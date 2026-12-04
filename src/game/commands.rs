use super::city::{
    CITY_MAX_LEVEL, City, CityEconomyEffects, CityMonthlyProjection, FACILITY_MAX_LEVEL,
    FacilityKind, ResourceCost, city_core_upgrade_cost, facility_kind_name, facility_upgrade_cost,
    project_city_monthly_change_with_siege,
};
use super::equipment::{EQUIPMENT_STOCK_LIMIT, EquipmentAction, EquipmentKind};
use super::events::*;
use super::history_db::{HistoricalCatalog, LifeEvent, LifeEventKind};
use super::ids::{CityId, FactionId, OfficerId, WILD_FACTION_ID};
use super::incidents::trigger_dynamic_incidents;
use super::items::{ITEM_STACK_LIMIT, ItemAction, ItemKind};
use super::model::*;
use super::officer::{
    Officer, OfficerStats, OfficerStatus, OfficialPostEffect, OfficialRank, official_post_spec,
    official_rank_loyalty_bonus, official_rank_order, official_rank_salary_bonus,
};
use super::personnel::{
    ADULT_AGE, LifecycleConfig, OfficerDepartureKind, OfficerGenerationProvider,
    RuleBasedChildGenerator, apply_annual_lifecycle_with_config, prepare_officer_succession,
};
use super::study::{OFFICER_STUDY_GOLD, StudyFocus, officer_study_forecast};
use super::technology::*;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct CommandReservations {
    city_ids: BTreeSet<CityId>,
    officer_ids: BTreeSet<OfficerId>,
}

const WOUNDED_PERCENT: u32 = 60;
const DEFENDER_MONTHLY_LOSS_PERCENT: u32 = 22;
const ATTACKER_MONTHLY_LOSS_PERCENT: u32 = 18;
const SORTIE_LOSS_PERCENT: u32 = 40;
pub const EXPEDITION_SIEGE_RESERVE_MONTHS: u32 = 48;
pub const GRAIN_SALE_FOOD_PER_LOT: i32 = 100;
pub const GRAIN_SALE_GOLD_PER_LOT: i32 = 40;
pub const GRAIN_SALE_MAX_LOTS: u8 = 10;
const OFFICER_RECRUITMENT_SUCCESS_PROGRESS: u8 = 100;
const WILD_OFFICER_MOVE_CHANCE_PERCENT: u32 = 35;

pub fn expedition_monthly_supply_for_troops(troops: TroopPool) -> u32 {
    troops.total().div_ceil(500).max(1)
}

pub fn queue_player_command(state: &mut GameState, command: Command) -> Result<(), CommandError> {
    ensure_faction_technology_states(state);
    if state.status != GameStatus::Running {
        return Err(CommandError::Invalid("游戏已经结束".to_string()));
    }
    if command.issuer_faction_id != state.player_faction_id {
        return Err(CommandError::Invalid("玩家只能提交己方命令".to_string()));
    }

    let mut reservations = pending_command_reservations(state)?;
    validate_command(state, &command, &mut reservations)?;
    if matches!(command.kind, CommandKind::ResupplyExpedition { .. }) {
        expedition_resupply_forecast(state, &command)?;
    }
    state.pending_commands.push(command);
    Ok(())
}

pub fn withdraw_player_command(state: &mut GameState, city_id: &str) -> Option<Command> {
    if state.status != GameStatus::Running {
        return None;
    }
    let index = state.pending_commands.iter().position(|command| {
        command.issuer_faction_id == state.player_faction_id && command.city_id == city_id
    })?;
    Some(state.pending_commands.remove(index))
}

pub(crate) fn clear_player_commands(state: &mut GameState) {
    if state.status == GameStatus::Running {
        state
            .pending_commands
            .retain(|command| command.issuer_faction_id != state.player_faction_id);
    }
}

pub fn queue_player_diplomacy(
    state: &mut GameState,
    mut order: DiplomacyOrder,
) -> Result<(), CommandError> {
    ensure_faction_technology_states(state);
    if state.status != GameStatus::Running {
        return Err(CommandError::Invalid("游戏已经结束".to_string()));
    }
    if order.issuer_faction_id != state.player_faction_id {
        return Err(CommandError::Invalid("玩家只能提交己方外交".to_string()));
    }
    order.submitted_turn = state.turn;
    validate_diplomacy_order(state, &order)?;
    state.pending_diplomacy.push(order);
    Ok(())
}

pub fn resolve_command_batch(state: &mut GameState, commands: Vec<Command>) -> TurnReport {
    resolve_command_batch_inner(state, commands, None, &RuleBasedChildGenerator)
}

pub fn resolve_command_batch_with_generation(
    state: &mut GameState,
    commands: Vec<Command>,
    generator: &dyn OfficerGenerationProvider,
) -> TurnReport {
    resolve_command_batch_inner(state, commands, None, generator)
}

pub fn resolve_command_batch_with_history<C: HistoricalCatalog>(
    state: &mut GameState,
    commands: Vec<Command>,
    catalog: &C,
) -> TurnReport {
    resolve_command_batch_inner(
        state,
        commands,
        Some(catalog as &dyn HistoricalCatalog),
        &RuleBasedChildGenerator,
    )
}

pub fn resolve_command_batch_with_history_and_generation<C: HistoricalCatalog>(
    state: &mut GameState,
    commands: Vec<Command>,
    catalog: &C,
    generator: &dyn OfficerGenerationProvider,
) -> TurnReport {
    resolve_command_batch_inner(
        state,
        commands,
        Some(catalog as &dyn HistoricalCatalog),
        generator,
    )
}

fn resolve_command_batch_inner(
    state: &mut GameState,
    commands: Vec<Command>,
    catalog: Option<&dyn HistoricalCatalog>,
    generator: &dyn OfficerGenerationProvider,
) -> TurnReport {
    if let Some(report) = finished_game_report(state) {
        return report;
    }
    ensure_faction_technology_states(state);
    begin_ai_research(state);
    expire_due_event_decisions(state);
    let previous_status = state.status.clone();
    let alive_before = alive_faction_ids(state);
    let mut report = TurnReport::new(state);
    let mut reservations = CommandReservations::default();
    reserve_officer_recruitments(state, &mut reservations);
    resolve_diplomacy_orders(state, &mut report);
    withdraw_expeditions_under_truce(state, &mut report);
    let command_count = commands.len();
    let mut executed_commands = 0;
    let mut rejected_commands = 0;

    for command in commands {
        match validate_and_apply_command(state, &command, &mut reservations, &mut report) {
            Ok(()) => {
                executed_commands += 1;
            }
            Err(error) => {
                rejected_commands += 1;
                report.warning(format!("命令被拒绝: {} ({error})", command.summary()));
            }
        }
    }
    report.info(format!(
        "本月处理军令 {command_count} 条，执行 {executed_commands} 条，拒绝 {rejected_commands} 条"
    ));

    resolve_due_army_movements(state, &mut report);
    apply_monthly_income(state, &mut report);
    advance_research_and_report(state, &mut report);
    record_destroyed_factions(state, &alive_before);
    state.pending_commands.clear();
    state.refresh_status();
    record_status_change(state, &previous_status);
    if state.status == GameStatus::Running {
        state.advance_month();
        update_diplomatic_treaties(state, &mut report);
        if let Some(catalog) = catalog {
            apply_due_life_events(state, catalog, &mut report);
            state.refresh_status();
        }
        advance_officer_recruitments(state, &mut report);
        move_wild_officers(state, &mut report);
        apply_annual_lifecycle_with_config(
            state,
            &mut report,
            generator,
            LifecycleConfig::default(),
        );
        if let Some(catalog) = catalog {
            trigger_dynamic_incidents(state, catalog, &mut report);
        }
    }
    append_turn_summary(state, &mut report);
    state.reports.push(report.clone());
    report
}

pub(super) fn finished_game_report(state: &GameState) -> Option<TurnReport> {
    if state.status == GameStatus::Running {
        return None;
    }
    let mut report = TurnReport::new(state);
    report.warning("游戏已经结束，无法继续结算月份");
    Some(report)
}

fn begin_ai_research(state: &mut GameState) {
    let faction_ids: Vec<FactionId> = state
        .factions
        .values()
        .filter(|faction| {
            faction.controlled_by == Controller::RuleAi && state.faction_alive(&faction.id)
        })
        .map(|faction| faction.id.clone())
        .collect();

    for faction_id in faction_ids {
        let Some(technology_id) = choose_ai_research(state, &faction_id) else {
            continue;
        };
        let _ = start_research(state, &faction_id, &technology_id);
    }
}

fn advance_research_and_report(state: &mut GameState, report: &mut TurnReport) {
    for completed in advance_active_research(state) {
        let faction_name = state
            .factions
            .get(&completed.faction_id)
            .map(|faction| faction.name.as_str())
            .unwrap_or(completed.faction_id.as_str());
        let Some(spec) = state.technology_catalog.spec(&completed.technology_id) else {
            report.warning(format!(
                "{faction_name} 完成未知太学研习：{}",
                completed.technology_id
            ));
            continue;
        };
        report.info(format!("{faction_name} 完成太学研习：{}", spec.name));
        if completed.faction_id == state.player_faction_id {
            record_game_event(
                state,
                GameEventDraft {
                    kind: GameEventKind::TechnologyCompleted,
                    severity: GameEventSeverity::Important,
                    scope: GameEventScope::Player,
                    title: "太学研习完成".to_string(),
                    summary: format!("{faction_name} 完成太学研习：{}", spec.name),
                    detail: format!("{} 已完成太学研习。{}", spec.name, spec.effect),
                    city_id: None,
                    faction_id: Some(completed.faction_id.clone()),
                    officer_id: None,
                    resolution: EventResolution::NoneRequired,
                },
            );
        }
    }
}

pub fn validate_command_for_state(
    state: &GameState,
    command: &Command,
) -> Result<(), CommandError> {
    let mut reservations = CommandReservations::default();
    reserve_officer_recruitments(state, &mut reservations);
    validate_command(state, command, &mut reservations)
}

pub fn validate_diplomacy_order(
    state: &GameState,
    order: &DiplomacyOrder,
) -> Result<(), CommandError> {
    if state.pending_diplomacy.iter().any(|pending| {
        pending.issuer_faction_id == order.issuer_faction_id
            && pending.target_faction_id == order.target_faction_id
    }) {
        return Err(CommandError::Invalid(
            "本月已向该势力提交外交提案".to_string(),
        ));
    }
    validate_diplomacy_order_base(state, order)?;
    let available = available_city_resources(state, &order.source_city_id)?;
    if order.offer.gold > available.gold
        || order.offer.food > available.food
        || order.offer.materials > available.materials
    {
        return Err(CommandError::Invalid(format!(
            "扣除已提交军令与外交承诺后，本城可用 {} 金、{} 粮、{} 建材",
            available.gold, available.food, available.materials
        )));
    }
    Ok(())
}

pub fn diplomacy_net_value(order: &DiplomacyOrder) -> i64 {
    order.offer.value() - order.request.value()
}

pub fn diplomacy_acceptance_score(state: &GameState, order: &DiplomacyOrder) -> i64 {
    let relation_score = state
        .relation(&order.issuer_faction_id, &order.target_faction_id)
        .map(|relation| i64::from(relation.score))
        .unwrap_or_default();
    relation_score + diplomacy_net_value(order) / 100
}

pub fn diplomacy_order_would_succeed(
    state: &GameState,
    order: &DiplomacyOrder,
) -> Result<bool, CommandError> {
    validate_diplomacy_order_base(state, order)?;
    Ok(order
        .kind
        .acceptance_threshold()
        .is_none_or(|threshold| diplomacy_acceptance_score(state, order) >= i64::from(threshold)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiplomacyForecast {
    pub acceptance_score: i64,
    pub threshold: Option<i32>,
    pub additional_offer_value: i64,
    pub treaty_until_turn: Option<u32>,
}

pub fn diplomacy_forecast(state: &GameState, order: &DiplomacyOrder) -> DiplomacyForecast {
    let threshold = order.kind.acceptance_threshold();
    let relation_score = state
        .relation(&order.issuer_faction_id, &order.target_faction_id)
        .map_or(0, |r| i64::from(r.score));
    let additional_offer_value = threshold.map_or(0, |threshold| {
        let score_delta = i64::from(threshold) - relation_score;
        // Integer division truncates toward zero: -99 value still scores zero.
        let minimum_net = score_delta * 100 - if score_delta <= 0 { 99 } else { 0 };
        (minimum_net - diplomacy_net_value(order)).max(0)
    });
    let treaty_until_turn = order.kind.treaty_months().map(|months| {
        let existing = state
            .relation(&order.issuer_faction_id, &order.target_faction_id)
            .and_then(|relation| {
                if order.kind == DiplomacyActionKind::PassageRight {
                    relation
                        .passage_rights
                        .get(&order.issuer_faction_id)
                        .copied()
                } else {
                    relation.truce_until_turn
                }
            });
        renewed_treaty_until(existing, state.turn, months)
    });
    DiplomacyForecast {
        acceptance_score: diplomacy_acceptance_score(state, order),
        threshold,
        additional_offer_value,
        treaty_until_turn,
    }
}

fn renewed_treaty_until(existing: Option<u32>, turn: u32, months: u32) -> u32 {
    existing
        .unwrap_or(0)
        .max(turn.saturating_add(months.saturating_sub(1)))
}

/// A single field engagement, before any subsequent monthly siege rounds.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct SortieForecast {
    pub food_cost: i32,
    pub sortie_losses: TroopPool,
    pub sortie_wounded: TroopPool,
    pub enemy_losses: TroopPool,
    pub enemy_wounded: TroopPool,
    pub enemy_remaining: u32,
    pub garrison_remaining: u32,
}

pub fn sortie_targets<'a>(state: &'a GameState, city_id: &str) -> Vec<&'a ArmyMovement> {
    let Some(city) = state.cities.get(city_id) else {
        return Vec::new();
    };
    state
        .army_movements
        .iter()
        .filter(|army| is_sortie_target(state, army, &city.id, &city.faction_id))
        .collect()
}

fn is_sortie_target(
    state: &GameState,
    army: &ArmyMovement,
    city_id: &str,
    faction_id: &str,
) -> bool {
    army.kind == ArmyMovementKind::Expedition
        && army.target_city_id == city_id
        && army.issuer_faction_id != faction_id
        && army
            .siege_started_turn
            .is_some_and(|turn| turn <= state.turn)
        && army.arrival_turn <= state.turn
        && !army.troops.is_empty()
}

fn sortie_target_index(state: &GameState, command: &Command) -> Result<usize, CommandError> {
    let CommandKind::Sortie {
        target_commander_id,
        ..
    } = &command.kind
    else {
        return Err(CommandError::Invalid("请选择出城迎击军令".into()));
    };
    let mut targets = state.army_movements.iter().enumerate().filter(|(_, army)| {
        army.commander_id == *target_commander_id
            && is_sortie_target(state, army, &command.city_id, &command.issuer_faction_id)
    });
    let (index, _) = targets
        .next()
        .ok_or_else(|| CommandError::Invalid("目标部队已不再围攻本城".into()))?;
    if targets.next().is_some() {
        return Err(CommandError::Invalid(
            "无法确定迎击目标，请重新选择部队".into(),
        ));
    }
    Ok(index)
}

pub fn sortie_forecast(
    state: &GameState,
    command: &Command,
) -> Result<SortieForecast, CommandError> {
    let CommandKind::Sortie { kind, amount, .. } = &command.kind else {
        return Err(CommandError::Invalid("请选择出城迎击军令".into()));
    };
    let city = state
        .cities
        .get(&command.city_id)
        .ok_or_else(|| CommandError::Invalid("城池不存在".into()))?;
    if city.faction_id != command.issuer_faction_id {
        return Err(CommandError::Invalid("只能从己方城池出城迎击".into()));
    }
    let officer_id = command
        .officer_id
        .as_ref()
        .ok_or_else(|| CommandError::Invalid("迎击必须选择主将".into()))?;
    validate_officer_in_city(state, officer_id, &city.id, &city.faction_id)?;
    let officer = state
        .officers
        .get(officer_id)
        .ok_or_else(|| CommandError::Invalid("主将不存在".into()))?;
    if *amount == 0 || *amount > city.troops.get(*kind) {
        return Err(CommandError::Invalid(
            "迎击兵力必须大于零且不超过本城对应兵种".into(),
        ));
    }
    if *amount > command_capacity_for_officer(officer) {
        return Err(CommandError::Invalid("迎击兵力超过主将统兵上限".into()));
    }
    let enemy = &state.army_movements[sortie_target_index(state, command)?];
    if state
        .relation(&city.faction_id, &enemy.issuer_faction_id)
        .is_some_and(|relation| relation.has_active_truce(state.turn))
        && !has_pending_declaration(state, &city.faction_id, &enemy.issuer_faction_id)
    {
        return Err(CommandError::Invalid("停战期内不能出城迎击".into()));
    }
    let cost = command_resource_cost(state, command)?;
    ensure_city_can_pay(&city_after_diplomatic_offers(state, city), cost, "出城迎击")?;
    let mut participants = TroopPool::default();
    participants.add(*kind, *amount);
    let assignment = ExpeditionAssignment::commander(officer_id.clone(), *kind, *amount);
    let own_bonuses = faction_technology_bonuses(state, &city.faction_id);
    let enemy_bonuses = faction_technology_bonuses(state, &enemy.issuer_faction_id);
    let own_score = apply_percent_bonus(
        field_score(state, &[assignment], city.training, enemy.troops),
        own_bonuses.attack_percent,
    );
    let enemy_score = apply_percent_bonus(
        expedition_field_score(state, enemy, participants),
        enemy_bonuses.defense_percent,
    );
    let total_score = own_score.saturating_add(enemy_score);
    // Damage is bounded by the number dealing it. A token force cannot turn
    // a commander's flat stat bonus into hundreds of enemy casualties.
    let enemy_losses = enemy.troops.loss_pool(apply_loss_reduction(
        monthly_loss(*amount, SORTIE_LOSS_PERCENT, own_score, total_score)
            .min(enemy.troops.total()),
        enemy_bonuses.battle_loss_reduction_percent,
    ));
    let sortie_losses = participants.loss_pool(apply_loss_reduction(
        monthly_loss(
            enemy.troops.total(),
            SORTIE_LOSS_PERCENT,
            enemy_score,
            total_score,
        )
        .min(*amount),
        own_bonuses.battle_loss_reduction_percent,
    ));
    Ok(SortieForecast {
        food_cost: cost.food,
        sortie_losses,
        sortie_wounded: wounded_pool_from_loss_with_bonus(
            sortie_losses,
            own_bonuses.retreat_survival_percent,
        ),
        enemy_losses,
        enemy_wounded: wounded_pool_from_loss_with_bonus(
            enemy_losses,
            enemy_bonuses.retreat_survival_percent,
        ),
        enemy_remaining: enemy.troops.total().saturating_sub(enemy_losses.total()),
        garrison_remaining: city.troops.total().saturating_sub(sortie_losses.total()),
    })
}

fn apply_sortie(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    let (Ok(forecast), Ok(index)) = (
        sortie_forecast(state, command),
        sortie_target_index(state, command),
    ) else {
        return;
    };
    let mut enemy = state.army_movements.remove(index);
    if let Some(city) = state.cities.get_mut(&command.city_id) {
        city.food -= forecast.food_cost;
        city.troops.saturating_sub_pool(forecast.sortie_losses);
        city.wounded_troops.add_pool(forecast.sortie_wounded);
    }
    enemy.troops.saturating_sub_pool(forecast.enemy_losses);
    enemy.wounded_troops.add_pool(forecast.enemy_wounded);
    reduce_assignments_by_loss(&mut enemy.assignments, forecast.enemy_losses);
    let detail = format!(
        "{} 出城迎击 {}：己方损失 {}（伤兵 {}），敌方损失 {}（伤兵 {}），敌军剩余 {}，耗粮 {}。其余围城部队仍会继续攻城。",
        city_name(state, &command.city_id),
        state
            .officers
            .get(&enemy.commander_id)
            .map(|officer| officer.name.as_str())
            .unwrap_or(&enemy.commander_id),
        forecast.sortie_losses.total(),
        forecast.sortie_wounded.total(),
        forecast.enemy_losses.total(),
        forecast.enemy_wounded.total(),
        forecast.enemy_remaining,
        forecast.food_cost,
    );
    report.info(detail.clone());
    record_battle_event(
        state,
        BattleEventDraft {
            severity: GameEventSeverity::Warning,
            attacker_faction_id: command.issuer_faction_id.clone(),
            defender_faction_id: enemy.issuer_faction_id.clone(),
            target_city_id: command.city_id.clone(),
            title: "出城迎击战报".into(),
            summary: format!(
                "{} 出城迎击，敌军剩余 {}",
                city_name(state, &command.city_id),
                forecast.enemy_remaining
            ),
            detail,
        },
    );
    if enemy.troops.is_empty() {
        return_expedition_to_friendly_city(state, &enemy, "围城部队被迎击击退".into(), report);
    } else {
        state.army_movements.insert(index, enemy);
    }
}

pub fn command_resource_cost(
    state: &GameState,
    command: &Command,
) -> Result<ResourceCost, CommandError> {
    let city = state
        .cities
        .get(&command.city_id)
        .ok_or_else(|| CommandError::Invalid("城池不存在".into()))?;
    Ok(match &command.kind {
        CommandKind::Develop { .. } => ResourceCost {
            gold: 80,
            food: 0,
            materials: 0,
        },
        CommandKind::UpgradeCityCore => city_core_upgrade_cost(city.level.saturating_add(1)),
        CommandKind::BuildFacility { kind } => {
            facility_upgrade_cost(*kind, next_facility_level(city, *kind)?)
        }
        CommandKind::Recruit { kind, amount } => {
            if *amount == 0 || *amount > 5000 {
                return Err(CommandError::Invalid("征兵数量必须在 1-5000 之间".into()));
            }
            recruit_cost_for_faction_kind(state, &command.issuer_faction_id, *kind, *amount)
        }
        CommandKind::Train => ResourceCost {
            gold: 40,
            food: 0,
            materials: 0,
        },
        CommandKind::SellGrain { lots } => {
            if !(1..=GRAIN_SALE_MAX_LOTS).contains(lots) {
                return Err(CommandError::Invalid(format!(
                    "售粮批数必须在 1 至 {GRAIN_SALE_MAX_LOTS} 之间"
                )));
            }
            ResourceCost {
                food: i32::from(*lots) * GRAIN_SALE_FOOD_PER_LOT,
                ..ResourceCost::default()
            }
        }
        CommandKind::Study { .. } => ResourceCost {
            gold: OFFICER_STUDY_GOLD,
            food: 0,
            materials: 0,
        },
        CommandKind::Sortie { amount, .. } => ResourceCost {
            gold: 0,
            food: i32::try_from(amount.div_ceil(100).saturating_add(10))
                .map_err(|_| CommandError::Invalid("迎击兵力过大".into()))?,
            materials: 0,
        },
        CommandKind::Provision {
            item,
            action: ItemAction::Purchase,
        } => ResourceCost {
            gold: item.price(),
            food: 0,
            materials: 0,
        },
        CommandKind::Outfit {
            equipment,
            action: EquipmentAction::Purchase,
        } => ResourceCost {
            gold: equipment.price(),
            food: 0,
            materials: 0,
        },
        CommandKind::Transfer { resources, .. } => {
            validate_resource_bundle(resources, "运输资源")?;
            ResourceCost {
                gold: resources.gold,
                food: resources.food,
                materials: resources.materials,
            }
        }
        CommandKind::Expedition { food_supply, .. } => ResourceCost {
            gold: 0,
            food: i32::try_from(*food_supply)
                .map_err(|_| CommandError::Invalid("出征粮草超过城池存粮".into()))?,
            materials: 0,
        },
        CommandKind::ResupplyExpedition { food, .. } => {
            if *food == 0 {
                return Err(CommandError::Invalid("补给粮草必须大于零".into()));
            }
            ResourceCost {
                food: i32::try_from(*food)
                    .map_err(|_| CommandError::Invalid("补给粮草超过城池存粮".into()))?,
                ..ResourceCost::default()
            }
        }
        CommandKind::DemolishFacility { .. }
        | CommandKind::RecallExpedition
        | CommandKind::Provision {
            action: ItemAction::Use | ItemAction::Sell,
            ..
        }
        | CommandKind::Outfit {
            action: EquipmentAction::Equip | EquipmentAction::Unequip | EquipmentAction::Sell,
            ..
        }
        | CommandKind::AppointGovernor { .. } => ResourceCost {
            gold: 0,
            food: 0,
            materials: 0,
        },
    })
}

