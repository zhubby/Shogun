use super::city::{
    CITY_MAX_LEVEL, City, CityMonthlyProjection, FacilityKind, city_core_upgrade_cost,
    facility_upgrade_cost,
};
use super::commands::{
    SortieForecast, appoint_official_post, available_city_resources, city_monthly_projection,
    command_capacity_for_officer, expedition_monthly_supply_for_troops,
    expedition_resupply_targets, expedition_supply_forecast, finished_game_report,
    officer_monthly_salary, recruit_cost_for_kind, resolve_command_batch,
    resolve_command_batch_with_generation, resolve_command_batch_with_history,
    resolve_command_batch_with_history_and_generation, sortie_forecast, sortie_targets,
    start_officer_recruitment, validate_command_for_state,
};
use super::equipment::{EquipmentAction, EquipmentKind};
use super::history_db::HistoricalCatalog;
use super::ids::{CityId, FactionId, OfficerId, OfficialPostId, WILD_FACTION_ID};
use super::items::{ItemAction, ItemKind};
use super::model::*;
use super::officer::{Officer, OfficerStatus, official_post_spec, official_rank_salary_bonus};
use super::personnel::OfficerGenerationProvider;
use super::study::{OFFICER_STUDY_GOLD, StudyFocus, officer_study_forecast};
use super::technology::ensure_faction_technology_states;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub trait AiProvider {
    fn decide(&self, request: AiDecisionRequest) -> AiDecisionResponse;
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AiDecisionRequest {
    pub turn: u32,
    pub year: i32,
    pub month: u8,
    pub faction_id: FactionId,
    pub cities: Vec<City>,
    pub officers: Vec<Officer>,
    pub roads: Vec<Road>,
    pub army_movements: Vec<ArmyMovement>,
    pub diplomacy: Vec<DiplomaticRelation>,
    #[serde(default)]
    pub city_monthly_projections: BTreeMap<CityId, CityMonthlyProjection>,
    #[serde(default)]
    pub city_items: BTreeMap<CityId, BTreeMap<ItemKind, u32>>,
    #[serde(default)]
    pub city_equipment: BTreeMap<CityId, BTreeMap<EquipmentKind, u32>>,
    #[serde(default)]
    pub ruler_id: Option<OfficerId>,
    #[serde(default)]
    pub busy_officer_ids: BTreeSet<OfficerId>,
    #[serde(default)]
    pub recruitment_target_ids: BTreeSet<OfficerId>,
    #[serde(default)]
    pub sortie_offers: Vec<AiSortieOffer>,
    #[serde(default)]
    pub expedition_resupply_offers: BTreeMap<CityId, Vec<Command>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiSortieOffer {
    pub command: Command,
    pub forecast: SortieForecast,
}

impl AiDecisionRequest {
    pub fn from_state(state: &GameState, faction_id: &str) -> Self {
        let city_monthly_projections = state
            .cities_for_faction(faction_id)
            .into_iter()
            .map(|city| (city.id.clone(), city_monthly_projection(state, city)))
            .collect();
        let expedition_resupply_offers =
            build_expedition_resupply_offers(state, faction_id, &city_monthly_projections);
        Self {
            turn: state.turn,
            year: state.year,
            month: state.month,
            faction_id: faction_id.to_string(),
            cities: state.cities.values().cloned().collect(),
            officers: state.officers.values().cloned().collect(),
            roads: state.roads.clone(),
            army_movements: state.army_movements.clone(),
            diplomacy: state.diplomacy.values().cloned().collect(),
            city_monthly_projections,
            city_items: state.city_items.clone(),
            city_equipment: state.city_equipment.clone(),
            ruler_id: state
                .factions
                .get(faction_id)
                .map(|faction| faction.ruler_id.clone()),
            busy_officer_ids: state
                .pending_officer_ids()
                .into_iter()
                .map(str::to_string)
                .collect(),
            recruitment_target_ids: state
                .officer_recruitments
                .iter()
                .map(|task| task.target_officer_id.clone())
                .collect(),
            sortie_offers: build_sortie_offers(state, faction_id),
            expedition_resupply_offers,
        }
    }
}

fn build_expedition_resupply_offers(
    state: &GameState,
    faction_id: &str,
    projections: &BTreeMap<CityId, CityMonthlyProjection>,
) -> BTreeMap<CityId, Vec<Command>> {
    let mut offers = BTreeMap::new();
    if !state.army_movements.iter().any(|army| {
        army.issuer_faction_id == faction_id
            && army.siege_started_turn.is_some()
            && army.food_supply < expedition_monthly_supply_for_troops(army.troops)
    }) {
        return offers;
    }

    for city in state.cities_for_faction(faction_id) {
        if state
            .pending_commands
            .iter()
            .any(|command| command.city_id == city.id)
            || state.army_movements.iter().any(|army| {
                army.kind == ArmyMovementKind::Expedition
                    && army.issuer_faction_id != faction_id
                    && army.target_city_id == city.id
                    && army.arrival_turn <= state.turn.saturating_add(1)
            })
        {
            continue;
        }
        let mut targets = expedition_resupply_targets(state, &city.id);
        if targets.is_empty() {
            continue;
        }
        let Some(projection) = projections.get(&city.id) else {
            continue;
        };
        let Ok(resources) = available_city_resources(state, &city.id) else {
            continue;
        };
        let reserve = 800i32.saturating_add(projection.net_food.saturating_neg().max(0));
        if resources.food <= reserve {
            continue;
        }
        let surplus = resources.food.abs_diff(reserve);
        targets.sort_by_key(|&army| {
            (
                std::cmp::Reverse(army.troops.total()),
                army.commander_id.as_str(),
            )
        });

        for army in targets {
            let monthly_food = expedition_monthly_supply_for_troops(army.troops);
            let defender = &state.cities[&army.target_city_id];
            if army.food_supply >= monthly_food
                || army.troops.total() < defender.troops.total().div_ceil(2).max(400)
                || surplus < monthly_food - army.food_supply
                || state.pending_commands.iter().any(|command| {
                    expedition_support_target(command) == Some(army.commander_id.as_str())
                })
            {
                continue;
            }
            let food = (monthly_food.saturating_mul(3) - army.food_supply).min(surplus);
            for officer in state.officers_in_city(&city.id) {
                let command = Command {
                    issuer_faction_id: faction_id.to_string(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind: CommandKind::ResupplyExpedition {
                        target_commander_id: army.commander_id.clone(),
                        food,
                    },
                };
                if validate_command_for_state(state, &command).is_ok() {
                    offers
                        .entry(city.id.clone())
                        .or_insert_with(Vec::new)
                        .push(command);
                }
            }
        }
    }
    offers
}

fn expedition_support_target(command: &Command) -> Option<&str> {
    match &command.kind {
        CommandKind::ResupplyExpedition {
            target_commander_id,
            ..
        } => Some(target_commander_id),
        CommandKind::RecallExpedition => command.officer_id.as_deref(),
        _ => None,
    }
}

fn build_sortie_offers(state: &GameState, faction_id: &str) -> Vec<AiSortieOffer> {
    let mut offers = Vec::new();
    for city in state.cities_for_faction(faction_id) {
        let targets = sortie_targets(state, &city.id);
        if targets.is_empty() {
            continue;
        }
        for officer in state
            .officers_in_city(&city.id)
            .into_iter()
            .filter(|officer| officer.is_active() && officer.faction_id == faction_id)
        {
            for kind in TroopKind::ALL {
                let amount = city
                    .troops
                    .get(kind)
                    .min(command_capacity_for_officer(officer));
                if amount == 0 {
                    continue;
                }
                for target in &targets {
                    let command = Command {
                        issuer_faction_id: faction_id.into(),
                        city_id: city.id.clone(),
                        officer_id: Some(officer.id.clone()),
                        kind: CommandKind::Sortie {
                            target_commander_id: target.commander_id.clone(),
                            kind,
                            amount,
                        },
                    };
                    if let Ok(forecast) = sortie_forecast(state, &command) {
                        offers.push(AiSortieOffer { command, forecast });
                    }
                }
            }
        }
    }
    offers
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiDecisionResponse {
    pub commands: Vec<Command>,
    pub diagnostics: Vec<String>,
    #[serde(default)]
    pub official_appointments: Vec<AiOfficialAppointment>,
    #[serde(default)]
    pub officer_recruitments: Vec<AiOfficerRecruitment>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiOfficerRecruitment {
    pub city_id: CityId,
    pub recruiter_officer_id: OfficerId,
    pub target_officer_id: OfficerId,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiOfficialAppointment {
    pub officer_id: OfficerId,
    pub office_id: OfficialPostId,
}

impl AiDecisionResponse {
    pub fn empty(message: impl Into<String>) -> Self {
        Self {
            commands: Vec::new(),
            diagnostics: vec![message.into()],
            official_appointments: Vec::new(),
            officer_recruitments: Vec::new(),
        }
    }

    pub fn from_json_str(input: &str) -> Self {
        match serde_json::from_str(input) {
            Ok(response) => response,
            Err(error) => Self::empty(format!("AI JSON 解析失败: {error}")),
        }
    }
}

#[derive(Default)]
pub struct MockAiProvider {
    pub scripted: BTreeMap<FactionId, String>,
}

impl AiProvider for MockAiProvider {
    fn decide(&self, request: AiDecisionRequest) -> AiDecisionResponse {
        self.scripted
            .get(&request.faction_id)
            .map(|json| AiDecisionResponse::from_json_str(json))
            .unwrap_or_else(|| AiDecisionResponse::empty("Mock AI 无命令"))
    }
}

#[derive(Default)]
pub struct RuleBasedAiProvider;

impl AiProvider for RuleBasedAiProvider {
    fn decide(&self, mut request: AiDecisionRequest) -> AiDecisionResponse {
        let official_appointments = plan_military_appointments(&request);
        let officer_count = request
            .officers
            .iter()
            .filter(|officer| officer.is_active() && officer.faction_id == request.faction_id)
            .count();
        let city_count = request
            .cities
            .iter()
            .filter(|city| city.faction_id == request.faction_id)
            .count();
        let mut officer_recruitments = if officer_count < city_count * 2 {
            plan_officer_recruitments(&request, &BTreeSet::new(), true)
        } else {
            Vec::new()
        };
        request.recruitment_target_ids.extend(
            officer_recruitments
                .iter()
                .map(|plan| plan.target_officer_id.clone()),
        );
        let mut used_officers: BTreeSet<_> = officer_recruitments
            .iter()
            .map(|plan| plan.recruiter_officer_id.clone())
            .collect();
        let mut commands = recall_exhausted_expeditions(&request);
        let recall_cities: BTreeSet<_> = commands
            .iter()
            .map(|command| command.city_id.clone())
            .collect();
        for command in &commands {
            if let Some(id) = &command.officer_id {
                used_officers.insert(id.clone());
            }
        }
        let mut diagnostics = Vec::new();

        for city in request
            .cities
            .iter()
            .filter(|city| city.faction_id == request.faction_id)
        {
            if recall_cities.contains(&city.id) {
                continue;
            }
            let officers: Vec<&Officer> = request
                .officers
                .iter()
                .filter(|officer| {
                    officer.faction_id == request.faction_id
                        && officer.is_active()
                        && officer.city_id.as_deref() == Some(city.id.as_str())
                        && !used_officers.contains(&officer.id)
                        && !request.busy_officer_ids.contains(&officer.id)
                })
                .collect();
            if officers.is_empty() {
                diagnostics.push(format!("{} 无可行动武将", city.name));
                continue;
            }

            if let Some(kind) = emergency_supply_command(&request, city) {
                let officer = best_politician(&officers);
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind,
                });
                continue;
            }

            if let Some(offer) = request
                .sortie_offers
                .iter()
                .filter(|offer| {
                    offer.command.city_id == city.id
                        && offer.command.issuer_faction_id == request.faction_id
                        && officers
                            .iter()
                            .any(|officer| Some(&officer.id) == offer.command.officer_id.as_ref())
                        && offer.forecast.sortie_losses.total().saturating_mul(4)
                            <= city.troops.total()
                        && (offer.forecast.enemy_remaining == 0
                            || offer.forecast.enemy_losses.total()
                                >= offer
                                    .forecast
                                    .sortie_losses
                                    .total()
                                    .saturating_mul(3)
                                    .div_ceil(2))
                })
                .max_by_key(|offer| {
                    (
                        offer.forecast.enemy_remaining == 0,
                        i64::from(offer.forecast.enemy_losses.total())
                            - i64::from(offer.forecast.sortie_losses.total()),
                    )
                })
            {
                if let Some(id) = &offer.command.officer_id {
                    used_officers.insert(id.clone());
                }
                diagnostics.push(format!(
                    "{} 出城迎击，预计敌损 {}、己损 {}",
                    city.name,
                    offer.forecast.enemy_losses.total(),
                    offer.forecast.sortie_losses.total()
                ));
                commands.push(offer.command.clone());
                continue;
            }

            if let Some(kind) = economic_recovery_command(&request, city) {
                let officer = best_politician(&officers);
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind,
                });
                continue;
            }

            if city.order < 55 && city.gold >= 80 {
                let officer = best_politician(&officers);
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind: CommandKind::Develop {
                        focus: DevelopmentFocus::Order,
                    },
                });
                continue;
            }

            if let Some(command) = request
                .expedition_resupply_offers
                .get(&city.id)
                .into_iter()
                .flatten()
                .find(|offer| {
                    let Some(target) = expedition_support_target(offer) else {
                        return false;
                    };
                    officers
                        .iter()
                        .any(|officer| offer.officer_id.as_ref() == Some(&officer.id))
                        && !commands
                            .iter()
                            .any(|planned| expedition_support_target(planned) == Some(target))
                })
            {
                if let Some(id) = &command.officer_id {
                    used_officers.insert(id.clone());
                }
                commands.push(command.clone());
                continue;
            }

            if let Some(officer) = governor_replacement(&request, city, &officers) {
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind: CommandKind::AppointGovernor {
                        target_officer_id: officer.id.clone(),
                    },
                });
                continue;
            }

            if let Some(command) = logistics_command(&request, city, &officers, &commands) {
                if let Some(officer_id) = &command.officer_id {
                    used_officers.insert(officer_id.clone());
                }
                if let CommandKind::Transfer { officer_ids, .. } = &command.kind {
                    used_officers.extend(officer_ids.iter().cloned());
                }
                diagnostics.push(format!(
                    "{} 分派人才与后勤：{}",
                    city.name,
                    command.summary()
                ));
                commands.push(command);
                continue;
            }

            if let Some(target_id) = best_attack_target(&request, city, &officers) {
                let assignments = ai_expedition_assignments(city, &officers);
                let mut troops = TroopPool::default();
                for assignment in &assignments {
                    troops.add(assignment.troop_kind, assignment.troops);
                }
                if let Some(commander) = assignments.first()
                    && let Some(food_supply) =
                        ai_expedition_food_supply(&request, city, &target_id, troops)
                {
                    used_officers.extend(
                        assignments
                            .iter()
                            .map(|assignment| assignment.officer_id.clone()),
                    );
                    commands.push(Command {
                        issuer_faction_id: request.faction_id.clone(),
                        city_id: city.id.clone(),
                        officer_id: Some(commander.officer_id.clone()),
                        kind: CommandKind::Expedition {
                            target_city_id: target_id,
                            assignments,
                            food_supply,
                        },
                    });
                    continue;
                }
                diagnostics.push(format!("{} 存粮不足，暂缓出征并继续经营", city.name));
            }

            if let Some((officer, kind)) = equipment_command(&request, city, &officers) {
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind,
                });
                continue;
            }

            if let Some(kind) = best_construction_command(&request, city) {
                let officer = best_politician(&officers);
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind,
                });
                continue;
            }

            if city.training < 55 && !city.troops.is_empty() && city.gold >= 40 {
                let officer = best_leader(&officers);
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind: CommandKind::Train,
                });
                continue;
            }

            let desired_garrison = if desired_city_staff(&request, city) == 4 {
                frontier_reinforcement_target(&request, city).max(8_000)
            } else {
                6_000
            };
            let recruit_amount = city
                .sustainable_recruitment_room()
                .min(
                    desired_garrison.saturating_sub(
                        city.troops
                            .total()
                            .saturating_add(city.wounded_troops.total()),
                    ),
                )
                .min(800);
            let recruit_cost = recruit_cost_for_kind(TroopKind::Infantry, recruit_amount);
            if recruit_amount >= 100
                && city.gold >= recruit_cost.gold
                && city.food >= recruit_cost.food
                && city.population > 10_000
            {
                let officer = best_politician(&officers);
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind: CommandKind::Recruit {
                        kind: TroopKind::Infantry,
                        amount: recruit_amount,
                    },
                });
                continue;
            }

            if let Some((officer, focus)) = study_candidate(&request, city, &officers) {
                used_officers.insert(officer.id.clone());
                commands.push(Command {
                    issuer_faction_id: request.faction_id.clone(),
                    city_id: city.id.clone(),
                    officer_id: Some(officer.id.clone()),
                    kind: CommandKind::Study { focus },
                });
                continue;
            }

            if city.gold < 80 {
                if let Some(kind) = surplus_stock_sale(&request, city) {
                    let officer = best_politician(&officers);
                    used_officers.insert(officer.id.clone());
                    diagnostics.push(format!("{} 出售多余府库储备，月末回笼库金", city.name));
                    commands.push(Command {
                        issuer_faction_id: request.faction_id.clone(),
                        city_id: city.id.clone(),
                        officer_id: Some(officer.id.clone()),
                        kind,
                    });
                    continue;
                }
                diagnostics.push(format!("{} 库金不足，暂缓内政并等待后勤", city.name));
                continue;
            }
            let officer = best_politician(&officers);
            used_officers.insert(officer.id.clone());
            commands.push(Command {
                issuer_faction_id: request.faction_id.clone(),
                city_id: city.id.clone(),
                officer_id: Some(officer.id.clone()),
                kind: CommandKind::Develop {
                    focus: if city.agriculture <= city.commerce {
                        DevelopmentFocus::Agriculture
                    } else {
                        DevelopmentFocus::Commerce
                    },
                },
            });
        }

        let remaining_recruitments = 2usize.saturating_sub(officer_recruitments.len());
        officer_recruitments.extend(
            plan_officer_recruitments(&request, &used_officers, false)
                .into_iter()
                .take(remaining_recruitments),
        );
        AiDecisionResponse {
            commands,
            diagnostics,
            official_appointments,
            officer_recruitments,
        }
    }
}

