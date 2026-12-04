use shogun::game::*;

fn game() -> GameState {
    let mut state = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    for officer in state.officers.values_mut() {
        officer.city_id = None;
        officer.office_id = None;
    }
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.gold = 10_000;
    city.food = 10_000;
    city.materials = 10_000;
    city.commerce = 0;
    city.agriculture = 0;
    city.population = 10_000;
    city.level = 1;
    city.order = 60;
    city.facilities.clear();
    city.governor_id = None;
    for id in ["liu_bei", "guan_yu", "zhang_fei"] {
        let officer = state.officers.get_mut(id).unwrap();
        officer.city_id = Some("pingyuan".into());
        officer.faction_id = "liu_bei".into();
        officer.status = OfficerStatus::Active;
    }
    state
}

fn develop() -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("liu_bei".into()),
        kind: CommandKind::Develop {
            focus: DevelopmentFocus::Commerce,
        },
    }
}

fn enemy_army(state: &GameState, arrival_turn: u32) -> ArmyMovement {
    ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::from_total(1_000),
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 1_000,
        wounded_troops: TroopPool::default(),
        assignments: vec![],
        siege_started_turn: None,
        training: 50,
        distance_li: 500,
        departure_turn: state.turn,
        arrival_turn,
    }
}

#[test]
fn management_summary_reuses_economy_and_preserves_the_entire_state() {
    let state = game();
    let before = serde_json::to_value(&state).unwrap();
    for city in state.cities.values() {
        let summary = city_management_summary(&state, &city.id).unwrap();
        assert_eq!(summary.projection, city_monthly_projection(&state, city));
        assert_eq!(
            summary.available_resources,
            available_city_resources(&state, &city.id).unwrap()
        );
    }
    assert_eq!(before, serde_json::to_value(&state).unwrap());
    assert!(city_management_summary(&state, "missing").is_err());
}

#[test]
fn idle_staff_excludes_queued_actions_recruitment_foreign_and_inactive_officers() {
    let mut state = game();
    for (id, status, faction) in [
        ("cao_cao", OfficerStatus::Active, "cao_cao"),
        ("jian_yong", OfficerStatus::Wild, "liu_bei"),
        ("sun_qian", OfficerStatus::Dead, "liu_bei"),
    ] {
        let officer = state.officers.get_mut(id).unwrap();
        officer.city_id = Some("pingyuan".into());
        officer.status = status;
        officer.faction_id = faction.into();
    }
    let before = city_management_summary(&state, "pingyuan").unwrap();
    assert_eq!((before.local_officers, before.idle_officers), (3, 3));
    assert!(!before.command_queued);
    queue_player_command(&mut state, develop()).unwrap();
    state.officer_recruitments.push(OfficerRecruitmentTask {
        id: "test_recruitment".into(),
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "pingyuan".into(),
        recruiter_officer_id: "guan_yu".into(),
        target_officer_id: "jian_yong".into(),
        progress: 0,
        attempt_months: 0,
        started_turn: state.turn,
    });
    let summary = city_management_summary(&state, "pingyuan").unwrap();
    assert_eq!((summary.local_officers, summary.idle_officers), (3, 1));
    assert!(summary.command_queued);
    assert!(
        !summary
            .alerts
            .contains(&CityManagementAlert::NoLocalOfficers)
    );
}

#[test]
fn shortage_alerts_require_an_uncovered_loss_not_just_a_negative_balance() {
    let mut state = game();
    let projection = city_monthly_projection(&state, &state.cities["pingyuan"]);
    assert!(projection.net_gold < 0);
    assert!(projection.net_food < 0);
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.gold = -projection.net_gold;
    city.food = -projection.net_food;
    let covered = city_management_summary(&state, "pingyuan").unwrap();
    assert!(!covered.alerts.contains(&CityManagementAlert::GoldShortfall));
    assert!(!covered.alerts.contains(&CityManagementAlert::FoodShortfall));
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.gold -= 1;
    city.food -= 1;
    let uncovered = city_management_summary(&state, "pingyuan").unwrap();
    assert!(
        uncovered
            .alerts
            .contains(&CityManagementAlert::GoldShortfall)
    );
    assert!(
        uncovered
            .alerts
            .contains(&CityManagementAlert::FoodShortfall)
    );
}