fn city_after_diplomatic_offers(state: &GameState, city: &City) -> City {
    let mut available = city.clone();
    for order in state.pending_diplomacy.iter().filter(|order| {
        order.source_city_id == city.id && order.issuer_faction_id == city.faction_id
    }) {
        available.gold = available
            .gold
            .saturating_sub(order.offer.gold.max(0))
            .max(0);
        available.food = available
            .food
            .saturating_sub(order.offer.food.max(0))
            .max(0);
        available.materials = available
            .materials
            .saturating_sub(order.offer.materials.max(0))
            .max(0);
    }
    available
}

pub fn available_city_resources(
    state: &GameState,
    city_id: &str,
) -> Result<ResourceBundle, CommandError> {
    let city = state
        .cities
        .get(city_id)
        .ok_or_else(|| CommandError::Invalid("城池不存在".into()))?;
    let available = city_after_diplomatic_offers(state, city);
    let mut resources = ResourceBundle {
        gold: available.gold.max(0),
        food: available.food.max(0),
        materials: available.materials.max(0),
    };
    for command in state.pending_commands.iter().filter(|command| {
        command.city_id == city_id && command.issuer_faction_id == city.faction_id
    }) {
        if let Ok(cost) = command_resource_cost(state, command) {
            resources.gold = resources.gold.saturating_sub(cost.gold).max(0);
            resources.food = resources.food.saturating_sub(cost.food).max(0);
            resources.materials = resources.materials.saturating_sub(cost.materials).max(0);
        }
    }
    Ok(resources)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrainSalePreview {
    pub available_food: i32,
    pub reserve_food: i32,
}

pub fn grain_sale_preview(state: &GameState, city_id: &str) -> Option<GrainSalePreview> {
    let city = state.cities.get(city_id)?;
    Some(GrainSalePreview {
        available_food: available_city_resources(state, city_id).ok()?.food,
        reserve_food: grain_sale_reserve(city),
    })
}

fn grain_sale_reserve(city: &City) -> i32 {
    let garrison = city
        .troops
        .total()
        .saturating_add(city.wounded_troops.total());
    (garrison.div_ceil(10) as i32).max(500)
}

fn validate_diplomacy_order_base(
    state: &GameState,
    order: &DiplomacyOrder,
) -> Result<(), CommandError> {
    if !state.factions.contains_key(&order.issuer_faction_id) {
        return Err(CommandError::Invalid("发起势力不存在".to_string()));
    }
    if order.target_faction_id == order.issuer_faction_id {
        return Err(CommandError::Invalid("不能对自己外交".to_string()));
    }
    if !state.factions.contains_key(&order.target_faction_id) {
        return Err(CommandError::Invalid("目标势力不存在".to_string()));
    }
    if !state.faction_alive(&order.issuer_faction_id) {
        return Err(CommandError::Invalid("发起势力已无城池".to_string()));
    }
    if !state.faction_alive(&order.target_faction_id) {
        return Err(CommandError::Invalid("目标势力已灭亡".to_string()));
    }
    validate_resource_bundle(&order.offer, "给出资源")?;
    validate_resource_bundle(&order.request, "要求资源")?;
    if order.kind == DiplomacyActionKind::ImproveRelations && !order.request.is_empty() {
        return Err(CommandError::Invalid("修好不能要求对方资源".to_string()));
    }
    if order.kind == DiplomacyActionKind::DeclareWar
        && (!order.offer.is_empty() || !order.request.is_empty())
    {
        return Err(CommandError::Invalid("宣战不能附带资源条款".to_string()));
    }
    if order.kind == DiplomacyActionKind::DemandSurrender
        && (!order.offer.is_empty() || !order.request.is_empty())
    {
        return Err(CommandError::Invalid("劝降不能附带资源条款".to_string()));
    }
    let source = state
        .cities
        .get(&order.source_city_id)
        .ok_or_else(|| CommandError::Invalid(format!("交付城 {} 不存在", order.source_city_id)))?;
    if source.faction_id != order.issuer_faction_id {
        return Err(CommandError::Invalid(format!(
            "{} 不是己方交付城",
            source.name
        )));
    }
    let receive = state
        .cities
        .get(&order.receive_city_id)
        .ok_or_else(|| CommandError::Invalid(format!("接收城 {} 不存在", order.receive_city_id)))?;
    if receive.faction_id != order.issuer_faction_id {
        return Err(CommandError::Invalid(format!(
            "{} 不是己方接收城",
            receive.name
        )));
    }
    if order.kind == DiplomacyActionKind::DemandSurrender {
        return validate_surrender(state, &order.issuer_faction_id, &order.target_faction_id);
    }
    ensure_city_can_pay_bundle(source, &order.offer, "外交给出资源")?;
    if !faction_can_pay_bundle(state, &order.target_faction_id, &order.request) {
        return Err(CommandError::Invalid("目标势力资源不足".to_string()));
    }
    if let Some(target) = diplomacy_receiving_city_for_faction(state, &order.target_faction_id)
        .and_then(|id| state.cities.get(&id))
    {
        ensure_city_can_receive_bundle(target, &ResourceBundle::default(), &order.offer)?;
    }
    let outgoing = if source.id == receive.id {
        &order.offer
    } else {
        &ResourceBundle::default()
    };
    ensure_city_can_receive_bundle(receive, outgoing, &order.request)?;
    Ok(())
}

fn validate_surrender(state: &GameState, issuer: &str, target: &str) -> Result<(), CommandError> {
    let issuer_cities = state.cities_for_faction(issuer);
    let required = (state.cities.len() * 3).div_ceil(4);
    if issuer_cities.len() < required {
        return Err(CommandError::Invalid(format!(
            "劝降需控制至少 {required} 城，当前控制 {} 城",
            issuer_cities.len()
        )));
    }
    let target_cities = state.cities_for_faction(target);
    if target_cities.len() > 4 {
        return Err(CommandError::Invalid(format!(
            "劝降对象最多控制 4 城，对方现有 {} 城",
            target_cities.len()
        )));
    }
    let shares_border = state.roads.iter().any(|road| {
        let endpoints = state.cities.get(&road.from).zip(state.cities.get(&road.to));
        endpoints.is_some_and(|(a, b)| {
            (a.faction_id == issuer && b.faction_id == target)
                || (a.faction_id == target && b.faction_id == issuer)
        })
    });
    if !shares_border {
        return Err(CommandError::Invalid(
            "劝降双方需要有道路直接连接的边境城池".to_string(),
        ));
    }
    let troop_total = |faction_id: &str, cities: &[&City]| -> u64 {
        cities
            .iter()
            .map(|city| u64::from(city.troops.total()))
            .sum::<u64>()
            + state
                .army_movements
                .iter()
                .filter(|movement| movement.issuer_faction_id == faction_id)
                .map(|movement| u64::from(movement.troops.total()))
                .sum::<u64>()
    };
    let issuer_troops = troop_total(issuer, &issuer_cities);
    let target_troops = troop_total(target, &target_cities);
    if issuer_troops < target_troops.saturating_mul(3).max(1) {
        return Err(CommandError::Invalid(format!(
            "劝降要求己方可战兵力达到对方三倍，己方 {issuer_troops}，对方 {target_troops}"
        )));
    }
    Ok(())
}

fn ensure_city_can_receive_bundle(
    city: &City,
    outgoing: &ResourceBundle,
    incoming: &ResourceBundle,
) -> Result<(), CommandError> {
    let exceeds_capacity = [
        (city.gold, outgoing.gold, incoming.gold),
        (city.food, outgoing.food, incoming.food),
        (city.materials, outgoing.materials, incoming.materials),
    ]
    .into_iter()
    .any(|(stock, outgoing, incoming)| {
        i64::from(stock) - i64::from(outgoing) + i64::from(incoming) > i64::from(i32::MAX)
    });
    if exceeds_capacity {
        return Err(CommandError::Invalid(format!(
            "{} 无法容纳本次外交交付的资源，请减少交付数量",
            city.name
        )));
    }
    Ok(())
}

fn validate_resource_bundle(bundle: &ResourceBundle, label: &str) -> Result<(), CommandError> {
    if bundle.gold < 0 || bundle.food < 0 || bundle.materials < 0 {
        return Err(CommandError::Invalid(format!("{label}不能为负")));
    }
    Ok(())
}

fn ensure_city_can_pay_bundle(
    city: &City,
    bundle: &ResourceBundle,
    action: &str,
) -> Result<(), CommandError> {
    if city.gold < bundle.gold || city.food < bundle.food || city.materials < bundle.materials {
        return Err(CommandError::Invalid(format!(
            "{action}需要 {} 金、{} 粮、{} 建材",
            bundle.gold, bundle.food, bundle.materials
        )));
    }
    Ok(())
}

fn faction_can_pay_bundle(state: &GameState, faction_id: &str, bundle: &ResourceBundle) -> bool {
    faction_resource_total(state, faction_id, DiplomacyResource::Gold) >= bundle.gold
        && faction_resource_total(state, faction_id, DiplomacyResource::Food) >= bundle.food
        && faction_resource_total(state, faction_id, DiplomacyResource::Materials)
            >= bundle.materials
}

pub fn appoint_official_post(
    state: &mut GameState,
    faction_id: &str,
    officer_id: &str,
    office_id: &str,
) -> Result<(), CommandError> {
    let new_spec = official_post_spec(office_id)
        .ok_or_else(|| CommandError::Invalid(format!("官职 {office_id} 不存在")))?;
    let officer = state
        .officers
        .get(officer_id)
        .ok_or_else(|| CommandError::Invalid(format!("武将 {officer_id} 不存在")))?;
    if officer.faction_id != faction_id {
        return Err(CommandError::Invalid(format!(
            "{} 不是己方武将",
            officer.name
        )));
    }
    if !officer.is_active() {
        return Err(CommandError::Invalid(format!(
            "{} 当前不可授官",
            officer.name
        )));
    }

    for other in state.officers.values_mut() {
        if other.faction_id == faction_id
            && other.id != officer_id
            && other.office_id.as_deref() == Some(office_id)
        {
            apply_loyalty_delta(
                &mut other.loyalty,
                -i16::from(official_rank_loyalty_bonus(new_spec.rank)),
            );
            other.office_id = None;
        }
    }
    let officer = state
        .officers
        .get_mut(officer_id)
        .ok_or_else(|| CommandError::Invalid(format!("武将 {officer_id} 不存在")))?;
    let old_rank = officer
        .office_id
        .as_deref()
        .and_then(official_post_spec)
        .map(|spec| spec.rank);
    let loyalty_delta = appointment_loyalty_delta(old_rank, new_spec.rank);
    apply_loyalty_delta(&mut officer.loyalty, loyalty_delta);
    officer.office_id = Some(office_id.to_string());
    Ok(())
}

pub fn dismiss_official_post(
    state: &mut GameState,
    faction_id: &str,
    officer_id: &str,
) -> Result<(), CommandError> {
    let officer = state
        .officers
        .get_mut(officer_id)
        .ok_or_else(|| CommandError::Invalid(format!("武将 {officer_id} 不存在")))?;
    if officer.faction_id != faction_id {
        return Err(CommandError::Invalid(format!(
            "{} 不是己方武将",
            officer.name
        )));
    }
    if let Some(spec) = officer.office_id.as_deref().and_then(official_post_spec) {
        apply_loyalty_delta(
            &mut officer.loyalty,
            -i16::from(official_rank_loyalty_bonus(spec.rank)),
        );
    }
    officer.office_id = None;
    Ok(())
}

pub fn start_officer_recruitment(
    state: &mut GameState,
    issuer_faction_id: &str,
    source_city_id: &str,
    recruiter_officer_id: &str,
    target_officer_id: &str,
) -> Result<OfficerRecruitmentTask, CommandError> {
    validate_officer_recruitment(
        state,
        issuer_faction_id,
        source_city_id,
        recruiter_officer_id,
        target_officer_id,
    )?;
    state.next_officer_recruitment_sequence += 1;
    let task = OfficerRecruitmentTask {
        id: format!(
            "officer-recruitment-{}",
            state.next_officer_recruitment_sequence
        ),
        issuer_faction_id: issuer_faction_id.to_string(),
        source_city_id: source_city_id.to_string(),
        recruiter_officer_id: recruiter_officer_id.to_string(),
        target_officer_id: target_officer_id.to_string(),
        progress: 0,
        attempt_months: 0,
        started_turn: state.turn,
    };
    state.officer_recruitments.push(task.clone());
    Ok(task)
}

pub fn cancel_officer_recruitment(
    state: &mut GameState,
    task_id: &str,
) -> Result<OfficerRecruitmentTask, CommandError> {
    let index = state
        .officer_recruitments
        .iter()
        .position(|task| task.id == task_id)
        .ok_or_else(|| CommandError::Invalid(format!("登用任务 {task_id} 不存在")))?;
    Ok(state.officer_recruitments.remove(index))
}

pub fn officer_recruitment_progress_gain(
    state: &GameState,
    task: &OfficerRecruitmentTask,
) -> Option<u8> {
    let recruiter = state.officers.get(&task.recruiter_officer_id)?;
    let target = state.officers.get(&task.target_officer_id)?;
    Some(recruitment_progress_gain(
        state,
        &task.source_city_id,
        recruiter,
        target,
    ))
}

fn appointment_loyalty_delta(old_rank: Option<OfficialRank>, new_rank: OfficialRank) -> i16 {
    let new_bonus = i16::from(official_rank_loyalty_bonus(new_rank));
    let Some(old_rank) = old_rank else {
        return new_bonus;
    };
    (official_rank_order(new_rank) - official_rank_order(old_rank)) * 2
}

fn apply_loyalty_delta(loyalty: &mut u8, delta: i16) {
    *loyalty = (i16::from(*loyalty) + delta).clamp(0, 100) as u8;
}

fn validate_officer_recruitment(
    state: &GameState,
    issuer_faction_id: &str,
    source_city_id: &str,
    recruiter_officer_id: &str,
    target_officer_id: &str,
) -> Result<(), CommandError> {
    if !state.factions.contains_key(issuer_faction_id) {
        return Err(CommandError::Invalid("发起势力不存在".to_string()));
    }
    let city = state
        .cities
        .get(source_city_id)
        .ok_or_else(|| CommandError::Invalid(format!("城池 {source_city_id} 不存在")))?;
    if city.faction_id != issuer_faction_id {
        return Err(CommandError::Invalid(format!("{} 不是己方城池", city.name)));
    }
    validate_officer_in_city(
        state,
        recruiter_officer_id,
        source_city_id,
        issuer_faction_id,
    )?;
    if state.pending_officer_ids().contains(recruiter_officer_id) {
        return Err(CommandError::Invalid(format!(
            "武将 {recruiter_officer_id} 本月已经行动"
        )));
    }
    if state.officer_recruitments.iter().any(|task| {
        task.recruiter_officer_id == recruiter_officer_id
            || task.target_officer_id == target_officer_id
    }) {
        return Err(CommandError::Invalid("登用相关武将已有任务".to_string()));
    }
    let target = state
        .officers
        .get(target_officer_id)
        .ok_or_else(|| CommandError::Invalid(format!("武将 {target_officer_id} 不存在")))?;
    if target.status != OfficerStatus::Wild || target.faction_id != WILD_FACTION_ID {
        return Err(CommandError::Invalid(format!(
            "{} 不是在野武将",
            target.name
        )));
    }
    if !target.is_adult_at(state.year) {
        return Err(CommandError::Invalid(format!("{} 尚未成年", target.name)));
    }
    if target.city_id.is_none() {
        return Err(CommandError::Invalid(format!(
            "{} 行踪不明，无法登用",
            target.name
        )));
    }
    Ok(())
}

fn validate_command(
    state: &GameState,
    command: &Command,
    reservations: &mut CommandReservations,
) -> Result<(), CommandError> {
    let city = state
        .cities
        .get(&command.city_id)
        .ok_or_else(|| CommandError::Invalid(format!("城池 {} 不存在", command.city_id)))?;
    let available_city = city_after_diplomatic_offers(state, city);
    let city = &available_city;
    if city.faction_id != command.issuer_faction_id {
        return Err(CommandError::Invalid(format!("{} 不是己方城池", city.name)));
    }
    if reservations.city_ids.contains(&command.city_id) {
        return Err(CommandError::Invalid(format!(
            "{} 本月已经有命令",
            city.name
        )));
    }

    let mut used_officers = BTreeSet::new();
    let officer_id = command
        .officer_id
        .as_ref()
        .ok_or_else(|| CommandError::Invalid("命令必须选择执行武将".to_string()))?;
    if command.kind != CommandKind::RecallExpedition {
        validate_officer_in_city(
            state,
            officer_id,
            &command.city_id,
            &command.issuer_faction_id,
        )?;
    }
    used_officers.insert(officer_id.clone());
    let cost = command_resource_cost(state, command)?;

    match &command.kind {
        CommandKind::RecallExpedition => {
            let movement = recallable_expedition(state, command)?;
            used_officers.extend(movement.officer_ids.iter().cloned());
        }
        CommandKind::ResupplyExpedition { .. } => {
            plan_expedition_resupply(state, city, command, cost.food)?;
        }
        CommandKind::Sortie { .. } => {
            sortie_forecast(state, command)?;
        }
        CommandKind::Develop { .. } => {
            if city.gold < cost.gold {
                return Err(CommandError::Invalid("开发需要至少 80 金".to_string()));
            }
        }
        CommandKind::UpgradeCityCore => {
            if city.level >= CITY_MAX_LEVEL {
                return Err(CommandError::Invalid("城镇核心已达最高等级".to_string()));
            }
            if city.order < 45 {
                return Err(CommandError::Invalid(
                    "治安低于 45，不能升级城镇核心".to_string(),
                ));
            }
            ensure_city_can_pay(city, cost, "升级城镇核心")?;
        }
        CommandKind::BuildFacility { .. } => {
            ensure_city_can_pay(city, cost, "建设设施")?;
        }
        CommandKind::DemolishFacility { kind } => {
            facility_demolition_preview(state, &city.id, *kind)?;
        }
        CommandKind::Recruit { amount, .. } => {
            if *amount == 0 || *amount > 5000 {
                return Err(CommandError::Invalid(
                    "征兵数量必须在 1-5000 之间".to_string(),
                ));
            }
            if city.gold < cost.gold || city.food < cost.food {
                return Err(CommandError::Invalid(format!(
                    "征兵需要 {} 金和 {} 粮",
                    cost.gold, cost.food
                )));
            }
            if city.population < amount.saturating_mul(2) {
                return Err(CommandError::Invalid("人口不足以征兵".to_string()));
            }
        }
        CommandKind::Train => {
            if city.troops.is_empty() {
                return Err(CommandError::Invalid("没有士兵可训练".to_string()));
            }
            if city.gold < cost.gold {
                return Err(CommandError::Invalid("训练需要至少 40 金".to_string()));
            }
        }
        CommandKind::SellGrain { lots } => {
            if besieging_faction_id(state, &city.id).is_some() {
                return Err(CommandError::Invalid("城池被围，无法出售余粮".into()));
            }
            let reserve = grain_sale_reserve(city);
            if city.food < reserve + cost.food {
                return Err(CommandError::Invalid(format!(
                    "出售余粮需要 {} 可用粮，售后须保留 {reserve} 粮",
                    reserve + cost.food
                )));
            }
            ensure_sale_gold_room(state, city, i32::from(*lots) * GRAIN_SALE_GOLD_PER_LOT)?;
        }
        CommandKind::Provision { item, action } => {
            validate_provision(state, command, city, *item, *action)?;
        }
        CommandKind::Study { focus } => {
            if besieging_faction_id(state, &city.id).is_some() {
                return Err(CommandError::Invalid("城池被围，无法安排研修".into()));
            }
            let officer = state
                .officers
                .get(officer_id)
                .ok_or_else(|| CommandError::Invalid("研修武将不存在".into()))?;
            if !officer.is_adult_at(state.year) {
                return Err(CommandError::Invalid("尚未成年，不能安排研修".into()));
            }
            officer_study_forecast(officer, *focus)?;
            ensure_city_can_pay(city, cost, "武将研修")?;
        }
        CommandKind::Outfit { equipment, action } => {
            validate_outfit(state, command, city, *equipment, *action)?
        }
        CommandKind::AppointGovernor { target_officer_id } => {
            validate_officer_in_city(
                state,
                target_officer_id,
                &command.city_id,
                &command.issuer_faction_id,
            )?;
            used_officers.insert(target_officer_id.clone());
        }
        CommandKind::Transfer {
            target_city_id,
            troops,
            officer_ids,
            resources,
            stock,
        } => {
            let target = state.cities.get(target_city_id).ok_or_else(|| {
                CommandError::Invalid(format!("目标城池 {target_city_id} 不存在"))
            })?;
            if target_city_id == &command.city_id {
                return Err(CommandError::Invalid("不能调动到同一座城".to_string()));
            }
            if target.faction_id != command.issuer_faction_id {
                return Err(CommandError::Invalid("只能向己方城池调动".to_string()));
            }
            if route_distance_li_for_faction(
                state,
                &command.issuer_faction_id,
                &command.city_id,
                target_city_id,
                false,
            )
            .is_none()
            {
                return Err(CommandError::Invalid(
                    "调动目标必须有可通行路线".to_string(),
                ));
            }
            validate_resource_bundle(resources, "运输资源")?;
            ensure_city_can_pay_bundle(city, resources, "运输资源")?;
            validate_transfer_stock(state, &city.id, stock)?;
            if (!resources.is_empty() || !stock.is_empty())
                && besieging_faction_id(state, &city.id).is_some()
            {
                return Err(CommandError::Invalid(
                    "城池被围，无法向外运输资源".to_string(),
                ));
            }
            if city.troops.checked_sub_pool(*troops).is_none() {
                return Err(CommandError::Invalid("调动兵力超过城池驻军".to_string()));
            }
            for transfer_officer_id in officer_ids {
                validate_officer_in_city(
                    state,
                    transfer_officer_id,
                    &command.city_id,
                    &command.issuer_faction_id,
                )?;
                used_officers.insert(transfer_officer_id.clone());
            }
        }
        CommandKind::Expedition {
            target_city_id,
            assignments,
            food_supply,
        } => {
            if besieging_faction_id(state, &command.city_id).is_some() {
                return Err(CommandError::Invalid(format!(
                    "{} 正被围攻，不能出征",
                    city.name
                )));
            }
            validate_expedition_assignments(state, command, city, assignments, &mut used_officers)?;
            if *food_supply == 0 {
                return Err(CommandError::Invalid("出征必须携带粮草".to_string()));
            }
            if city.food < cost.food {
                return Err(CommandError::Invalid("出征粮草超过城池存粮".to_string()));
            }
            let target = state.cities.get(target_city_id).ok_or_else(|| {
                CommandError::Invalid(format!("目标城池 {target_city_id} 不存在"))
            })?;
            if target.faction_id == command.issuer_faction_id {
                return Err(CommandError::Invalid("不能攻击己方城池".to_string()));
            }
            let target_block = expedition_target_block(state, &command.issuer_faction_id, target);
            if target_block == Some(ExpeditionTargetBlock::OtherFactionSiege) {
                return Err(CommandError::Invalid(format!(
                    "{} 已被其他势力围攻",
                    target.name
                )));
            }
            if route_distance_li_for_faction(
                state,
                &command.issuer_faction_id,
                &command.city_id,
                target_city_id,
                true,
            )
            .is_none()
            {
                return Err(CommandError::Invalid(
                    "出征目标必须有可通行路线".to_string(),
                ));
            }
            if target_block == Some(ExpeditionTargetBlock::Truce) {
                return Err(CommandError::Invalid("停战期内不能出征".to_string()));
            }
        }
    }

    for used_officer in used_officers {
        if reservations.officer_ids.contains(&used_officer) {
            return Err(CommandError::Invalid(format!(
                "武将 {used_officer} 本月已经行动"
            )));
        }
        reservations.officer_ids.insert(used_officer);
    }
    reservations.city_ids.insert(command.city_id.clone());
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExpeditionTargetBlock {
    OtherFactionSiege,
    Truce,
}

pub(crate) fn expedition_target_block(
    state: &GameState,
    issuer_faction_id: &str,
    target: &City,
) -> Option<ExpeditionTargetBlock> {
    if besieging_faction_id(state, &target.id).is_some_and(|faction| faction != issuer_faction_id) {
        return Some(ExpeditionTargetBlock::OtherFactionSiege);
    }
    let under_truce = state
        .relation(issuer_faction_id, &target.faction_id)
        .is_some_and(|relation| relation.has_active_truce(state.turn))
        && !has_pending_declaration(state, issuer_faction_id, &target.faction_id);
    under_truce.then_some(ExpeditionTargetBlock::Truce)
}

fn has_pending_declaration(
    state: &GameState,
    issuer_faction_id: &str,
    target_faction_id: &str,
) -> bool {
    state.pending_diplomacy.iter().any(|order| {
        order.issuer_faction_id == issuer_faction_id
            && order.target_faction_id == target_faction_id
            && order.kind == DiplomacyActionKind::DeclareWar
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpeditionResupplyForecast {
    pub food_before: u32,
    pub food_after: u32,
    pub monthly_food: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpeditionResupplySource {
    pub city_id: CityId,
    pub officer_id: OfficerId,
    pub available_food: u32,
}

/// Lists cities that can submit a new order for the player's siege this month.
pub fn expedition_resupply_sources(
    state: &GameState,
    commander_id: &str,
) -> Vec<ExpeditionResupplySource> {
    if state.status != GameStatus::Running {
        return Vec::new();
    }
    let Ok(mut reservations) = pending_command_reservations(state) else {
        return Vec::new();
    };
    let projected = project_resupply_commands(state, commander_id);
    let mut sources = Vec::new();
    for city in state.cities_for_faction(&state.player_faction_id) {
        let Some(projected_city) = projected.cities.get(&city.id) else {
            continue;
        };
        let Ok((_, army)) = resupply_target(&projected, projected_city, commander_id) else {
            continue;
        };
        let available_food = resupply_food_limit(state, projected_city, army);
        if available_food == 0 || reservations.city_ids.contains(&city.id) {
            continue;
        }
        let Some(officer) = state
            .officers_in_city(&city.id)
            .into_iter()
            .find(|officer| {
                officer.faction_id == city.faction_id
                    && !reservations.officer_ids.contains(&officer.id)
            })
        else {
            continue;
        };
        let command = Command {
            issuer_faction_id: city.faction_id.clone(),
            city_id: city.id.clone(),
            officer_id: Some(officer.id.clone()),
            kind: CommandKind::ResupplyExpedition {
                target_commander_id: commander_id.to_owned(),
                food: available_food,
            },
        };
        let Ok(cost) = command_resource_cost(state, &command) else {
            continue;
        };
        if plan_expedition_resupply(&projected, projected_city, &command, cost.food).is_ok()
            && validate_command(state, &command, &mut reservations).is_ok()
        {
            sources.push(ExpeditionResupplySource {
                city_id: city.id.clone(),
                officer_id: officer.id.clone(),
                available_food,
            });
        }
    }
    sources.sort_by(|a, b| {
        b.available_food
            .cmp(&a.available_food)
            .then_with(|| a.city_id.cmp(&b.city_id))
    });
    sources
}

pub fn expedition_resupply_targets<'a>(
    state: &'a GameState,
    city_id: &str,
) -> Vec<&'a ArmyMovement> {
    let Some(city) = state.cities.get(city_id) else {
        return Vec::new();
    };
    state
        .army_movements
        .iter()
        .filter(|army| is_expedition_resupply_target(state, city, army))
        .collect()
}

fn is_expedition_resupply_target(state: &GameState, city: &City, army: &ArmyMovement) -> bool {
    army.kind == ArmyMovementKind::Expedition
        && army.issuer_faction_id == city.faction_id
        && army
            .siege_started_turn
            .is_some_and(|turn| turn <= state.turn)
        && army.arrival_turn <= state.turn
        && !army.troops.is_empty()
        && state.are_adjacent(&city.id, &army.target_city_id)
        && state
            .cities
            .get(&army.target_city_id)
            .is_some_and(|target| {
                target.faction_id != city.faction_id
                    && !state
                        .relation(&city.faction_id, &target.faction_id)
                        .is_some_and(|relation| relation.has_active_truce(state.turn))
            })
}

pub fn expedition_resupply_forecast(
    state: &GameState,
    command: &Command,
) -> Result<ExpeditionResupplyForecast, CommandError> {
    let cost = command_resource_cost(state, command)?;
    let CommandKind::ResupplyExpedition {
        target_commander_id,
        ..
    } = &command.kind
    else {
        return Err(CommandError::Invalid("请选择围城补粮军令".into()));
    };
    let projected = project_resupply_commands(state, target_commander_id);
    let city = projected
        .cities
        .get(&command.city_id)
        .ok_or_else(|| CommandError::Invalid("补给城池不存在".into()))?;
    let forecast = plan_expedition_resupply(&projected, city, command, cost.food)
        .map(|(_, forecast)| forecast);
    forecast.map_err(|error| {
        resupply_projection_error(state, &projected, city, target_commander_id, error)
    })
}

pub(crate) fn expedition_resupply_budget(
    state: &GameState,
    city_id: &str,
    commander_id: &str,
) -> Result<ExpeditionResupplyBudget, CommandError> {
    let projected = project_resupply_commands(state, commander_id);
    let city = projected
        .cities
        .get(city_id)
        .ok_or_else(|| CommandError::Invalid("补给城池不存在".into()))?;
    let (_, army) = resupply_target(&projected, city, commander_id)
        .map_err(|error| resupply_projection_error(state, &projected, city, commander_id, error))?;
    if besieging_faction_id(state, city_id).is_some()
        || besieging_faction_id(&projected, city_id).is_some()
    {
        return Err(CommandError::Invalid("本城被围，无法向外补粮".into()));
    }
    Ok(ExpeditionResupplyBudget {
        food_before: army.food_supply,
        monthly_food: expedition_monthly_supply_for_troops(army.troops),
        available_food: resupply_food_limit(state, city, army),
    })
}

pub(crate) struct ExpeditionResupplyBudget {
    pub food_before: u32,
    pub monthly_food: u32,
    pub available_food: u32,
}

fn resupply_food_limit(state: &GameState, projected_city: &City, army: &ArmyMovement) -> u32 {
    let available_food = available_city_resources(state, &projected_city.id)
        .map_or(0, |resources| {
            resources.food.min(projected_city.food).max(0) as u32
        });
    available_food.min((i32::MAX as u32).saturating_sub(army.food_supply))
}

fn resupply_projection_error(
    current: &GameState,
    projected: &GameState,
    city: &City,
    commander_id: &str,
    error: CommandError,
) -> CommandError {
    let Ok((_, army)) = resupply_target(current, city, commander_id) else {
        return error;
    };
    if projected
        .cities
        .get(&army.target_city_id)
        .is_some_and(|target| {
            projected
                .relation(&army.issuer_faction_id, &target.faction_id)
                .is_some_and(|relation| relation.has_active_truce(projected.turn))
        })
    {
        return CommandError::Invalid("预计先达成停战，围城部队将撤回".into());
    }
    if projected.army_movements.iter().any(|movement| {
        movement.commander_id == commander_id && movement.kind == ArmyMovementKind::Retreat
    }) {
        return CommandError::Invalid("撤军令排在前面，部队将先撤出围城".into());
    }
    error
}

fn project_resupply_commands<'a>(state: &'a GameState, commander_id: &str) -> Cow<'a, GameState> {
    let affects_siege = state
        .pending_commands
        .iter()
        .any(|command| match &command.kind {
            CommandKind::ResupplyExpedition {
                target_commander_id,
                ..
            } => target_commander_id == commander_id,
            CommandKind::RecallExpedition | CommandKind::Sortie { .. } => true,
            _ => false,
        });
    let has_due_choice = state.events.iter().any(|event| {
        matches!(&event.resolution, EventResolution::PendingDecision { deadline_turn, .. }
            if *deadline_turn <= state.turn)
    });
    if !affects_siege && state.pending_diplomacy.is_empty() && !has_due_choice {
        return Cow::Borrowed(state);
    }

    // Replay known orders through the command phase, before siege rounds and income.
    let mut projected = state.clone();
    expire_due_event_decisions(&mut projected);
    let mut report = TurnReport::new(&projected);
    let mut reservations = CommandReservations::default();
    reserve_officer_recruitments(&projected, &mut reservations);
    resolve_diplomacy_orders(&mut projected, &mut report);
    withdraw_expeditions_under_truce(&mut projected, &mut report);
    for command in &state.pending_commands {
        let _ = validate_and_apply_command(&mut projected, command, &mut reservations, &mut report);
    }
    Cow::Owned(projected)
}

fn resupply_target<'a>(
    state: &'a GameState,
    city: &City,
    commander_id: &str,
) -> Result<(usize, &'a ArmyMovement), CommandError> {
    let mut targets = state.army_movements.iter().enumerate().filter(|(_, army)| {
        army.commander_id == commander_id && is_expedition_resupply_target(state, city, army)
    });
    let target = targets.next().ok_or_else(|| {
        CommandError::Invalid("目标须为己方正在围城的部队，且围城地与本城有直达道路".into())
    })?;
    if targets.next().is_some() {
        return Err(CommandError::Invalid(
            "无法确定补给目标，请重新选择部队".into(),
        ));
    }
    Ok(target)
}

fn validate_and_apply_command(
    state: &mut GameState,
    command: &Command,
    reservations: &mut CommandReservations,
    report: &mut TurnReport,
) -> Result<(), CommandError> {
    validate_command(state, command, reservations)?;
    apply_command(state, command, report);
    Ok(())
}

fn plan_expedition_resupply(
    state: &GameState,
    city: &City,
    command: &Command,
    food_cost: i32,
) -> Result<(usize, ExpeditionResupplyForecast), CommandError> {
    let CommandKind::ResupplyExpedition {
        target_commander_id,
        food,
    } = &command.kind
    else {
        return Err(CommandError::Invalid("请选择围城补粮军令".into()));
    };
    if city.faction_id != command.issuer_faction_id {
        return Err(CommandError::Invalid("只能由己方城池补粮".into()));
    }
    if besieging_faction_id(state, &city.id).is_some() {
        return Err(CommandError::Invalid("本城被围，无法向外补粮".into()));
    }
    if city.food < food_cost {
        return Err(CommandError::Invalid("补给粮草超过本城可用存粮".into()));
    }
    let (index, army) = resupply_target(state, city, target_commander_id)?;
    let food_after = army
        .food_supply
        .checked_add(*food)
        .filter(|sum| i32::try_from(*sum).is_ok())
        .ok_or_else(|| CommandError::Invalid("部队无法接收这么多粮草".into()))?;
    Ok((
        index,
        ExpeditionResupplyForecast {
            food_before: army.food_supply,
            food_after,
            monthly_food: expedition_monthly_supply_for_troops(army.troops),
        },
    ))
}

fn apply_expedition_resupply(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    let CommandKind::ResupplyExpedition { food, .. } = command.kind else {
        return;
    };
    let Ok(food_cost) = i32::try_from(food) else {
        return;
    };
    let Some(city) = state.cities.get(&command.city_id) else {
        return;
    };
    let Ok((index, forecast)) = plan_expedition_resupply(state, city, command, food_cost) else {
        return;
    };
    let army = &state.army_movements[index];
    let commander = state
        .officers
        .get(&army.commander_id)
        .map(|officer| officer.name.as_str())
        .unwrap_or("主将不详");
    let target = city_name(state, &army.target_city_id);
    report.info(format!(
        "{} 向围攻 {target} 的{commander}所部送达 {food} 粮，耗粮前随军粮草 {}",
        city.name, forecast.food_after
    ));
    if let Some(city) = state.cities.get_mut(&command.city_id) {
        city.food -= food_cost;
        state.army_movements[index].food_supply = forecast.food_after;
    }
}

fn recallable_expedition<'a>(
    state: &'a GameState,
    command: &Command,
) -> Result<&'a ArmyMovement, CommandError> {
    let commander = command
        .officer_id
        .as_deref()
        .and_then(|id| state.officers.get(id))
        .ok_or_else(|| CommandError::Invalid("请选择围城部队主将".to_string()))?;
    if commander.faction_id != command.issuer_faction_id || !commander.is_active() {
        return Err(CommandError::Invalid(
            "只能撤回己方在任主将的部队".to_string(),
        ));
    }
    let movement = state
        .army_movements
        .iter()
        .find(|movement| {
            movement.commander_id == commander.id
                && movement.issuer_faction_id == command.issuer_faction_id
                && movement.kind == ArmyMovementKind::Expedition
                && movement.siege_started_turn.is_some()
        })
        .ok_or_else(|| {
            CommandError::Invalid("该主将没有正在围城的部队；行军中请等待抵达".to_string())
        })?;
    if route_distance_li_for_faction(
        state,
        &command.issuer_faction_id,
        &movement.target_city_id,
        &command.city_id,
        false,
    )
    .is_none()
    {
        return Err(CommandError::Invalid(
            "围城地点至接应城池没有可通行的撤军路线".to_string(),
        ));
    }
    Ok(movement)
}

