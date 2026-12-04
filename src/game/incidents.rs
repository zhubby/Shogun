use super::city::City;
use super::events::{
    DynamicEventChoice, DynamicEventCondition, DynamicEventConditionKind, DynamicEventTargetScope,
    DynamicEventTemplate, EventChoice, EventResolution, GameEventDraft, GameEventScope,
    GameEventSeverity, has_pending_dynamic_event_for_city, has_pending_player_dynamic_event,
    record_game_event_with_metadata, resolve_event_decision,
};
use super::history_db::HistoricalCatalog;
use super::ids::{CityId, FactionId};
use super::model::{
    GameState, TurnReport, deterministic_hash_seed, deterministic_index_seed,
    deterministic_percent_seed,
};
use super::stories::{
    StoryProgress, StoryRecord, selected_story_link, story_context_error, story_progress,
};

const PLAYER_GLOBAL_COOLDOWN_KEY: &str = "dynamic:player:global";
const AI_GLOBAL_COOLDOWN_KEY: &str = "dynamic:ai:global";
const PLAYER_COOLDOWN_MIN_TURNS: u32 = 4;
const PLAYER_COOLDOWN_SPAN: usize = 3;
const AI_INCIDENT_CHANCE_PERCENT: u32 = 25;

#[derive(Clone)]
struct IncidentCandidate {
    template: DynamicEventTemplate,
    city_id: CityId,
    faction_id: FactionId,
    related_faction_id: Option<FactionId>,
    weight: u32,
    previous_event_id: Option<String>,
}