fn study_candidate<'a>(
    request: &AiDecisionRequest,
    city: &City,
    officers: &[&'a Officer],
) -> Option<(&'a Officer, StudyFocus)> {
    let projection = request.city_monthly_projections.get(&city.id)?;
    if !request.turn.is_multiple_of(3)
        || officers.len() < 2
        || city.gold < 1_000 + OFFICER_STUDY_GOLD
        || city.food < 3_000
        || city.order < 75
        || (!city.troops.is_empty() && city.training < 70)
        || projection.net_gold < 40
        || projection.net_food < 0
        || desired_city_staff(request, city) == 4
        || request.army_movements.iter().any(|army| {
            army.kind == ArmyMovementKind::Expedition
                && army.target_city_id == city.id
                && army.issuer_faction_id != request.faction_id
        })
    {
        return None;
    }
    for (focus, target) in [
        (StudyFocus::Politics, 85),
        (StudyFocus::Leadership, 90),
        (StudyFocus::Intelligence, 85),
        (StudyFocus::Strength, 90),
        (StudyFocus::Charm, 85),
    ] {
        if let Some(officer) = officers
            .iter()
            .copied()
            .filter(|officer| {
                officer.is_adult_at(request.year)
                    && (60..target).contains(&focus.value(officer.unassisted_stats()))
                    && officer_study_forecast(officer, focus).is_ok()
            })
            .max_by_key(|officer| {
                (
                    focus.value(officer.unassisted_stats()),
                    std::cmp::Reverse(officer.id.as_str()),
                )
            })
        {
            return Some((officer, focus));
        }
    }
    None
}