fn apply_recall_expedition(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    let Some(commander_id) = command.officer_id.as_deref() else {
        return;
    };
    let Some(index) = state.army_movements.iter().position(|movement| {
        movement.commander_id == commander_id && movement.kind == ArmyMovementKind::Expedition
    }) else {
        return;
    };
    let origin_id = state.army_movements[index].target_city_id.clone();
    let Some(distance_li) = route_distance_li_for_faction(
        state,
        &command.issuer_faction_id,
        &origin_id,
        &command.city_id,
        false,
    ) else {
        return;
    };
    let months = travel_months_for_faction(state, &command.issuer_faction_id, distance_li);
    let origin_name = city_name(state, &origin_id);
    let destination_name = city_name(state, &command.city_id);
    let commander_name = state
        .officers
        .get(commander_id)
        .map(|officer| officer.name.clone())
        .unwrap_or_else(|| "主将".to_string());
    let movement = &mut state.army_movements[index];
    movement.kind = ArmyMovementKind::Retreat;
    movement.source_city_id = origin_id;
    movement.target_city_id = command.city_id.clone();
    movement.siege_started_turn = None;
    movement.distance_li = distance_li;
    movement.departure_turn = state.turn;
    movement.arrival_turn = state.turn + months;
    report.info(format!("{commander_name} 撤出{origin_name}围城，返回{destination_name}：{} 兵、{} 伤兵，携粮 {}，预计 {} 月抵达", movement.troops.total(), movement.wounded_troops.total(), movement.food_supply, months));
}

fn pending_command_reservations(state: &GameState) -> Result<CommandReservations, CommandError> {
    let mut reservations = CommandReservations::default();
    reserve_officer_recruitments(state, &mut reservations);
    for pending in &state.pending_commands {
        validate_command(state, pending, &mut reservations)?;
    }
    Ok(reservations)
}

fn reserve_officer_recruitments(state: &GameState, reservations: &mut CommandReservations) {
    for task in &state.officer_recruitments {
        reservations
            .officer_ids
            .insert(task.recruiter_officer_id.clone());
    }
}

fn validate_officer_in_city(
    state: &GameState,
    officer_id: &str,
    city_id: &str,
    faction_id: &str,
) -> Result<(), CommandError> {
    let officer = state
        .officers
        .get(officer_id)
        .ok_or_else(|| CommandError::Invalid(format!("武将 {officer_id} 不存在")))?;
    if officer.faction_id != faction_id {
        return Err(CommandError::Invalid(format!(
            "{} 不是己方武将",
            officer.name
        )));
    }
    if officer.city_id.as_deref() != Some(city_id) {
        return Err(CommandError::Invalid(format!(
            "{} 不在命令城池",
            officer.name
        )));
    }
    if !officer.is_active() {
        return Err(CommandError::Invalid(format!(
            "{} 当前不可行动",
            officer.name
        )));
    }
    Ok(())
}

fn validate_expedition_assignments(
    state: &GameState,
    command: &Command,
    city: &City,
    assignments: &[ExpeditionAssignment],
    used_officers: &mut BTreeSet<OfficerId>,
) -> Result<(), CommandError> {
    if assignments.is_empty() {
        return Err(CommandError::Invalid("出征必须至少选择主将".to_string()));
    }
    if assignments.len() > 3 {
        return Err(CommandError::Invalid("出征最多选择三名武将".to_string()));
    }

    let command_officer_id = command
        .officer_id
        .as_deref()
        .ok_or_else(|| CommandError::Invalid("命令必须选择执行武将".to_string()))?;
    let mut commander_count = 0;
    let mut assignment_officers = BTreeSet::new();
    let mut troops = TroopPool::default();

    for assignment in assignments {
        if assignment.troops == 0 {
            return Err(CommandError::Invalid("出征兵力必须大于 0".to_string()));
        }
        if !assignment_officers.insert(assignment.officer_id.clone()) {
            return Err(CommandError::Invalid("出征武将不能重复".to_string()));
        }
        validate_officer_in_city(
            state,
            &assignment.officer_id,
            &command.city_id,
            &command.issuer_faction_id,
        )?;
        let officer = state.officers.get(&assignment.officer_id).unwrap();
        let capacity = command_capacity_for_officer(officer);
        if assignment.troops > capacity {
            return Err(CommandError::Invalid(format!(
                "{} 统兵超过官阶上限 {}",
                officer.name, capacity
            )));
        }
        if assignment.role == ExpeditionRole::Commander {
            commander_count += 1;
            if assignment.officer_id != command_officer_id {
                return Err(CommandError::Invalid(
                    "出征主将必须与命令执行武将一致".to_string(),
                ));
            }
        }
        troops.add(assignment.troop_kind, assignment.troops);
    }

    if commander_count != 1 {
        return Err(CommandError::Invalid(
            "出征必须且只能有一名主将".to_string(),
        ));
    }
    if city.troops.checked_sub_pool(troops).is_none() {
        return Err(CommandError::Invalid("出征兵力超过城池驻军".to_string()));
    }
    used_officers.extend(assignment_officers);
    Ok(())
}

fn troop_pool_for_assignments(assignments: &[ExpeditionAssignment]) -> TroopPool {
    let mut troops = TroopPool::default();
    for assignment in assignments {
        troops.add(assignment.troop_kind, assignment.troops);
    }
    troops
}

pub fn command_capacity_for_officer(officer: &Officer) -> u32 {
    let rank_order = officer
        .office_id
        .as_deref()
        .and_then(official_post_spec)
        .map(|spec| official_rank_order(spec.rank))
        .unwrap_or(1)
        .max(1) as u32;
    2_000
        + rank_order * 1_300
        + officer
            .equipment
            .map(EquipmentKind::command_capacity_bonus)
            .unwrap_or(0)
}

fn ensure_city_can_pay(city: &City, cost: ResourceCost, action: &str) -> Result<(), CommandError> {
    if city.gold < cost.gold || city.food < cost.food || city.materials < cost.materials {
        return Err(CommandError::Invalid(format!(
            "{action}需要 {} 金、{} 粮、{} 建材",
            cost.gold, cost.food, cost.materials
        )));
    }
    Ok(())
}

