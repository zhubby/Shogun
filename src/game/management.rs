//! City management forecasts and development planning. Forecasts use the current city, while
//! spendable stocks also subtract queued commands and diplomatic commitments.

use super::{
    ArmyMovementKind, City, CityId, CityMonthlyProjection, Command, CommandError, CommandKind,
    DevelopmentFocus, ExpeditionAssignment, GameState, GameStatus, MarchForecast, OfficerId,
    ResourceBundle, TroopPool, available_city_resources, city_monthly_projection,
    command_resource_cost, expedition_monthly_supply_for_troops, expedition_target_block,
    march_forecast_for_faction, queue_player_command, validate_command_for_state,
};
use std::cmp::{Ordering, Reverse};
use std::collections::BTreeSet;

/// Suggests one economic development order per eligible rear city.
pub fn rear_development_orders(state: &GameState) -> Vec<Command> {
    if state.status != GameStatus::Running {
        return Vec::new();
    }
    let busy = state.pending_officer_ids();
    state
        .cities_for_faction(&state.player_faction_id)
        .into_iter()
        .filter_map(|city| {
            let focus = if city.order < 60 {
                DevelopmentFocus::Order
            } else if city.commerce < 999 {
                DevelopmentFocus::Commerce
            } else if city.agriculture < 999 {
                DevelopmentFocus::Agriculture
            } else {
                return None;
            };
            let officer = state
                .officers_in_city(&city.id)
                .into_iter()
                .filter(|officer| {
                    officer.faction_id == city.faction_id && !busy.contains(officer.id.as_str())
                })
                .max_by_key(|officer| {
                    let stats = officer.effective_stats();
                    match focus {
                        DevelopmentFocus::Order => stats.charm,
                        _ => stats.politics,
                    }
                })?;
            let command = Command {
                issuer_faction_id: city.faction_id.clone(),
                city_id: city.id.clone(),
                officer_id: Some(officer.id.clone()),
                kind: CommandKind::Develop { focus },
            };
            (eligible_rear_development(state, &command)
                && validate_command_for_state(state, &command).is_ok())
            .then_some(command)
        })
        .collect()
}

/// Queues the selected orders that still meet the eligibility and command rules.
pub fn queue_rear_development_orders(state: &mut GameState, commands: &[Command]) -> usize {
    if state.status != GameStatus::Running {
        return 0;
    }
    let mut queued = 0;
    for command in commands {
        if eligible_rear_development(state, command)
            && queue_player_command(state, command.clone()).is_ok()
        {
            queued += 1;
        }
    }
    queued
}

fn eligible_rear_development(state: &GameState, command: &Command) -> bool {
    let (Some(city), CommandKind::Develop { focus }) =
        (state.cities.get(&command.city_id), &command.kind)
    else {
        return false;
    };
    let at_limit = match focus {
        DevelopmentFocus::Agriculture => city.agriculture >= 999,
        DevelopmentFocus::Commerce => city.commerce >= 999,
        DevelopmentFocus::Defense => city.defense >= 999,
        DevelopmentFocus::Order => city.order >= 100,
    };
    if at_limit
        || city.faction_id != state.player_faction_id
        || command.issuer_faction_id != city.faction_id
        || state
            .player_pending_commands()
            .any(|pending| pending.city_id == city.id)
        || borders_other_faction(state, city)
    {
        return false;
    }
    let threat = city_defense_forecast(state, city);
    if threat.first_contact_turn.is_some() {
        return false;
    }
    let (Ok(available), Ok(cost)) = (
        available_city_resources(state, &city.id),
        command_resource_cost(state, command),
    ) else {
        return false;
    };
    let gold = available.gold - cost.gold;
    gold >= 0 && gold.saturating_add(city_monthly_projection(state, city).net_gold) >= 0
}