pub fn finish_turn_with_ai<P: AiProvider>(state: &mut GameState, provider: &P) -> TurnReport {
    if let Some(report) = finished_game_report(state) {
        return report;
    }
    ensure_faction_technology_states(state);
    let (commands, notes) = pending_and_ai_commands(state, provider);
    let report = resolve_command_batch(state, commands);
    report_ai_preparation(state, report, notes)
}

pub fn finish_turn_with_ai_with_generation<P: AiProvider>(
    state: &mut GameState,
    provider: &P,
    generator: &dyn OfficerGenerationProvider,
) -> TurnReport {
    if let Some(report) = finished_game_report(state) {
        return report;
    }
    ensure_faction_technology_states(state);
    let (commands, notes) = pending_and_ai_commands(state, provider);
    let report = resolve_command_batch_with_generation(state, commands, generator);
    report_ai_preparation(state, report, notes)
}

pub fn finish_turn_with_ai_with_history<P: AiProvider, C: HistoricalCatalog>(
    state: &mut GameState,
    provider: &P,
    catalog: &C,
) -> TurnReport {
    if let Some(report) = finished_game_report(state) {
        return report;
    }
    ensure_faction_technology_states(state);
    let (commands, notes) = pending_and_ai_commands(state, provider);
    let report = resolve_command_batch_with_history(state, commands, catalog);
    report_ai_preparation(state, report, notes)
}

pub fn finish_turn_with_ai_with_history_and_generation<P: AiProvider, C: HistoricalCatalog>(
    state: &mut GameState,
    provider: &P,
    catalog: &C,
    generator: &dyn OfficerGenerationProvider,
) -> TurnReport {
    if let Some(report) = finished_game_report(state) {
        return report;
    }
    ensure_faction_technology_states(state);
    let (commands, notes) = pending_and_ai_commands(state, provider);
    let report =
        resolve_command_batch_with_history_and_generation(state, commands, catalog, generator);
    report_ai_preparation(state, report, notes)
}

fn pending_and_ai_commands<P: AiProvider>(
    state: &mut GameState,
    provider: &P,
) -> (Vec<Command>, Vec<ReportEntry>) {
    let mut commands = state.pending_commands.clone();
    let mut notes = Vec::new();
    let ai_factions: Vec<FactionId> = state
        .factions
        .values()
        .filter(|faction| {
            faction.controlled_by == Controller::RuleAi && state.faction_alive(&faction.id)
        })
        .map(|faction| faction.id.clone())
        .collect();

    for faction_id in ai_factions {
        let request = AiDecisionRequest::from_state(state, &faction_id);
        let response = provider.decide(request);
        for appointment in response.official_appointments {
            let result = appoint_official_post(
                state,
                &faction_id,
                &appointment.officer_id,
                &appointment.office_id,
            );
            let (severity, message) = match result {
                Ok(()) => {
                    let name = state
                        .officers
                        .get(&appointment.officer_id)
                        .map(|officer| officer.name.as_str())
                        .unwrap_or("武将");
                    let office = official_post_spec(&appointment.office_id)
                        .map(|spec| spec.name)
                        .unwrap_or("官职");
                    (
                        ReportSeverity::Info,
                        format!("{name} 获任{office}，统兵上限与俸禄依官阶调整"),
                    )
                }
                Err(error) => (ReportSeverity::Warning, format!("AI 任官被拒绝：{error}")),
            };
            notes.push(ReportEntry { severity, message });
        }
        for plan in response.officer_recruitments {
            let result = start_officer_recruitment(
                state,
                &faction_id,
                &plan.city_id,
                &plan.recruiter_officer_id,
                &plan.target_officer_id,
            );
            let (severity, message) = match result {
                Ok(_) => (ReportSeverity::Info, "AI 开始寻访在野人才".to_string()),
                Err(error) => (ReportSeverity::Warning, format!("AI 登用被拒绝：{error}")),
            };
            notes.push(ReportEntry { severity, message });
        }
        commands.extend(
            response
                .commands
                .into_iter()
                .filter(|command| command.issuer_faction_id == faction_id),
        );
    }
    (commands, notes)
}