fn next_facility_level(city: &City, kind: FacilityKind) -> Result<u8, CommandError> {
    if let Some(facility) = city.facility(kind) {
        if facility.level >= FACILITY_MAX_LEVEL {
            return Err(CommandError::Invalid("设施已达最高等级".to_string()));
        }
        let target_level = facility.level + 1;
        if target_level > city.level {
            return Err(CommandError::Invalid(
                "设施等级不能超过城镇核心等级".to_string(),
            ));
        }
        return Ok(target_level);
    }

    if city.facilities.len() >= city.facility_slots() {
        return Err(CommandError::Invalid("城镇设施槽位已满".to_string()));
    }
    Ok(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacilityDemolitionPreview {
    pub level: u8,
    pub recovered_materials: i32,
    pub before: CityMonthlyProjection,
    pub after: CityMonthlyProjection,
}

pub fn facility_demolition_preview(
    state: &GameState,
    city_id: &str,
    kind: FacilityKind,
) -> Result<FacilityDemolitionPreview, CommandError> {
    let city = state
        .cities
        .get(city_id)
        .ok_or_else(|| CommandError::Invalid("城池不存在".to_string()))?;
    let facility = city
        .facility(kind)
        .ok_or_else(|| CommandError::Invalid("本城没有该设施".to_string()))?;
    if state.army_movements.iter().any(|army| {
        army.kind == ArmyMovementKind::Expedition
            && army.target_city_id == city_id
            && army.issuer_faction_id != city.faction_id
            && army.siege_started_turn.is_some()
    }) {
        return Err(CommandError::Invalid("围城中不能拆除设施".to_string()));
    }
    let level = facility.level.clamp(1, FACILITY_MAX_LEVEL);
    let recovered_materials = (1..=level)
        .map(|level| facility_upgrade_cost(kind, level).materials)
        .sum::<i32>()
        / 2;
    let mut changed = city.clone();
    changed.facilities.retain(|facility| facility.kind != kind);
    Ok(FacilityDemolitionPreview {
        level,
        recovered_materials,
        before: city_monthly_projection(state, city),
        after: city_monthly_projection(state, &changed),
    })
}

fn apply_command(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    match &command.kind {
        CommandKind::RecallExpedition => apply_recall_expedition(state, command, report),
        CommandKind::ResupplyExpedition { .. } => apply_expedition_resupply(state, command, report),
        CommandKind::Sortie { .. } => apply_sortie(state, command, report),
        CommandKind::Develop { focus } => apply_develop(state, command, focus, report),
        CommandKind::UpgradeCityCore => apply_upgrade_city_core(state, command, report),
        CommandKind::BuildFacility { kind } => apply_build_facility(state, command, *kind, report),
        CommandKind::DemolishFacility { kind } => {
            apply_demolish_facility(state, command, *kind, report);
        }
        CommandKind::Recruit { kind, amount } => {
            apply_recruit(state, command, *kind, *amount, report)
        }
        CommandKind::Train => apply_train(state, command, report),
        CommandKind::SellGrain { lots } => {
            if let Some(city) = state.cities.get_mut(&command.city_id) {
                let food = i32::from(*lots) * GRAIN_SALE_FOOD_PER_LOT;
                let gold = i32::from(*lots) * GRAIN_SALE_GOLD_PER_LOT;
                city.food -= food;
                city.gold += gold;
                report.info(format!("{} 出售余粮 {food}，收入 {gold} 金", city.name));
            }
        }
        CommandKind::Study { focus } => apply_study(state, command, *focus, report),
        CommandKind::Provision { item, action } => {
            apply_provision(state, command, *item, *action, report);
        }
        CommandKind::Outfit { equipment, action } => {
            apply_outfit(state, command, *equipment, *action, report)
        }
        CommandKind::AppointGovernor { target_officer_id } => {
            apply_appoint_governor(state, command, target_officer_id, report)
        }
        CommandKind::Transfer { .. } => apply_transfer(state, command, report),
        CommandKind::Expedition {
            target_city_id,
            assignments,
            food_supply,
        } => apply_expedition(
            state,
            command,
            target_city_id,
            assignments,
            *food_supply,
            report,
        ),
    }
}

fn apply_study(
    state: &mut GameState,
    command: &Command,
    focus: StudyFocus,
    report: &mut TurnReport,
) {
    let Some(officer_id) = command.officer_id.as_ref() else {
        return;
    };
    let (Some(city), Some(officer)) = (
        state.cities.get_mut(&command.city_id),
        state.officers.get_mut(officer_id),
    ) else {
        return;
    };
    let Ok(forecast) = officer_study_forecast(officer, focus) else {
        return;
    };
    city.gold -= OFFICER_STUDY_GOLD;
    focus.set(&mut officer.study_bonus, forecast.learned_after);
    report.info(format!(
        "{}在{}完成{}研修，支出 {} 金；基础与研修合计 {}→{}，本局该项研修累计 +{}，人物基础不变",
        officer.name,
        city.name,
        focus.label(),
        OFFICER_STUDY_GOLD,
        forecast.unassisted_before,
        forecast.unassisted_after,
        forecast.learned_after
    ));
}

fn validate_outfit(
    state: &GameState,
    command: &Command,
    city: &City,
    equipment: EquipmentKind,
    action: EquipmentAction,
) -> Result<(), CommandError> {
    let officer = command
        .officer_id
        .as_ref()
        .and_then(|id| state.officers.get(id))
        .ok_or_else(|| CommandError::Invalid("请选择配发器具的武将".to_string()))?;
    let stock = state.equipment_count(&city.id, equipment);
    match action {
        EquipmentAction::Purchase => {
            if besieging_faction_id(state, &city.id).is_some() {
                return Err(CommandError::Invalid(
                    "城池被围，工匠无法送达器具".to_string(),
                ));
            }
            if stock >= EQUIPMENT_STOCK_LIMIT {
                return Err(CommandError::Invalid(format!(
                    "{}库存已满",
                    equipment.name()
                )));
            }
            if city.gold < equipment.price() {
                return Err(CommandError::Invalid(format!(
                    "购置{}需要 {} 金",
                    equipment.name(),
                    equipment.price()
                )));
            }
        }
        EquipmentAction::Equip => {
            if officer.equipment == Some(equipment) {
                return Err(CommandError::Invalid(format!(
                    "{}已经装备{}",
                    officer.name,
                    equipment.name()
                )));
            }
            if stock == 0 {
                return Err(CommandError::Invalid(format!(
                    "城内没有{}，请先购置",
                    equipment.name()
                )));
            }
            if let Some(old) = officer.equipment
                && state.equipment_count(&city.id, old) >= EQUIPMENT_STOCK_LIMIT
            {
                return Err(CommandError::Invalid(format!(
                    "{}库存已满，无法收回旧器具",
                    old.name()
                )));
            }
        }
        EquipmentAction::Unequip => {
            if officer.equipment != Some(equipment) {
                return Err(CommandError::Invalid(format!(
                    "{}未装备{}",
                    officer.name,
                    equipment.name()
                )));
            }
            if stock >= EQUIPMENT_STOCK_LIMIT {
                return Err(CommandError::Invalid(format!(
                    "{}库存已满，无法卸下",
                    equipment.name()
                )));
            }
        }
        EquipmentAction::Sell => {
            if stock == 0 {
                return Err(CommandError::Invalid(format!(
                    "本城府库没有{}可出售，随身器具须先卸下入库",
                    equipment.name()
                )));
            }
            validate_stock_sale(state, city, equipment.sale_price())?;
        }
    }
    Ok(())
}

fn apply_outfit(
    state: &mut GameState,
    command: &Command,
    equipment: EquipmentKind,
    action: EquipmentAction,
    report: &mut TurnReport,
) {
    let Some(officer_id) = command.officer_id.as_ref() else {
        return;
    };
    let Some(officer) = state.officers.get(officer_id) else {
        return;
    };
    let name = officer.name.clone();
    let old = officer.equipment;
    let Some(city) = state.cities.get_mut(&command.city_id) else {
        return;
    };
    let city_name = city.name.clone();
    let stock = state
        .city_equipment
        .entry(command.city_id.clone())
        .or_default();
    let detail = match action {
        EquipmentAction::Purchase => {
            city.gold -= equipment.price();
            *stock.entry(equipment).or_default() += 1;
            format!("支出 {} 金，器具入库", equipment.price())
        }
        EquipmentAction::Equip => {
            let count = stock.entry(equipment).or_default();
            *count = count.saturating_sub(1);
            if let Some(old) = old {
                *stock.entry(old).or_default() += 1;
            }
            if let Some(officer) = state.officers.get_mut(officer_id) {
                officer.equipment = Some(equipment);
            }
            old.map(|old| format!("原有{}已收回本城府库", old.name()))
                .unwrap_or_else(|| "器具随身携带".to_string())
        }
        EquipmentAction::Unequip => {
            *stock.entry(equipment).or_default() += 1;
            if let Some(officer) = state.officers.get_mut(officer_id) {
                officer.equipment = None;
            }
            "器具已收回本城府库".to_string()
        }
        EquipmentAction::Sell => {
            let count = stock.entry(equipment).or_default();
            *count = count.saturating_sub(1);
            city.gold += equipment.sale_price();
            format!("府库器具减少 1 件，收入 {} 金", equipment.sale_price())
        }
    };
    let summary = format!(
        "{name} 在{city_name}{}{}：{detail}",
        action.label(),
        equipment.name()
    );
    report.info(&summary);
    if command.issuer_faction_id == state.player_faction_id {
        record_game_event(
            state,
            GameEventDraft {
                kind: GameEventKind::Economy,
                severity: GameEventSeverity::Info,
                scope: GameEventScope::Player,
                title: format!("{}{}", action.label(), equipment.name()),
                summary: summary.clone(),
                detail: summary,
                city_id: Some(command.city_id.clone()),
                faction_id: Some(command.issuer_faction_id.clone()),
                officer_id: command.officer_id.clone(),
                resolution: EventResolution::NoneRequired,
            },
        );
    }
}

fn validate_provision(
    state: &GameState,
    command: &Command,
    city: &City,
    item: ItemKind,
    action: ItemAction,
) -> Result<(), CommandError> {
    if besieging_faction_id(state, &city.id).is_some() && action == ItemAction::Purchase {
        return Err(CommandError::Invalid(
            "城池被围，商旅无法送达物资".to_string(),
        ));
    }
    let count = state.item_count(&city.id, item);
    if action == ItemAction::Purchase {
        if count >= ITEM_STACK_LIMIT {
            return Err(CommandError::Invalid(format!(
                "{}库存已满（上限 {ITEM_STACK_LIMIT}）",
                item.name()
            )));
        }
        if city.gold < item.price() {
            return Err(CommandError::Invalid(format!(
                "购置{}需要 {} 金",
                item.name(),
                item.price()
            )));
        }
        return Ok(());
    }
    if count == 0 {
        return Err(CommandError::Invalid(format!(
            "城内没有{}，请先购置",
            item.name()
        )));
    }
    if action == ItemAction::Sell {
        return validate_stock_sale(state, city, item.sale_price());
    }
    let useful = match item {
        ItemKind::Medicine => !city.wounded_troops.is_empty(),
        ItemKind::DrillManual => !city.troops.is_empty() && city.training < 100,
        ItemKind::GrainVoucher => city.food <= i32::MAX - item.effect_amount() as i32,
        ItemKind::ToolCrate => city.materials <= i32::MAX - item.effect_amount() as i32,
        ItemKind::ReliefSupplies => city.order < 100,
        ItemKind::SilkGift => command
            .officer_id
            .as_ref()
            .and_then(|id| state.officers.get(id))
            .is_some_and(|officer| officer.loyalty < 100),
    };
    if !useful {
        return Err(CommandError::Invalid(format!(
            "当前无法从{}获得收益，请调整军令或执行武将",
            item.name()
        )));
    }
    Ok(())
}

fn validate_stock_sale(state: &GameState, city: &City, price: i32) -> Result<(), CommandError> {
    if besieging_faction_id(state, &city.id).is_some() {
        return Err(CommandError::Invalid(
            "城池被围，商旅无法收购物资或器具".into(),
        ));
    }
    ensure_sale_gold_room(state, city, price)
}

fn ensure_sale_gold_room(state: &GameState, city: &City, price: i32) -> Result<(), CommandError> {
    // Use actual coffers: pending diplomatic offers must not create fictitious
    // room for a sale, just as the future proceeds cannot fund those offers.
    if state
        .cities
        .get(&city.id)
        .is_none_or(|actual| actual.gold.checked_add(price).is_none())
    {
        return Err(CommandError::Invalid(
            "府库金钱余量不足，无法接收售款".into(),
        ));
    }
    Ok(())
}

fn apply_provision(
    state: &mut GameState,
    command: &Command,
    item: ItemKind,
    action: ItemAction,
    report: &mut TurnReport,
) {
    let Some(officer_id) = command.officer_id.as_ref() else {
        return;
    };
    let Some(officer) = state.officers.get_mut(officer_id) else {
        return;
    };
    let officer_name = officer.name.clone();
    let Some(city) = state.cities.get_mut(&command.city_id) else {
        return;
    };
    let count = state
        .city_items
        .entry(city.id.clone())
        .or_default()
        .entry(item)
        .or_default();
    let effect = if action == ItemAction::Purchase {
        city.gold -= item.price();
        *count += 1;
        format!("支出 {} 金，库存增至 {}", item.price(), *count)
    } else if action == ItemAction::Sell {
        *count = count.saturating_sub(1);
        city.gold += item.sale_price();
        format!("府库物资减少 1 份，收入 {} 金", item.sale_price())
    } else {
        *count = count.saturating_sub(1);
        let amount = item.effect_amount();
        match item {
            ItemKind::Medicine => {
                let recovered = city.wounded_troops.loss_pool(amount);
                city.wounded_troops.saturating_sub_pool(recovered);
                city.troops.add_pool(recovered);
                format!("{} 名伤兵归队", recovered.total())
            }
            ItemKind::DrillManual => {
                let previous = city.training;
                city.training = city.training.saturating_add(amount as u8).min(100);
                format!("训练度 {previous} → {}", city.training)
            }
            ItemKind::GrainVoucher => {
                city.food += amount as i32;
                format!("粮草增加 {amount}")
            }
            ItemKind::ToolCrate => {
                city.materials += amount as i32;
                format!("建材增加 {amount}")
            }
            ItemKind::ReliefSupplies => {
                let previous = city.order;
                city.order = city.order.saturating_add(amount as u8).min(100);
                format!("治安 {previous} → {}", city.order)
            }
            ItemKind::SilkGift => {
                let previous = officer.loyalty;
                officer.loyalty = officer.loyalty.saturating_add(amount as u8).min(100);
                format!(
                    "{officer_name} 获赐绢帛，忠诚 {previous} → {}",
                    officer.loyalty
                )
            }
        }
    };
    let summary = format!(
        "{officer_name} 在{}{}{}：{effect}",
        city.name,
        action.label(),
        item.name()
    );
    report.info(&summary);
    if command.issuer_faction_id == state.player_faction_id {
        record_game_event(
            state,
            GameEventDraft {
                kind: GameEventKind::Economy,
                severity: GameEventSeverity::Info,
                scope: GameEventScope::Player,
                title: format!("{}{}", action.label(), item.name()),
                summary: summary.clone(),
                detail: summary,
                city_id: Some(command.city_id.clone()),
                faction_id: Some(command.issuer_faction_id.clone()),
                officer_id: command.officer_id.clone(),
                resolution: EventResolution::NoneRequired,
            },
        );
    }
}

fn apply_develop(
    state: &mut GameState,
    command: &Command,
    focus: &DevelopmentFocus,
    report: &mut TurnReport,
) {
    let officer = state
        .officers
        .get(command.officer_id.as_ref().unwrap())
        .unwrap();
    let bonuses = faction_technology_bonuses(state, &command.issuer_faction_id);
    let gain = 8
        + u16::from(officer.effective_stats().politics) / 5
        + bonuses.development_bonus
        + match focus {
            DevelopmentFocus::Agriculture => bonuses.agriculture_development_bonus,
            DevelopmentFocus::Commerce => bonuses.commerce_development_bonus,
            DevelopmentFocus::Defense => 0,
            DevelopmentFocus::Order => 0,
        };
    let city = state.cities.get_mut(&command.city_id).unwrap();
    city.gold -= 80;
    match focus {
        DevelopmentFocus::Agriculture => city.agriculture += gain,
        DevelopmentFocus::Commerce => city.commerce += gain,
        DevelopmentFocus::Defense => city.defense += gain,
        DevelopmentFocus::Order => {
            city.order = city.order.saturating_add(
                (4 + officer.effective_stats().charm / 15 + bonuses.order_development_bonus)
                    .min(12),
            );
        }
    }
    city.clamp_fields();
    report.info(format!("{} 执行开发，{} 有所提升", officer.name, city.name));
}

fn apply_upgrade_city_core(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    let officer = state
        .officers
        .get(command.officer_id.as_ref().unwrap())
        .unwrap();
    let officer_name = officer.name.clone();
    let city = state.cities.get_mut(&command.city_id).unwrap();
    let next_level = city.level + 1;
    let cost = city_core_upgrade_cost(next_level);
    city.gold -= cost.gold;
    city.food -= cost.food;
    city.materials -= cost.materials;
    city.level = next_level.min(CITY_MAX_LEVEL);
    city.order = city.order.saturating_sub(2);
    city.clamp_fields();
    let city_name = city.name.clone();
    let city_level = city.level;
    report.info(format!(
        "{} 主持扩建，{} 城镇核心升至 {} 级",
        officer_name, city_name, city_level
    ));
    if command.issuer_faction_id == state.player_faction_id {
        record_game_event(
            state,
            GameEventDraft {
                kind: GameEventKind::CityDevelopment,
                severity: GameEventSeverity::Info,
                scope: GameEventScope::Player,
                title: "城镇升级".to_string(),
                summary: format!("{city_name} 城镇核心升至 {city_level} 级"),
                detail: format!(
                    "{officer_name} 主持扩建，{city_name} 的城镇核心升至 {city_level} 级。"
                ),
                city_id: Some(command.city_id.clone()),
                faction_id: Some(command.issuer_faction_id.clone()),
                officer_id: command.officer_id.clone(),
                resolution: EventResolution::NoneRequired,
            },
        );
    }
}

fn apply_demolish_facility(
    state: &mut GameState,
    command: &Command,
    kind: FacilityKind,
    report: &mut TurnReport,
) {
    let Ok(preview) = facility_demolition_preview(state, &command.city_id, kind) else {
        return;
    };
    let Some(city) = state.cities.get_mut(&command.city_id) else {
        return;
    };
    city.facilities.retain(|facility| facility.kind != kind);
    city.materials = city.materials.saturating_add(preview.recovered_materials);
    report.info(format!(
        "{} 拆除 {} {}级，回收 {} 建材，释放 1 个设施槽位；设施月度效果已移除",
        city.name,
        facility_kind_name(kind),
        preview.level,
        preview.recovered_materials
    ));
}

fn apply_build_facility(
    state: &mut GameState,
    command: &Command,
    kind: FacilityKind,
    report: &mut TurnReport,
) {
    let officer = state
        .officers
        .get(command.officer_id.as_ref().unwrap())
        .unwrap();
    let officer_name = officer.name.clone();
    let city = state.cities.get_mut(&command.city_id).unwrap();
    let target_level = next_facility_level(city, kind).unwrap();
    let cost = facility_upgrade_cost(kind, target_level);
    city.gold -= cost.gold;
    city.food -= cost.food;
    city.materials -= cost.materials;
    if let Some(facility) = city
        .facilities
        .iter_mut()
        .find(|facility| facility.kind == kind)
    {
        facility.level = target_level;
    } else {
        city.facilities.push(super::city::CityFacility {
            kind,
            level: target_level,
        });
    }
    city.order = city.order.saturating_sub(1);
    city.clamp_fields();
    let city_name = city.name.clone();
    let facility_name = facility_kind_name(kind);
    report.info(format!(
        "{officer_name} 主持建设，{city_name} 的 {facility_name} 达到 {target_level} 级"
    ));
    if command.issuer_faction_id == state.player_faction_id {
        record_game_event(
            state,
            GameEventDraft {
                kind: GameEventKind::CityDevelopment,
                severity: GameEventSeverity::Info,
                scope: GameEventScope::Player,
                title: "设施建设".to_string(),
                summary: format!("{city_name} 的 {facility_name} 达到 {target_level} 级"),
                detail: format!(
                    "{officer_name} 主持建设，{city_name} 的 {facility_name} 达到 {target_level} 级。"
                ),
                city_id: Some(command.city_id.clone()),
                faction_id: Some(command.issuer_faction_id.clone()),
                officer_id: command.officer_id.clone(),
                resolution: EventResolution::NoneRequired,
            },
        );
    }
}

fn apply_recruit(
    state: &mut GameState,
    command: &Command,
    kind: TroopKind,
    amount: u32,
    report: &mut TurnReport,
) {
    let officer = state
        .officers
        .get(command.officer_id.as_ref().unwrap())
        .unwrap();
    let cost = recruit_cost_for_faction_kind(state, &command.issuer_faction_id, kind, amount);
    let city = state.cities.get_mut(&command.city_id).unwrap();
    city.gold -= cost.gold;
    city.food -= cost.food;
    city.population = city.population.saturating_sub(amount * 2);
    city.troops.add(kind, amount);
    city.order = city.order.saturating_sub(2);
    city.clamp_fields();
    report.info(format!(
        "{} 在 {} 征募 {} {}",
        officer.name,
        city.name,
        kind.label(),
        amount
    ));
}

fn apply_train(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    let officer = state
        .officers
        .get(command.officer_id.as_ref().unwrap())
        .unwrap();
    let bonus =
        faction_technology_bonuses(state, &command.issuer_faction_id).training_command_bonus;
    let city = state.cities.get_mut(&command.city_id).unwrap();
    city.gold -= 40;
    city.training = city
        .training
        .saturating_add((6 + officer.effective_stats().leadership / 12).min(15) + bonus);
    city.clamp_fields();
    report.info(format!("{} 训练 {} 驻军", officer.name, city.name));
}

fn apply_appoint_governor(
    state: &mut GameState,
    command: &Command,
    target_officer_id: &str,
    report: &mut TurnReport,
) {
    let officer_name = state
        .officers
        .get(target_officer_id)
        .map(|officer| officer.name.clone())
        .unwrap_or_else(|| target_officer_id.to_string());
    let city = state.cities.get_mut(&command.city_id).unwrap();
    city.governor_id = Some(target_officer_id.to_string());
    report.info(format!("{} 被任命为 {} 太守", officer_name, city.name));
}

fn validate_transfer_stock(
    state: &GameState,
    city_id: &str,
    stock: &super::stock::StockCargo,
) -> Result<(), CommandError> {
    for (&item, &amount) in &stock.items {
        if amount > ITEM_STACK_LIMIT || amount > state.item_count(city_id, item) {
            return Err(CommandError::Invalid(format!(
                "{}运输数量超过本城府库库存",
                item.name()
            )));
        }
    }
    for (&equipment, &amount) in &stock.equipment {
        if amount > EQUIPMENT_STOCK_LIMIT || amount > state.equipment_count(city_id, equipment) {
            return Err(CommandError::Invalid(format!(
                "{}运输数量超过本城未配发库存；随身器具须先卸下",
                equipment.name()
            )));
        }
    }
    Ok(())
}

/// Missing room is a delivery condition, not a reason to discard goods in transit.
pub fn transfer_stock_room_shortage(
    state: &GameState,
    city_id: &str,
    stock: &super::stock::StockCargo,
) -> Option<String> {
    let goods: Vec<_> = stock
        .items
        .iter()
        .filter(|(item, count)| {
            **count > ITEM_STACK_LIMIT.saturating_sub(state.item_count(city_id, **item))
        })
        .map(|(item, _)| item.name())
        .chain(
            stock
                .equipment
                .iter()
                .filter(|(equipment, count)| {
                    **count
                        > EQUIPMENT_STOCK_LIMIT
                            .saturating_sub(state.equipment_count(city_id, **equipment))
                })
                .map(|(equipment, _)| equipment.name()),
        )
        .collect();
    (!goods.is_empty()).then(|| goods.join("、"))
}

fn apply_transfer(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    let CommandKind::Transfer {
        target_city_id,
        troops,
        officer_ids,
        resources,
        stock,
    } = &command.kind
    else {
        return;
    };
    let troops = *troops;
    let source_name = state.cities[&command.city_id].name.clone();
    let target_name = state.cities[target_city_id].name.clone();
    let distance_li = route_distance_li_for_faction(
        state,
        &command.issuer_faction_id,
        &command.city_id,
        target_city_id,
        false,
    )
    .unwrap_or_default();
    let travel_months = travel_months_for_faction(state, &command.issuer_faction_id, distance_li);
    let source_training = state.cities[&command.city_id].training;
    let moving_officers = movement_officer_ids(command.officer_id.as_ref().unwrap(), officer_ids);
    let moving_officer_count = moving_officers.len();
    {
        let source = state.cities.get_mut(&command.city_id).unwrap();
        source.troops.saturating_sub_pool(troops);
        source.gold -= resources.gold;
        source.food -= resources.food;
        source.materials -= resources.materials;
    }
    for officer_id in &moving_officers {
        if let Some(officer) = state.officers.get_mut(officer_id) {
            officer.city_id = None;
        }
    }
    for (&item, &amount) in &stock.items {
        if amount > 0
            && let Some(count) = state
                .city_items
                .get_mut(&command.city_id)
                .and_then(|inventory| inventory.get_mut(&item))
        {
            *count -= amount;
        }
    }
    for (&equipment, &amount) in &stock.equipment {
        if amount > 0
            && let Some(count) = state
                .city_equipment
                .get_mut(&command.city_id)
                .and_then(|inventory| inventory.get_mut(&equipment))
        {
            *count -= amount;
        }
    }
    state.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Transfer,
        issuer_faction_id: command.issuer_faction_id.clone(),
        source_city_id: command.city_id.clone(),
        target_city_id: target_city_id.to_string(),
        commander_id: command.officer_id.clone().unwrap(),
        officer_ids: moving_officers,
        troops,
        cargo: resources.clone(),
        stock: stock.clone(),
        stock_delivery_waiting: false,
        food_supply: 0,
        wounded_troops: TroopPool::default(),
        assignments: Vec::new(),
        siege_started_turn: None,
        training: source_training,
        distance_li,
        departure_turn: state.turn,
        arrival_turn: state.turn + travel_months,
    });
    report.info(format!(
        "{} 向 {} 调动出发：{} 兵、{} 名武将，携带 {} 金、{} 粮、{} 建材，距离 {} 里，预计行军 {} 月",
        source_name,
        target_name,
        troops.total(),
        moving_officer_count,
        resources.gold, resources.food, resources.materials,
        distance_li,
        travel_months
    ));
    clear_departing_governor(state, command, report);
    if !stock.is_empty() {
        report.info(format!(
            "府库货物随调动队出发：{}；抵达后入库，满库时人员先入城、货物等待交付",
            stock.summary()
        ));
    }
}

fn apply_expedition(
    state: &mut GameState,
    command: &Command,
    target_city_id: &str,
    assignments: &[ExpeditionAssignment],
    food_supply: u32,
    report: &mut TurnReport,
) {
    let troops = troop_pool_for_assignments(assignments);
    let attacker = state
        .officers
        .get(command.officer_id.as_ref().unwrap())
        .unwrap();
    let attacker_name = attacker.name.clone();
    let source_city = state.cities[&command.city_id].clone();
    let target_city = state.cities[target_city_id].clone();
    let distance_li = route_distance_li_for_faction(
        state,
        &command.issuer_faction_id,
        &command.city_id,
        target_city_id,
        true,
    )
    .unwrap_or_default();
    let travel_months = travel_months_for_faction(state, &command.issuer_faction_id, distance_li);
    mark_factions_hostile(state, &command.issuer_faction_id, &target_city.faction_id);
    {
        let source = state.cities.get_mut(&command.city_id).unwrap();
        source.troops.saturating_sub_pool(troops);
        source.food = source
            .food
            .saturating_sub(i32::try_from(food_supply).unwrap_or(i32::MAX));
    }
    for assignment in assignments {
        if let Some(officer) = state.officers.get_mut(&assignment.officer_id) {
            officer.city_id = None;
        }
    }
    let officer_ids: Vec<_> = assignments
        .iter()
        .map(|assignment| assignment.officer_id.clone())
        .collect();
    state.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: command.issuer_faction_id.clone(),
        source_city_id: command.city_id.clone(),
        target_city_id: target_city_id.to_string(),
        commander_id: command.officer_id.clone().unwrap(),
        officer_ids,
        troops,
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply,
        wounded_troops: TroopPool::default(),
        assignments: assignments.to_vec(),
        siege_started_turn: None,
        training: source_city.training,
        distance_li,
        departure_turn: state.turn,
        arrival_turn: state.turn + travel_months,
    });
    report.info(format!(
        "{} 率兵从 {} 出征 {}：{} 兵，携粮 {}，距离 {} 里，预计行军 {} 月",
        attacker_name,
        source_city.name,
        target_city.name,
        troops.total(),
        food_supply,
        distance_li,
        travel_months
    ));
    clear_departing_governor(state, command, report);
}