fn borders_other_faction(state: &GameState, city: &City) -> bool {
    state.roads.iter().any(|road| {
        let neighbor = if road.from == city.id {
            &road.to
        } else if road.to == city.id {
            &road.from
        } else {
            return false;
        };
        state
            .cities
            .get(neighbor)
            .is_some_and(|target| target.faction_id != city.faction_id)
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MovingForce {
    pub(crate) armies: usize,
    pub(crate) troops: u64,
}

impl MovingForce {
    fn add(&mut self, troops: super::TroopPool) {
        self.armies += 1;
        self.troops +=
            u64::from(troops.infantry) + u64::from(troops.cavalry) + u64::from(troops.archers);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CityDefenseForecast {
    pub(crate) besieging: MovingForce,
    pub(crate) incoming: MovingForce,
    pub(crate) next_enemy_turn: Option<u32>,
    pub(crate) first_contact_turn: Option<u32>,
    first_contact_month: MovingForce,
    pub(crate) next_reinforcement_turn: Option<u32>,
    pub(crate) reinforcements_before_contact: MovingForce,
    pub(crate) reinforcements_after_contact_that_month: MovingForce,
    pub(crate) reinforcements_in_later_months: MovingForce,
}

/// A snapshot of current marches, comparing their scheduled dates and resolution order.
pub(crate) fn city_defense_forecast(state: &GameState, city: &City) -> CityDefenseForecast {
    let mut forecast = CityDefenseForecast::default();
    let mut first_contact = None;
    let mut reinforcements = Vec::new();
    for (index, movement) in state.army_movements.iter().enumerate() {
        if movement.target_city_id != city.id || movement.troops.is_empty() {
            continue;
        }
        let first_food_turn = state.turn.max(movement.departure_turn.saturating_add(1));
        let turn = if movement.kind == ArmyMovementKind::Transfer {
            movement.arrival_turn.max(state.turn)
        } else {
            movement.arrival_turn.max(first_food_turn)
        };
        let schedule = (turn, index);
        match movement.kind {
            ArmyMovementKind::Expedition if movement.issuer_faction_id != city.faction_id => {
                if state
                    .relation(&movement.issuer_faction_id, &city.faction_id)
                    .is_some_and(|relation| relation.has_active_truce(state.turn))
                {
                    continue;
                }
                if movement.siege_started_turn.is_some() {
                    forecast.besieging.add(movement.troops);
                } else {
                    forecast.incoming.add(movement.troops);
                    forecast.next_enemy_turn = Some(
                        forecast
                            .next_enemy_turn
                            .map_or(turn, |previous| previous.min(turn)),
                    );
                }
                if first_contact.is_none_or(|(previous_turn, _)| turn < previous_turn) {
                    forecast.first_contact_month = MovingForce::default();
                    first_contact = Some(schedule);
                }
                if first_contact.is_some_and(|(contact_turn, _)| contact_turn == turn) {
                    forecast.first_contact_month.add(movement.troops);
                }
            }
            _ if movement.issuer_faction_id == city.faction_id
                && !movement.stock_delivery_waiting =>
            {
                if movement.kind == ArmyMovementKind::Expedition {
                    // An expedition still pays for its arrival month when it enters a friendly city.
                    let months = u64::from(turn - first_food_turn) + 1;
                    let monthly = u64::from(expedition_monthly_supply_for_troops(movement.troops));
                    if u64::from(movement.food_supply) < months * monthly {
                        continue;
                    }
                }
                reinforcements.push((schedule, movement.troops));
                forecast.next_reinforcement_turn = Some(
                    forecast
                        .next_reinforcement_turn
                        .map_or(turn, |previous| previous.min(turn)),
                );
            }
            _ => {}
        }
    }
    forecast.first_contact_turn = first_contact.map(|(turn, _)| turn);
    for (schedule, troops) in reinforcements {
        let force = match first_contact {
            Some(contact) if schedule.0 > contact.0 => &mut forecast.reinforcements_in_later_months,
            Some(contact) if schedule > contact => {
                &mut forecast.reinforcements_after_contact_that_month
            }
            _ => &mut forecast.reinforcements_before_contact,
        };
        force.add(troops);
    }
    forecast
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CityDefenseReserve {
    pub enemy_troops: u64,
    pub timely_reinforcements: u64,
    pub queued_timely_reinforcements: u64,
    pub recommended_garrison: u64,
}

/// A planning guideline based on the known forces in the earliest combat month.
pub fn city_defense_reserve(state: &GameState, city_id: &str) -> Option<CityDefenseReserve> {
    let city = state.cities.get(city_id)?;
    let forecast = city_defense_forecast(state, city);
    let contact_turn = forecast.first_contact_turn?;
    let enemy_troops = forecast.first_contact_month.troops;
    let queued_timely_reinforcements = queued_aid_before_contact(state, city, contact_turn);
    let timely_reinforcements =
        forecast.reinforcements_before_contact.troops + queued_timely_reinforcements;
    Some(CityDefenseReserve {
        enemy_troops,
        timely_reinforcements,
        queued_timely_reinforcements,
        recommended_garrison: enemy_troops.saturating_sub(timely_reinforcements),
    })
}

fn queued_aid_before_contact(state: &GameState, target: &City, contact_turn: u32) -> u64 {
    // New transfers enter the queue behind known hostiles for that same month.
    queued_aid(state, target, |arrival_turn| arrival_turn < contact_turn)
}

fn queued_aid(state: &GameState, target: &City, include_arrival: impl Fn(u32) -> bool) -> u64 {
    state
        .pending_commands
        .iter()
        .filter_map(|command| {
            let CommandKind::Transfer {
                target_city_id,
                troops,
                ..
            } = &command.kind
            else {
                return None;
            };
            if target_city_id != &target.id
                || command.issuer_faction_id != target.faction_id
                || troops.is_empty()
                || validate_command_for_state(state, command).is_err()
            {
                return None;
            }
            let march = march_forecast_for_faction(
                state,
                &target.faction_id,
                &command.city_id,
                &target.id,
                false,
            )?;
            include_arrival(march.arrival_turn).then_some(u64::from(troops.total()))
        })
        .sum()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CityReinforcementOption {
    pub source_city_id: CityId,
    pub officer_id: OfficerId,
    pub troops: TroopPool,
    pub remaining_garrison: u32,
    pub remaining_officers: usize,
    pub source_borders_other_faction: bool,
    pub march: MarchForecast,
    pub timing: Option<Ordering>,
}

/// Suggest dispatches to a threatened player city using ordinary transfer orders.
pub fn city_reinforcement_options(
    state: &GameState,
    target_id: &str,
) -> Vec<CityReinforcementOption> {
    reinforcement_options(state, target_id, None)
}

/// Plan transfers to build up a chosen garrison, including before enemies are spotted.
pub fn city_garrison_options(
    state: &GameState,
    target_id: &str,
    desired_garrison: u32,
) -> Vec<CityReinforcementOption> {
    reinforcement_options(state, target_id, Some(desired_garrison))
}

fn reinforcement_options(
    state: &GameState,
    target_id: &str,
    desired_garrison: Option<u32>,
) -> Vec<CityReinforcementOption> {
    let faction_id = &state.player_faction_id;
    let Some(target) = state
        .cities
        .get(target_id)
        .filter(|city| state.status == GameStatus::Running && &city.faction_id == faction_id)
    else {
        return Vec::new();
    };
    let forecast = city_defense_forecast(state, target);
    let (goal, expected_aid) = match (desired_garrison, forecast.first_contact_turn) {
        (Some(goal), _) => (
            u64::from(goal),
            forecast.reinforcements_before_contact.troops
                + forecast.reinforcements_after_contact_that_month.troops
                + forecast.reinforcements_in_later_months.troops
                + queued_aid(state, target, |_| true),
        ),
        (None, Some(contact_turn)) => (
            forecast.first_contact_month.troops,
            forecast.reinforcements_before_contact.troops
                + queued_aid_before_contact(state, target, contact_turn),
        ),
        (None, None) => return Vec::new(),
    };
    let departing = state
        .player_pending_commands()
        .find(|command| command.city_id == target_id)
        .map_or(0, |command| match &command.kind {
            CommandKind::Transfer { troops, .. } => u64::from(troops.total()),
            CommandKind::Expedition { assignments, .. } => assignments
                .iter()
                .map(|assignment| u64::from(assignment.troops))
                .sum(),
            _ => 0,
        });
    let garrison = u64::from(target.troops.total()).saturating_sub(departing);
    let missing = goal.saturating_sub(garrison).saturating_sub(expected_aid);
    if missing == 0 {
        return Vec::new();
    }

    let busy_cities = state.pending_city_ids();
    let busy_officers = state.pending_officer_ids();
    let ruler = state
        .factions
        .get(faction_id)
        .map(|faction| &faction.ruler_id);
    let mut options: Vec<_> = state
        .cities_for_faction(faction_id)
        .into_iter()
        .filter_map(|source| {
            let available = source.troops.total() / 2;
            if source.id == target_id
                || available == 0
                || busy_cities.contains(source.id.as_str())
                || city_defense_forecast(state, source)
                    .first_contact_turn
                    .is_some()
            {
                return None;
            }
            let local_officers: Vec<_> = state
                .officers_in_city(&source.id)
                .into_iter()
                .filter(|officer| &officer.faction_id == faction_id)
                .collect();
            let officer = local_officers
                .iter()
                .filter(|officer| {
                    !busy_officers.contains(officer.id.as_str())
                        && source.governor_id.as_ref() != Some(&officer.id)
                        && ruler != Some(&officer.id)
                })
                .max_by_key(|officer| officer.effective_stats().leadership)?;
            let march =
                march_forecast_for_faction(state, faction_id, &source.id, target_id, false)?;
            let troops = source
                .troops
                .loss_pool(missing.min(u64::from(available)) as u32);
            let command = Command {
                issuer_faction_id: faction_id.clone(),
                city_id: source.id.clone(),
                officer_id: Some(officer.id.clone()),
                kind: CommandKind::Transfer {
                    target_city_id: target.id.clone(),
                    troops,
                    officer_ids: Vec::new(),
                    resources: ResourceBundle::default(),
                    stock: Default::default(),
                },
            };
            validate_command_for_state(state, &command).ok()?;
            Some(CityReinforcementOption {
                source_city_id: source.id.clone(),
                officer_id: officer.id.clone(),
                troops,
                remaining_garrison: source.troops.total() - troops.total(),
                remaining_officers: local_officers.len() - 1,
                source_borders_other_faction: borders_other_faction(state, source),
                timing: forecast
                    .first_contact_turn
                    .map(|contact_turn| march.arrival_turn.cmp(&contact_turn)),
                march,
            })
        })
        .collect();
    options.sort_by(|a, b| {
        (
            a.march.arrival_turn,
            Reverse(a.troops.total()),
            &a.source_city_id,
        )
            .cmp(&(
                b.march.arrival_turn,
                Reverse(b.troops.total()),
                &b.source_city_id,
            ))
    });
    options
}

impl CityDefenseReserve {
    /// Keep the selected commander and deputies in order, reducing later assignments first.
    pub fn limit_expedition(self, garrison: TroopPool, assignments: &mut [ExpeditionAssignment]) {
        let mut budget =
            u64::from(garrison.total()).saturating_sub(self.recommended_garrison) as u32;
        let mut available = garrison;
        for assignment in assignments {
            let stationed = available.get(assignment.troop_kind);
            assignment.troops = assignment.troops.min(budget).min(stationed);
            available.set(assignment.troop_kind, stationed - assignment.troops);
            budget -= assignment.troops;
        }
    }
}

/// Foreign cities a neighboring road reaches without a diplomatic or siege block.
pub(crate) fn adjacent_expedition_targets<'a>(state: &'a GameState, city: &City) -> Vec<&'a City> {
    let adjacent: BTreeSet<_> = state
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
        .collect();
    let mut targets: Vec<_> = adjacent
        .into_iter()
        .filter_map(|id| state.cities.get(id))
        .filter(|target| {
            target.faction_id != city.faction_id
                && expedition_target_block(state, &city.faction_id, target).is_none()
        })
        .collect();
    targets.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    targets
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CityManagementAlert {
    UnderSiege,
    GoldShortfall,
    FoodShortfall,
    MaterialsShortfall,
    IncomingArmy,
    LowOrder,
    NoLocalOfficers,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CityManagementSummary {
    pub projection: CityMonthlyProjection,
    pub available_resources: ResourceBundle,
    /// Active officers of the city's owner physically stationed here.
    pub local_officers: usize,
    /// Local officers without a queued action or ongoing recruitment assignment.
    /// This does not guarantee eligibility for every command.
    pub idle_officers: usize,
    pub command_queued: bool,
    pub besieging_armies: usize,
    pub incoming_armies: usize,
    pub next_enemy_arrival_months: Option<u32>,
    pub alerts: Vec<CityManagementAlert>,
}

pub fn city_management_summary(
    state: &GameState,
    city_id: &str,
) -> Result<CityManagementSummary, CommandError> {
    let city = state
        .cities
        .get(city_id)
        .ok_or_else(|| CommandError::Invalid("城池不存在".into()))?;
    let available_resources = available_city_resources(state, city_id)?;
    let projection = city_monthly_projection(state, city);
    let busy = state.pending_officer_ids();
    let local: Vec<_> = state
        .officers_in_city(city_id)
        .into_iter()
        .filter(|officer| officer.faction_id == city.faction_id)
        .collect();
    let idle_officers = local
        .iter()
        .filter(|officer| !busy.contains(officer.id.as_str()))
        .count();
    let mut besieging_armies = 0;
    let mut incoming_armies = 0;
    let mut next_enemy_arrival_months: Option<u32> = None;
    for movement in state.army_movements.iter().filter(|movement| {
        movement.kind == ArmyMovementKind::Expedition
            && movement.target_city_id == city_id
            && movement.issuer_faction_id != city.faction_id
    }) {
        // Match the established siege restriction: arrival alone is not a blockade.
        if movement.siege_started_turn.is_some() {
            besieging_armies += 1;
        } else {
            incoming_armies += 1;
            let months = movement.arrival_turn.saturating_sub(state.turn);
            next_enemy_arrival_months =
                Some(next_enemy_arrival_months.map_or(months, |previous| previous.min(months)));
        }
    }

    let mut alerts = Vec::new();
    if besieging_armies > 0 {
        alerts.push(CityManagementAlert::UnderSiege);
    }
    for (stock, net, alert) in [
        (
            available_resources.gold,
            projection.net_gold,
            CityManagementAlert::GoldShortfall,
        ),
        (
            available_resources.food,
            projection.net_food,
            CityManagementAlert::FoodShortfall,
        ),
        (
            available_resources.materials,
            projection.net_materials,
            CityManagementAlert::MaterialsShortfall,
        ),
    ] {
        if stock.saturating_add(net) < 0 {
            alerts.push(alert);
        }
    }
    if incoming_armies > 0 {
        alerts.push(CityManagementAlert::IncomingArmy);
    }
    // Below 45, public order makes the natural population-growth term negative.
    if city.order < 45 {
        alerts.push(CityManagementAlert::LowOrder);
    }
    if local.is_empty() {
        alerts.push(CityManagementAlert::NoLocalOfficers);
    }
    Ok(CityManagementSummary {
        projection,
        available_resources,
        local_officers: local.len(),
        idle_officers,
        command_queued: state.pending_commands.iter().any(|command| {
            command.city_id == city_id && command.issuer_faction_id == city.faction_id
        }),
        besieging_armies,
        incoming_armies,
        next_enemy_arrival_months,
        alerts,
    })
}