fn report_ai_preparation(
    state: &mut GameState,
    mut report: TurnReport,
    notes: Vec<ReportEntry>,
) -> TurnReport {
    if !notes.is_empty() {
        report.entries.splice(0..0, notes);
        if let Some(saved) = state
            .reports
            .last_mut()
            .filter(|saved| saved.turn == report.turn)
        {
            *saved = report.clone();
        }
    }
    report
}

fn plan_officer_recruitments(
    request: &AiDecisionRequest,
    used_officers: &BTreeSet<OfficerId>,
    allow_sole_officer: bool,
) -> Vec<AiOfficerRecruitment> {
    let mut targets: Vec<_> = request
        .officers
        .iter()
        .filter(|officer| {
            officer.status == OfficerStatus::Wild
                && officer.faction_id == WILD_FACTION_ID
                && officer.is_adult_at(request.year)
                && !request.recruitment_target_ids.contains(&officer.id)
                && officer.city_id.as_ref().is_some_and(|id| {
                    request
                        .cities
                        .iter()
                        .any(|city| city.id == *id && city.faction_id == request.faction_id)
                })
        })
        .collect();
    targets.sort_by_key(|officer| {
        (
            std::cmp::Reverse(
                officer
                    .effective_stats()
                    .leadership
                    .max(officer.effective_stats().politics),
            ),
            &officer.id,
        )
    });
    let mut plans = Vec::new();
    for city in request
        .cities
        .iter()
        .filter(|city| city.faction_id == request.faction_id)
    {
        if city_is_besieged(request, &city.id) || city.order < 55 || city.food < 300 {
            continue;
        }
        let local: Vec<_> = request
            .officers
            .iter()
            .filter(|officer| {
                officer.is_active()
                    && officer.faction_id == request.faction_id
                    && officer.city_id.as_deref() == Some(city.id.as_str())
            })
            .collect();
        if (allow_sole_officer && local.len() != 1) || (!allow_sole_officer && local.len() < 2) {
            continue;
        }
        let Some(recruiter) = local
            .into_iter()
            .filter(|officer| {
                !request.busy_officer_ids.contains(&officer.id)
                    && !used_officers.contains(&officer.id)
                    && (allow_sole_officer
                        || (request.ruler_id.as_deref() != Some(officer.id.as_str())
                            && city.governor_id.as_deref() != Some(officer.id.as_str())))
            })
            .max_by_key(|officer| {
                (
                    u16::from(officer.effective_stats().charm)
                        + u16::from(officer.effective_stats().politics),
                    std::cmp::Reverse(&officer.id),
                )
            })
        else {
            continue;
        };
        let Some(target) = targets.first().copied() else {
            break;
        };
        plans.push(AiOfficerRecruitment {
            city_id: city.id.clone(),
            recruiter_officer_id: recruiter.id.clone(),
            target_officer_id: target.id.clone(),
        });
        targets.remove(0);
        if plans.len() == 2 {
            break;
        }
    }
    plans
}

fn governor_replacement<'a>(
    request: &AiDecisionRequest,
    city: &City,
    officers: &[&'a Officer],
) -> Option<&'a Officer> {
    if desired_city_staff(request, city) != 2 || officers.len() < 2 {
        return None;
    }
    let governor = officers
        .iter()
        .copied()
        .find(|officer| city.governor_id.as_deref() == Some(officer.id.as_str()))?;
    if request.ruler_id.as_deref() == Some(governor.id.as_str())
        || governor.effective_stats().leadership < 70
        || officers.iter().any(|officer| {
            officer.id != governor.id
                && u16::from(officer.effective_stats().leadership) + 10
                    > u16::from(governor.effective_stats().leadership)
        })
    {
        return None;
    }
    let reachable = friendly_reachable_cities(request, &city.id);
    if !request.cities.iter().any(|target| {
        target.faction_id == request.faction_id
            && reachable.contains(&target.id)
            && desired_city_staff(request, target) == 4
            && request
                .officers
                .iter()
                .filter(|officer| {
                    officer.is_active()
                        && officer.faction_id == request.faction_id
                        && officer.city_id.as_deref() == Some(target.id.as_str())
                })
                .count()
                < 4
    }) {
        return None;
    }
    officers
        .iter()
        .copied()
        .filter(|officer| {
            officer.id != governor.id
                && u16::from(officer.effective_stats().politics)
                    >= u16::from(governor.effective_stats().politics) + 10
        })
        .max_by_key(|officer| {
            (
                officer.effective_stats().politics,
                std::cmp::Reverse(&officer.id),
            )
        })
}

fn plan_military_appointments(request: &AiDecisionRequest) -> Vec<AiOfficialAppointment> {
    let mut candidates: Vec<_> = request
        .officers
        .iter()
        .filter(|officer| {
            officer.faction_id == request.faction_id
                && officer.is_active()
                && officer.office_id.is_none()
                && officer.effective_stats().leadership >= 60
                && !request.busy_officer_ids.contains(&officer.id)
                && officer.city_id.as_ref().is_some_and(|id| {
                    request.cities.iter().any(|city| {
                        city.id == *id
                            && city.faction_id == request.faction_id
                            && city.troops.total() >= 4_000
                            && desired_city_staff(request, city) == 4
                    })
                })
        })
        .collect();
    candidates.sort_by_key(|officer| {
        (
            std::cmp::Reverse(
                u16::from(officer.effective_stats().leadership) * 3
                    + u16::from(officer.effective_stats().strength),
            ),
            &officer.id,
        )
    });
    let mut salaries: BTreeMap<&str, i32> = BTreeMap::new();
    for officer in request
        .officers
        .iter()
        .filter(|officer| officer.faction_id == request.faction_id && officer.is_active())
    {
        if let Some(city_id) = officer.city_id.as_deref() {
            *salaries.entry(city_id).or_default() += officer_monthly_salary(officer);
        }
    }
    let mut assigned = BTreeSet::new();
    let mut plans = Vec::new();
    for office_id in [
        "da_jiangjun",
        "piaoqi_jiangjun",
        "cheqi_jiangjun",
        "wei_jiangjun",
        "qian_jiangjun",
        "zuo_jiangjun",
        "you_jiangjun",
        "hou_jiangjun",
    ] {
        if request.officers.iter().any(|officer| {
            officer.faction_id == request.faction_id
                && officer.is_active()
                && officer.office_id.as_deref() == Some(office_id)
        }) {
            continue;
        }
        let Some(spec) = official_post_spec(office_id) else {
            continue;
        };
        let bonus = official_rank_salary_bonus(spec.rank);
        let candidate = candidates.iter().copied().find(|officer| {
            let Some(city_id) = officer.city_id.as_deref() else {
                return false;
            };
            !assigned.contains(&officer.id)
                && request.cities.iter().any(|city| {
                    city.id == city_id
                        && city.gold
                            >= 300 + (salaries.get(city_id).copied().unwrap_or(0) + bonus) * 3
                })
        });
        if let Some(officer) = candidate {
            assigned.insert(officer.id.clone());
            if let Some(city_id) = officer.city_id.as_deref() {
                *salaries.entry(city_id).or_default() += bonus;
            }
            plans.push(AiOfficialAppointment {
                officer_id: officer.id.clone(),
                office_id: office_id.to_string(),
            });
        }
    }
    plans
}

pub fn legal_ai_commands(state: &GameState, response: &AiDecisionResponse) -> Vec<Command> {
    response
        .commands
        .iter()
        .filter(|command| validate_command_for_state(state, command).is_ok())
        .cloned()
        .collect()
}