#[test]
fn shortage_uses_command_and_diplomacy_reservations_without_crediting_receipts() {
    let mut state = game();
    queue_player_command(&mut state, develop()).unwrap();
    let available = available_city_resources(&state, "pingyuan").unwrap();
    assert!(available.gold < state.cities["pingyuan"].gold);
    let proposal = DiplomacyOrder {
        issuer_faction_id: "liu_bei".into(),
        target_faction_id: "cao_cao".into(),
        kind: DiplomacyActionKind::ResourceExchange,
        source_city_id: "pingyuan".into(),
        receive_city_id: "pingyuan".into(),
        offer: ResourceBundle {
            gold: available.gold,
            ..Default::default()
        },
        request: ResourceBundle {
            food: 20_000,
            ..Default::default()
        },
        submitted_turn: state.turn,
    };
    queue_player_diplomacy(&mut state, proposal).unwrap();
    let summary = city_management_summary(&state, "pingyuan").unwrap();
    assert_eq!(summary.available_resources.gold, 0);
    assert_eq!(summary.available_resources.food, available.food);
    assert!(summary.alerts.contains(&CityManagementAlert::GoldShortfall));
    assert_eq!(
        summary.projection,
        city_monthly_projection(&state, &state.cities["pingyuan"])
    );
}

#[test]
fn siege_and_incoming_armies_are_distinct_and_ignore_friendly_logistical_movements() {
    let mut state = game();
    let army = enemy_army(&state, state.turn + 2);
    let mut siege = army.clone();
    siege.arrival_turn = state.turn;
    siege.siege_started_turn = Some(state.turn);
    state.army_movements = vec![army.clone(), siege];
    for kind in [ArmyMovementKind::Transfer, ArmyMovementKind::Retreat] {
        let mut movement = army.clone();
        movement.kind = kind;
        state.army_movements.push(movement);
    }
    let mut friendly = army.clone();
    friendly.issuer_faction_id = "liu_bei".into();
    state.army_movements.push(friendly);
    let mut elsewhere = army;
    elsewhere.target_city_id = "xiapi".into();
    state.army_movements.push(elsewhere);
    let summary = city_management_summary(&state, "pingyuan").unwrap();
    assert_eq!(summary.besieging_armies, 1);
    assert_eq!(summary.incoming_armies, 1);
    assert_eq!(summary.next_enemy_arrival_months, Some(2));
    assert!(summary.alerts.contains(&CityManagementAlert::UnderSiege));
    assert!(summary.alerts.contains(&CityManagementAlert::IncomingArmy));
    let arrived = enemy_army(&state, state.turn.saturating_sub(1));
    state.army_movements = vec![arrived];
    let summary = city_management_summary(&state, "pingyuan").unwrap();
    assert_eq!(summary.besieging_armies, 0);
    assert_eq!(summary.next_enemy_arrival_months, Some(0));
    assert!(!summary.alerts.contains(&CityManagementAlert::UnderSiege));
}

#[test]
fn defense_reserve_counts_the_first_enemy_month_and_only_aid_that_arrives_in_time() {
    let mut state = game();
    let first = enemy_army(&state, state.turn + 1);
    let mut same_month = first.clone();
    same_month.troops = TroopPool::new(800, 0, 0);
    let later = enemy_army(&state, state.turn + 2);
    let relief = ArmyMovement {
        kind: ArmyMovementKind::Transfer,
        issuer_faction_id: "liu_bei".into(),
        troops: TroopPool::new(400, 0, 0),
        ..first.clone()
    };
    state.army_movements = vec![later, relief.clone(), first, same_month, relief];
    let reserve = city_defense_reserve(&state, "pingyuan").unwrap();
    assert_eq!(reserve.enemy_troops, 1_800);
    assert_eq!(reserve.timely_reinforcements, 400);
    assert_eq!(reserve.queued_timely_reinforcements, 0);
    assert_eq!(reserve.recommended_garrison, 1_400);

    let garrison = TroopPool::new(2_000, 100, 0);
    let mut assignments = [
        ExpeditionAssignment::commander("liu_bei".into(), TroopKind::Infantry, 500),
        ExpeditionAssignment::deputy("guan_yu".into(), TroopKind::Cavalry, 150),
        ExpeditionAssignment::deputy("zhang_fei".into(), TroopKind::Infantry, 200),
    ];
    reserve.limit_expedition(garrison, &mut assignments);
    assert_eq!(
        assignments.map(|assignment| assignment.troops),
        [500, 100, 100]
    );

    let mut commander = [ExpeditionAssignment::commander(
        "liu_bei".into(),
        TroopKind::Infantry,
        500,
    )];
    reserve.limit_expedition(TroopPool::new(1_400, 0, 0), &mut commander);
    assert_eq!(commander[0].troops, 0);
}