pub(crate) fn departing_governor<'a>(city: &'a City, command: &Command) -> Option<&'a str> {
    let governor = city.governor_id.as_deref()?;
    if command.city_id != city.id {
        return None;
    }
    let departs = match &command.kind {
        CommandKind::Transfer { officer_ids, .. } => {
            command.officer_id.as_deref() == Some(governor)
                || officer_ids.iter().any(|id| id == governor)
        }
        CommandKind::Expedition { assignments, .. } => assignments
            .iter()
            .any(|assignment| assignment.officer_id == governor),
        _ => false,
    };
    departs.then_some(governor)
}

fn clear_departing_governor(state: &mut GameState, command: &Command, report: &mut TurnReport) {
    let city = state.cities.get_mut(&command.city_id).unwrap();
    let Some(governor) = departing_governor(city, command) else {
        return;
    };
    if command.issuer_faction_id == state.player_faction_id {
        let name = state
            .officers
            .get(governor)
            .map_or(governor, |officer| officer.name.as_str());
        report.warning(format!(
            "{} 太守 {name} 随队离城，太守职位空缺。",
            city.name
        ));
    }
    city.governor_id = None;
}

fn movement_officer_ids(commander_id: &str, officer_ids: &[OfficerId]) -> Vec<OfficerId> {
    let mut moving = vec![commander_id.to_string()];
    for officer_id in officer_ids {
        if !moving.iter().any(|moving_id| moving_id == officer_id) {
            moving.push(officer_id.clone());
        }
    }
    moving
}

pub(super) fn besieging_faction_id<'a>(state: &'a GameState, city_id: &str) -> Option<&'a str> {
    besieging_faction_id_in_movements(state.army_movements.iter(), city_id)
}

fn besieging_faction_id_in_movements<'a>(
    movements: impl IntoIterator<Item = &'a ArmyMovement>,
    city_id: &str,
) -> Option<&'a str> {
    movements
        .into_iter()
        .find(|movement| is_besieging_city(movement, city_id))
        .map(|movement| movement.issuer_faction_id.as_str())
}

fn is_besieging_city(movement: &ArmyMovement, city_id: &str) -> bool {
    movement.kind == ArmyMovementKind::Expedition
        && movement.siege_started_turn.is_some()
        && movement.target_city_id == city_id
}

fn mark_factions_hostile(state: &mut GameState, faction_a: &str, faction_b: &str) {
    state
        .relation_mut(faction_a, faction_b)
        .mark_hostile(faction_a, faction_b);
}

fn withdraw_expeditions_under_truce(state: &mut GameState, report: &mut TurnReport) {
    let mut movements = std::mem::take(&mut state.army_movements);
    movements.retain(|movement| {
        if movement.kind != ArmyMovementKind::Expedition {
            return true;
        }
        let Some(target) = state.cities.get(&movement.target_city_id) else {
            return true;
        };
        if !state
            .relation(&movement.issuer_faction_id, &target.faction_id)
            .is_some_and(|relation| relation.has_active_truce(state.turn))
        {
            return true;
        }
        let reason = format!(
            "与 {} 停战，撤回前往 {} 的远征",
            faction_name(state, &target.faction_id),
            target.name
        );
        return_expedition_to_friendly_city(state, movement, reason, report);
        false
    });
    state.army_movements = movements;
}

fn resolve_due_army_movements(state: &mut GameState, report: &mut TurnReport) {
    let mut movements = std::mem::take(&mut state.army_movements).into_iter();
    let mut pending = Vec::new();
    while let Some(movement) = movements.next() {
        match movement.kind {
            ArmyMovementKind::Retreat => {
                if let Some(movement) = resolve_retreat_month(state, movement, report) {
                    pending.push(movement);
                }
            }
            ArmyMovementKind::Transfer => {
                if movement.arrival_turn <= state.turn {
                    if let Some(movement) = resolve_transfer_arrival(state, movement, report) {
                        pending.push(movement);
                    }
                } else {
                    pending.push(movement);
                }
            }
            ArmyMovementKind::Expedition => {
                let target_city_id = movement.target_city_id.clone();
                let previous_owner = state
                    .cities
                    .get(&target_city_id)
                    .map(|city| city.faction_id.clone());
                let besieger = besieging_faction_id_in_movements(
                    pending.iter().chain(movements.as_slice()),
                    &target_city_id,
                );
                if let Some(movement) = resolve_expedition_month(state, movement, besieger, report)
                {
                    pending.push(movement);
                } else if let Some(owner) = state
                    .cities
                    .get(&target_city_id)
                    .map(|city| &city.faction_id)
                    .filter(|owner| Some(*owner) != previous_owner.as_ref())
                    .cloned()
                {
                    // Allies that have already fought defend the city against later arrivals.
                    pending.retain(|army| {
                        if is_besieging_city(army, &target_city_id)
                            && army.issuer_faction_id == owner
                        {
                            garrison_friendly_expedition(state, army, report);
                            return false;
                        }
                        true
                    });
                    for army in movements.as_mut_slice() {
                        if is_besieging_city(army, &target_city_id)
                            && army.issuer_faction_id == owner
                        {
                            army.siege_started_turn = None;
                        }
                    }
                }
            }
        }
    }
    state.army_movements = pending;
}

pub(super) fn release_officer_tasks(
    state: &mut GameState,
    officer_id: &str,
    report: &mut TurnReport,
) {
    let name = state
        .officers
        .get(officer_id)
        .map(|officer| officer.name.clone())
        .unwrap_or_else(|| officer_id.to_string());
    let pending_before = state.pending_commands.len();
    state.pending_commands.retain(|command| {
        let mut officers = BTreeSet::new();
        command.collect_officer_ids(&mut officers);
        !officers.contains(officer_id)
    });
    let recruitment_before = state.officer_recruitments.len();
    state.officer_recruitments.retain(|task| {
        task.recruiter_officer_id != officer_id && task.target_officer_id != officer_id
    });
    if state.pending_commands.len() != pending_before
        || state.officer_recruitments.len() != recruitment_before
    {
        report.warning(format!("{name} 离场，相关待执行军令与登用任务已取消"));
    }
    let movements = std::mem::take(&mut state.army_movements);
    for mut movement in movements {
        // A parked freight delivery only retains the courier's name as attribution.
        // The courier has already entered the city and can take other assignments.
        if movement.kind == ArmyMovementKind::Transfer
            && movement.stock_delivery_waiting
            && movement.officer_ids.is_empty()
        {
            state.army_movements.push(movement);
            continue;
        }
        if movement.commander_id != officer_id
            && !movement.officer_ids.iter().any(|id| id == officer_id)
            && !movement
                .assignments
                .iter()
                .any(|assignment| assignment.officer_id == officer_id)
        {
            state.army_movements.push(movement);
            continue;
        }
        let old_commander = movement.commander_id.clone();
        let survivors: BTreeSet<_> = movement
            .officer_ids
            .iter()
            .chain(std::iter::once(&movement.commander_id))
            .chain(
                movement
                    .assignments
                    .iter()
                    .map(|assignment| &assignment.officer_id),
            )
            .filter(|id| {
                id.as_str() != officer_id
                    && state.officers.get(*id).is_some_and(|officer| {
                        officer.is_active() && officer.faction_id == movement.issuer_faction_id
                    })
            })
            .cloned()
            .collect();
        movement.officer_ids = survivors.iter().cloned().collect();
        let successor = if survivors.contains(&old_commander) {
            Some(old_commander.clone())
        } else {
            survivors
                .iter()
                .filter_map(|id| state.officers.get(id).map(|officer| (id, officer)))
                .max_by_key(|(id, officer)| {
                    (
                        officer.effective_stats().leadership,
                        officer.effective_stats().strength,
                        std::cmp::Reverse(*id),
                    )
                })
                .map(|(id, _)| id.clone())
        };
        let mut orphaned = TroopPool::default();
        movement.assignments.retain(|assignment| {
            if survivors.contains(&assignment.officer_id) {
                return true;
            }
            orphaned.add(assignment.troop_kind, assignment.troops);
            false
        });
        let Some(successor) = successor else {
            withdraw_after_officer_departure(state, movement, &name, report);
            continue;
        };
        movement.commander_id = successor.clone();
        if movement.kind == ArmyMovementKind::Expedition && !orphaned.is_empty() {
            for assignment in &mut movement.assignments {
                let Some(officer) = state.officers.get(&assignment.officer_id) else {
                    continue;
                };
                let room = command_capacity_for_officer(officer).saturating_sub(assignment.troops);
                let inherited = room.min(orphaned.get(assignment.troop_kind));
                assignment.troops += inherited;
                orphaned.set(
                    assignment.troop_kind,
                    orphaned.get(assignment.troop_kind) - inherited,
                );
            }
            if !orphaned.is_empty() {
                withdraw_after_officer_departure(state, movement, &name, report);
                continue;
            }
        }
        if movement.kind == ArmyMovementKind::Expedition
            && movement.assignments.is_empty()
            && movement.troops.total() > command_capacity_for_officer(&state.officers[&successor])
        {
            withdraw_after_officer_departure(state, movement, &name, report);
            continue;
        }
        for assignment in &mut movement.assignments {
            assignment.role = if assignment.officer_id == successor {
                ExpeditionRole::Commander
            } else {
                ExpeditionRole::Deputy
            };
        }
        if old_commander != successor {
            report.warning(format!(
                "{name} 离场，{} 接替统领部队，兵员、伤兵与随军物资保留",
                state.officers[&successor].name
            ));
        } else {
            report.info(format!("{name} 离场，随行部队完成交接，继续原定任务"));
        }
        state.army_movements.push(movement);
    }
}

fn withdraw_after_officer_departure(
    state: &mut GameState,
    mut movement: ArmyMovement,
    name: &str,
    report: &mut TurnReport,
) {
    if !movement.stock.is_empty() {
        report.warning(format!(
            "{name} 离场后无人能承接原有编制，运输队携全部货物回营；人员、部队及金粮先入城，府库货物不足时等待交付"
        ));
        movement.kind = ArmyMovementKind::Transfer;
        movement.target_city_id = movement.source_city_id.clone();
        if let Some(waiting) = resolve_transfer_arrival(state, movement, report) {
            state.army_movements.push(waiting);
        }
        return;
    }
    return_movement_to_friendly_city_with_wounded(
        state,
        &movement,
        movement.troops,
        movement.wounded_troops,
        format!("{name} 离场后无人能承接原有编制，部队回营整编"),
        report,
    );
}

fn resolve_expedition_month(
    state: &mut GameState,
    mut movement: ArmyMovement,
    besieger: Option<&str>,
    report: &mut TurnReport,
) -> Option<ArmyMovement> {
    if movement.departure_turn >= state.turn {
        return Some(movement);
    }
    if movement.troops.is_empty() {
        return_expedition_to_friendly_city(
            state,
            &movement,
            "出征队已无可战兵".to_string(),
            report,
        );
        return None;
    }

    let monthly_supply = expedition_monthly_supply_for_troops(movement.troops);
    if movement.food_supply < monthly_supply {
        return_expedition_to_friendly_city(state, &movement, "粮草耗尽".to_string(), report);
        return None;
    }
    movement.food_supply -= monthly_supply;

    if movement.arrival_turn > state.turn {
        report.info(format!(
            "出征队行军消耗粮草 {monthly_supply}，剩余 {}",
            movement.food_supply
        ));
        return Some(movement);
    }

    resolve_expedition_arrival(state, movement, besieger, report)
}

fn resolve_retreat_month(
    state: &mut GameState,
    mut movement: ArmyMovement,
    report: &mut TurnReport,
) -> Option<ArmyMovement> {
    if movement.departure_turn >= state.turn {
        return Some(movement);
    }
    let supply = expedition_monthly_supply_for_troops(movement.troops).min(movement.food_supply);
    movement.food_supply -= supply;
    if movement.arrival_turn > state.turn {
        return Some(movement);
    }
    let resources = movement_resources_on_arrival(&movement);
    if state
        .cities
        .get(&movement.target_city_id)
        .is_some_and(|city| city.faction_id == movement.issuer_faction_id)
    {
        place_movement_at_city(state, &movement, &movement.target_city_id, movement.troops);
        place_wounded_at_city(state, &movement.target_city_id, movement.wounded_troops);
        report.info(format!(
            "撤军队抵达{}：{} 兵、{} 伤兵与随行武将入城，余粮 {} 入库",
            city_name(state, &movement.target_city_id),
            movement.troops.total(),
            movement.wounded_troops.total(),
            resources.food
        ));
    } else {
        return_movement_to_friendly_city_with_wounded(
            state,
            &movement,
            movement.troops,
            movement.wounded_troops,
            "撤军接应城池已失守".to_string(),
            report,
        );
    }
    None
}

fn resolve_transfer_arrival(
    state: &mut GameState,
    mut movement: ArmyMovement,
    report: &mut TurnReport,
) -> Option<ArmyMovement> {
    let mut target_name = city_name(state, &movement.target_city_id);
    let target_owned = state
        .cities
        .get(&movement.target_city_id)
        .is_some_and(|city| city.faction_id == movement.issuer_faction_id);
    if !target_owned {
        if movement.stock.is_empty() {
            return_movement_to_friendly_city_with_wounded(
                state,
                &movement,
                movement.troops,
                movement.wounded_troops,
                format!("调动目标 {target_name} 已不属己方"),
                report,
            );
            return None;
        }
        let fallback = state
            .cities
            .get(&movement.source_city_id)
            .filter(|city| city.faction_id == movement.issuer_faction_id)
            .or_else(|| {
                state
                    .cities
                    .values()
                    .find(|city| city.faction_id == movement.issuer_faction_id)
            });
        let Some(fallback) = fallback else {
            report.warning(format!(
                "无己方府库接收，随队货物遗失：{}",
                movement.stock.summary()
            ));
            return_movement_to_friendly_city_with_wounded(
                state,
                &movement,
                movement.troops,
                movement.wounded_troops,
                format!("调动目标 {target_name} 已不属己方"),
                report,
            );
            return None;
        };
        report.warning(format!(
            "调动目标 {target_name} 已不属己方，队伍改由 {} 接收，保留全部随队货物",
            fallback.name
        ));
        movement.target_city_id = fallback.id.clone();
        target_name = fallback.name.clone();
    }
    if let Some(goods) =
        transfer_stock_room_shortage(state, &movement.target_city_id, &movement.stock)
    {
        if !movement.stock_delivery_waiting {
            place_movement_at_city(state, &movement, &movement.target_city_id, movement.troops);
            place_wounded_at_city(state, &movement.target_city_id, movement.wounded_troops);
            report.info(format!("调动队抵达 {target_name}：人员、部队及金粮建材先入城，武将可另行处理库存，为待交付货物腾出空间"));
            movement.troops = TroopPool::default();
            movement.wounded_troops = TroopPool::default();
            movement.cargo = ResourceBundle::default();
            movement.food_supply = 0;
            movement.officer_ids.clear();
            movement.assignments.clear();
        }
        report.warning(format!("{target_name} 的{goods}府库余量不足；全部府库货物留队等待交付，下月重试，不重复交付已入城的人员和资源"));
        movement.stock_delivery_waiting = true;
        movement.arrival_turn = state.turn.saturating_add(1);
        return Some(movement);
    }
    {
        let resources = movement_resources_on_arrival(&movement);
        for (&item, &amount) in &movement.stock.items {
            if amount > 0 {
                *state
                    .city_items
                    .entry(movement.target_city_id.clone())
                    .or_default()
                    .entry(item)
                    .or_default() += amount;
            }
        }
        for (&equipment, &amount) in &movement.stock.equipment {
            if amount > 0 {
                *state
                    .city_equipment
                    .entry(movement.target_city_id.clone())
                    .or_default()
                    .entry(equipment)
                    .or_default() += amount;
            }
        }
        place_movement_at_city(state, &movement, &movement.target_city_id, movement.troops);
        place_wounded_at_city(state, &movement.target_city_id, movement.wounded_troops);
        report.info(format!(
            "调动队抵达 {}：{} 兵、{} 名武将入城，{} 金、{} 粮、{} 建材入库",
            target_name,
            movement.troops.total(),
            movement.officer_ids.len(),
            resources.gold,
            resources.food,
            resources.materials,
        ));
        if !movement.stock.is_empty() {
            report.info(format!(
                "{target_name} 府库货物交付：{}；未自动使用或装备",
                movement.stock.summary()
            ));
        }
    }
    None
}

fn resolve_expedition_arrival(
    state: &mut GameState,
    mut movement: ArmyMovement,
    besieger: Option<&str>,
    report: &mut TurnReport,
) -> Option<ArmyMovement> {
    let Some(target_city) = state.cities.get(&movement.target_city_id).cloned() else {
        return_expedition_to_friendly_city(
            state,
            &movement,
            format!("出征目标 {} 不存在", movement.target_city_id),
            report,
        );
        return None;
    };

    if target_city.faction_id == movement.issuer_faction_id {
        garrison_friendly_expedition(state, &movement, report);
        return None;
    }

    if state
        .relation(&movement.issuer_faction_id, &target_city.faction_id)
        .is_some_and(|relation| relation.has_active_truce(state.turn))
    {
        return_expedition_to_friendly_city(
            state,
            &movement,
            format!("{} 已处于停战期，出征队撤回", target_city.name),
            report,
        );
        return None;
    }

    if besieger.is_some_and(|faction| faction != movement.issuer_faction_id) {
        return_expedition_to_friendly_city(
            state,
            &movement,
            format!("{} 已被其他势力围攻，出征队撤回", target_city.name),
            report,
        );
        return None;
    }

    let Some(attacker) = state.officers.get(&movement.commander_id) else {
        return_expedition_to_friendly_city(
            state,
            &movement,
            format!("主将 {} 不存在，出征队撤回", movement.commander_id),
            report,
        );
        return None;
    };
    if !attacker.is_active() {
        return_expedition_to_friendly_city(
            state,
            &movement,
            format!("主将 {} 当前不可行动，出征队撤回", attacker.name),
            report,
        );
        return None;
    }
    let attacker_name = attacker.name.clone();

    if movement.siege_started_turn.is_none() {
        mark_factions_hostile(state, &movement.issuer_faction_id, &target_city.faction_id);
        movement.siege_started_turn = Some(state.turn);
        report.info(format!(
            "{} 抵达 {}，开始围攻，剩余粮草 {}",
            attacker_name, target_city.name, movement.food_supply
        ));
    }

    resolve_expedition_siege_round(state, movement, &target_city, report)
}

fn garrison_friendly_expedition(
    state: &mut GameState,
    movement: &ArmyMovement,
    report: &mut TurnReport,
) {
    let city_id = &movement.target_city_id;
    let resources = movement_resources_on_arrival(movement);
    place_movement_at_city(state, movement, city_id, movement.troops);
    place_wounded_at_city(state, city_id, movement.wounded_troops);
    report.info(format!(
        "出征队进入 {}，{} 兵、{} 伤兵入城，{} 金、{} 粮、{} 建材入库",
        city_name(state, city_id),
        movement.troops.total(),
        movement.wounded_troops.total(),
        resources.gold,
        resources.food,
        resources.materials,
    ));
}