impl IncidentCandidate {
    fn starts_personal_story_arc(&self) -> bool {
        self.template.story.as_ref().is_some_and(|story| {
            story.chapter == 1 && story.subject_officer_id.is_some() && !story.next.is_empty()
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IncidentAudience {
    Player,
    Ai,
}

pub fn trigger_dynamic_incidents(
    state: &mut GameState,
    catalog: &dyn HistoricalCatalog,
    report: &mut TurnReport,
) {
    if state.status != super::model::GameStatus::Running {
        return;
    }
    clear_expired_cooldowns(state);
    let templates = match catalog.dynamic_event_templates() {
        Ok(templates) => templates,
        Err(error) => {
            report.warning(format!("读取动态事件失败: {error}"));
            return;
        }
    };

    interrupt_invalid_stories(state, report);
    if !has_pending_player_dynamic_event(state)
        && let Some(candidate) = story_continuation(state, &templates, report)
    {
        record_player_incident(state, candidate, report);
        return;
    }

    if !has_pending_player_dynamic_event(state)
        && !cooldown_active(state, PLAYER_GLOBAL_COOLDOWN_KEY)
        && let Some(candidate) =
            select_incident_candidate(state, &templates, IncidentAudience::Player)
    {
        record_player_incident(state, candidate, report);
        return;
    }

    if cooldown_active(state, AI_GLOBAL_COOLDOWN_KEY)
        || deterministic_percent_seed(
            &state.scenario_id,
            &state.turn.to_string(),
            "dynamic-ai-incident",
        ) >= AI_INCIDENT_CHANCE_PERCENT
    {
        return;
    }

    if let Some(candidate) = select_incident_candidate(state, &templates, IncidentAudience::Ai) {
        record_ai_incident(state, candidate, report);
    }
}

fn select_incident_candidate(
    state: &GameState,
    templates: &[DynamicEventTemplate],
    audience: IncidentAudience,
) -> Option<IncidentCandidate> {
    let mut candidates = Vec::new();
    for template in templates
        .iter()
        .filter(|template| template.enabled && !template.opening_only)
    {
        if let Some(story) = &template.story
            && (audience != IncidentAudience::Player
                || story.chapter != 1
                || state.turn < 6
                || state.events.iter().any(|event| {
                    event
                        .story
                        .as_ref()
                        .is_some_and(|s| s.chapter.story_id == story.story_id)
                })
                || state.events.iter().any(|event| {
                    matches!(
                        story_progress(state, event),
                        Some(StoryProgress::Pending | StoryProgress::Waiting { .. })
                    )
                }))
        {
            continue;
        }
        if audience == IncidentAudience::Ai && !records_ai_world_event(template) {
            continue;
        }
        if default_choice(template).is_none() {
            continue;
        }
        for city in state.cities.values() {
            if template
                .story
                .as_ref()
                .and_then(|story| story.subject_officer_id.as_ref())
                .is_some_and(|id| {
                    state.officers.get(id).is_none_or(|officer| {
                        !officer.is_active()
                            || !officer.is_adult_at(state.year)
                            || officer.faction_id != city.faction_id
                            || officer.city_id.as_deref() != Some(&city.id)
                    })
                })
                || (template.story.is_some()
                    && super::commands::besieging_faction_id(state, &city.id).is_some())
            {
                continue;
            }
            if !city_matches_audience(state, city, &template.target_scope, audience) {
                continue;
            }
            let related_faction_id = related_faction_for_template(state, city, template);
            if matches!(template.target_scope, DynamicEventTargetScope::BorderCity)
                && related_faction_id.is_none()
            {
                continue;
            }
            if cooldown_active(state, &target_cooldown_key(&template.id, &city.id))
                || has_pending_dynamic_event_for_city(state, &template.id, &city.id)
                || !template.conditions.iter().all(|condition| {
                    condition_matches(state, city, related_faction_id.as_deref(), condition)
                })
            {
                continue;
            }

            let weight = adjusted_weight(state, city, related_faction_id.as_deref(), template);
            if weight == 0 {
                continue;
            }
            candidates.push(IncidentCandidate {
                template: template.clone(),
                city_id: city.id.clone(),
                faction_id: city.faction_id.clone(),
                related_faction_id,
                weight,
                previous_event_id: None,
            });
        }
    }

    if candidates
        .iter()
        .any(IncidentCandidate::starts_personal_story_arc)
    {
        candidates.retain(IncidentCandidate::starts_personal_story_arc);
    }
    select_weighted_candidate(state, candidates, audience)
}

fn record_player_incident(
    state: &mut GameState,
    candidate: IncidentCandidate,
    report: &mut TurnReport,
) {
    let Some(default_choice) = default_choice(&candidate.template) else {
        return;
    };
    record_incident_event(
        state,
        &candidate,
        GameEventScope::Player,
        EventResolution::PendingDecision {
            deadline_turn: state.turn + candidate.template.deadline_turns,
            default_choice_id: default_choice.id.clone(),
            choices: event_choices(state, &candidate),
        },
    );
    set_player_cooldown(state);
    set_target_cooldown(state, &candidate);
    if let Some(event) = state.events.last() {
        report.info(format!("《{}》{}", event.title, event.summary));
    }
}

pub(super) fn record_scenario_opening(
    state: &mut GameState,
    city_id: CityId,
    template: DynamicEventTemplate,
) -> Result<(), String> {
    if !template.opening_only
        || template
            .story
            .as_ref()
            .is_none_or(|story| story.chapter != 1)
        || default_choice(&template).is_none()
        || state
            .cities
            .get(&city_id)
            .is_none_or(|city| city.faction_id != state.player_faction_id)
    {
        return Err(format!("剧本开场事件配置无效：{}", template.id));
    }
    let candidate = IncidentCandidate {
        template,
        city_id,
        faction_id: state.player_faction_id.clone(),
        related_faction_id: None,
        weight: 1,
        previous_event_id: None,
    };
    let mut report = TurnReport::new(state);
    record_player_incident(state, candidate, &mut report);
    Ok(())
}

fn record_ai_incident(
    state: &mut GameState,
    candidate: IncidentCandidate,
    report: &mut TurnReport,
) {
    let Some(default_choice) = default_choice(&candidate.template) else {
        return;
    };
    let event_id = record_incident_event(
        state,
        &candidate,
        candidate.template.scope.clone(),
        EventResolution::PendingDecision {
            deadline_turn: state.turn,
            default_choice_id: default_choice.id.clone(),
            choices: event_choices(state, &candidate),
        },
    );
    if let Err(error) = resolve_event_decision(state, &event_id, &default_choice.id) {
        let title = render_template_text(state, &candidate, &candidate.template.title);
        report.warning(format!("《{title}》未能按默认选项处理（{error}）"));
    }
    set_cooldown(state, AI_GLOBAL_COOLDOWN_KEY.to_string(), 4);
    set_target_cooldown(state, &candidate);
}

fn record_incident_event(
    state: &mut GameState,
    candidate: &IncidentCandidate,
    scope: GameEventScope,
    resolution: EventResolution,
) -> String {
    let id = record_game_event_with_metadata(
        state,
        GameEventDraft {
            kind: candidate.template.kind.clone(),
            severity: candidate.template.severity.clone(),
            scope,
            title: render_template_text(state, candidate, &candidate.template.title),
            summary: render_template_text(state, candidate, &candidate.template.summary),
            detail: render_template_text(state, candidate, &candidate.template.detail),
            city_id: Some(candidate.city_id.clone()),
            faction_id: Some(candidate.faction_id.clone()),
            officer_id: candidate
                .template
                .story
                .as_ref()
                .and_then(|s| s.subject_officer_id.clone())
                .or_else(|| {
                    incident_governor(state, &candidate.city_id).map(|officer| officer.id.clone())
                }),
            resolution,
        },
        Some(candidate.template.id.clone()),
        candidate.related_faction_id.clone(),
    );
    if let Some(event) = state.events.last_mut() {
        event.story = candidate.template.story.clone().map(|chapter| StoryRecord {
            chapter,
            previous_event_id: candidate.previous_event_id.clone(),
            interruption: None,
            interrupted_turn: None,
        });
    }
    id
}

fn interrupt_invalid_stories(state: &mut GameState, report: &mut TurnReport) {
    let invalid: Vec<_> = state
        .events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| {
            matches!(
                story_progress(state, event),
                Some(StoryProgress::Pending | StoryProgress::Waiting { .. })
            )
            .then(|| story_context_error(state, event))
            .flatten()
            .map(|reason| (index, reason))
        })
        .collect();
    for (index, reason) in invalid {
        if let Some(story) = &mut state.events[index].story {
            story.interruption = Some(reason.clone());
            story.interrupted_turn = Some(state.turn);
        }
        if matches!(
            state.events[index].resolution,
            EventResolution::PendingDecision { .. }
        ) {
            state.events[index].resolution = EventResolution::Cancelled {
                reason: reason.clone(),
                turn: state.turn,
            };
        }
        state.events[index].popup_pending = true;
        state.events[index].viewed = false;
        report.info(format!("{}：{reason}", state.events[index].title));
    }
}

fn story_continuation(
    state: &mut GameState,
    templates: &[DynamicEventTemplate],
    report: &mut TurnReport,
) -> Option<IncidentCandidate> {
    let mut due: Vec<_> = state
        .events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| match story_progress(state, event) {
            Some(StoryProgress::Waiting { due_turn }) if due_turn <= state.turn => {
                Some((due_turn, event.sequence, index))
            }
            _ => None,
        })
        .collect();
    due.sort();
    for (_, _, index) in due {
        let event = &state.events[index];
        let (link, _) = selected_story_link(event)?;
        let story = event.story.as_ref()?;
        let next = templates.iter().find(|template| {
            template.id == link.template_id
                && template.enabled
                && template.story.as_ref().is_some_and(|next| {
                    next.story_id == story.chapter.story_id
                        && next.chapter > story.chapter.chapter
                        && next.subject_officer_id == story.chapter.subject_officer_id
                })
                && default_choice(template).is_some()
        });
        if let Some(template) = next {
            return Some(IncidentCandidate {
                template: template.clone(),
                city_id: event.city_id.clone()?,
                faction_id: event.faction_id.clone()?,
                related_faction_id: event.related_faction_id.clone(),
                weight: 1,
                previous_event_id: Some(event.id.clone()),
            });
        }
        let reason = "当前资料库缺少可用的后续章节，故事中止";
        if let Some(story) = &mut state.events[index].story {
            story.interruption = Some(reason.into());
            story.interrupted_turn = Some(state.turn);
        }
        state.events[index].viewed = false;
        state.events[index].popup_pending = true;
        report.warning(format!("{}：{reason}", state.events[index].title));
    }
    None
}

fn event_choices(state: &GameState, candidate: &IncidentCandidate) -> Vec<EventChoice> {
    candidate
        .template
        .choices
        .iter()
        .map(|choice| EventChoice {
            id: choice.id.clone(),
            label: choice.label.clone(),
            description: choice.description.clone(),
            outcome_text: render_template_text(state, candidate, &choice.outcome_text),
            requirements: choice.requirements.clone(),
            effects: choice.effects.clone(),
        })
        .collect()
}

fn default_choice(template: &DynamicEventTemplate) -> Option<&DynamicEventChoice> {
    template.choices.iter().find(|choice| choice.is_default)
}

fn records_ai_world_event(template: &DynamicEventTemplate) -> bool {
    template.scope == GameEventScope::World
        && matches!(
            template.severity,
            GameEventSeverity::Important | GameEventSeverity::Critical
        )
}

fn city_matches_audience(
    state: &GameState,
    city: &City,
    target_scope: &DynamicEventTargetScope,
    audience: IncidentAudience,
) -> bool {
    let player_owned = city.faction_id == state.player_faction_id;
    match audience {
        IncidentAudience::Player => {
            player_owned
                && matches!(
                    target_scope,
                    DynamicEventTargetScope::PlayerCity
                        | DynamicEventTargetScope::AnyCity
                        | DynamicEventTargetScope::BorderCity
                )
        }
        IncidentAudience::Ai => {
            !player_owned
                && matches!(
                    target_scope,
                    DynamicEventTargetScope::AiCity
                        | DynamicEventTargetScope::AnyCity
                        | DynamicEventTargetScope::BorderCity
                )
        }
    }
}

fn related_faction_for_template(
    state: &GameState,
    city: &City,
    template: &DynamicEventTemplate,
) -> Option<FactionId> {
    if !matches!(template.target_scope, DynamicEventTargetScope::BorderCity)
        && !template
            .conditions
            .iter()
            .any(|condition| condition.kind == DynamicEventConditionKind::AdjacentEnemy)
    {
        return None;
    }
    let mut related = state
        .roads
        .iter()
        .filter_map(|road| {
            let neighbor_id = if road.from == city.id {
                Some(road.to.as_str())
            } else if road.to == city.id {
                Some(road.from.as_str())
            } else {
                None
            }?;
            let neighbor = state.cities.get(neighbor_id)?;
            (neighbor.faction_id != city.faction_id).then_some(neighbor.faction_id.clone())
        })
        .collect::<Vec<_>>();
    related.sort();
    related.dedup();
    if related.is_empty() {
        return None;
    }
    let index = deterministic_index_seed(
        &format!("{}:{}", state.scenario_id, state.turn),
        &city.id,
        &template.id,
        related.len(),
    );
    related.into_iter().nth(index)
}

fn adjusted_weight(
    state: &GameState,
    city: &City,
    related_faction_id: Option<&str>,
    template: &DynamicEventTemplate,
) -> u32 {
    let mut weight = u64::from(template.base_weight);
    for modifier in &template.weight_modifiers {
        if condition_matches(
            state,
            city,
            related_faction_id,
            &DynamicEventCondition {
                kind: modifier.kind.clone(),
                min_value: modifier.min_value,
                max_value: modifier.max_value,
            },
        ) {
            weight = weight.saturating_mul(u64::from(modifier.multiplier_percent)) / 100;
        }
    }
    weight.min(u64::from(u32::MAX)).max(1) as u32
}

fn select_weighted_candidate(
    state: &GameState,
    candidates: Vec<IncidentCandidate>,
    audience: IncidentAudience,
) -> Option<IncidentCandidate> {
    let total_weight = candidates
        .iter()
        .map(|candidate| u64::from(candidate.weight))
        .sum::<u64>();
    if total_weight == 0 {
        return None;
    }

    let salt = match audience {
        IncidentAudience::Player => "dynamic-player-candidate",
        IncidentAudience::Ai => "dynamic-ai-candidate",
    };
    let mut roll =
        deterministic_hash_seed(&state.scenario_id, &state.turn.to_string(), salt) % total_weight;
    for candidate in candidates {
        let weight = u64::from(candidate.weight);
        if roll < weight {
            return Some(candidate);
        }
        roll -= weight;
    }
    None
}

fn condition_matches(
    state: &GameState,
    city: &City,
    related_faction_id: Option<&str>,
    condition: &DynamicEventCondition,
) -> bool {
    match condition.kind {
        DynamicEventConditionKind::CityFoodBelowPopulationThreshold => {
            city.food < famine_food_threshold(city.population)
        }
        DynamicEventConditionKind::CityFoodAtLeast => {
            city.food >= condition.min_value.unwrap_or_default()
        }
        DynamicEventConditionKind::CityOrderAtMost => {
            i32::from(city.order) <= condition.max_value.unwrap_or(i32::MAX)
        }
        DynamicEventConditionKind::CityOrderAtLeast => {
            i32::from(city.order) >= condition.min_value.unwrap_or_default()
        }
        DynamicEventConditionKind::CityPopulationAtLeast => {
            city.population >= condition.min_value.unwrap_or_default().max(0) as u32
        }
        DynamicEventConditionKind::CityTroopsAtLeast => {
            city.troops.total() >= condition.min_value.unwrap_or_default().max(0) as u32
        }
        DynamicEventConditionKind::CityDefenseAtLeast => {
            i32::from(city.defense) >= condition.min_value.unwrap_or_default()
        }
        DynamicEventConditionKind::CityTrainingAtMost => {
            i32::from(city.training) <= condition.max_value.unwrap_or(i32::MAX)
        }
        DynamicEventConditionKind::CityAgricultureAtLeast => {
            i32::from(city.agriculture) >= condition.min_value.unwrap_or_default()
        }
        DynamicEventConditionKind::CityCommerceAtLeast => {
            i32::from(city.commerce) >= condition.min_value.unwrap_or_default()
        }
        DynamicEventConditionKind::MonthRange => {
            let month = i32::from(state.month);
            month >= condition.min_value.unwrap_or(1) && month <= condition.max_value.unwrap_or(12)
        }
        DynamicEventConditionKind::AdjacentEnemy => related_faction_id.is_some(),
    }
}

fn famine_food_threshold(population: u32) -> i32 {
    (population / 200).min(i32::MAX as u32) as i32
}

fn render_template_text(
    state: &GameState,
    candidate: &IncidentCandidate,
    template_text: &str,
) -> String {
    let city_name = state
        .cities
        .get(&candidate.city_id)
        .map(|city| city.name.as_str())
        .unwrap_or(candidate.city_id.as_str());
    let faction_name = state
        .factions
        .get(&candidate.faction_id)
        .map(|faction| faction.name.as_str())
        .unwrap_or(candidate.faction_id.as_str());
    let related_faction_name = candidate
        .related_faction_id
        .as_deref()
        .and_then(|faction_id| state.factions.get(faction_id))
        .map(|faction| faction.name.as_str())
        .or(candidate.related_faction_id.as_deref())
        .unwrap_or("邻近势力");

    template_text
        .replace("{city}", city_name)
        .replace("{faction}", faction_name)
        .replace("{related_faction}", related_faction_name)
        .replace(
            "{officer}",
            candidate
                .template
                .story
                .as_ref()
                .and_then(|story| story.subject_officer_id.as_ref())
                .and_then(|id| state.officers.get(id))
                .map(|officer| officer.name.as_str())
                .unwrap_or("本城吏员"),
        )
        .replace(
            "{governor}",
            &incident_governor(state, &candidate.city_id)
                .map(|officer| format!("太守{}", officer.name))
                .unwrap_or_else(|| "本城吏员".into()),
        )
}

fn incident_governor<'a>(
    state: &'a GameState,
    city_id: &str,
) -> Option<&'a super::officer::Officer> {
    let city = state.cities.get(city_id)?;
    city.governor_id
        .as_deref()
        .and_then(|id| state.officers.get(id))
        .filter(|officer| {
            officer.faction_id == city.faction_id
                && officer.city_id.as_deref() == Some(city_id)
                && officer.is_active()
        })
}