#[test]
fn defense_reserve_counts_same_month_friendly_expedition_in_resolution_order() {
    let mut state = game();
    state.turn = 10;
    state.diplomacy.clear();
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.troops = TroopPool::from_total(3_200);
    let city_name = city.name.clone();
    let officer = state.officers.get_mut("guan_yu").unwrap();
    officer.city_id = None;
    state.officers.get_mut("cao_cao").unwrap().status = OfficerStatus::Active;

    let troops = TroopPool::new(400, 150, 100);
    let enemy = ArmyMovement {
        departure_turn: state.turn - 1,
        ..enemy_army(&state, state.turn)
    };
    let friendly = ArmyMovement {
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "xiapi".into(),
        commander_id: "guan_yu".into(),
        officer_ids: vec!["guan_yu".into()],
        troops,
        food_supply: expedition_monthly_supply_for_troops(troops),
        ..enemy.clone()
    };
    state.army_movements = vec![friendly, enemy];

    for (friendly_first, timely) in [(true, 650), (false, 0)] {
        let reserve = city_defense_reserve(&state, "pingyuan").unwrap();
        assert_eq!(reserve.enemy_troops, 1_000);
        assert_eq!(reserve.timely_reinforcements, timely);
        assert_eq!(reserve.queued_timely_reinforcements, 0);
        assert_eq!(reserve.recommended_garrison, 1_000 - timely);

        let mut settled = state.clone();
        let report = resolve_command_batch(&mut settled, Vec::new());
        let arrival = report
            .entries
            .iter()
            .position(|entry| {
                entry
                    .message
                    .starts_with(&format!("出征队进入 {city_name}"))
            })
            .unwrap();
        let battle = report
            .entries
            .iter()
            .position(|entry| entry.message.contains(&format!("围攻 {city_name}：")))
            .unwrap();
        assert_eq!(arrival < battle, friendly_first);
        state.army_movements.swap(0, 1);
    }
}

#[test]
fn defense_reserve_counts_friendly_expedition_only_with_food_through_arrival() {
    let mut state = game();
    state.turn = 10;
    state.diplomacy.clear();
    state.cities.get_mut("xiapi").unwrap().faction_id = "liu_bei".into();
    state.officers.get_mut("guan_yu").unwrap().city_id = None;

    let arrival_turn = state.turn + 2;
    let enemy = enemy_army(&state, arrival_turn + 1);
    let troops = TroopPool::from_total(650);
    let required_food = 2 * expedition_monthly_supply_for_troops(troops);
    let friendly = ArmyMovement {
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "xiapi".into(),
        commander_id: "guan_yu".into(),
        officer_ids: vec!["guan_yu".into()],
        troops,
        arrival_turn,
        ..enemy.clone()
    };
    state.army_movements = vec![enemy, friendly];

    for (food, timely, destination) in [
        (required_food, 650, "pingyuan"),
        (required_food - 1, 0, "xiapi"),
    ] {
        state.army_movements[1].food_supply = food;
        let reserve = city_defense_reserve(&state, "pingyuan").unwrap();
        assert_eq!(reserve.timely_reinforcements, timely);
        assert_eq!(reserve.recommended_garrison, 1_000 - timely);

        let mut settled = state.clone();
        for _ in settled.turn..=arrival_turn {
            resolve_command_batch(&mut settled, Vec::new());
        }
        assert_eq!(
            settled.officers["guan_yu"].city_id.as_deref(),
            Some(destination)
        );
    }
}

