use super::equipment::{EQUIPMENT_STOCK_LIMIT, EquipmentAction, EquipmentKind};
use super::ids::{CityId, FactionId, OfficerId};
use super::items::{ITEM_STACK_LIMIT, ItemAction, ItemKind};
use super::model::CommandKind;
use super::model::{GameState, TroopPool};
use super::stories::{StoryChapter, StoryRecord, story_context_error};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GameEvent {
    pub id: String,
    pub sequence: u64,
    pub year: i32,
    pub month: u8,
    pub turn: u32,
    pub kind: GameEventKind,
    pub severity: GameEventSeverity,
    pub scope: GameEventScope,
    pub title: String,
    pub summary: String,
    pub detail: String,
    pub outcome_text: String,
    pub city_id: Option<CityId>,
    pub faction_id: Option<FactionId>,
    pub related_faction_id: Option<FactionId>,
    pub officer_id: Option<OfficerId>,
    pub template_id: Option<String>,
    pub story: Option<StoryRecord>,
    pub viewed: bool,
    pub popup_pending: bool,
    pub resolution: EventResolution,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum GameEventKind {
    CityDevelopment,
    Battle,
    CityCaptured,
    FactionDestroyed,
    TechnologyCompleted,
    HistoricalLife,
    OfficerLifecycle,
    Succession,
    Famine,
    NaturalDisaster,
    PublicOrder,
    Economy,
    Military,
    Diplomacy,
    Opportunity,
    GameStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum GameEventSeverity {
    Info,
    Important,
    Warning,
    Critical,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum GameEventScope {
    Player,
    World,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum EventResolution {
    NoneRequired,
    PendingDecision {
        deadline_turn: u32,
        default_choice_id: String,
        choices: Vec<EventChoice>,
    },
    Resolved {
        choice_id: Option<String>,
        label: String,
        turn: u32,
    },
    Expired {
        choice_id: String,
        label: String,
        turn: u32,
    },
    Cancelled {
        reason: String,
        turn: u32,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EventChoice {
    pub id: String,
    pub label: String,
    pub description: String,
    pub outcome_text: String,
    pub requirements: EventChoiceRequirements,
    pub effects: EventChoiceEffects,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventChoiceRequirements {
    pub city_items: BTreeMap<ItemKind, u32>,
    pub city_gold: i32,
    pub city_food: i32,
    pub city_materials: i32,
    pub dynamic: Vec<DynamicEventRequirement>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventChoiceEffects {
    pub city_equipment: BTreeMap<EquipmentKind, u32>,
    pub city_items: BTreeMap<ItemKind, i32>,
    pub city_gold: i32,
    pub city_food: i32,
    pub city_materials: i32,
    pub city_order: i32,
    pub city_population: i32,
    pub dynamic: Vec<DynamicEventEffect>,
    pub set_faction_ruler_id: Option<super::ids::OfficerId>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DynamicEventRequirement {
    pub kind: DynamicEventRequirementKind,
    pub amount: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DynamicEventRequirementKind {
    CityGold,
    CityFood,
    CityMaterials,
    CityTroops,
    CityOrder,
    CityPopulation,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DynamicEventEffect {
    pub kind: DynamicEventEffectKind,
    pub amount: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DynamicEventEffectKind {
    CityGold,
    CityFood,
    CityMaterials,
    CityOrder,
    CityPopulation,
    CityPopulationPercent,
    CityTraining,
    CityAgriculture,
    CityCommerce,
    CityDefense,
    CityTroops,
    CityTroopsPercent,
    CityWoundedTroops,
    DiplomaticScore,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DynamicEventTemplate {
    pub opening_only: bool,
    pub story: Option<StoryChapter>,
    pub id: String,
    pub kind: GameEventKind,
    pub severity: GameEventSeverity,
    pub scope: GameEventScope,
    pub target_scope: DynamicEventTargetScope,
    pub base_weight: u32,
    pub target_cooldown_turns: u32,
    pub deadline_turns: u32,
    pub enabled: bool,
    pub title: String,
    pub summary: String,
    pub detail: String,
    pub conditions: Vec<DynamicEventCondition>,
    pub weight_modifiers: Vec<DynamicEventWeightModifier>,
    pub choices: Vec<DynamicEventChoice>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DynamicEventTargetScope {
    PlayerCity,
    AiCity,
    AnyCity,
    BorderCity,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DynamicEventCondition {
    pub kind: DynamicEventConditionKind,
    pub min_value: Option<i32>,
    pub max_value: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum DynamicEventConditionKind {
    CityFoodBelowPopulationThreshold,
    CityFoodAtLeast,
    CityOrderAtMost,
    CityOrderAtLeast,
    CityPopulationAtLeast,
    CityTroopsAtLeast,
    CityDefenseAtLeast,
    CityTrainingAtMost,
    CityAgricultureAtLeast,
    CityCommerceAtLeast,
    MonthRange,
    AdjacentEnemy,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DynamicEventWeightModifier {
    pub kind: DynamicEventConditionKind,
    pub min_value: Option<i32>,
    pub max_value: Option<i32>,
    pub multiplier_percent: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DynamicEventChoice {
    pub id: String,
    pub label: String,
    pub description: String,
    pub outcome_text: String,
    pub is_default: bool,
    pub requirements: EventChoiceRequirements,
    pub effects: EventChoiceEffects,
}

#[derive(Clone, Debug)]
pub struct GameEventDraft {
    pub kind: GameEventKind,
    pub severity: GameEventSeverity,
    pub scope: GameEventScope,
    pub title: String,
    pub summary: String,
    pub detail: String,
    pub city_id: Option<CityId>,
    pub faction_id: Option<FactionId>,
    pub officer_id: Option<OfficerId>,
    pub resolution: EventResolution,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EventError {
    #[error("事件 {0} 不存在")]
    NotFound(String),
    #[error("事件 {0} 不需要决策")]
    NoDecisionRequired(String),
    #[error("事件 {event_id} 没有选项 {choice_id}")]
    InvalidChoice { event_id: String, choice_id: String },
    #[error("{0}")]
    RequirementsNotMet(String),
}

pub fn record_game_event(state: &mut GameState, draft: GameEventDraft) -> String {
    record_game_event_with_metadata(state, draft, None, None)
}

pub fn record_game_event_with_metadata(
    state: &mut GameState,
    draft: GameEventDraft,
    template_id: Option<String>,
    related_faction_id: Option<FactionId>,
) -> String {
    state.next_event_sequence += 1;
    let sequence = state.next_event_sequence;
    let id = format!("event-{sequence}");
    state.events.push(GameEvent {
        id: id.clone(),
        sequence,
        year: state.year,
        month: state.month,
        turn: state.turn,
        kind: draft.kind,
        severity: draft.severity,
        scope: draft.scope,
        title: draft.title,
        summary: draft.summary,
        detail: draft.detail,
        outcome_text: String::new(),
        city_id: draft.city_id,
        faction_id: draft.faction_id,
        related_faction_id,
        officer_id: draft.officer_id,
        template_id,
        story: None,
        viewed: false,
        popup_pending: true,
        resolution: draft.resolution,
    });
    id
}

pub fn dismiss_event_popup(state: &mut GameState, event_id: &str) -> Result<(), EventError> {
    let event = event_mut(state, event_id)?;
    event.popup_pending = false;
    event.viewed = true;
    Ok(())
}

pub fn mark_event_viewed(state: &mut GameState, event_id: &str) -> Result<(), EventError> {
    let event = event_mut(state, event_id)?;
    event.viewed = true;
    event.popup_pending = false;
    Ok(())
}

/// Acknowledges records without making or dismissing any pending decision.
pub fn acknowledge_event_records(state: &mut GameState, event_ids: &[String]) -> usize {
    let ids: BTreeSet<_> = event_ids.iter().map(String::as_str).collect();
    let mut count = 0;
    for event in &mut state.events {
        if ids.contains(event.id.as_str())
            && !matches!(event.resolution, EventResolution::PendingDecision { .. })
            && (!event.viewed || event.popup_pending)
        {
            event.viewed = true;
            event.popup_pending = false;
            count += 1;
        }
    }
    count
}

pub fn resolve_event_decision(
    state: &mut GameState,
    event_id: &str,
    choice_id: &str,
) -> Result<(), EventError> {
    if state.status != super::model::GameStatus::Running {
        return Err(EventError::RequirementsNotMet(
            "游戏已经结束，无法处理决策".into(),
        ));
    }
    let event_index = event_index(state, event_id)?;
    let choice = pending_choice(&state.events[event_index], choice_id)?;
    apply_choice_effects(state, event_index, &choice, DecisionOutcome::Resolved)
}

/// The same checks are used by both decision surfaces and actual resolution.
pub fn validate_event_decision(
    state: &GameState,
    event_id: &str,
    choice_id: &str,
) -> Result<(), EventError> {
    if state.status != super::model::GameStatus::Running {
        return Err(EventError::RequirementsNotMet(
            "游戏已经结束，无法处理决策".into(),
        ));
    }
    let index = event_index(state, event_id)?;
    let choice = pending_choice(&state.events[index], choice_id)?;
    if choice.effects.set_faction_ruler_id.is_some() {
        let event = &state.events[index];
        let eligible = choice
            .effects
            .set_faction_ruler_id
            .as_deref()
            .and_then(|id| state.officers.get(id))
            .is_some_and(|officer| {
                Some(&officer.faction_id) == event.faction_id.as_ref()
                    && officer.is_active()
                    && officer.is_adult_at(state.year)
            });
        return if eligible {
            Ok(())
        } else {
            Err(EventError::RequirementsNotMet("继承人当前不可继位".into()))
        };
    }
    validate_city_choice(state, &state.events[index], &choice)
}

pub fn available_city_item_count(state: &GameState, city_id: &str, item: ItemKind) -> u32 {
    let reserved = state
        .pending_commands
        .iter()
        .filter(|command| {
            command.city_id == city_id
                && state
                    .cities
                    .get(city_id)
                    .is_some_and(|city| city.faction_id == command.issuer_faction_id)
        })
        .map(|command| match &command.kind {
            CommandKind::Provision {
                item: pending,
                action: ItemAction::Use | ItemAction::Sell,
            } if *pending == item => 1,
            CommandKind::Transfer { stock, .. } => stock.item_count(item),
            _ => 0,
        })
        .fold(0u32, u32::saturating_add);
    state.item_count(city_id, item).saturating_sub(reserved)
}

fn validate_city_choice(
    state: &GameState,
    event: &GameEvent,
    choice: &EventChoice,
) -> Result<(), EventError> {
    if let Some(reason) = story_context_error(state, event) {
        return Err(EventError::RequirementsNotMet(reason));
    }
    let city = event
        .city_id
        .as_deref()
        .and_then(|id| state.cities.get(id))
        .ok_or_else(|| EventError::RequirementsNotMet("目标城池已不存在".into()))?;
    let faction = event
        .faction_id
        .as_deref()
        .unwrap_or(&state.player_faction_id);
    if city.faction_id != faction {
        return Err(EventError::RequirementsNotMet(
            "目标城池已不属事件势力".into(),
        ));
    }
    let available = super::commands::available_city_resources(state, &city.id)
        .map_err(|error| EventError::RequirementsNotMet(error.to_string()))?;
    let mut spendable = city.clone();
    spendable.gold = available.gold;
    spendable.food = available.food;
    spendable.materials = available.materials;
    if !city_meets_choice_requirements(&spendable, &choice.requirements) {
        return Err(EventError::RequirementsNotMet(format!(
            "{} 可用资源或条件不足，无法执行 {}；请检查已提交军令与外交承诺",
            city.name, choice.label
        )));
    }
    for item in ItemKind::ALL {
        let required = choice
            .requirements
            .city_items
            .get(&item)
            .copied()
            .unwrap_or(0);
        let delta = choice.effects.city_items.get(&item).copied().unwrap_or(0);
        let needed = required.max(if delta < 0 { delta.unsigned_abs() } else { 0 });
        let available = available_city_item_count(state, &city.id, item);
        if needed > available {
            return Err(EventError::RequirementsNotMet(format!(
                "{}需要 {needed} 份{}，扣除待发使用、出售与运输军令后可用 {available} 份",
                city.name,
                item.name()
            )));
        }
        let reserved_purchases = state.pending_commands.iter().filter(|command| {
            command.city_id == city.id && command.issuer_faction_id == city.faction_id
                && matches!(command.kind, CommandKind::Provision { item: pending, action: ItemAction::Purchase } if pending == item)
        }).count();
        let after = i64::from(state.item_count(&city.id, item)) + i64::from(delta);
        if delta > 0
            && after + reserved_purchases.min(ITEM_STACK_LIMIT as usize) as i64
                > i64::from(ITEM_STACK_LIMIT)
        {
            return Err(EventError::RequirementsNotMet(format!(
                "{}库存余量不足（含待发购置，上限 {ITEM_STACK_LIMIT}）",
                item.name()
            )));
        }
        if delta > 0 && super::commands::besieging_faction_id(state, &city.id).is_some() {
            return Err(EventError::RequirementsNotMet(
                "城池被围，无法接收新送达的物资".into(),
            ));
        }
    }
    for (equipment, count) in &choice.effects.city_equipment {
        if *count == 0 {
            continue;
        }
        let purchases = state.pending_commands.iter().filter(|command| {
            command.city_id == city.id && command.issuer_faction_id == city.faction_id
                && matches!(command.kind, CommandKind::Outfit { equipment: pending, action: EquipmentAction::Purchase | EquipmentAction::Unequip } if pending == *equipment)
        }).count();
        // Equipping another implement can also return this one to the stockroom.
        let swaps = state
            .pending_commands
            .iter()
            .filter(|command| {
                command.city_id == city.id
                    && command.issuer_faction_id == city.faction_id
                    && matches!(
                        command.kind,
                        CommandKind::Outfit {
                            action: EquipmentAction::Equip,
                            ..
                        }
                    )
                    && command
                        .officer_id
                        .as_ref()
                        .and_then(|id| state.officers.get(id))
                        .is_some_and(|officer| officer.equipment == Some(*equipment))
            })
            .count();
        if u64::from(state.equipment_count(&city.id, *equipment))
            + u64::from(*count)
            + purchases as u64
            + swaps as u64
            > u64::from(EQUIPMENT_STOCK_LIMIT)
        {
            return Err(EventError::RequirementsNotMet(format!(
                "{}库存余量不足（含待发购置及回收，上限 {EQUIPMENT_STOCK_LIMIT}）",
                equipment.name()
            )));
        }
        if super::commands::besieging_faction_id(state, &city.id).is_some() {
            return Err(EventError::RequirementsNotMet(
                "城池被围，无法接收新送达的器具".into(),
            ));
        }
    }
    if choice
        .effects
        .dynamic
        .iter()
        .any(|effect| effect.kind == DynamicEventEffectKind::DiplomaticScore && effect.amount != 0)
        && event.related_faction_id.is_none()
    {
        return Err(EventError::RequirementsNotMet("事件缺少相关势力".into()));
    }
    Ok(())
}

pub fn expire_due_event_decisions(state: &mut GameState) {
    if state.status != super::model::GameStatus::Running {
        return;
    }
    let now_turn = state.turn;
    let due: Vec<(usize, String)> = state
        .events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| {
            due_default_choice(event, now_turn).map(|(id, _)| (index, id.to_owned()))
        })
        .collect();

    for (event_index, default_choice_id) in due {
        let choice = match pending_choice(&state.events[event_index], &default_choice_id) {
            Ok(choice) => choice,
            Err(_) => {
                set_cancelled(state, event_index, "默认选项不可用");
                continue;
            }
        };
        if let Err(error) =
            apply_choice_effects(state, event_index, &choice, DecisionOutcome::Expired)
        {
            set_cancelled(
                state,
                event_index,
                &format!("到期默认处理无法执行：{error}"),
            );
        }
    }
}

fn due_default_choice(event: &GameEvent, turn: u32) -> Option<(&str, &[EventChoice])> {
    match &event.resolution {
        EventResolution::PendingDecision {
            deadline_turn,
            default_choice_id,
            choices,
        } if *deadline_turn <= turn => Some((default_choice_id, choices)),
        _ => None,
    }
}

pub(crate) fn due_player_event_decisions(
    state: &GameState,
) -> impl Iterator<Item = (&GameEvent, Option<&EventChoice>)> {
    state.events.iter().filter_map(|event| {
        if event.scope != GameEventScope::Player {
            return None;
        }
        let (default_id, choices) = due_default_choice(event, state.turn)?;
        Some((event, choices.iter().find(|choice| choice.id == default_id)))
    })
}

pub fn pending_event_count(state: &GameState) -> usize {
    state
        .events
        .iter()
        .filter(|event| matches!(event.resolution, EventResolution::PendingDecision { .. }))
        .count()
}

pub fn unread_event_count(state: &GameState) -> usize {
    state.events.iter().filter(|event| !event.viewed).count()
}

pub fn popup_event_id(state: &GameState) -> Option<&str> {
    let pending = state
        .events
        .iter()
        .filter(|event| event.popup_pending && event.scope == GameEventScope::Player)
        .filter_map(|event| {
            if let EventResolution::PendingDecision { deadline_turn, .. } = event.resolution {
                Some((deadline_turn, event.sequence, event))
            } else {
                None
            }
        })
        .min_by_key(|(deadline, sequence, _)| (*deadline, *sequence));
    if let Some((_, _, event)) = pending {
        return Some(&event.id);
    }
    // Older records remain unread in the journal, without obstructing current news.
    state
        .events
        .iter()
        .filter(|event| {
            event.popup_pending
                && event_activity_turn(event) <= state.turn
                && state.turn.saturating_sub(event_activity_turn(event)) <= 1
                && !matches!(event.resolution, EventResolution::PendingDecision { .. })
        })
        .max_by_key(|event| {
            (
                match event.severity {
                    GameEventSeverity::Critical => 3,
                    GameEventSeverity::Warning => 2,
                    GameEventSeverity::Important => 1,
                    GameEventSeverity::Info => 0,
                },
                event.sequence,
            )
        })
        .map(|event| event.id.as_str())
}

/// A story interrupted today is new news, even if its chapter began earlier.
pub fn event_activity_turn(event: &GameEvent) -> u32 {
    event
        .story
        .as_ref()
        .and_then(|story| story.interrupted_turn)
        .unwrap_or(event.turn)
        .max(event.turn)
}

pub fn has_pending_famine_for_city(state: &GameState, city_id: &str) -> bool {
    state.events.iter().any(|event| {
        event.kind == GameEventKind::Famine
            && event.city_id.as_deref() == Some(city_id)
            && matches!(event.resolution, EventResolution::PendingDecision { .. })
    })
}

pub fn has_pending_dynamic_event_for_city(
    state: &GameState,
    template_id: &str,
    city_id: &str,
) -> bool {
    state.events.iter().any(|event| {
        event.template_id.as_deref() == Some(template_id)
            && event.city_id.as_deref() == Some(city_id)
            && matches!(event.resolution, EventResolution::PendingDecision { .. })
    })
}

pub fn has_pending_player_dynamic_event(state: &GameState) -> bool {
    state.events.iter().any(|event| {
        event.template_id.is_some()
            && event.scope == GameEventScope::Player
            && matches!(event.resolution, EventResolution::PendingDecision { .. })
    })
}

fn event_mut<'a>(
    state: &'a mut GameState,
    event_id: &str,
) -> Result<&'a mut GameEvent, EventError> {
    state
        .events
        .iter_mut()
        .find(|event| event.id == event_id)
        .ok_or_else(|| EventError::NotFound(event_id.to_string()))
}

fn event_index(state: &GameState, event_id: &str) -> Result<usize, EventError> {
    state
        .events
        .iter()
        .position(|event| event.id == event_id)
        .ok_or_else(|| EventError::NotFound(event_id.to_string()))
}

fn pending_choice(event: &GameEvent, choice_id: &str) -> Result<EventChoice, EventError> {
    let EventResolution::PendingDecision { choices, .. } = &event.resolution else {
        return Err(EventError::NoDecisionRequired(event.id.clone()));
    };
    choices
        .iter()
        .find(|choice| choice.id == choice_id)
        .cloned()
        .ok_or_else(|| EventError::InvalidChoice {
            event_id: event.id.clone(),
            choice_id: choice_id.to_string(),
        })
}

#[derive(Clone, Copy)]
enum DecisionOutcome {
    Resolved,
    Expired,
}

fn apply_choice_effects(
    state: &mut GameState,
    event_index: usize,
    choice: &EventChoice,
    outcome: DecisionOutcome,
) -> Result<(), EventError> {
    if choice.effects.set_faction_ruler_id.is_some() {
        return apply_succession_choice_effects(state, event_index, choice, outcome);
    }

    if let Some(reason) = story_context_error(state, &state.events[event_index]) {
        set_cancelled(state, event_index, &reason);
        return Ok(());
    }

    let event_id = state.events[event_index].id.clone();
    let Some(city_id) = state.events[event_index].city_id.clone() else {
        set_cancelled(state, event_index, "事件缺少目标城池");
        return Ok(());
    };
    let expected_faction_id = state.events[event_index]
        .faction_id
        .clone()
        .unwrap_or_else(|| state.player_faction_id.clone());

    {
        let Some(city) = state.cities.get(&city_id) else {
            set_cancelled(state, event_index, "目标城池已不存在");
            return Ok(());
        };
        if city.faction_id != expected_faction_id {
            set_cancelled(state, event_index, "目标城池已不属事件势力");
            return Ok(());
        }
    }
    validate_city_choice(state, &state.events[event_index], choice)?;

    let diplomatic_delta: i32 = choice
        .effects
        .dynamic
        .iter()
        .filter(|effect| effect.kind == DynamicEventEffectKind::DiplomaticScore)
        .map(|effect| effect.amount)
        .sum();
    let related_faction_id = if diplomatic_delta != 0 {
        let Some(related_faction_id) = state.events[event_index].related_faction_id.clone() else {
            set_cancelled(state, event_index, "事件缺少相关势力");
            return Ok(());
        };
        Some(related_faction_id)
    } else {
        None
    };

    let city = state.cities.get_mut(&city_id).ok_or_else(|| {
        EventError::RequirementsNotMet(format!("事件 {event_id} 的目标城池已不存在"))
    })?;
    city.gold = city.gold.saturating_add(choice.effects.city_gold);
    city.food = city.food.saturating_add(choice.effects.city_food);
    city.materials = city.materials.saturating_add(choice.effects.city_materials);
    city.order = apply_i32_to_u8(city.order, choice.effects.city_order, 0, 100);
    city.population = apply_i32_to_u32(city.population, choice.effects.city_population);
    apply_dynamic_city_effects(
        city,
        choice
            .effects
            .dynamic
            .iter()
            .filter(|effect| effect.kind != DynamicEventEffectKind::DiplomaticScore),
    );
    city.clamp_fields();

    for (item, delta) in &choice.effects.city_items {
        let stock = state
            .city_items
            .entry(city_id.clone())
            .or_default()
            .entry(*item)
            .or_default();
        *stock = (i64::from(*stock) + i64::from(*delta)) as u32;
    }
    for (equipment, count) in &choice.effects.city_equipment {
        if *count > 0 {
            *state
                .city_equipment
                .entry(city_id.clone())
                .or_default()
                .entry(*equipment)
                .or_default() += count;
        }
    }

    if let Some(related_faction_id) = related_faction_id {
        let relation = state.relation_mut(&expected_faction_id, &related_faction_id);
        relation.score = (i32::from(relation.score) + diplomatic_delta).clamp(-100, 100) as i16;
    }

    let turn = state.turn;
    let label = choice.label.clone();
    state.events[event_index].viewed = true;
    state.events[event_index].popup_pending = false;
    state.events[event_index].outcome_text = choice.outcome_text.clone();
    state.events[event_index].resolution = match outcome {
        DecisionOutcome::Resolved => EventResolution::Resolved {
            choice_id: Some(choice.id.clone()),
            label,
            turn,
        },
        DecisionOutcome::Expired => EventResolution::Expired {
            choice_id: choice.id.clone(),
            label,
            turn,
        },
    };
    Ok(())
}

fn apply_succession_choice_effects(
    state: &mut GameState,
    event_index: usize,
    choice: &EventChoice,
    outcome: DecisionOutcome,
) -> Result<(), EventError> {
    let Some(faction_id) = state.events[event_index].faction_id.clone() else {
        set_cancelled(state, event_index, "事件缺少目标势力");
        return Ok(());
    };
    let Some(new_ruler_id) = choice.effects.set_faction_ruler_id.clone() else {
        set_cancelled(state, event_index, "事件缺少继承人");
        return Ok(());
    };

    {
        let Some(officer) = state.officers.get(&new_ruler_id) else {
            set_cancelled(state, event_index, "继承人已不存在");
            return Ok(());
        };
        if officer.faction_id != faction_id
            || !officer.is_active()
            || !officer.is_adult_at(state.year)
        {
            set_cancelled(state, event_index, "继承人当前不可继位");
            return Ok(());
        }
    }

    let Some(faction) = state.factions.get_mut(&faction_id) else {
        set_cancelled(state, event_index, "目标势力已不存在");
        return Ok(());
    };
    faction.ruler_id = new_ruler_id.clone();
    faction.heir_id = Some(new_ruler_id);

    let turn = state.turn;
    let label = choice.label.clone();
    state.events[event_index].viewed = true;
    state.events[event_index].popup_pending = false;
    state.events[event_index].outcome_text = choice.outcome_text.clone();
    state.events[event_index].resolution = match outcome {
        DecisionOutcome::Resolved => EventResolution::Resolved {
            choice_id: Some(choice.id.clone()),
            label,
            turn,
        },
        DecisionOutcome::Expired => EventResolution::Expired {
            choice_id: choice.id.clone(),
            label,
            turn,
        },
    };
    Ok(())
}

fn set_cancelled(state: &mut GameState, event_index: usize, reason: &str) {
    if let Some(story) = &mut state.events[event_index].story {
        story.interruption = Some(reason.into());
        story.interrupted_turn = Some(state.turn);
    }
    state.events[event_index].viewed = true;
    state.events[event_index].popup_pending = false;
    state.events[event_index].resolution = EventResolution::Cancelled {
        reason: reason.to_string(),
        turn: state.turn,
    };
}

fn apply_i32_to_u8(value: u8, delta: i32, min: u8, max: u8) -> u8 {
    (i32::from(value) + delta).clamp(i32::from(min), i32::from(max)) as u8
}

fn apply_i32_to_u32(value: u32, delta: i32) -> u32 {
    if delta >= 0 {
        value.saturating_add(delta as u32)
    } else {
        value.saturating_sub(delta.unsigned_abs())
    }
}

fn city_meets_choice_requirements(
    city: &super::city::City,
    requirements: &EventChoiceRequirements,
) -> bool {
    if city.gold < requirements.city_gold
        || city.food < requirements.city_food
        || city.materials < requirements.city_materials
    {
        return false;
    }

    requirements
        .dynamic
        .iter()
        .all(|requirement| match requirement.kind {
            DynamicEventRequirementKind::CityGold => city.gold >= requirement.amount,
            DynamicEventRequirementKind::CityFood => city.food >= requirement.amount,
            DynamicEventRequirementKind::CityMaterials => city.materials >= requirement.amount,
            DynamicEventRequirementKind::CityTroops => {
                city.troops.total() >= requirement.amount.max(0) as u32
            }
            DynamicEventRequirementKind::CityOrder => i32::from(city.order) >= requirement.amount,
            DynamicEventRequirementKind::CityPopulation => {
                city.population >= requirement.amount.max(0) as u32
            }
        })
}

fn apply_dynamic_city_effects<'a>(
    city: &mut super::city::City,
    effects: impl Iterator<Item = &'a DynamicEventEffect>,
) {
    for effect in effects {
        match effect.kind {
            DynamicEventEffectKind::CityGold => city.gold = city.gold.saturating_add(effect.amount),
            DynamicEventEffectKind::CityFood => city.food = city.food.saturating_add(effect.amount),
            DynamicEventEffectKind::CityMaterials => {
                city.materials = city.materials.saturating_add(effect.amount)
            }
            DynamicEventEffectKind::CityOrder => {
                city.order = apply_i32_to_u8(city.order, effect.amount, 0, 100);
            }
            DynamicEventEffectKind::CityPopulation => {
                city.population = apply_i32_to_u32(city.population, effect.amount);
            }
            DynamicEventEffectKind::CityPopulationPercent => {
                let delta = percent_delta(city.population, effect.amount);
                city.population = apply_i32_to_u32(city.population, delta);
            }
            DynamicEventEffectKind::CityTraining => {
                city.training = apply_i32_to_u8(city.training, effect.amount, 0, 100);
            }
            DynamicEventEffectKind::CityAgriculture => {
                city.agriculture = apply_i32_to_u16(city.agriculture, effect.amount, 0, 999);
            }
            DynamicEventEffectKind::CityCommerce => {
                city.commerce = apply_i32_to_u16(city.commerce, effect.amount, 0, 999);
            }
            DynamicEventEffectKind::CityDefense => {
                city.defense = apply_i32_to_u16(city.defense, effect.amount, 0, 999);
            }
            DynamicEventEffectKind::CityTroops => {
                apply_i32_to_troop_pool(&mut city.troops, effect.amount);
            }
            DynamicEventEffectKind::CityTroopsPercent => {
                let delta = percent_delta(city.troops.total(), effect.amount);
                apply_i32_to_troop_pool(&mut city.troops, delta);
            }
            DynamicEventEffectKind::CityWoundedTroops => {
                apply_i32_to_troop_pool(&mut city.wounded_troops, effect.amount);
            }
            DynamicEventEffectKind::DiplomaticScore => {}
        }
    }
}

fn apply_i32_to_u16(value: u16, delta: i32, min: u16, max: u16) -> u16 {
    (i32::from(value) + delta).clamp(i32::from(min), i32::from(max)) as u16
}

fn apply_i32_to_troop_pool(pool: &mut TroopPool, delta: i32) {
    if delta >= 0 {
        pool.add_total_preserving_ratio(delta as u32);
    } else {
        pool.saturating_sub_pool(pool.loss_pool(delta.unsigned_abs()));
    }
}

fn percent_delta(value: u32, percent: i32) -> i32 {
    let magnitude = (i64::from(value) * i64::from(percent.unsigned_abs()) / 100)
        .min(i64::from(i32::MAX)) as i32;
    if percent >= 0 { magnitude } else { -magnitude }
}