fn recall_exhausted_expeditions(request: &AiDecisionRequest) -> Vec<Command> {
    let mut commands = Vec::new();
    let mut used_cities = BTreeSet::new();
    for movement in request.army_movements.iter().filter(|movement| {
        movement.issuer_faction_id == request.faction_id
            && movement.kind == ArmyMovementKind::Expedition
            && movement.siege_started_turn.is_some()
            && movement.troops.total() < 400
            && !request.busy_officer_ids.contains(&movement.commander_id)
    }) {
        let Some(target) = request
            .cities
            .iter()
            .find(|city| city.id == movement.target_city_id)
        else {
            continue;
        };
        let allied_troops: u32 = request
            .army_movements
            .iter()
            .filter(|other| {
                other.issuer_faction_id == request.faction_id
                    && other.kind == ArmyMovementKind::Expedition
                    && other.target_city_id == target.id
            })
            .map(|other| other.troops.total())
            .sum();
        if target.faction_id == request.faction_id
            || target.troops.total() <= movement.troops.total().saturating_mul(4)
            || allied_troops >= target.troops.total().saturating_mul(2)
        {
            continue;
        }
        if !request.officers.iter().any(|officer| {
            officer.id == movement.commander_id
                && officer.faction_id == request.faction_id
                && officer.is_active()
        }) {
            continue;
        }
        let reachable = friendly_reachable_cities(request, &target.id);
        let destination = request
            .cities
            .iter()
            .filter(|city| {
                city.faction_id == request.faction_id
                    && reachable.contains(&city.id)
                    && !used_cities.contains(&city.id)
            })
            .min_by_key(|city| {
                (
                    city.id != movement.source_city_id,
                    map_distance_li(target.position, city.position),
                    &city.id,
                )
            });
        if let Some(destination) = destination {
            used_cities.insert(destination.id.clone());
            commands.push(Command {
                issuer_faction_id: request.faction_id.clone(),
                city_id: destination.id.clone(),
                officer_id: Some(movement.commander_id.clone()),
                kind: CommandKind::RecallExpedition,
            });
        }
    }
    commands
}

fn logistics_command(
    request: &AiDecisionRequest,
    city: &City,
    officers: &[&Officer],
    planned: &[Command],
) -> Option<Command> {
    if officers.len() < 2 || city_is_besieged(request, &city.id) {
        return None;
    }
    let mut couriers: Vec<_> = officers
        .iter()
        .copied()
        .filter(|officer| {
            request.ruler_id.as_deref() != Some(officer.id.as_str())
                && city.governor_id.as_deref() != Some(officer.id.as_str())
        })
        .collect();
    couriers.sort_by(|a, b| {
        b.effective_stats()
            .politics
            .cmp(&a.effective_stats().politics)
            .then_with(|| a.id.cmp(&b.id))
    });
    let reachable = friendly_reachable_cities(request, &city.id);
    let targets: Vec<_> = request
        .cities
        .iter()
        .filter(|target| {
            target.id != city.id
                && target.faction_id == request.faction_id
                && reachable.contains(&target.id)
                && !request.army_movements.iter().any(|movement| {
                    movement.kind == ArmyMovementKind::Transfer
                        && movement.issuer_faction_id == request.faction_id
                        && movement.target_city_id == target.id
                })
                && !planned.iter().any(|command| {
                    matches!(&command.kind,
                CommandKind::Transfer { target_city_id, .. } if target_city_id == &target.id)
                })
        })
        .collect();
    let mut reserve = desired_city_staff(request, city);
    let understaffed = targets
        .iter()
        .copied()
        .filter_map(|target| {
            let present = request
                .officers
                .iter()
                .filter(|officer| {
                    officer.is_active()
                        && officer.faction_id == request.faction_id
                        && officer.city_id.as_deref() == Some(target.id.as_str())
                })
                .count();
            let desired = desired_city_staff(request, target);
            (present < desired).then(|| (target, desired - present, present == 0, desired))
        })
        .max_by_key(|(target, deficit, empty, desired)| {
            (
                *empty,
                *desired,
                *deficit,
                target.gold,
                target.population,
                std::cmp::Reverse(&target.id),
            )
        });
    if reserve == 2
        && understaffed.is_some_and(|(_, _, _, desired)| desired == 4)
        && couriers
            .iter()
            .any(|officer| officer.effective_stats().leadership >= 60)
    {
        reserve = 1;
    }
    let (target, officer_count, resources, troops) = if officers.len() > reserve
        && understaffed.is_some()
    {
        let (target, deficit, _, _) = understaffed?;
        let count = (officers.len() - reserve)
            .min(3)
            .min(couriers.len())
            .min(deficit);
        let resources = ResourceBundle {
            gold: (200 - target.gold).max(0).min((city.gold - 400).max(0)),
            food: (600 - target.food).max(0).min((city.food - 800).max(0)),
            materials: (150 - target.materials)
                .max(0)
                .min((city.materials - 300).max(0)),
        };
        (
            target,
            count.max(1),
            resources,
            rear_reinforcement_troops(request, city, target),
        )
    } else if desired_city_staff(request, city) == 2
        && city.troops.total() > 3_000
        && let Some(target) = targets
            .iter()
            .copied()
            .filter(|target| {
                desired_city_staff(request, target) == 4
                    && target
                        .troops
                        .total()
                        .saturating_add(target.wounded_troops.total())
                        < frontier_reinforcement_target(request, target)
            })
            .min_by_key(|target| (target.troops.total(), &target.id))
    {
        let troops = rear_reinforcement_troops(request, city, target);
        let resources = ResourceBundle {
            gold: 0,
            food: (1_000 - target.food).max(0).min((city.food - 800).max(0)),
            materials: 0,
        };
        (target, 1, resources, troops)
    } else {
        let salary_reserve: i32 = officers
            .iter()
            .map(|officer| officer_monthly_salary(officer))
            .sum();
        let gold_reserve = 400.max(salary_reserve.saturating_mul(2));
        let (target, resources, _) = targets
            .into_iter()
            .filter_map(|target| {
                let resources = ResourceBundle {
                    gold: if target.gold < 100 {
                        (600 - target.gold).min((city.gold - gold_reserve).max(0))
                    } else {
                        0
                    },
                    food: if target.food < 200 {
                        (1000 - target.food).min((city.food - 800).max(0))
                    } else {
                        0
                    },
                    materials: if target.materials < 100 {
                        (400 - target.materials).min((city.materials - 600).max(0))
                    } else {
                        0
                    },
                };
                let stock = surplus_stock_for_transfer(request, city, target);
                let stock_value: i64 = stock
                    .items
                    .iter()
                    .map(|(item, count)| i64::from(item.price()) * i64::from(*count))
                    .sum::<i64>()
                    + stock
                        .equipment
                        .iter()
                        .map(|(equipment, count)| i64::from(equipment.price()) * i64::from(*count))
                        .sum::<i64>();
                (!resources.is_empty() || !stock.is_empty()).then_some((
                    target,
                    resources,
                    stock_value,
                ))
            })
            .max_by_key(|(target, resources, stock_value)| {
                (
                    resources.value() + stock_value,
                    std::cmp::Reverse(&target.id),
                )
            })?;
        (target, 1, resources, TroopPool::default())
    };
    if desired_city_staff(request, target) == 4 {
        couriers.sort_by_key(|officer| {
            (
                std::cmp::Reverse(officer.effective_stats().leadership),
                std::cmp::Reverse(officer.effective_stats().strength),
                &officer.id,
            )
        });
    }
    let commander = *couriers.first()?;
    Some(Command {
        issuer_faction_id: request.faction_id.clone(),
        city_id: city.id.clone(),
        officer_id: Some(commander.id.clone()),
        kind: CommandKind::Transfer {
            target_city_id: target.id.clone(),
            troops,
            officer_ids: couriers
                .iter()
                .skip(1)
                .take(officer_count.saturating_sub(1))
                .map(|officer| officer.id.clone())
                .collect(),
            resources,
            stock: surplus_stock_for_transfer(request, city, target),
        },
    })
}