fn set_player_cooldown(state: &mut GameState) {
    let cooldown = PLAYER_COOLDOWN_MIN_TURNS
        + deterministic_index_seed(
            &state.scenario_id,
            &state.turn.to_string(),
            PLAYER_GLOBAL_COOLDOWN_KEY,
            PLAYER_COOLDOWN_SPAN,
        ) as u32;
    set_cooldown(state, PLAYER_GLOBAL_COOLDOWN_KEY.to_string(), cooldown);
}

fn set_target_cooldown(state: &mut GameState, candidate: &IncidentCandidate) {
    set_cooldown(
        state,
        target_cooldown_key(&candidate.template.id, &candidate.city_id),
        candidate.template.target_cooldown_turns,
    );
}

fn set_cooldown(state: &mut GameState, key: String, duration_turns: u32) {
    if duration_turns == 0 {
        return;
    }
    state
        .dynamic_event_cooldowns
        .insert(key, state.turn.saturating_add(duration_turns));
}

fn cooldown_active(state: &GameState, key: &str) -> bool {
    state
        .dynamic_event_cooldowns
        .get(key)
        .is_some_and(|until_turn| *until_turn >= state.turn)
}

fn clear_expired_cooldowns(state: &mut GameState) {
    let turn = state.turn;
    state
        .dynamic_event_cooldowns
        .retain(|_, until_turn| *until_turn >= turn);
}

fn target_cooldown_key(template_id: &str, city_id: &str) -> String {
    format!("dynamic:target:{template_id}:{city_id}")
}