fn resolve_expedition_siege_round(
    state: &mut GameState,
    mut movement: ArmyMovement,
    target_city: &City,
    report: &mut TurnReport,
) -> Option<ArmyMovement> {
    let attacker = state.officers[&movement.commander_id].clone();
    if target_city.troops.is_empty() {
        capture_city_after_siege(state, &movement, target_city, report);
        return None;
    }
    let attacker_bonuses = faction_technology_bonuses(state, &movement.issuer_faction_id);
    let losses = {
        let assignments = expedition_combat_assignments(&movement);
        siege_round_losses(
            state,
            target_city,
            &assignments,
            movement.troops,
            movement.training,
            &attacker_bonuses,
        )
    };
    let Some(losses) = losses else {
        return_expedition_to_friendly_city(state, &movement, "攻守皆无战力".to_string(), report);
        return None;
    };

    let attacker_loss_pool = movement.troops.loss_pool(losses.attacker_loss);
    let attacker_wounded = wounded_pool_from_loss_with_bonus(
        attacker_loss_pool,
        attacker_bonuses.retreat_survival_percent,
    );
    movement.troops.saturating_sub_pool(attacker_loss_pool);
    movement.wounded_troops.add_pool(attacker_wounded);
    reduce_assignments_by_loss(&mut movement.assignments, attacker_loss_pool);

    let defender_loss_pool = target_city.troops.loss_pool(losses.defender_loss);
    let defender_wounded = wounded_pool_from_loss(defender_loss_pool);
    {
        let target = state.cities.get_mut(&movement.target_city_id).unwrap();
        target.troops.saturating_sub_pool(defender_loss_pool);
        target.wounded_troops.add_pool(defender_wounded);
        target.training = target.training.saturating_sub(1);
    }

    let defender_remaining = state.cities[&movement.target_city_id].troops.total();
    report.info(format!(
        "{} 围攻 {}：攻方损失 {}（伤兵 {}），守方损失 {}（伤兵 {}），守军剩余 {}，粮草 {}",
        attacker.name,
        target_city.name,
        attacker_loss_pool.total(),
        attacker_wounded.total(),
        defender_loss_pool.total(),
        defender_wounded.total(),
        defender_remaining,
        movement.food_supply
    ));
    record_battle_event(
        state,
        BattleEventDraft {
            severity: GameEventSeverity::Warning,
            attacker_faction_id: movement.issuer_faction_id.clone(),
            defender_faction_id: target_city.faction_id.clone(),
            target_city_id: movement.target_city_id.clone(),
            title: "围攻战报".to_string(),
            summary: format!(
                "{} 围攻 {}，守军剩余 {}",
                attacker.name, target_city.name, defender_remaining
            ),
            detail: format!(
                "本月攻方损失 {}、伤兵 {}；守方损失 {}、伤兵 {}；攻方粮草剩余 {}。",
                attacker_loss_pool.total(),
                attacker_wounded.total(),
                defender_loss_pool.total(),
                defender_wounded.total(),
                movement.food_supply
            ),
        },
    );

    if movement.troops.is_empty() {
        return_expedition_to_friendly_city(state, &movement, "攻方已无可战兵".to_string(), report);
        None
    } else if defender_remaining == 0 {
        let target = state.cities[&movement.target_city_id].clone();
        capture_city_after_siege(state, &movement, &target, report);
        None
    } else {
        Some(movement)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExpeditionSiegeForecast {
    pub attacker_loss: u32,
    pub defender_loss: u32,
    pub defender_remaining: u32,
}

/// Estimates one round against the current garrison, before any intervening orders.
pub fn expedition_siege_forecast(
    state: &GameState,
    command: &Command,
) -> Option<ExpeditionSiegeForecast> {
    let CommandKind::Expedition {
        target_city_id,
        assignments,
        ..
    } = &command.kind
    else {
        return None;
    };
    let source = state.cities.get(&command.city_id)?;
    let target = state.cities.get(target_city_id)?;
    if source.faction_id != command.issuer_faction_id
        || target.faction_id == command.issuer_faction_id
        || expedition_target_block(state, &command.issuer_faction_id, target).is_some()
    {
        return None;
    }
    validate_expedition_assignments(state, command, source, assignments, &mut BTreeSet::new())
        .ok()?;
    siege_round_losses(
        state,
        target,
        assignments,
        troop_pool_for_assignments(assignments),
        source.training,
        &faction_technology_bonuses(state, &command.issuer_faction_id),
    )
}

fn siege_round_losses(
    state: &GameState,
    target: &City,
    assignments: &[ExpeditionAssignment],
    attacking_troops: TroopPool,
    training: u8,
    attacker_bonuses: &TechnologyBonuses,
) -> Option<ExpeditionSiegeForecast> {
    let garrison = target.troops.total();
    if garrison == 0 {
        return Some(ExpeditionSiegeForecast::default());
    }
    let governor = target
        .governor_id
        .as_ref()
        .and_then(|id| state.officers.get(id));
    let defender_bonuses = faction_technology_bonuses(state, &target.faction_id);
    let equipment_siege_percent = assignments
        .iter()
        .filter(|assignment| assignment.troops > 0)
        .filter_map(|assignment| state.officers.get(&assignment.officer_id))
        .filter(|officer| officer.is_active())
        .filter_map(|officer| officer.equipment)
        .map(EquipmentKind::siege_percent)
        .sum::<i32>()
        .min(12);
    let attack_score = apply_percent_bonus(
        field_score(state, assignments, training, target.troops),
        attacker_bonuses.attack_percent
            + attacker_bonuses.siege_attack_percent
            + equipment_siege_percent,
    );
    let defense_score = apply_percent_bonus(
        city_defense_score(target, governor, attacking_troops),
        defender_bonuses.defense_percent,
    );
    let total_score = attack_score.saturating_add(defense_score);
    if total_score == 0 {
        return None;
    }
    // Use the larger army size so an overwhelming army can finish a small garrison.
    let defender_loss = monthly_loss(
        garrison.max(attacking_troops.total()),
        DEFENDER_MONTHLY_LOSS_PERCENT,
        attack_score,
        total_score,
    )
    .min(garrison);
    let attacker_loss = apply_loss_reduction(
        monthly_loss(
            attacking_troops.total(),
            ATTACKER_MONTHLY_LOSS_PERCENT,
            defense_score,
            total_score,
        ),
        attacker_bonuses.battle_loss_reduction_percent,
    );
    Some(ExpeditionSiegeForecast {
        attacker_loss,
        defender_loss,
        defender_remaining: garrison - defender_loss,
    })
}

fn expedition_combat_assignments(movement: &ArmyMovement) -> Cow<'_, [ExpeditionAssignment]> {
    if movement.assignments.is_empty() {
        Cow::Owned(vec![ExpeditionAssignment::commander(
            movement.commander_id.clone(),
            TroopKind::Infantry,
            movement.troops.total(),
        )])
    } else {
        Cow::Borrowed(&movement.assignments)
    }
}

fn expedition_field_score(state: &GameState, movement: &ArmyMovement, opponent: TroopPool) -> u32 {
    let assignments = expedition_combat_assignments(movement);
    field_score(state, &assignments, movement.training, opponent)
}

fn field_score(
    state: &GameState,
    assignments: &[ExpeditionAssignment],
    training: u8,
    opponent: TroopPool,
) -> u32 {
    let mut score = 0u32;
    for assignment in assignments {
        if assignment.troops == 0 {
            continue;
        }
        let Some(officer) = state.officers.get(&assignment.officer_id) else {
            continue;
        };
        let troop_score = assignment.troops.saturating_mul(60 + u32::from(training)) / 100;
        let matchup_score = troop_score
            .saturating_mul(troop_matchup_percent(assignment.troop_kind, opponent))
            / 100;
        let role_score = if assignment.role == ExpeditionRole::Commander {
            matchup_score * 110 / 100
                + u32::from(officer.effective_stats().leadership) * 18
                + u32::from(officer.effective_stats().strength) * 10
        } else {
            matchup_score
                + u32::from(officer.effective_stats().leadership) * 12
                + u32::from(officer.effective_stats().strength) * 6
        };
        score = score.saturating_add(apply_percent_bonus(
            role_score,
            officer
                .equipment
                .map(EquipmentKind::battle_percent)
                .unwrap_or(0),
        ));
    }
    score
}

fn city_defense_score(city: &City, governor: Option<&Officer>, attacking_troops: TroopPool) -> u32 {
    let mut troop_score = 0u32;
    for kind in TroopKind::ALL {
        let count = city.troops.get(kind);
        let trained = count * (55 + u32::from(city.training)) / 100;
        troop_score = troop_score
            .saturating_add(trained * troop_matchup_percent(kind, attacking_troops) / 100);
    }
    let leadership = governor
        .map(|officer| u32::from(officer.effective_stats().leadership))
        .unwrap_or(45);
    let strength = governor
        .map(|officer| u32::from(officer.effective_stats().strength))
        .unwrap_or(45);
    let score = troop_score
        + u32::from(city.defense) * 12
        + leadership * 15
        + strength * 6
        + u32::from(city.order) * 5;
    apply_percent_bonus(
        score,
        governor
            .and_then(|officer| officer.equipment)
            .map(|equipment| equipment.battle_percent() + equipment.governor_defense_percent())
            .unwrap_or(0),
    )
}

fn troop_matchup_percent(kind: TroopKind, opponent: TroopPool) -> u32 {
    let total = opponent.total();
    if total == 0 {
        return 100;
    }
    let advantaged = opponent.get(kind.counters()) * 20 / total;
    let countered = opponent.get(kind.countered_by()) * 20 / total;
    (100 + advantaged).saturating_sub(countered).clamp(75, 125)
}

fn monthly_loss(units: u32, loss_percent: u32, pressure_score: u32, total_score: u32) -> u32 {
    if units == 0 || pressure_score == 0 || total_score == 0 {
        return 0;
    }
    let loss = u64::from(units)
        .saturating_mul(u64::from(loss_percent))
        .saturating_mul(u64::from(pressure_score))
        / u64::from(total_score)
        / 100;
    (loss as u32).clamp(1, units)
}

fn apply_loss_reduction(loss: u32, reduction_percent: i32) -> u32 {
    if loss == 0 {
        return 0;
    }
    let reduction = reduction_percent.clamp(0, 95) as u32;
    loss.saturating_mul(100 - reduction).div_ceil(100).max(1)
}

fn wounded_pool_from_loss(loss_pool: TroopPool) -> TroopPool {
    wounded_pool_from_loss_with_bonus(loss_pool, 0)
}

fn wounded_pool_from_loss_with_bonus(loss_pool: TroopPool, bonus_percent: i32) -> TroopPool {
    let wounded_percent = (WOUNDED_PERCENT as i32 + bonus_percent).clamp(0, 95) as u32;
    let wounded_total = loss_pool
        .total()
        .saturating_mul(wounded_percent)
        .saturating_add(50)
        / 100;
    loss_pool.loss_pool(wounded_total)
}

fn reduce_assignments_by_loss(assignments: &mut [ExpeditionAssignment], loss_pool: TroopPool) {
    for kind in TroopKind::ALL {
        let kind_loss = loss_pool.get(kind);
        if kind_loss == 0 {
            continue;
        }
        let total_for_kind: u32 = assignments
            .iter()
            .filter(|assignment| assignment.troop_kind == kind)
            .map(|assignment| assignment.troops)
            .sum();
        if total_for_kind == 0 {
            continue;
        }

        let mut remaining = kind_loss;
        for assignment in assignments
            .iter_mut()
            .filter(|assignment| assignment.troop_kind == kind)
        {
            if remaining == 0 {
                break;
            }
            let share = u64::from(kind_loss).saturating_mul(u64::from(assignment.troops))
                / u64::from(total_for_kind);
            let removed = (share as u32).min(assignment.troops).min(remaining);
            assignment.troops -= removed;
            remaining -= removed;
        }

        while remaining > 0 {
            let Some(assignment) = assignments
                .iter_mut()
                .find(|assignment| assignment.troop_kind == kind && assignment.troops > 0)
            else {
                break;
            };
            assignment.troops -= 1;
            remaining -= 1;
        }
    }
}

fn place_movement_at_city(
    state: &mut GameState,
    movement: &ArmyMovement,
    city_id: &str,
    troops: TroopPool,
) {
    if let Some(city) = state.cities.get_mut(city_id) {
        city.troops.add_pool(troops);
    }
    place_movement_resources_at_city(state, movement, city_id);
    place_movement_officers_at_city(state, movement, city_id);
}

fn movement_resources_on_arrival(movement: &ArmyMovement) -> ResourceBundle {
    ResourceBundle {
        food: movement
            .cargo
            .food
            .saturating_add(i32::try_from(movement.food_supply).unwrap_or(i32::MAX)),
        ..movement.cargo.clone()
    }
}

fn place_movement_resources_at_city(state: &mut GameState, movement: &ArmyMovement, city_id: &str) {
    let resources = movement_resources_on_arrival(movement);
    if let Some(city) = state.cities.get_mut(city_id) {
        city.gold = city.gold.saturating_add(resources.gold);
        city.food = city.food.saturating_add(resources.food);
        city.materials = city.materials.saturating_add(resources.materials);
    }
}

fn place_wounded_at_city(state: &mut GameState, city_id: &str, wounded_troops: TroopPool) {
    if let Some(city) = state.cities.get_mut(city_id) {
        city.wounded_troops.add_pool(wounded_troops);
    }
}

fn apply_percent_bonus(value: u32, percent: i32) -> u32 {
    if percent >= 0 {
        value.saturating_add(value.saturating_mul(percent as u32) / 100)
    } else {
        value.saturating_sub(value.saturating_mul(percent.unsigned_abs()) / 100)
    }
}

fn place_movement_officers_at_city(state: &mut GameState, movement: &ArmyMovement, city_id: &str) {
    for officer_id in &movement.officer_ids {
        if let Some(officer) = state.officers.get_mut(officer_id)
            && officer.is_active()
        {
            officer.city_id = Some(city_id.to_string());
        }
    }
}

fn return_expedition_to_friendly_city(
    state: &mut GameState,
    movement: &ArmyMovement,
    reason: String,
    report: &mut TurnReport,
) {
    return_movement_to_friendly_city_with_wounded(
        state,
        movement,
        movement.troops,
        movement.wounded_troops,
        reason,
        report,
    );
}

fn return_movement_to_friendly_city_with_wounded(
    state: &mut GameState,
    movement: &ArmyMovement,
    troops: TroopPool,
    wounded_troops: TroopPool,
    reason: String,
    report: &mut TurnReport,
) {
    let resources = movement_resources_on_arrival(movement);
    let fallback_city_id = state
        .cities
        .get(&movement.source_city_id)
        .filter(|city| city.faction_id == movement.issuer_faction_id)
        .map(|city| city.id.clone())
        .or_else(|| {
            state
                .cities
                .values()
                .find(|city| city.faction_id == movement.issuer_faction_id)
                .map(|city| city.id.clone())
        });

    if let Some(city_id) = fallback_city_id {
        let city_name = city_name(state, &city_id);
        place_movement_at_city(state, movement, &city_id, troops);
        place_wounded_at_city(state, &city_id, wounded_troops);
        report.warning(format!(
            "{reason}，队伍退回 {city_name}，保全 {} 兵、{} 伤兵，带回 {} 金、{} 粮、{} 建材",
            troops.total(),
            wounded_troops.total(),
            resources.gold,
            resources.food,
            resources.materials,
        ));
    } else {
        for officer_id in &movement.officer_ids {
            if let Some(officer) = state.officers.get_mut(officer_id)
                && officer.is_active()
            {
                officer.faction_id = WILD_FACTION_ID.to_string();
                officer.city_id = None;
                officer.office_id = None;
                officer.status = OfficerStatus::Wild;
            }
        }
        report.warning(format!(
            "{reason}，无己方城池可退，{} 兵、{} 伤兵溃散，遗失 {} 金、{} 粮、{} 建材",
            troops.total(),
            wounded_troops.total(),
            resources.gold,
            resources.food,
            resources.materials,
        ));
    }
}

fn capture_city_after_siege(
    state: &mut GameState,
    movement: &ArmyMovement,
    target_city: &City,
    report: &mut TurnReport,
) {
    let attacker = state.officers[&movement.commander_id].clone();
    let old_faction = target_city.faction_id.clone();
    let old_faction_name = faction_name(state, &old_faction);
    let attacker_faction_name = faction_name(state, &movement.issuer_faction_id);
    let defender_wounded = target_city.wounded_troops;
    {
        let target = state.cities.get_mut(&movement.target_city_id).unwrap();
        target.faction_id = movement.issuer_faction_id.clone();
        target.troops = movement.troops;
        target.wounded_troops = movement.wounded_troops;
        target.training = movement.training.saturating_div(2).max(20);
        target.governor_id = Some(movement.commander_id.clone());
        target.order = target.order.saturating_sub(12);
        target.clamp_fields();
    }
    let resources = movement_resources_on_arrival(movement);
    place_movement_resources_at_city(state, movement, &movement.target_city_id);
    place_movement_officers_at_city(state, movement, &movement.target_city_id);
    retreat_defenders(
        state,
        &movement.target_city_id,
        &old_faction,
        defender_wounded,
    );
    report.info(format!(
        "{} 攻下 {}，剩余兵力 {}，伤兵 {}，{} 金、{} 粮、{} 建材入库",
        attacker.name,
        target_city.name,
        movement.troops.total(),
        movement.wounded_troops.total(),
        resources.gold,
        resources.food,
        resources.materials,
    ));
    record_battle_event(
        state,
        BattleEventDraft {
            severity: GameEventSeverity::Important,
            attacker_faction_id: movement.issuer_faction_id.clone(),
            defender_faction_id: old_faction.clone(),
            target_city_id: movement.target_city_id.clone(),
            title: "攻城胜利".to_string(),
            summary: format!(
                "{} 攻下 {}，剩余兵力 {}",
                attacker.name,
                target_city.name,
                movement.troops.total()
            ),
            detail: format!(
                "{attacker_faction_name} 自 {} 出征，击败 {old_faction_name}，夺取 {}；{} 伤兵入城，随军剩余 {} 金、{} 粮、{} 建材入库。",
                city_name(state, &movement.source_city_id),
                target_city.name,
                movement.wounded_troops.total(),
                resources.gold,
                resources.food,
                resources.materials,
            ),
        },
    );
    record_game_event(
        state,
        GameEventDraft {
            kind: GameEventKind::CityCaptured,
            severity: GameEventSeverity::Critical,
            scope: GameEventScope::World,
            title: "城池易主".to_string(),
            summary: format!(
                "{} 由 {old_faction_name} 转归 {attacker_faction_name}",
                target_city.name
            ),
            detail: format!(
                "{} 被 {} 攻下，原属 {old_faction_name}，现属 {attacker_faction_name}，守城秩序下降。",
                target_city.name, attacker.name
            ),
            city_id: Some(movement.target_city_id.clone()),
            faction_id: Some(movement.issuer_faction_id.clone()),
            officer_id: Some(movement.commander_id.clone()),
            resolution: EventResolution::NoneRequired,
        },
    );
}

struct BattleEventDraft {
    severity: GameEventSeverity,
    attacker_faction_id: FactionId,
    defender_faction_id: FactionId,
    target_city_id: CityId,
    title: String,
    summary: String,
    detail: String,
}

fn record_battle_event(state: &mut GameState, draft: BattleEventDraft) {
    if draft.attacker_faction_id != state.player_faction_id
        && draft.defender_faction_id != state.player_faction_id
    {
        return;
    }
    let faction_id = if draft.attacker_faction_id == state.player_faction_id {
        draft.attacker_faction_id
    } else {
        draft.defender_faction_id
    };
    record_game_event(
        state,
        GameEventDraft {
            kind: GameEventKind::Battle,
            severity: draft.severity,
            scope: GameEventScope::Player,
            title: draft.title,
            summary: draft.summary,
            detail: draft.detail,
            city_id: Some(draft.target_city_id),
            faction_id: Some(faction_id),
            officer_id: None,
            resolution: EventResolution::NoneRequired,
        },
    );
}

fn city_name(state: &GameState, city_id: &str) -> String {
    state
        .cities
        .get(city_id)
        .map(|city| city.name.clone())
        .unwrap_or_else(|| city_id.to_string())
}

fn faction_name(state: &GameState, faction_id: &str) -> String {
    state
        .factions
        .get(faction_id)
        .map(|faction| faction.name.clone())
        .unwrap_or_else(|| faction_id.to_string())
}

fn resolve_diplomacy_orders(state: &mut GameState, report: &mut TurnReport) {
    let orders = std::mem::take(&mut state.pending_diplomacy);
    if orders.is_empty() {
        return;
    }

    let mut seen_targets = BTreeSet::new();
    let order_count = orders.len();
    let mut accepted = 0;
    let mut rejected = 0;
    for order in orders {
        let key = (
            order.issuer_faction_id.clone(),
            order.target_faction_id.clone(),
        );
        if !seen_targets.insert(key) {
            rejected += 1;
            report.warning(format!("外交被拒绝: {} (本月重复提案)", order.summary()));
            continue;
        }
        match validate_diplomacy_order_base(state, &order) {
            Ok(()) => {
                if apply_diplomacy_order(state, &order, report) {
                    accepted += 1;
                } else {
                    rejected += 1;
                }
            }
            Err(error) => {
                rejected += 1;
                report.warning(format!("外交被拒绝: {} ({error})", order.summary()));
            }
        }
    }
    report.info(format!(
        "本月处理外交提案 {order_count} 条，接受 {accepted} 条，拒绝 {rejected} 条"
    ));
}

fn apply_diplomacy_order(
    state: &mut GameState,
    order: &DiplomacyOrder,
    report: &mut TurnReport,
) -> bool {
    let issuer_name = faction_name(state, &order.issuer_faction_id);
    let target_name = faction_name(state, &order.target_faction_id);
    let forecast = diplomacy_forecast(state, order);
    let accepted = forecast
        .threshold
        .is_none_or(|threshold| forecast.acceptance_score >= i64::from(threshold));

    if !accepted {
        if order.kind != DiplomacyActionKind::ResourceExchange {
            let relation = state.relation_mut(&order.issuer_faction_id, &order.target_faction_id);
            relation.score = (relation.score - 2).clamp(-100, 100);
        }
        report.warning(format!(
            "{target_name} 拒绝 {issuer_name} 的{}提案",
            order.kind.label()
        ));
        return false;
    }

    match order.kind {
        DiplomacyActionKind::DemandSurrender => apply_surrender(state, order, report),
        DiplomacyActionKind::DeclareWar => {
            let relation = state.relation_mut(&order.issuer_faction_id, &order.target_faction_id);
            relation.mark_hostile(&order.issuer_faction_id, &order.target_faction_id);
            report.info(format!("{issuer_name} 向 {target_name} 宣战"));
        }
        DiplomacyActionKind::ImproveRelations => {
            transfer_diplomacy_resources(state, order);
            let score_delta = 8 + order.offer.value() / 200;
            let relation = state.relation_mut(&order.issuer_faction_id, &order.target_faction_id);
            relation.score = (i64::from(relation.score) + score_delta).clamp(-100, 100) as i16;
            report.info(format!(
                "{issuer_name} 与 {target_name} 修好，关系提升 {score_delta}"
            ));
        }
        DiplomacyActionKind::ResourceExchange => {
            transfer_diplomacy_resources(state, order);
            let relation = state.relation_mut(&order.issuer_faction_id, &order.target_faction_id);
            relation.score = (relation.score + 1).clamp(-100, 100);
            report.info(format!("{issuer_name} 与 {target_name} 完成互市"));
        }
        DiplomacyActionKind::Truce => {
            transfer_diplomacy_resources(state, order);
            let relation = state.relation_mut(&order.issuer_faction_id, &order.target_faction_id);
            relation.truce_until_turn = forecast.treaty_until_turn;
            relation.score = (relation.score + 5).clamp(-100, 100);
            report.info(format!("{issuer_name} 与 {target_name} 达成 6 个月停战"));
        }
        DiplomacyActionKind::RequestPeace => {
            transfer_diplomacy_resources(state, order);
            let relation = state.relation_mut(&order.issuer_faction_id, &order.target_faction_id);
            relation.truce_until_turn = forecast.treaty_until_turn;
            relation.score = relation.score.max(0);
            report.info(format!(
                "{issuer_name} 与 {target_name} 求和成功，停战 12 个月"
            ));
        }
        DiplomacyActionKind::PassageRight => {
            transfer_diplomacy_resources(state, order);
            let relation = state.relation_mut(&order.issuer_faction_id, &order.target_faction_id);
            if let Some(until) = forecast.treaty_until_turn {
                relation
                    .passage_rights
                    .insert(order.issuer_faction_id.clone(), until);
            }
            relation.score = (relation.score + 3).clamp(-100, 100);
            report.info(format!("{target_name} 准许 {issuer_name} 借道 12 个月"));
        }
    }
    if let Some(until) = forecast.treaty_until_turn {
        report.info(format!(
            "条约保护至第 {until} 回合（含），续签不缩短已有期限"
        ));
        diplomacy_treaty_notice(
            state,
            &order.issuer_faction_id,
            &order.target_faction_id,
            "条约签订",
            format!(
                "{issuer_name} 与 {target_name} 完成{}，保护至第 {until} 回合（含）。签约当月计入期限；已有更长期限保留。",
                order.kind.label()
            ),
            GameEventSeverity::Info,
        );
    }
    true
}

fn apply_surrender(state: &mut GameState, order: &DiplomacyOrder, report: &mut TurnReport) {
    let issuer = &order.issuer_faction_id;
    let target = &order.target_faction_id;
    let cities: BTreeSet<_> = state
        .cities_for_faction(target)
        .into_iter()
        .map(|city| city.id.clone())
        .collect();
    let Some(fallback) = cities.first() else {
        return;
    };
    let city_names = cities
        .iter()
        .map(|id| city_name(state, id))
        .collect::<Vec<_>>()
        .join("、");
    let mut recalled_officers = BTreeSet::new();
    let mut recalled_armies = 0;
    for movement in &mut state.army_movements {
        if movement.issuer_faction_id == *issuer
            && movement.kind == ArmyMovementKind::Expedition
            && cities.contains(&movement.target_city_id)
        {
            movement.siege_started_turn = None;
        }
        if movement.issuer_faction_id != *target {
            continue;
        }
        let destination = if movement.kind != ArmyMovementKind::Expedition
            && cities.contains(&movement.target_city_id)
        {
            &movement.target_city_id
        } else if cities.contains(&movement.source_city_id) {
            &movement.source_city_id
        } else {
            fallback
        };
        movement.target_city_id = destination.clone();
        movement.issuer_faction_id.clone_from(issuer);
        movement.kind = ArmyMovementKind::Transfer;
        movement.arrival_turn = state.turn;
        movement.siege_started_turn = None;
        movement.assignments.clear();
        recalled_officers.extend(movement.officer_ids.iter().cloned());
        recalled_armies += 1;
    }

    for officer in state.officers.values_mut().filter(|officer| {
        officer.faction_id == *target
            && matches!(officer.status, OfficerStatus::Active | OfficerStatus::Minor)
    }) {
        officer.faction_id.clone_from(issuer);
        officer.office_id = None;
        if !recalled_officers.contains(&officer.id)
            && !officer
                .city_id
                .as_ref()
                .is_some_and(|id| cities.contains(id))
        {
            officer.city_id = Some(fallback.clone());
        }
    }
    for city_id in &cities {
        let city = state.cities.get_mut(city_id).unwrap();
        city.faction_id.clone_from(issuer);
        if city.governor_id.as_ref().is_some_and(|id| {
            state.officers.get(id).is_none_or(|officer| {
                officer.faction_id != *issuer
                    || !officer.is_active()
                    || officer.city_id.as_ref() != Some(city_id)
            })
        }) {
            city.governor_id = None;
        }
    }
    state
        .officer_recruitments
        .retain(|task| task.issuer_faction_id != *target);
    state
        .diplomacy
        .retain(|_, relation| relation.faction_a != *target && relation.faction_b != *target);

    let headline = format!(
        "{} 接受 {} 的劝降，交接 {}",
        faction_name(state, target),
        faction_name(state, issuer),
        city_names,
    );
    report.info(&headline);
    diplomacy_treaty_notice(
        state,
        issuer,
        target,
        "势力归降",
        format!("{headline}。驻军、府库和在任人员随城交接，{recalled_armies} 支在外部队归队。"),
        GameEventSeverity::Critical,
    );
}

fn diplomacy_treaty_notice(
    state: &mut GameState,
    a: &str,
    b: &str,
    title: &str,
    detail: String,
    severity: GameEventSeverity,
) {
    if a != state.player_faction_id && b != state.player_faction_id {
        return;
    }
    let other = if a == state.player_faction_id { b } else { a }.to_string();
    record_game_event_with_metadata(
        state,
        GameEventDraft {
            kind: GameEventKind::Diplomacy,
            severity,
            scope: GameEventScope::Player,
            title: title.into(),
            summary: detail.clone(),
            detail,
            city_id: None,
            faction_id: Some(state.player_faction_id.clone()),
            officer_id: None,
            resolution: EventResolution::NoneRequired,
        },
        None,
        Some(other),
    );
}

fn update_diplomatic_treaties(state: &mut GameState, report: &mut TurnReport) {
    let turn = state.turn;
    let mut notices = Vec::new();
    for relation in state.diplomacy.values_mut() {
        if let Some(until) = relation.truce_until_turn.filter(|until| *until <= turn) {
            notices.push((
                relation.faction_a.clone(),
                relation.faction_b.clone(),
                until < turn,
                None,
            ));
            if until < turn {
                relation.truce_until_turn = None;
            }
        }
        relation.passage_rights.retain(|grantee, until| {
            if *until <= turn {
                notices.push((
                    relation.faction_a.clone(),
                    relation.faction_b.clone(),
                    *until < turn,
                    Some(grantee.clone()),
                ));
            }
            *until >= turn
        });
    }
    for (a, b, expired, grantee) in notices {
        if a != state.player_faction_id && b != state.player_faction_id {
            continue;
        }
        let a_name = faction_name(state, &a);
        let b_name = faction_name(state, &b);
        let kind = grantee
            .map(|id| format!("{} 的借道权", faction_name(state, &id)))
            .unwrap_or_else(|| "停战".to_string());
        let title = if expired {
            "条约到期"
        } else {
            "条约即将到期"
        };
        let detail = if expired {
            format!(
                "{a_name} 与 {b_name} 的{kind}已到期。后续行动将按当前外交关系与通行权重新检查。"
            )
        } else {
            format!("{a_name} 与 {b_name} 的{kind}本月仍有效，下月失效。请安排续约、补给与驻防。")
        };
        report.info(detail.clone());
        diplomacy_treaty_notice(state, &a, &b, title, detail, GameEventSeverity::Warning);
    }
}

fn transfer_diplomacy_resources(state: &mut GameState, order: &DiplomacyOrder) {
    if !order.offer.is_empty() {
        deduct_city_bundle(state, &order.source_city_id, &order.offer);
        if let Some(target_city_id) =
            diplomacy_receiving_city_for_faction(state, &order.target_faction_id)
        {
            add_city_bundle(state, &target_city_id, &order.offer);
        }
    }
    if !order.request.is_empty() {
        deduct_faction_bundle(state, &order.target_faction_id, &order.request);
        add_city_bundle(state, &order.receive_city_id, &order.request);
    }
}

fn diplomacy_receiving_city_for_faction(state: &GameState, faction_id: &str) -> Option<CityId> {
    state
        .factions
        .get(faction_id)
        .and_then(|faction| state.officers.get(&faction.ruler_id))
        .and_then(|ruler| ruler.city_id.as_deref())
        .and_then(|city_id| state.cities.get(city_id))
        .filter(|city| city.faction_id == faction_id)
        .map(|city| city.id.clone())
        .or_else(|| {
            state
                .cities
                .values()
                .find(|city| city.faction_id == faction_id)
                .map(|city| city.id.clone())
        })
}

fn deduct_city_bundle(state: &mut GameState, city_id: &str, bundle: &ResourceBundle) {
    let Some(city) = state.cities.get_mut(city_id) else {
        return;
    };
    city.gold -= bundle.gold;
    city.food -= bundle.food;
    city.materials -= bundle.materials;
}

fn add_city_bundle(state: &mut GameState, city_id: &str, bundle: &ResourceBundle) {
    let Some(city) = state.cities.get_mut(city_id) else {
        return;
    };
    city.gold += bundle.gold;
    city.food += bundle.food;
    city.materials += bundle.materials;
}

fn deduct_faction_bundle(state: &mut GameState, faction_id: &str, bundle: &ResourceBundle) {
    deduct_faction_resource(state, faction_id, DiplomacyResource::Gold, bundle.gold);
    deduct_faction_resource(state, faction_id, DiplomacyResource::Food, bundle.food);
    deduct_faction_resource(
        state,
        faction_id,
        DiplomacyResource::Materials,
        bundle.materials,
    );
}

#[derive(Clone, Copy)]
enum DiplomacyResource {
    Gold,
    Food,
    Materials,
}

fn faction_resource_total(state: &GameState, faction_id: &str, resource: DiplomacyResource) -> i32 {
    state
        .cities
        .values()
        .filter(|city| city.faction_id == faction_id)
        .map(|city| city_resource(city, resource).max(0))
        .fold(0, i32::saturating_add)
}

fn deduct_faction_resource(
    state: &mut GameState,
    faction_id: &str,
    resource: DiplomacyResource,
    mut amount: i32,
) {
    if amount <= 0 {
        return;
    }
    let mut city_ids: Vec<_> = state
        .cities
        .values()
        .filter(|city| city.faction_id == faction_id && city_resource(city, resource) > 0)
        .map(|city| (city.id.clone(), city_resource(city, resource)))
        .collect();
    city_ids.sort_by(|(left_id, left_amount), (right_id, right_amount)| {
        right_amount
            .cmp(left_amount)
            .then_with(|| left_id.cmp(right_id))
    });
    for (city_id, _) in city_ids {
        if amount <= 0 {
            break;
        }
        let Some(city) = state.cities.get_mut(&city_id) else {
            continue;
        };
        let paid = city_resource(city, resource).min(amount);
        set_city_resource(city, resource, city_resource(city, resource) - paid);
        amount -= paid;
    }
}

fn city_resource(city: &City, resource: DiplomacyResource) -> i32 {
    match resource {
        DiplomacyResource::Gold => city.gold,
        DiplomacyResource::Food => city.food,
        DiplomacyResource::Materials => city.materials,
    }
}

fn set_city_resource(city: &mut City, resource: DiplomacyResource, amount: i32) {
    match resource {
        DiplomacyResource::Gold => city.gold = amount,
        DiplomacyResource::Food => city.food = amount,
        DiplomacyResource::Materials => city.materials = amount,
    }
}

fn retreat_defenders(
    state: &mut GameState,
    captured_city_id: &str,
    old_faction_id: &str,
    wounded_troops: TroopPool,
) {
    let fallback_city = state
        .cities
        .values()
        .find(|city| city.faction_id == old_faction_id && city.id != captured_city_id)
        .map(|city| city.id.clone());
    if let Some(city_id) = &fallback_city
        && let Some(city) = state.cities.get_mut(city_id)
    {
        city.wounded_troops.add_pool(wounded_troops);
    }
    for officer in state.officers.values_mut() {
        if officer.faction_id == old_faction_id
            && officer.city_id.as_deref() == Some(captured_city_id)
        {
            officer.city_id = fallback_city.clone();
        }
    }
}

pub fn officer_monthly_salary(officer: &Officer) -> i32 {
    let mut salary = officer_base_monthly_salary(officer);
    if let Some(spec) = officer.office_id.as_deref().and_then(official_post_spec) {
        salary += official_rank_salary_bonus(spec.rank);
    }
    salary
}

pub fn officer_base_monthly_salary(officer: &Officer) -> i32 {
    let stats = officer.stats;
    10 + (i32::from(stats.leadership)
        + i32::from(stats.strength)
        + i32::from(stats.intelligence)
        + i32::from(stats.politics)
        + i32::from(stats.charm))
        / 50
}

pub fn city_official_effects(state: &GameState, city_id: &str) -> CityEconomyEffects {
    let Some(city) = state.cities.get(city_id) else {
        return CityEconomyEffects::default();
    };
    let mut effects = CityEconomyEffects::default();
    for officer in state.officers.values().filter(|officer| {
        officer.is_active()
            && officer.city_id.as_deref() == Some(city_id)
            && officer.faction_id == city.faction_id
    }) {
        effects.add(officer_city_effects(officer, city));
    }
    effects
}

pub fn city_combined_effects(state: &GameState, city_id: &str) -> CityEconomyEffects {
    let mut effects = city_official_effects(state, city_id);
    if let Some(city) = state.cities.get(city_id) {
        effects.add(faction_technology_city_effects(state, &city.faction_id));
    }
    effects
}

fn official_effect_to_city_effect(effect: OfficialPostEffect) -> CityEconomyEffects {
    CityEconomyEffects {
        gold_income: effect.gold_income,
        food_income: effect.food_income,
        materials_income: effect.materials_income,
        gold_percent: effect.gold_percent,
        food_percent: effect.food_percent,
        materials_percent: effect.materials_percent,
        population_growth: effect.population_growth,
        troop_recovery: effect.troop_recovery,
        order: effect.order,
        training: effect.training,
        defense: effect.defense,
        ..CityEconomyEffects::default()
    }
}

fn officer_city_effects(officer: &Officer, city: &City) -> CityEconomyEffects {
    let mut effects = officer
        .office_id
        .as_deref()
        .and_then(official_post_spec)
        .map(|spec| official_effect_to_city_effect(spec.effect))
        .unwrap_or_default();
    if city.governor_id.as_deref() == Some(officer.id.as_str())
        && let Some(equipment) = officer.equipment
    {
        effects.gold_income += equipment.governor_gold();
        effects.food_income += equipment.governor_food();
        effects.wounded_recovery += equipment.wounded_recovery();
    }
    effects
}

pub fn city_monthly_projection(state: &GameState, city: &City) -> CityMonthlyProjection {
    let salary = state
        .officers_in_city(&city.id)
        .into_iter()
        .filter(|officer| officer.faction_id == city.faction_id)
        .map(officer_monthly_salary)
        .sum();
    let besieged = state.army_movements.iter().any(|movement| {
        movement.kind == ArmyMovementKind::Expedition
            && movement.arrival_turn <= state.turn
            && movement.target_city_id == city.id
    });
    project_city_monthly_change_with_siege(
        city,
        salary,
        city_combined_effects(state, &city.id),
        besieged,
    )
}

fn apply_monthly_income(state: &mut GameState, report: &mut TurnReport) {
    let player_faction_id = state.player_faction_id.clone();
    let besieged_city_ids: BTreeSet<CityId> = state
        .army_movements
        .iter()
        .filter(|movement| {
            movement.kind == ArmyMovementKind::Expedition && movement.arrival_turn <= state.turn
        })
        .map(|movement| movement.target_city_id.clone())
        .collect();
    let salaries = city_salary_totals(state);
    let official_effects = city_official_effect_totals(state);
    let technology_effects = city_technology_effect_totals(state);
    let mut total_gold_delta = 0;
    let mut total_food_delta = 0;
    let mut total_materials_delta = 0;
    let mut total_population_delta = 0;
    let mut total_troop_delta = 0;
    let mut total_wounded_recovered = 0;
    let mut total_salary = 0;
    let mut player_gold_delta = 0;
    let mut player_food_delta = 0;
    let mut player_materials_delta = 0;
    let mut player_population_delta = 0;
    let mut player_troop_delta = 0;
    let mut player_wounded_recovered = 0;
    let mut player_salary = 0;
    let mut player_city_count = 0;

    for city in state.cities.values_mut() {
        let salary = salaries.get(&city.id).copied().unwrap_or_default();
        let mut extra_effects = official_effects.get(&city.id).copied().unwrap_or_default();
        extra_effects.add(
            technology_effects
                .get(&city.id)
                .copied()
                .unwrap_or_default(),
        );
        let besieged = besieged_city_ids.contains(&city.id);
        let projection =
            project_city_monthly_change_with_siege(city, salary, extra_effects, besieged);
        let troop_delta = projection.troop_delta;
        let gold_before = city.gold;
        let food_before = city.food;
        let materials_before = city.materials;
        city.gold = city.gold.saturating_add(projection.net_gold);
        city.food = city.food.saturating_add(projection.net_food);
        city.materials = city.materials.saturating_add(projection.net_materials);
        city.population = apply_i32_to_u32(city.population, projection.population_delta);
        apply_i32_to_troop_pool(&mut city.troops, troop_delta);
        let wounded_recovered = recover_wounded_troops(city, projection.wounded_recovery as u32);
        city.order = apply_i32_to_u8(city.order, projection.order_delta, 0, 100);
        city.training = apply_i32_to_u8(city.training, projection.training_delta, 0, 100);
        city.defense = apply_i32_to_u16(city.defense, projection.defense_delta, 0, 999);
        city.clamp_fields();

        let gold_delta = city.gold - gold_before;
        let food_delta = city.food - food_before;
        let materials_delta = city.materials - materials_before;
        total_gold_delta += i64::from(gold_delta);
        total_food_delta += i64::from(food_delta);
        total_materials_delta += i64::from(materials_delta);
        total_population_delta += projection.population_delta;
        total_troop_delta += troop_delta + wounded_recovered as i32;
        total_wounded_recovered += wounded_recovered;
        total_salary += salary;
        if city.faction_id == player_faction_id {
            player_city_count += 1;
            player_gold_delta += i64::from(gold_delta);
            player_food_delta += i64::from(food_delta);
            player_materials_delta += i64::from(materials_delta);
            player_population_delta += projection.population_delta;
            player_troop_delta += troop_delta + wounded_recovered as i32;
            player_wounded_recovered += wounded_recovered;
            player_salary += salary;
        }
    }
    report.info(format!(
        "各城完成月度经济结算：全图金 {total_gold_delta:+}、粮 {total_food_delta:+}、建材 {total_materials_delta:+}、人口 {total_population_delta:+}、兵 {total_troop_delta:+}、伤兵恢复 {total_wounded_recovered}、应计俸禄 {total_salary}；玩家 {player_city_count} 城金 {player_gold_delta:+}、粮 {player_food_delta:+}、建材 {player_materials_delta:+}、人口 {player_population_delta:+}、兵 {player_troop_delta:+}、伤兵恢复 {player_wounded_recovered}、应计俸禄 {player_salary}"
    ));
}

fn city_salary_totals(state: &GameState) -> BTreeMap<CityId, i32> {
    let mut salaries = BTreeMap::new();
    for officer in state
        .officers
        .values()
        .filter(|officer| officer.is_active())
    {
        let Some(city_id) = &officer.city_id else {
            continue;
        };
        let Some(city) = state.cities.get(city_id) else {
            continue;
        };
        if city.faction_id != officer.faction_id {
            continue;
        }
        *salaries.entry(city_id.clone()).or_insert(0) += officer_monthly_salary(officer);
    }
    salaries
}

fn city_official_effect_totals(state: &GameState) -> BTreeMap<CityId, CityEconomyEffects> {
    let mut effects_by_city = BTreeMap::new();
    for officer in state
        .officers
        .values()
        .filter(|officer| officer.is_active())
    {
        let Some(city_id) = &officer.city_id else {
            continue;
        };
        let Some(city) = state.cities.get(city_id) else {
            continue;
        };
        if city.faction_id != officer.faction_id {
            continue;
        }
        effects_by_city
            .entry(city_id.clone())
            .or_insert_with(CityEconomyEffects::default)
            .add(officer_city_effects(officer, city));
    }
    effects_by_city
}

fn city_technology_effect_totals(state: &GameState) -> BTreeMap<CityId, CityEconomyEffects> {
    state
        .cities
        .values()
        .map(|city| {
            (
                city.id.clone(),
                faction_technology_city_effects(state, &city.faction_id),
            )
        })
        .collect()
}

fn apply_i32_to_u32(value: u32, delta: i32) -> u32 {
    if delta >= 0 {
        value.saturating_add(delta as u32)
    } else {
        value.saturating_sub(delta.unsigned_abs())
    }
}

fn apply_i32_to_troop_pool(troops: &mut TroopPool, delta: i32) {
    if delta >= 0 {
        troops.add_total_preserving_ratio(delta as u32);
    } else {
        *troops = troops.surviving_after_loss(delta.unsigned_abs());
    }
}

fn recover_wounded_troops(city: &mut City, amount: u32) -> u32 {
    if amount == 0 || city.wounded_troops.is_empty() {
        return 0;
    }
    let recovered = city
        .wounded_troops
        .loss_pool(amount.min(city.wounded_troops.total()));
    city.wounded_troops.saturating_sub_pool(recovered);
    city.troops.add_pool(recovered);
    recovered.total()
}

fn apply_i32_to_u8(value: u8, delta: i32, min: u8, max: u8) -> u8 {
    (i32::from(value) + delta).clamp(i32::from(min), i32::from(max)) as u8
}

fn apply_i32_to_u16(value: u16, delta: i32, min: u16, max: u16) -> u16 {
    (i32::from(value) + delta).clamp(i32::from(min), i32::from(max)) as u16
}

fn append_turn_summary(state: &GameState, report: &mut TurnReport) {
    let mut player_city_count = 0;
    let mut player_troops = 0;
    let mut player_wounded = 0;
    let mut player_gold = 0;
    let mut player_food = 0;
    let mut player_materials = 0;

    for city in state
        .cities
        .values()
        .filter(|city| city.faction_id == state.player_faction_id)
    {
        player_city_count += 1;
        player_troops += u64::from(city.troops.total());
        player_wounded += u64::from(city.wounded_troops.total());
        player_gold += i64::from(city.gold);
        player_food += i64::from(city.food);
        player_materials += i64::from(city.materials);
    }

    let alive_factions = state
        .factions
        .keys()
        .filter(|faction_id| state.faction_alive(faction_id))
        .count();

    report.info(format!(
        "进入 {}年{}月，存续势力 {} 个；玩家控制 {} 城，兵力 {}，伤兵 {}，金 {}，粮 {}，建材 {}",
        state.year,
        state.month,
        alive_factions,
        player_city_count,
        player_troops,
        player_wounded,
        player_gold,
        player_food,
        player_materials
    ));

    match &state.status {
        GameStatus::Running => {}
        GameStatus::Victory { reason } => report.info(format!("胜利：{reason}")),
        GameStatus::Defeat { reason } => report.warning(format!("失败：{reason}")),
    }
}

fn alive_faction_ids(state: &GameState) -> BTreeSet<FactionId> {
    state
        .factions
        .keys()
        .filter(|faction_id| state.faction_alive(faction_id))
        .cloned()
        .collect()
}

fn record_destroyed_factions(state: &mut GameState, alive_before: &BTreeSet<FactionId>) {
    for faction_id in alive_before {
        if state.faction_alive(faction_id) {
            continue;
        }
        let already_recorded = state.events.iter().any(|event| {
            event.kind == GameEventKind::FactionDestroyed
                && event.faction_id.as_deref() == Some(faction_id.as_str())
        });
        if already_recorded {
            continue;
        }
        let faction_name = faction_name(state, faction_id);
        record_game_event(
            state,
            GameEventDraft {
                kind: GameEventKind::FactionDestroyed,
                severity: GameEventSeverity::Critical,
                scope: GameEventScope::World,
                title: "势力覆灭".to_string(),
                summary: format!("{faction_name} 失去全部城池"),
                detail: format!("{faction_name} 已失去全部城池，退出当前争霸局势。"),
                city_id: None,
                faction_id: Some(faction_id.clone()),
                officer_id: None,
                resolution: EventResolution::NoneRequired,
            },
        );
    }
}

fn record_status_change(state: &mut GameState, previous_status: &GameStatus) {
    if previous_status != &GameStatus::Running || state.status == GameStatus::Running {
        return;
    }
    let (title, severity, summary, detail) = match &state.status {
        GameStatus::Victory { reason } => (
            "胜利",
            GameEventSeverity::Critical,
            format!("胜利：{reason}"),
            format!("玩家势力达成胜利条件：{reason}。"),
        ),
        GameStatus::Defeat { reason } => (
            "失败",
            GameEventSeverity::Critical,
            format!("失败：{reason}"),
            format!("玩家势力触发失败条件：{reason}。"),
        ),
        GameStatus::Running => return,
    };
    record_game_event(
        state,
        GameEventDraft {
            kind: GameEventKind::GameStatus,
            severity,
            scope: GameEventScope::Player,
            title: title.to_string(),
            summary,
            detail,
            city_id: None,
            faction_id: Some(state.player_faction_id.clone()),
            officer_id: None,
            resolution: EventResolution::NoneRequired,
        },
    );
}

fn deterministic_index(state: &GameState, turn: u32, key: &str, salt: &str, len: usize) -> usize {
    deterministic_index_seed(&format!("{}:{turn}", state.scenario_id), key, salt, len)
}

fn deterministic_percent(state: &GameState, turn: u32, key: &str, salt: &str) -> u32 {
    deterministic_percent_seed(&format!("{}:{turn}", state.scenario_id), key, salt)
}

fn advance_officer_recruitments(state: &mut GameState, report: &mut TurnReport) {
    let tasks = std::mem::take(&mut state.officer_recruitments);
    let mut pending = Vec::new();

    for mut task in tasks {
        let Some(recruiter) = state.officers.get(&task.recruiter_officer_id).cloned() else {
            report.warning(format!("登用任务 {} 因执行武将不存在而取消", task.id));
            continue;
        };
        let Some(target) = state.officers.get(&task.target_officer_id).cloned() else {
            report.warning(format!("登用任务 {} 因目标武将不存在而取消", task.id));
            continue;
        };
        if !recruiter.is_active() || recruiter.faction_id != task.issuer_faction_id {
            report.warning(format!("{} 无法继续执行登用任务", recruiter.name));
            continue;
        }
        if target.status != OfficerStatus::Wild || target.faction_id != WILD_FACTION_ID {
            report.info(format!("{} 已不在野，登用任务结束", target.name));
            continue;
        }

        task.attempt_months += 1;
        let gain = recruitment_progress_gain(state, &task.source_city_id, &recruiter, &target);
        task.progress = task
            .progress
            .saturating_add(gain)
            .min(OFFICER_RECRUITMENT_SUCCESS_PROGRESS);

        if task.progress >= OFFICER_RECRUITMENT_SUCCESS_PROGRESS {
            complete_officer_recruitment(state, &task, &recruiter, &target, report);
            continue;
        }

        if task.attempt_months >= 2
            && deterministic_percent(
                state,
                state.turn,
                &task.target_officer_id,
                &format!("recruitment-refusal-{}", task.id),
            ) < recruitment_refusal_chance(&recruiter, &target, task.attempt_months)
        {
            report.warning(format!("{} 拒绝了 {} 的登用", target.name, recruiter.name));
            record_recruitment_event(
                state,
                GameEventSeverity::Warning,
                format!("{} 拒绝登用", target.name),
                format!("{} 拒绝了 {} 的登用，仍在野。", target.name, recruiter.name),
                &task,
                Some(task.target_officer_id.clone()),
            );
            continue;
        }

        report.info(format!(
            "{} 继续登用 {}，进度 {}%",
            recruiter.name, target.name, task.progress
        ));
        pending.push(task);
    }

    state.officer_recruitments = pending;
}

fn complete_officer_recruitment(
    state: &mut GameState,
    task: &OfficerRecruitmentTask,
    recruiter: &Officer,
    target: &Officer,
    report: &mut TurnReport,
) {
    let loyalty = (70 + recruiter.effective_stats().charm / 4).clamp(70, 95);
    if let Some(target) = state.officers.get_mut(&task.target_officer_id) {
        target.faction_id = task.issuer_faction_id.clone();
        target.city_id = Some(task.source_city_id.clone());
        target.status = OfficerStatus::Active;
        target.loyalty = loyalty;
    }
    report.info(format!("{} 登用 {} 成功", recruiter.name, target.name));
    record_recruitment_event(
        state,
        GameEventSeverity::Important,
        format!("{} 加入麾下", target.name),
        format!(
            "{} 说服 {} 加入麾下，{} 现驻于 {}。",
            recruiter.name,
            target.name,
            target.name,
            city_name(state, &task.source_city_id)
        ),
        task,
        Some(task.target_officer_id.clone()),
    );
}

fn recruitment_progress_gain(
    state: &GameState,
    source_city_id: &str,
    recruiter: &Officer,
    target: &Officer,
) -> u8 {
    let ability = (u16::from(recruiter.effective_stats().charm)
        + u16::from(recruiter.effective_stats().politics))
        / 2;
    let target_resistance = u16::from(target.effective_stats().charm) / 6;
    let distance_penalty = target
        .city_id
        .as_deref()
        .and_then(|target_city_id| state.road_distance_li(source_city_id, target_city_id))
        .map(|distance| (distance / 250).min(8) as u16)
        .unwrap_or(10);
    (18 + ability / 6
        + u16::from(
            recruiter
                .equipment
                .map(EquipmentKind::recruitment_bonus)
                .unwrap_or(0),
        ))
    .saturating_sub(target_resistance + distance_penalty)
    .clamp(8, 45) as u8
}

fn recruitment_refusal_chance(recruiter: &Officer, target: &Officer, attempt_months: u32) -> u32 {
    let resistance = u32::from(target.effective_stats().charm / 12);
    let persuasion =
        u32::from((recruiter.effective_stats().charm + recruiter.effective_stats().politics) / 30);
    (4 + attempt_months.saturating_sub(1) * 2 + resistance)
        .saturating_sub(persuasion)
        .clamp(2, 22)
}

fn record_recruitment_event(
    state: &mut GameState,
    severity: GameEventSeverity,
    summary: String,
    detail: String,
    task: &OfficerRecruitmentTask,
    officer_id: Option<OfficerId>,
) {
    let scope = if task.issuer_faction_id == state.player_faction_id {
        GameEventScope::Player
    } else {
        GameEventScope::World
    };
    record_game_event(
        state,
        GameEventDraft {
            kind: GameEventKind::OfficerLifecycle,
            severity,
            scope,
            title: "武将登用".to_string(),
            summary,
            detail,
            city_id: Some(task.source_city_id.clone()),
            faction_id: Some(task.issuer_faction_id.clone()),
            officer_id,
            resolution: EventResolution::NoneRequired,
        },
    );
}

fn move_wild_officers(state: &mut GameState, report: &mut TurnReport) {
    let recruited_targets = state
        .officer_recruitments
        .iter()
        .map(|task| task.target_officer_id.as_str())
        .collect::<BTreeSet<_>>();
    let ids = state
        .officers
        .values()
        .filter(|officer| {
            officer.status == OfficerStatus::Wild
                && officer.faction_id == WILD_FACTION_ID
                && officer.is_adult_at(state.year)
                && !recruited_targets.contains(officer.id.as_str())
        })
        .map(|officer| officer.id.clone())
        .collect::<Vec<_>>();

    for officer_id in ids {
        let Some(target_city_id) = next_wild_officer_city(state, &officer_id) else {
            continue;
        };
        let current_city_id = state
            .officers
            .get(&officer_id)
            .and_then(|officer| officer.city_id.clone());
        if current_city_id.as_deref() == Some(target_city_id.as_str()) {
            continue;
        }
        let old_city = current_city_id
            .as_deref()
            .map(|city_id| city_name(state, city_id))
            .unwrap_or_else(|| "野外".to_string());
        let new_city = city_name(state, &target_city_id);
        let Some(officer) = state.officers.get_mut(&officer_id) else {
            continue;
        };
        officer.city_id = Some(target_city_id);
        report.info(format!(
            "在野武将 {} 从 {} 移动到 {}",
            officer.name, old_city, new_city
        ));
    }
}

fn next_wild_officer_city(state: &GameState, officer_id: &str) -> Option<CityId> {
    let officer = state.officers.get(officer_id)?;
    if officer.city_id.is_none() {
        return deterministic_city_id(state, officer_id, "wild-placement");
    }
    if deterministic_percent(state, state.turn, officer_id, "wild-move")
        >= WILD_OFFICER_MOVE_CHANCE_PERCENT
    {
        return officer.city_id.clone();
    }
    let city_id = officer.city_id.as_deref()?;
    let mut neighbors = state
        .roads
        .iter()
        .filter_map(|road| {
            if road.from == city_id && state.cities.contains_key(&road.to) {
                Some(road.to.clone())
            } else if road.to == city_id && state.cities.contains_key(&road.from) {
                Some(road.from.clone())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    neighbors.sort();
    neighbors.dedup();
    if neighbors.is_empty() {
        return officer.city_id.clone();
    }
    let index = deterministic_index(
        state,
        state.turn,
        officer_id,
        "wild-neighbor",
        neighbors.len(),
    );
    neighbors.get(index).cloned()
}

fn deterministic_city_id(state: &GameState, key: &str, salt: &str) -> Option<CityId> {
    if state.cities.is_empty() {
        return None;
    }
    let index = deterministic_index(state, state.turn, key, salt, state.cities.len());
    state.cities.keys().nth(index).cloned()
}

fn apply_due_life_events(
    state: &mut GameState,
    catalog: &dyn HistoricalCatalog,
    report: &mut TurnReport,
) {
    let Ok(events) = catalog.life_events_until(state.year, state.month) else {
        report.warning("读取武将履历事件失败");
        return;
    };

    for event in events {
        if state.applied_event_ids.contains(&event.id) {
            continue;
        }
        if state
            .officers
            .get(&event.officer_id)
            .is_some_and(|officer| officer.status == OfficerStatus::Dead)
            && event.kind != LifeEventKind::Die
        {
            report.info(format!(
                "{} 已去世，后续履历仅作资料记录",
                state.officers[&event.officer_id].name
            ));
            state.applied_event_ids.insert(event.id);
            continue;
        }
        if event
            .requires_defeated_faction_id
            .as_deref()
            .is_some_and(|faction| state.faction_alive(faction))
        {
            continue;
        }
        if event.requires_target_city_control {
            if state
                .officers
                .get(&event.officer_id)
                .is_some_and(|officer| {
                    officer.is_active() && Some(&officer.faction_id) == event.faction_id.as_ref()
                })
            {
                state.applied_event_ids.insert(event.id);
                continue;
            }
            let target_city = event
                .city_id
                .as_ref()
                .and_then(|city_id| state.cities.get(city_id));
            if !target_city.is_some_and(|city| Some(&city.faction_id) == event.faction_id.as_ref())
            {
                continue;
            }
        }
        if event.kind == LifeEventKind::Appear
            && state
                .officers
                .get(&event.officer_id)
                .is_some_and(|officer| officer.status != OfficerStatus::Unavailable)
        {
            state.applied_event_ids.insert(event.id);
            continue;
        }
        if event.kind == LifeEventKind::BecomeUnavailable
            && let Some(faction_id) = event.faction_id.as_deref()
            && state
                .officers
                .get(&event.officer_id)
                .is_some_and(|officer| {
                    officer.faction_id != faction_id && officer.faction_id != WILD_FACTION_ID
                })
        {
            state.applied_event_ids.insert(event.id);
            continue;
        }
        if event.kind == LifeEventKind::MoveToCity {
            apply_historical_posting(state, &event, report);
            state.applied_event_ids.insert(event.id);
            continue;
        }
        let officer_profile = match catalog.officer_profile(&event.officer_id) {
            Ok(profile) => profile,
            Err(_) => {
                report.warning(format!("读取武将 {} 资料失败", event.officer_id));
                continue;
            }
        };
        let officer_name = officer_profile
            .as_ref()
            .map(|profile| profile.name.clone())
            .unwrap_or_else(|| event.officer_id.clone());

        let entering = matches!(
            event.kind,
            LifeEventKind::Appear | LifeEventKind::ServeFaction
        );
        if entering
            && officer_profile
                .as_ref()
                .is_some_and(|profile| profile.birth_year.is_some_and(|year| year > state.year))
        {
            // Keep a premature custom event pending until the person is born.
            continue;
        }
        if entering
            && !state.officers.contains_key(&event.officer_id)
            && officer_profile
                .as_ref()
                .is_some_and(|profile| profile.death_year.is_some_and(|year| year < state.year))
        {
            state.applied_event_ids.insert(event.id);
            continue;
        }

        match event.kind {
            LifeEventKind::Appear | LifeEventKind::ServeFaction => {
                let previous_faction_id = state
                    .officers
                    .get(&event.officer_id)
                    .map(|officer| officer.faction_id.clone());
                let (target_faction_id, city_id, mut status) = resolve_life_event_assignment(
                    state,
                    &event.officer_id,
                    &event.id,
                    event.faction_id.as_deref(),
                    event.city_id.as_deref(),
                );
                let birth_year = officer_profile
                    .as_ref()
                    .and_then(|profile| profile.birth_year)
                    .or_else(|| {
                        state
                            .officers
                            .get(&event.officer_id)
                            .map(|officer| officer.birth_year)
                            .filter(|year| *year != 0)
                    })
                    .unwrap_or(event.year - ADULT_AGE as i32);
                if state.year.saturating_sub(birth_year) < ADULT_AGE as i32 {
                    status = OfficerStatus::Minor;
                }
                if state
                    .officers
                    .get(&event.officer_id)
                    .is_some_and(|officer| {
                        officer.faction_id != target_faction_id
                            || officer.city_id != city_id
                            || officer.status != status
                    })
                {
                    release_officer_tasks(state, &event.officer_id, report);
                    for city in state.cities.values_mut() {
                        if city.governor_id.as_ref() == Some(&event.officer_id) {
                            city.governor_id = None;
                        }
                    }
                }
                let requested_player_scope = event.faction_id.as_deref()
                    == Some(state.player_faction_id.as_str())
                    || event.city_id.as_deref().is_some_and(|city_id| {
                        state
                            .cities
                            .get(city_id)
                            .is_some_and(|city| city.faction_id == state.player_faction_id)
                    });
                let visible_to_player = previous_faction_id.as_deref()
                    == Some(state.player_faction_id.as_str())
                    || target_faction_id == state.player_faction_id
                    || requested_player_scope;
                let stats = officer_profile
                    .as_ref()
                    .map(|profile| profile.stats)
                    .unwrap_or(OfficerStats {
                        leadership: 50,
                        strength: 50,
                        intelligence: 50,
                        politics: 50,
                        charm: 50,
                    });

                state
                    .officers
                    .entry(event.officer_id.clone())
                    .and_modify(|officer| {
                        officer.faction_id = target_faction_id.clone();
                        officer.city_id = city_id.clone();
                        officer.status = status.clone();
                        officer.birth_year = birth_year;
                        if let Some(loyalty) = event.loyalty {
                            officer.loyalty = loyalty;
                        }
                        officer.gender = officer_profile
                            .as_ref()
                            .map(|profile| profile.gender.clone())
                            .unwrap_or_default();
                        officer.profile = officer_profile.clone();
                    })
                    .or_insert(Officer {
                        id: event.officer_id.clone(),
                        name: officer_name.clone(),
                        faction_id: target_faction_id.clone(),
                        city_id: city_id.clone(),
                        office_id: None,
                        stats,
                        study_bonus: Default::default(),
                        equipment: None,
                        loyalty: event.loyalty.unwrap_or(75),
                        birth_year,
                        gender: officer_profile
                            .as_ref()
                            .map(|profile| profile.gender.clone())
                            .unwrap_or_default(),
                        status: status.clone(),
                        profile: officer_profile.clone(),
                    });

                let (summary, dated_summary) = if event.requires_target_city_control {
                    let summary = format!(
                        "{officer_name} 归附 {}",
                        faction_name(state, &target_faction_id)
                    );
                    let dated_summary = format!("{}年{}月，{summary}", state.year, state.month);
                    (summary, dated_summary)
                } else {
                    (
                        format!("{officer_name} 进入局势"),
                        format!(
                            "{officer_name} 于 {}年{}月进入局势",
                            event.year, event.month
                        ),
                    )
                };
                report.info(dated_summary.clone());
                if visible_to_player {
                    let location = city_id
                        .as_deref()
                        .map(|id| city_name(state, id))
                        .unwrap_or_else(|| "野外".to_string());
                    record_game_event(
                        state,
                        GameEventDraft {
                            kind: GameEventKind::HistoricalLife,
                            severity: GameEventSeverity::Info,
                            scope: GameEventScope::Player,
                            title: "武将履历".to_string(),
                            summary,
                            detail: format!("{dated_summary}，当前在 {location}。"),
                            city_id,
                            faction_id: Some(target_faction_id),
                            officer_id: Some(event.officer_id.clone()),
                            resolution: EventResolution::NoneRequired,
                        },
                    );
                }
            }
            LifeEventKind::BecomeUnavailable => {
                if state.officers.contains_key(&event.officer_id) {
                    if let Err(error) = prepare_officer_succession(
                        state,
                        &event.officer_id,
                        OfficerDepartureKind::Unavailable,
                        report,
                    ) {
                        report.warning(format!("履历离场暂缓：{error}"));
                        state.applied_event_ids.insert(event.id);
                        continue;
                    }
                    release_officer_tasks(state, &event.officer_id, report);
                }
                if let Some(officer) = state.officers.get_mut(&event.officer_id) {
                    let visible_to_player = officer.faction_id == state.player_faction_id;
                    let officer_faction_id = officer.faction_id.clone();
                    let old_city_id = officer.city_id.clone();
                    let officer_name = officer.name.clone();
                    officer.city_id = None;
                    officer.office_id = None;
                    officer.status = OfficerStatus::Unavailable;
                    for city in state.cities.values_mut() {
                        if city.governor_id.as_deref() == Some(&event.officer_id) {
                            city.governor_id = None;
                        }
                    }
                    report.info(format!("{} 离开当前局势", officer.name));
                    if visible_to_player {
                        record_game_event(
                            state,
                            GameEventDraft {
                                kind: GameEventKind::HistoricalLife,
                                severity: GameEventSeverity::Warning,
                                scope: GameEventScope::Player,
                                title: "武将履历".to_string(),
                                summary: format!("{officer_name} 离开当前局势"),
                                detail: format!("{officer_name} 于履历事件中离开当前局势。"),
                                city_id: old_city_id,
                                faction_id: Some(officer_faction_id),
                                officer_id: Some(event.officer_id.clone()),
                                resolution: EventResolution::NoneRequired,
                            },
                        );
                    }
                }
            }
            LifeEventKind::Die => {
                if state.officers.contains_key(&event.officer_id) {
                    report.info(format!(
                        "{} 的历史卒年已记录为资料，不再强制离场",
                        officer_name
                    ));
                }
            }
            LifeEventKind::MoveToCity => {
                unreachable!("postings are handled before profile loading")
            }
        }

        state.applied_event_ids.insert(event.id);
    }
}

fn apply_historical_posting(state: &mut GameState, event: &LifeEvent, report: &mut TurnReport) {
    let Some(officer) = state.officers.get_mut(&event.officer_id) else {
        return;
    };
    let (Some(origin_id), Some(target_id)) = (officer.city_id.as_deref(), event.city_id.as_deref())
    else {
        return;
    };
    let faction_id = &officer.faction_id;
    if !matches!(officer.status, OfficerStatus::Active | OfficerStatus::Minor)
        || origin_id == target_id
        || event.faction_id.as_ref().is_some_and(|id| id != faction_id)
        || state
            .cities
            .get(target_id)
            .is_none_or(|city| &city.faction_id != faction_id)
        || state
            .officer_recruitments
            .iter()
            .any(|task| task.recruiter_officer_id == officer.id)
    {
        return;
    }
    let Some(origin) = state.cities.get_mut(origin_id) else {
        return;
    };
    if &origin.faction_id != faction_id
        || besieging_faction_id_in_movements(state.army_movements.iter(), origin_id).is_some()
        || besieging_faction_id_in_movements(state.army_movements.iter(), target_id).is_some()
    {
        return;
    }
    if origin.governor_id.as_ref() == Some(&officer.id) {
        origin.governor_id = None;
    }
    officer.city_id = Some(target_id.to_owned());
    let summary = format!("{} 改驻{}", officer.name, state.cities[target_id].name);
    let faction_id = officer.faction_id.clone();
    report.info(summary.clone());
    if faction_id == state.player_faction_id {
        record_game_event(
            state,
            GameEventDraft {
                kind: GameEventKind::HistoricalLife,
                severity: GameEventSeverity::Info,
                scope: GameEventScope::Player,
                title: "武将调任".into(),
                summary,
                detail: event.notes.clone(),
                city_id: Some(target_id.to_owned()),
                faction_id: Some(faction_id),
                officer_id: Some(event.officer_id.clone()),
                resolution: EventResolution::NoneRequired,
            },
        );
    }
}

pub fn resolve_life_event_assignment(
    state: &GameState,
    officer_id: &str,
    _event_id: &str,
    requested_faction_id: Option<&str>,
    requested_city_id: Option<&str>,
) -> (String, Option<String>, OfficerStatus) {
    let target_faction_id = requested_faction_id
        .map(str::to_string)
        .or_else(|| {
            requested_city_id
                .and_then(|city_id| state.cities.get(city_id))
                .map(|city| city.faction_id.clone())
        })
        .unwrap_or_else(|| WILD_FACTION_ID.to_string());

    if target_faction_id == WILD_FACTION_ID || !state.faction_alive(&target_faction_id) {
        return (
            WILD_FACTION_ID.to_string(),
            requested_city_id
                .and_then(|city_id| state.cities.get(city_id))
                .map(|city| city.id.clone())
                .or_else(|| deterministic_city_id(state, officer_id, "life-event-wild")),
            OfficerStatus::Wild,
        );
    }

    let city_id = requested_city_id
        .and_then(|city_id| state.cities.get(city_id))
        .filter(|city| city.faction_id == target_faction_id)
        .map(|city| city.id.clone())
        .or_else(|| {
            state
                .cities
                .values()
                .find(|city| city.faction_id == target_faction_id)
                .map(|city| city.id.clone())
        });

    match city_id {
        Some(city_id) => (target_faction_id, Some(city_id), OfficerStatus::Active),
        None => (
            WILD_FACTION_ID.to_string(),
            deterministic_city_id(state, officer_id, "life-event-wild"),
            OfficerStatus::Wild,
        ),
    }
}

pub fn recruit_cost(amount: u32) -> ResourceCost {
    recruit_cost_for_kind(TroopKind::Infantry, amount)
}

pub fn recruit_cost_for_kind(kind: TroopKind, amount: u32) -> ResourceCost {
    let multiplier = match kind {
        TroopKind::Infantry => 100,
        TroopKind::Archers => 120,
        TroopKind::Cavalry => 150,
    };
    ResourceCost {
        gold: (((amount / 10) as i32 + 30) * multiplier) / 100,
        food: (((amount / 4) as i32 + 80) * multiplier) / 100,
        materials: 0,
    }
}

pub fn recruit_cost_for_faction(state: &GameState, faction_id: &str, amount: u32) -> ResourceCost {
    recruit_cost_for_faction_kind(state, faction_id, TroopKind::Infantry, amount)
}

pub fn recruit_cost_for_faction_kind(
    state: &GameState,
    faction_id: &str,
    kind: TroopKind,
    amount: u32,
) -> ResourceCost {
    let mut cost = recruit_cost_for_kind(kind, amount);
    let discount = faction_technology_bonuses(state, faction_id)
        .recruit_gold_discount_percent
        .clamp(0, 80);
    cost.gold = cost.gold * (100 - discount) / 100;
    cost
}

pub fn travel_months_for_faction(state: &GameState, faction_id: &str, distance_li: u32) -> u32 {
    let reduction = faction_technology_bonuses(state, faction_id).travel_month_reduction;
    travel_months_for_distance(distance_li)
        .saturating_sub(reduction)
        .max(1)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarchForecast {
    pub city_ids: Vec<CityId>,
    pub distance_li: u32,
    pub travel_months: u32,
    pub arrival_turn: u32,
    pub arrival_year: i32,
    pub arrival_month: u8,
}

/// Calendar month whose end-of-month resolution processes `turn`.
pub fn campaign_date_at_turn(state: &GameState, turn: u32) -> Option<(i32, u8)> {
    if !(1..=12).contains(&state.month) {
        return None;
    }
    let month_index =
        i64::from(state.year) * 12 + i64::from(state.month.checked_sub(1)?) + i64::from(turn)
            - i64::from(state.turn);
    Some((
        i32::try_from(month_index.div_euclid(12)).ok()?,
        u8::try_from(month_index.rem_euclid(12) + 1).ok()?,
    ))
}

pub fn march_forecast_for_faction(
    state: &GameState,
    faction_id: &str,
    source_city_id: &str,
    target_city_id: &str,
    target_may_be_hostile: bool,
) -> Option<MarchForecast> {
    if source_city_id == target_city_id {
        return None;
    }
    let (distance_li, city_ids) = route_for_faction(
        state,
        faction_id,
        source_city_id,
        target_city_id,
        target_may_be_hostile,
    )?;
    let travel_months = travel_months_for_faction(state, faction_id, distance_li);
    let arrival_turn = state.turn.checked_add(travel_months)?;
    let (arrival_year, arrival_month) = campaign_date_at_turn(state, arrival_turn)?;
    Some(MarchForecast {
        city_ids,
        distance_li,
        travel_months,
        arrival_turn,
        arrival_year,
        arrival_month,
    })
}

/// Another faction's expedition may start a siege before this order arrives.
pub fn competing_expedition_before_arrival<'a>(
    state: &'a GameState,
    faction_id: &str,
    target_city_id: &str,
    arrival_turn: u32,
) -> Option<&'a ArmyMovement> {
    let owner = &state.cities.get(target_city_id)?.faction_id;
    state
        .army_movements
        .iter()
        .filter(|army| {
            army.kind == ArmyMovementKind::Expedition
                && army.target_city_id == target_city_id
                && army.issuer_faction_id != faction_id
                && &army.issuer_faction_id != owner
                && army.siege_started_turn.is_none()
                && army.arrival_turn <= arrival_turn
        })
        .min_by_key(|army| army.arrival_turn)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpeditionSupplyForecast {
    pub monthly_food: u32,
    /// Includes the payment made immediately before the first siege round.
    pub food_to_arrive: u32,
    pub recommended_food: u32,
    pub food_after_arrival: u32,
    pub can_reach_target: bool,
}

pub fn expedition_supply_forecast(
    troops: TroopPool,
    travel_months: u32,
    food_supply: u32,
) -> ExpeditionSupplyForecast {
    let monthly_food = expedition_monthly_supply_for_troops(troops);
    let food_to_arrive = monthly_food.saturating_mul(travel_months);
    ExpeditionSupplyForecast {
        monthly_food,
        food_to_arrive,
        recommended_food: monthly_food
            .saturating_mul(travel_months.saturating_add(EXPEDITION_SIEGE_RESERVE_MONTHS)),
        food_after_arrival: food_supply.saturating_sub(food_to_arrive),
        can_reach_target: food_supply >= food_to_arrive,
    }
}

pub fn route_distance_li_for_faction(
    state: &GameState,
    faction_id: &str,
    source_city_id: &str,
    target_city_id: &str,
    target_may_be_hostile: bool,
) -> Option<u32> {
    route_for_faction(
        state,
        faction_id,
        source_city_id,
        target_city_id,
        target_may_be_hostile,
    )
    .map(|(distance, _)| distance)
}

fn route_for_faction(
    state: &GameState,
    faction_id: &str,
    source_city_id: &str,
    target_city_id: &str,
    target_may_be_hostile: bool,
) -> Option<(u32, Vec<CityId>)> {
    if !state.cities.contains_key(source_city_id) || !state.cities.contains_key(target_city_id) {
        return None;
    }
    if source_city_id == target_city_id {
        return Some((0, vec![source_city_id.to_string()]));
    }

    let mut distances = BTreeMap::from([(source_city_id.to_string(), 0_u32)]);
    let mut visited = BTreeSet::new();
    let mut previous: BTreeMap<CityId, CityId> = BTreeMap::new();

    loop {
        let (current_id, current_distance) = distances
            .iter()
            .filter(|(city_id, _)| !visited.contains(city_id.as_str()))
            .min_by_key(|(city_id, distance)| (*distance, city_id.as_str()))
            .map(|(city_id, distance)| (city_id.clone(), *distance))?;
        if current_id == target_city_id {
            let mut city_ids = vec![current_id];
            while city_ids.last()?.as_str() != source_city_id {
                city_ids.push(previous.get(city_ids.last()?)?.clone());
            }
            city_ids.reverse();
            return Some((current_distance, city_ids));
        }
        visited.insert(current_id.clone());

        for road in state
            .roads
            .iter()
            .filter(|road| road.from == current_id || road.to == current_id)
        {
            let next_id = if road.from == current_id {
                road.to.as_str()
            } else {
                road.from.as_str()
            };
            if visited.contains(next_id) {
                continue;
            }
            if !(target_may_be_hostile && next_id == target_city_id)
                && !city_passable_for_faction(state, faction_id, next_id)
            {
                continue;
            }
            let Some(edge_distance) = direct_road_distance_li(state, &current_id, next_id) else {
                continue;
            };
            let next_distance = current_distance.saturating_add(edge_distance);
            if distances
                .get(next_id)
                .is_none_or(|distance| next_distance < *distance)
            {
                distances.insert(next_id.to_string(), next_distance);
                previous.insert(next_id.to_string(), current_id.clone());
            }
        }
    }
}

fn direct_road_distance_li(state: &GameState, from: &str, to: &str) -> Option<u32> {
    let from_city = state.cities.get(from)?;
    let to_city = state.cities.get(to)?;
    Some(map_distance_li(from_city.position, to_city.position))
}

fn city_passable_for_faction(state: &GameState, faction_id: &str, city_id: &str) -> bool {
    let Some(city) = state.cities.get(city_id) else {
        return false;
    };
    city.faction_id == faction_id
        || state
            .relation(faction_id, &city.faction_id)
            .is_some_and(|relation| relation.has_passage_right(faction_id, state.turn))
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CommandError {
    #[error("{0}")]
    Invalid(String),
}