fn surplus_stock_for_transfer(
    request: &AiDecisionRequest,
    source: &City,
    target: &City,
) -> super::stock::StockCargo {
    let mut cargo = super::stock::StockCargo::default();
    for item in ItemKind::ALL {
        let source_count = request
            .city_items
            .get(&source.id)
            .and_then(|stock| stock.get(&item))
            .copied()
            .unwrap_or(0);
        let target_count = request
            .city_items
            .get(&target.id)
            .and_then(|stock| stock.get(&item))
            .copied()
            .unwrap_or(0);
        let needed = match item {
            ItemKind::Medicine => target.wounded_troops.total() > 0,
            ItemKind::DrillManual => target.training < 80,
            ItemKind::GrainVoucher => target.food < 800,
            ItemKind::ToolCrate => target.materials < 250,
            ItemKind::ReliefSupplies => target.order < 80,
            ItemKind::SilkGift => request.officers.iter().any(|officer| {
                officer.is_active()
                    && officer.faction_id == request.faction_id
                    && officer.city_id.as_deref() == Some(target.id.as_str())
                    && officer.loyalty < 80
            }),
        };
        if source_count > 1 && target_count == 0 && needed {
            cargo.items.insert(item, 1);
        }
    }
    for equipment in EquipmentKind::ALL {
        let source_count = request
            .city_equipment
            .get(&source.id)
            .and_then(|stock| stock.get(&equipment))
            .copied()
            .unwrap_or(0);
        let target_count = request
            .city_equipment
            .get(&target.id)
            .and_then(|stock| stock.get(&equipment))
            .copied()
            .unwrap_or(0);
        if source_count > 1
            && target_count == 0
            && request.officers.iter().any(|officer| {
                officer.is_active()
                    && officer.faction_id == request.faction_id
                    && officer.city_id.as_deref() == Some(target.id.as_str())
                    && officer.equipment.is_none()
            })
        {
            cargo.equipment.insert(equipment, 1);
        }
    }
    cargo
}

fn desired_city_staff(request: &AiDecisionRequest, city: &City) -> usize {
    let frontier = request.roads.iter().any(|road| {
        let target_id = if road.from == city.id {
            Some(&road.to)
        } else if road.to == city.id {
            Some(&road.from)
        } else {
            None
        };
        target_id.is_some_and(|id| {
            request
                .cities
                .iter()
                .any(|target| target.id == *id && target.faction_id != request.faction_id)
        })
    });
    if frontier { 4 } else { 2 }
}

fn rear_reinforcement_troops(request: &AiDecisionRequest, city: &City, target: &City) -> TroopPool {
    if desired_city_staff(request, city) != 2
        || desired_city_staff(request, target) != 4
        || city.troops.total() <= 3_000
    {
        return TroopPool::default();
    }
    let reserve = (city.troops.total() / 3).max(1_000);
    let needed = frontier_reinforcement_target(request, target).saturating_sub(
        target
            .troops
            .total()
            .saturating_add(target.wounded_troops.total()),
    );
    city.troops
        .loss_pool((city.troops.total() - reserve).min(needed))
}

fn frontier_reinforcement_target(request: &AiDecisionRequest, city: &City) -> u32 {
    request
        .roads
        .iter()
        .filter_map(|road| {
            if road.from == city.id {
                Some(&road.to)
            } else if road.to == city.id {
                Some(&road.from)
            } else {
                None
            }
        })
        .filter_map(|id| {
            request
                .cities
                .iter()
                .find(|target| target.id == *id && target.faction_id != request.faction_id)
        })
        .map(|target| target.troops.total().saturating_mul(2))
        .max()
        .unwrap_or(4_000)
        .max(4_000)
        .min(city.standing_garrison_limit())
}

fn friendly_reachable_cities(request: &AiDecisionRequest, source_id: &str) -> BTreeSet<CityId> {
    let friendly: BTreeSet<_> = request
        .cities
        .iter()
        .filter(|city| city.faction_id == request.faction_id)
        .map(|city| city.id.as_str())
        .collect();
    let mut reached = BTreeSet::new();
    let mut frontier = vec![source_id.to_string()];
    while let Some(city_id) = frontier.pop() {
        if !reached.insert(city_id.clone()) {
            continue;
        }
        for road in &request.roads {
            let target = if road.from == city_id {
                Some(&road.to)
            } else if road.to == city_id {
                Some(&road.from)
            } else {
                None
            };
            if let Some(target) = target
                && friendly.contains(target.as_str())
                && !reached.contains(target)
            {
                frontier.push(target.clone());
            }
        }
    }
    reached
}

fn city_is_besieged(request: &AiDecisionRequest, city_id: &str) -> bool {
    request.army_movements.iter().any(|movement| {
        movement.kind == ArmyMovementKind::Expedition
            && movement.target_city_id == city_id
            && movement.siege_started_turn.is_some()
    })
}

fn equipment_command<'a>(
    request: &AiDecisionRequest,
    city: &City,
    officers: &[&'a Officer],
) -> Option<(&'a Officer, CommandKind)> {
    // Expeditions and emergency supplies run first. Never spend a defensive month outfitting.
    if city_is_besieged(request, &city.id)
        || city.training < 55
        || city.food < 1_000
        || city.troops.total() < 1_200
    {
        return None;
    }
    let leader = best_leader(officers);
    let governor = officers
        .iter()
        .copied()
        .find(|officer| city.governor_id.as_deref() == Some(officer.id.as_str()));
    let governor_preference = governor_equipment_preference(request, city);
    let stock = |equipment| {
        request
            .city_equipment
            .get(&city.id)
            .and_then(|inventory| inventory.get(&equipment))
            .copied()
            .unwrap_or(0)
    };
    // Each officer is equipped once. No monthly gear swapping or duplicate stockpiling.
    for &officer in officers
        .iter()
        .filter(|officer| officer.equipment.is_none())
    {
        let preference: &[EquipmentKind] =
            if city.governor_id.as_deref() == Some(officer.id.as_str()) {
                &[
                    governor_preference,
                    EquipmentKind::AdministrativeLedger,
                    EquipmentKind::HealerKit,
                    EquipmentKind::FarmingManual,
                    EquipmentKind::DefensePlans,
                    EquipmentKind::FineSword,
                ]
            } else if officer.id == leader.id {
                &[
                    EquipmentKind::CommandBanner,
                    EquipmentKind::FineSword,
                    EquipmentKind::StrategyNotes,
                ]
            } else {
                &[
                    EquipmentKind::StrategyNotes,
                    EquipmentKind::EnvoyJade,
                    EquipmentKind::FineSword,
                ]
            };
        if let Some(equipment) = preference
            .iter()
            .copied()
            .find(|&equipment| stock(equipment) > 0)
        {
            return Some((
                officer,
                CommandKind::Outfit {
                    equipment,
                    action: EquipmentAction::Equip,
                },
            ));
        }
    }
    let (officer, equipment) =
        if let Some(governor) = governor.filter(|officer| officer.equipment.is_none()) {
            (governor, governor_preference)
        } else if leader.equipment.is_none() {
            (leader, EquipmentKind::CommandBanner)
        } else {
            return None;
        };
    let salary: i32 = request
        .officers
        .iter()
        .filter(|officer| {
            officer.is_active()
                && officer.city_id.as_deref() == Some(city.id.as_str())
                && officer.faction_id == request.faction_id
        })
        .map(officer_monthly_salary)
        .sum();
    (stock(equipment) == 0 && city.gold >= equipment.price() + 600 + salary * 3).then_some((
        officer,
        CommandKind::Outfit {
            equipment,
            action: EquipmentAction::Purchase,
        },
    ))
}