#[test]
fn reinforcement_options_consider_queued_marches_and_same_month_combat_order() {
    use std::cmp::Ordering;

    let mut state = game();
    let target = state.cities.get_mut("pingyuan").unwrap();
    target.troops = TroopPool::from_total(400);
    let position = target.position;
    for (city_id, officer_id, troops) in
        [("xuchang", "guan_yu", 1_501), ("xiapi", "zhang_fei", 1_000)]
    {
        let city = state.cities.get_mut(city_id).unwrap();
        city.faction_id = "liu_bei".into();
        city.position = position;
        city.governor_id = None;
        city.troops = TroopPool::from_total(troops);
        state.officers.get_mut(officer_id).unwrap().city_id = Some(city_id.into());
    }
    state.roads = ["xuchang", "xiapi"]
        .map(|id| Road {
            from: id.into(),
            to: "pingyuan".into(),
        })
        .to_vec();
    let mut threat = enemy_army(&state, state.turn + 2);
    threat.source_city_id = "jianye".into();
    state.army_movements.push(threat);

    let options = city_reinforcement_options(&state, "pingyuan");
    assert_eq!(options.len(), 2);
    let first = &options[0];
    assert_eq!(first.source_city_id, "xuchang");
    assert_eq!(first.officer_id, "guan_yu");
    assert_eq!(first.troops.total(), 600);
    assert_eq!(first.remaining_garrison, 901);
    assert_eq!(first.timing, Some(Ordering::Less));
    assert_eq!(options[1].troops.total(), 500);
    let relief = Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: first.source_city_id.clone(),
        officer_id: Some(first.officer_id.clone()),
        kind: CommandKind::Transfer {
            target_city_id: "pingyuan".into(),
            troops: first.troops,
            officer_ids: Vec::new(),
            resources: ResourceBundle::default(),
            stock: StockCargo::default(),
        },
    };
    queue_player_command(&mut state, relief).unwrap();
    assert!(city_reinforcement_options(&state, "pingyuan").is_empty());
    let reserve = city_defense_reserve(&state, "pingyuan").unwrap();
    assert_eq!(reserve.queued_timely_reinforcements, 600);
    assert_eq!(reserve.recommended_garrison, 400);

    state.army_movements[0].arrival_turn = first.march.arrival_turn;
    let options = city_reinforcement_options(&state, "pingyuan");
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].source_city_id, "xiapi");
    assert_eq!(options[0].timing, Some(Ordering::Equal));
    assert_eq!(options[0].remaining_garrison, 500);
    let reserve = city_defense_reserve(&state, "pingyuan").unwrap();
    assert_eq!(reserve.queued_timely_reinforcements, 0);
    assert_eq!(reserve.recommended_garrison, 1_000);
}

#[test]
fn garrison_planning_counts_orders_and_movements_before_an_enemy_is_spotted() {
    let mut state = game();
    let target = state.cities.get_mut("pingyuan").unwrap();
    target.troops = TroopPool::from_total(400);
    let position = target.position;
    for (city_id, officer_id) in [("xuchang", "guan_yu"), ("xiapi", "zhang_fei")] {
        let city = state.cities.get_mut(city_id).unwrap();
        city.faction_id = "liu_bei".into();
        city.position = position;
        city.governor_id = None;
        city.troops = TroopPool::from_total(1_200);
        state.officers.get_mut(officer_id).unwrap().city_id = Some(city_id.into());
    }
    state.roads = ["xuchang", "xiapi"]
        .map(|id| Road {
            from: id.into(),
            to: "pingyuan".into(),
        })
        .to_vec();

    assert!(city_reinforcement_options(&state, "pingyuan").is_empty());
    let options = city_garrison_options(&state, "pingyuan", 1_300);
    assert_eq!(options.len(), 2);
    let first = &options[0];
    assert_eq!(first.troops.total(), 600);
    assert_eq!(first.remaining_garrison, 600);
    assert_eq!(first.remaining_officers, 0);
    assert!(!first.source_borders_other_faction);
    assert_eq!(first.timing, None);
    state.roads.push(Road {
        from: first.source_city_id.clone(),
        to: "ye".into(),
    });
    assert!(city_garrison_options(&state, "pingyuan", 1_300)[0].source_borders_other_faction);
    let command = Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: first.source_city_id.clone(),
        officer_id: Some(first.officer_id.clone()),
        kind: CommandKind::Transfer {
            target_city_id: "pingyuan".into(),
            troops: first.troops,
            officer_ids: Vec::new(),
            resources: ResourceBundle::default(),
            stock: StockCargo::default(),
        },
    };
    queue_player_command(&mut state, command.clone()).unwrap();
    let options = city_garrison_options(&state, "pingyuan", 1_300);
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].troops.total(), 300);
    assert!(city_garrison_options(&state, "pingyuan", 1_000).is_empty());

    let arrival_turn = first.march.arrival_turn;
    resolve_command_batch(&mut state, vec![command]);
    assert!(state.pending_commands.is_empty());
    assert_eq!(state.army_movements[0].arrival_turn, arrival_turn);
    assert!(city_garrison_options(&state, "pingyuan", 1_000).is_empty());
    for _ in state.turn..=arrival_turn {
        resolve_command_batch(&mut state, Vec::new());
    }
    assert_eq!(state.cities["pingyuan"].troops.total(), 1_000);
    assert_eq!(
        state.officers[&first.officer_id].city_id.as_deref(),
        Some("pingyuan")
    );
}