fn governor_equipment_preference(request: &AiDecisionRequest, city: &City) -> EquipmentKind {
    let incoming = request.army_movements.iter().any(|army| {
        army.kind == ArmyMovementKind::Expedition
            && army.target_city_id == city.id
            && army.issuer_faction_id != request.faction_id
    });
    if incoming {
        return EquipmentKind::DefensePlans;
    }
    if request
        .city_monthly_projections
        .get(&city.id)
        .is_some_and(|projection| {
            projection.net_food < 0 || (city.food < 2_000 && projection.net_food < 80)
        })
    {
        return EquipmentKind::FarmingManual;
    }
    let exposed = request.roads.iter().any(|road| {
        let neighbor = if road.from == city.id {
            Some(&road.to)
        } else if road.to == city.id {
            Some(&road.from)
        } else {
            None
        };
        neighbor
            .and_then(|id| request.cities.iter().find(|other| other.id == *id))
            .is_some_and(|other| {
                other.faction_id != request.faction_id
                    && !has_truce(request, &request.faction_id, &other.faction_id)
                    && other.troops.total() >= city.troops.total()
            })
    });
    if exposed {
        EquipmentKind::DefensePlans
    } else {
        EquipmentKind::AdministrativeLedger
    }
}

fn emergency_supply_command(request: &AiDecisionRequest, city: &City) -> Option<CommandKind> {
    let item = if city.food < 300 {
        ItemKind::GrainVoucher
    } else if city.order < 40 {
        ItemKind::ReliefSupplies
    } else if city.wounded_troops.total() >= ItemKind::Medicine.effect_amount()
        && (city.troops.total() < 1_200 || city.wounded_troops.total() > city.troops.total())
    {
        ItemKind::Medicine
    } else {
        return None;
    };
    let count = request
        .city_items
        .get(&city.id)
        .and_then(|inventory| inventory.get(&item))
        .copied()
        .unwrap_or(0);
    let action = if count > 0 {
        ItemAction::Use
    } else if item == ItemKind::ReliefSupplies {
        // Two-month relief purchases cannot repair -6 order/month; use development.
        return None;
    } else if city.gold >= item.price() {
        if city_is_besieged(request, &city.id) {
            return None;
        }
        ItemAction::Purchase
    } else {
        return None;
    };
    Some(CommandKind::Provision { item, action })
}

fn surplus_stock_sale(request: &AiDecisionRequest, city: &City) -> Option<CommandKind> {
    if city_is_besieged(request, &city.id) {
        return None;
    }
    // Keep at least one of each implement and every emergency supply. Selling
    // surplus is a fallback after useful commands, not a buy/sell income loop.
    if let Some(equipment) = EquipmentKind::ALL
        .into_iter()
        .filter(|equipment| {
            request
                .city_equipment
                .get(&city.id)
                .and_then(|stock| stock.get(equipment))
                .is_some_and(|count| *count >= 2)
        })
        .max_by_key(|equipment| equipment.sale_price())
    {
        return Some(CommandKind::Outfit {
            equipment,
            action: EquipmentAction::Sell,
        });
    }
    [
        ItemKind::SilkGift,
        ItemKind::DrillManual,
        ItemKind::ToolCrate,
    ]
    .into_iter()
    .filter(|item| {
        request
            .city_items
            .get(&city.id)
            .and_then(|stock| stock.get(item))
            .is_some_and(|count| *count >= 2)
    })
    .max_by_key(|item| item.sale_price())
    .map(|item| CommandKind::Provision {
        item,
        action: ItemAction::Sell,
    })
}

fn best_attack_target(
    request: &AiDecisionRequest,
    city: &City,
    officers: &[&Officer],
) -> Option<CityId> {
    if city.troops.total() < 1_200 || city.training < 45 || city_is_besieged(request, &city.id) {
        return None;
    }

    let adjacent = request.roads.iter().filter_map(|road| {
        if road.from == city.id {
            Some(road.to.as_str())
        } else if road.to == city.id {
            Some(road.from.as_str())
        } else {
            None
        }
    });

    adjacent
        .filter_map(|city_id| {
            request
                .cities
                .iter()
                .find(|candidate| candidate.id == city_id)
        })
        .filter(|target| target.faction_id != city.faction_id)
        .filter(|target| !expedition_already_sufficient(request, target))
        .filter(|target| {
            !request.army_movements.iter().any(|movement| {
                movement.kind == ArmyMovementKind::Expedition
                    && movement.target_city_id == target.id
                    && movement.siege_started_turn.is_some()
                    && movement.issuer_faction_id != request.faction_id
            })
        })
        .filter(|target| !has_truce(request, &city.faction_id, &target.faction_id))
        .filter(|target| {
            let deployable: u32 = ai_expedition_assignments(city, officers)
                .iter()
                .map(|assignment| assignment.troops)
                .sum();
            let supporting = friendly_attack_support(request, city, target);
            let required = (target.troops.total() / 2)
                .saturating_add(u32::from(target.defense) * 3)
                .max(600);
            deployable.saturating_add(supporting) >= required
        })
        .min_by_key(|target| target.troops.total() + u32::from(target.defense) * 8)
        .map(|target| target.id.clone())
}

fn friendly_attack_support(request: &AiDecisionRequest, source: &City, target: &City) -> u32 {
    let marching = request
        .army_movements
        .iter()
        .filter(|army| {
            army.issuer_faction_id == request.faction_id
                && army.kind == ArmyMovementKind::Expedition
                && army.target_city_id == target.id
        })
        .map(|army| army.troops.total())
        .fold(0u32, u32::saturating_add);
    request
        .cities
        .iter()
        .filter(|city| {
            city.id != source.id
                && city.faction_id == request.faction_id
                && city.training >= 45
                && !city_is_besieged(request, &city.id)
                && request.roads.iter().any(|road| {
                    (road.from == city.id && road.to == target.id)
                        || (road.to == city.id && road.from == target.id)
                })
        })
        .map(|city| {
            let officers: Vec<_> = request
                .officers
                .iter()
                .filter(|officer| {
                    officer.faction_id == request.faction_id
                        && officer.is_active()
                        && officer.city_id.as_deref() == Some(city.id.as_str())
                        && !request.busy_officer_ids.contains(&officer.id)
                })
                .collect();
            let assignments = ai_expedition_assignments(city, &officers);
            let mut troops = TroopPool::default();
            for assignment in assignments {
                troops.add(assignment.troop_kind, assignment.troops);
            }
            if ai_expedition_food_supply(request, city, &target.id, troops).is_some() {
                troops.total()
            } else {
                0
            }
        })
        .fold(marching, u32::saturating_add)
}

fn ai_expedition_food_supply(
    request: &AiDecisionRequest,
    city: &City,
    target_id: &str,
    troops: TroopPool,
) -> Option<u32> {
    if troops.is_empty() {
        return None;
    }
    let target = request
        .cities
        .iter()
        .find(|candidate| candidate.id == target_id)?;
    let distance_li = request.roads.iter().find_map(|road| {
        if road.from == city.id && road.to == target.id
            || road.from == target.id && road.to == city.id
        {
            Some(map_distance_li(city.position, target.position))
        } else {
            None
        }
    })?;
    let travel_months = travel_months_for_distance(distance_li);
    // Sieges resolve through monthly attrition. A four-month reserve forced
    // otherwise viable armies to retreat long before a garrison could fall.
    let supply = expedition_supply_forecast(troops, travel_months, 0).recommended_food;
    (city.food >= i32::try_from(supply).unwrap_or(i32::MAX)).then_some(supply)
}