#[test]
fn low_order_threshold_and_absent_officers_are_explicit() {
    let mut state = game();
    state.cities.get_mut("pingyuan").unwrap().order = 45;
    assert!(
        !city_management_summary(&state, "pingyuan")
            .unwrap()
            .alerts
            .contains(&CityManagementAlert::LowOrder)
    );
    state.cities.get_mut("pingyuan").unwrap().order = 44;
    for officer in state.officers.values_mut() {
        officer.city_id = None;
    }
    let summary = city_management_summary(&state, "pingyuan").unwrap();
    assert!(summary.alerts.contains(&CityManagementAlert::LowOrder));
    assert!(
        summary
            .alerts
            .contains(&CityManagementAlert::NoLocalOfficers)
    );
    assert_eq!((summary.local_officers, summary.idle_officers), (0, 0));
    assert!(!summary.command_queued);
}

#[test]
fn rear_development_skips_frontlines_threats_and_committed_gold() {
    let mut state = game();
    state.roads.clear();
    let draft = rear_development_orders(&state);
    assert_eq!(draft.len(), 1);
    assert_eq!(draft[0].city_id, "pingyuan");
    assert_eq!(
        draft[0].kind,
        CommandKind::Develop {
            focus: DevelopmentFocus::Commerce,
        }
    );

    state.cities.get_mut("xuchang").unwrap().faction_id = "cao_cao".into();
    state.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(state.turn + 5);
    state.roads.push(Road {
        from: "xuchang".into(),
        to: "pingyuan".into(),
    });
    assert!(rear_development_orders(&state).is_empty());
    assert_eq!(queue_rear_development_orders(&mut state, &draft), 0);
    state.roads.clear();
    state.relation_mut("liu_bei", "cao_cao").truce_until_turn = None;

    state
        .army_movements
        .push(enemy_army(&state, state.turn + 1));
    assert!(rear_development_orders(&state).is_empty());
    state.army_movements[0].siege_started_turn = Some(state.turn);
    assert!(rear_development_orders(&state).is_empty());
    state.army_movements.clear();

    let offered_gold = state.cities["pingyuan"].gold - 79;
    let order = DiplomacyOrder {
        kind: DiplomacyActionKind::ResourceExchange,
        issuer_faction_id: "liu_bei".into(),
        target_faction_id: "cao_cao".into(),
        source_city_id: "pingyuan".into(),
        receive_city_id: "pingyuan".into(),
        offer: ResourceBundle {
            gold: offered_gold,
            ..Default::default()
        },
        request: ResourceBundle {
            food: 100,
            ..Default::default()
        },
        submitted_turn: state.turn,
    };
    queue_player_diplomacy(&mut state, order).unwrap();
    assert_eq!(
        available_city_resources(&state, "pingyuan").unwrap().gold,
        79
    );
    assert!(rear_development_orders(&state).is_empty());
    assert_eq!(queue_rear_development_orders(&mut state, &draft), 0);
}

#[test]
fn rear_development_can_queue_a_subset_and_discards_stale_orders() {
    let mut state = game();
    state.roads.clear();
    let mut other = state.cities["pingyuan"].clone();
    other.id = "xuchang".into();
    other.order = 45;
    state.cities.insert(other.id.clone(), other);
    state.officers.get_mut("zhang_fei").unwrap().city_id = Some("xuchang".into());
    let original = state.clone();
    let draft = rear_development_orders(&state);
    assert_eq!(state, original);
    assert_eq!(draft.len(), 2);
    assert_eq!(draft[1].city_id, "xuchang");
    assert_eq!(
        draft[1].kind,
        CommandKind::Develop {
            focus: DevelopmentFocus::Order,
        }
    );
    let available = available_city_resources(&state, "xuchang").unwrap().gold;
    assert_eq!(queue_rear_development_orders(&mut state, &draft[1..]), 1);
    assert_eq!(state.pending_commands, draft[1..]);
    assert_eq!(
        available_city_resources(&state, "xuchang").unwrap().gold,
        available - 80
    );
    assert_eq!(queue_rear_development_orders(&mut state, &draft[1..]), 0);
    assert_eq!(
        withdraw_player_command(&mut state, "xuchang"),
        Some(draft[1].clone())
    );
    assert_eq!(
        available_city_resources(&state, "xuchang").unwrap().gold,
        available
    );
}