fn ai_expedition_assignments(city: &City, officers: &[&Officer]) -> Vec<ExpeditionAssignment> {
    let mut leaders = officers.to_vec();
    let deployable = city
        .troops
        .total()
        .saturating_sub((city.troops.total() / 4).max(600));
    leaders.sort_by_key(|officer| {
        (
            std::cmp::Reverse(
                u64::from(command_capacity_for_officer(officer).min(deployable))
                    * (100 + u64::from(officer.effective_stats().leadership)),
            ),
            std::cmp::Reverse(officer.effective_stats().leadership),
            std::cmp::Reverse(officer.effective_stats().strength),
            &officer.id,
        )
    });
    let mut available = city.troops;
    let mut budget = available
        .total()
        .saturating_sub((available.total() / 4).max(600));
    let mut assignments = Vec::new();
    for officer in leaders.into_iter().take(3) {
        if budget == 0 || available.is_empty() {
            break;
        }
        let troop_kind = dominant_troop_kind(available);
        let troops = available
            .get(troop_kind)
            .min(command_capacity_for_officer(officer))
            .min(budget);
        available.set(troop_kind, available.get(troop_kind) - troops);
        budget -= troops;
        assignments.push(if assignments.is_empty() {
            ExpeditionAssignment::commander(officer.id.clone(), troop_kind, troops)
        } else {
            ExpeditionAssignment::deputy(officer.id.clone(), troop_kind, troops)
        });
    }
    assignments
}

fn dominant_troop_kind(troops: TroopPool) -> TroopKind {
    TroopKind::ALL
        .into_iter()
        .max_by_key(|kind| troops.get(*kind))
        .unwrap_or(TroopKind::Infantry)
}

fn expedition_already_sufficient(request: &AiDecisionRequest, target: &City) -> bool {
    let mut besieging_troops = 0u32;
    for movement in request.army_movements.iter().filter(|movement| {
        movement.kind == ArmyMovementKind::Expedition
            && movement.issuer_faction_id == request.faction_id
            && movement.target_city_id == target.id
    }) {
        if movement.siege_started_turn.is_none() {
            return true;
        }
        besieging_troops = besieging_troops.saturating_add(movement.troops.total());
    }
    besieging_troops > 0
        && besieging_troops
            >= target
                .troops
                .total()
                .saturating_mul(2)
                .saturating_add(u32::from(target.defense) * 4)
}

fn economic_recovery_command(request: &AiDecisionRequest, city: &City) -> Option<CommandKind> {
    let projection = request.city_monthly_projections.get(&city.id)?;
    if projection.net_gold >= 0
        || city_is_besieged(request, &city.id)
        || city.gold
            > projection
                .net_gold
                .saturating_neg()
                .saturating_mul(6)
                .saturating_add(120)
    {
        return None;
    }
    let incoming_enemy = request.army_movements.iter().any(|army| {
        army.kind == ArmyMovementKind::Expedition
            && army.target_city_id == city.id
            && army.issuer_faction_id != request.faction_id
    });
    let peaceful = !incoming_enemy
        && request.roads.iter().all(|road| {
            let neighbor = if road.from == city.id {
                Some(&road.to)
            } else if road.to == city.id {
                Some(&road.from)
            } else {
                None
            };
            neighbor
                .and_then(|id| request.cities.iter().find(|other| other.id == *id))
                .is_none_or(|other| {
                    other.faction_id == request.faction_id
                        || has_truce(request, &request.faction_id, &other.faction_id)
                })
        });
    if peaceful
        && (city.gold < 80 || city.facilities.len() >= city.facility_slots())
        && let Some(kind) = [FacilityKind::DrillGround, FacilityKind::Barracks]
            .into_iter()
            .find(|kind| city.has_facility(*kind))
    {
        return Some(CommandKind::DemolishFacility { kind });
    }
    if city.order < 55 {
        return None;
    }
    let level = city
        .facility(FacilityKind::Market)
        .map_or(1, |facility| facility.level + 1);
    if level <= super::city::FACILITY_MAX_LEVEL
        && level <= city.level
        && (city.has_facility(FacilityKind::Market)
            || city.facilities.len() < city.facility_slots())
        && can_pay(city, facility_upgrade_cost(FacilityKind::Market, level))
    {
        return Some(CommandKind::BuildFacility {
            kind: FacilityKind::Market,
        });
    }
    (city.gold >= 80 && city.commerce < 999).then_some(CommandKind::Develop {
        focus: DevelopmentFocus::Commerce,
    })
}

fn best_construction_command(request: &AiDecisionRequest, city: &City) -> Option<CommandKind> {
    if city.order >= 45 && city.level < CITY_MAX_LEVEL {
        let cost = city_core_upgrade_cost(city.level + 1);
        if city.facilities.len() >= city.facility_slots() && can_pay(city, cost) {
            return Some(CommandKind::UpgradeCityCore);
        }
    }

    for kind in preferred_new_facilities(city) {
        if !can_sustain_military_facility(request, city, kind) {
            continue;
        }
        if city.has_facility(kind) || city.facilities.len() >= city.facility_slots() {
            continue;
        }
        let cost = facility_upgrade_cost(kind, 1);
        if can_pay(city, cost) {
            return Some(CommandKind::BuildFacility { kind });
        }
    }

    for kind in [
        FacilityKind::Farmland,
        FacilityKind::Market,
        FacilityKind::Workshop,
        FacilityKind::Barracks,
        FacilityKind::Walls,
        FacilityKind::Administration,
        FacilityKind::Granary,
        FacilityKind::Medical,
        FacilityKind::RelayStation,
    ] {
        if !can_sustain_military_facility(request, city, kind) {
            continue;
        }
        let Some(facility) = city.facility(kind) else {
            continue;
        };
        if facility.level >= 5 || facility.level >= city.level {
            continue;
        }
        let target_level = facility.level + 1;
        let cost = facility_upgrade_cost(kind, target_level);
        if can_pay(city, cost) {
            return Some(CommandKind::BuildFacility { kind });
        }
    }

    if city.order >= 45 && city.level < CITY_MAX_LEVEL {
        let cost = city_core_upgrade_cost(city.level + 1);
        if can_pay(city, cost) {
            return Some(CommandKind::UpgradeCityCore);
        }
    }
    None
}

fn can_sustain_military_facility(
    request: &AiDecisionRequest,
    city: &City,
    kind: FacilityKind,
) -> bool {
    !matches!(kind, FacilityKind::Barracks | FacilityKind::DrillGround)
        || request
            .city_monthly_projections
            .get(&city.id)
            .is_none_or(|projection| projection.net_gold >= 12 && projection.order_delta >= 1)
}

fn preferred_new_facilities(city: &City) -> Vec<FacilityKind> {
    let mut kinds = Vec::new();
    if city.food < city.population as i32 / 80 || city.agriculture <= city.commerce {
        kinds.push(FacilityKind::Farmland);
        kinds.push(FacilityKind::Irrigation);
        kinds.push(FacilityKind::Granary);
    }
    if city.materials < 300 {
        kinds.push(FacilityKind::Workshop);
        kinds.push(FacilityKind::Quarry);
    }
    if city.troops.total() >= 3_000 {
        kinds.push(FacilityKind::Barracks);
        kinds.push(FacilityKind::DrillGround);
    }
    if city.wounded_troops.total() >= 500 || city.troops.total() >= 5_000 {
        kinds.push(FacilityKind::Medical);
    }
    if city.defense < 180 {
        kinds.push(FacilityKind::Walls);
    }
    kinds.extend([
        FacilityKind::Market,
        FacilityKind::Administration,
        FacilityKind::TradeDepot,
        FacilityKind::RelayStation,
    ]);
    kinds
}

fn can_pay(city: &City, cost: super::city::ResourceCost) -> bool {
    city.gold >= cost.gold && city.food >= cost.food && city.materials >= cost.materials
}

fn has_truce(request: &AiDecisionRequest, a: &str, b: &str) -> bool {
    request
        .diplomacy
        .iter()
        .find(|relation| {
            (relation.faction_a == a && relation.faction_b == b)
                || (relation.faction_a == b && relation.faction_b == a)
        })
        .is_some_and(|relation| relation.has_active_truce(request.turn))
}

fn best_leader<'a>(officers: &[&'a Officer]) -> &'a Officer {
    officers
        .iter()
        .copied()
        .max_by_key(|officer| officer.effective_stats().leadership)
        .unwrap()
}

fn best_politician<'a>(officers: &[&'a Officer]) -> &'a Officer {
    officers
        .iter()
        .copied()
        .max_by_key(|officer| officer.effective_stats().politics)
        .unwrap()
}
