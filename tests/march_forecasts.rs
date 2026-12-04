use shogun::game::*;

fn game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    game.turn = 10;
    game.year = 200;
    game.month = 11;
    game.diplomacy.clear();
    for (id, faction, x) in [
        ("pingyuan", "liu_bei", 0.0),
        ("xiapi", "cao_cao", 200.0),
        ("xuchang", "liu_bei", 400.0),
        ("jianye", "sun_quan", 600.0),
    ] {
        let city = game.cities.get_mut(id).unwrap();
        city.faction_id = faction.into();
        city.position = MapPosition { x, y: 0.0 };
        city.gold = 20_000;
        city.food = 20_000;
        city.troops = TroopPool::new(6000, 0, 0);
        city.wounded_troops = TroopPool::default();
        city.facilities.clear();
        city.governor_id = None;
    }
    let officer = game.officers.get_mut("liu_bei").unwrap();
    officer.city_id = Some("pingyuan".into());
    officer.status = OfficerStatus::Active;
    officer.office_id = None;
    game.roads = vec![
        Road {
            from: "pingyuan".into(),
            to: "xiapi".into(),
        },
        Road {
            from: "xiapi".into(),
            to: "xuchang".into(),
        },
        Road {
            from: "xuchang".into(),
            to: "jianye".into(),
        },
    ];
    game.relation_mut("liu_bei", "cao_cao")
        .passage_rights
        .insert("liu_bei".into(), 30);
    game
}

fn transfer() -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("liu_bei".into()),
        kind: CommandKind::Transfer {
            stock: StockCargo::default(),
            target_city_id: "xuchang".into(),
            troops: TroopPool::default(),
            officer_ids: Vec::new(),
            resources: ResourceBundle {
                gold: 17,
                food: 23,
                materials: 7,
            },
        },
    }
}

fn expedition(food_supply: u32) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("liu_bei".into()),
        kind: CommandKind::Expedition {
            target_city_id: "jianye".into(),
            assignments: vec![ExpeditionAssignment::commander(
                "liu_bei".into(),
                TroopKind::Infantry,
                1000,
            )],
            food_supply,
        },
    }
}

#[test]
fn march_forecast_lists_real_passage_route_and_rolls_calendar_into_next_year() {
    let game = game();
    let before = game.clone();
    let forecast =
        march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap();
    assert_eq!(forecast.city_ids, ["pingyuan", "xiapi", "xuchang"]);
    assert_eq!(forecast.distance_li, 1600);
    assert_eq!(forecast.travel_months, 3);
    assert_eq!(
        (
            forecast.arrival_year,
            forecast.arrival_month,
            forecast.arrival_turn
        ),
        (201, 2, 13)
    );
    assert_eq!(
        route_distance_li_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false),
        Some(forecast.distance_li)
    );
    assert_eq!(game, before);
}

#[test]
fn passage_is_directional_and_expires_without_leaking_a_route_forecast() {
    let mut game = game();
    for case in 0..3 {
        let turn = game.turn;
        let relation = game.relation_mut("liu_bei", "cao_cao");
        relation.passage_rights.clear();
        match case {
            0 => {
                relation.passage_rights.insert("cao_cao".into(), turn + 5);
            }
            1 => {
                relation.passage_rights.insert("liu_bei".into(), turn - 1);
            }
            _ => {}
        }
        assert!(
            march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).is_none()
        );
        assert!(
            route_distance_li_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).is_none()
        );
    }
    let turn = game.turn;
    game.relation_mut("liu_bei", "cao_cao")
        .passage_rights
        .insert("liu_bei".into(), turn);
    assert!(march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).is_some());
}

#[test]
fn hostile_destination_does_not_allow_crossing_unapproved_intermediate_cities() {
    let mut game = game();
    assert!(march_forecast_for_faction(&game, "liu_bei", "pingyuan", "jianye", true).is_some());
    assert!(march_forecast_for_faction(&game, "liu_bei", "pingyuan", "jianye", false).is_none());
    game.relation_mut("liu_bei", "cao_cao")
        .passage_rights
        .clear();
    assert!(march_forecast_for_faction(&game, "liu_bei", "pingyuan", "jianye", true).is_none());
    assert!(march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xiapi", true).is_some());
}

#[test]
fn route_forecast_chooses_the_shortest_passable_path_independent_of_road_order() {
    let mut game = game();
    let alternate = game.cities.get_mut("ye").unwrap();
    alternate.faction_id = "liu_bei".into();
    alternate.position = MapPosition { x: 200.0, y: 50.0 };
    game.roads.extend([
        Road {
            from: "pingyuan".into(),
            to: "ye".into(),
        },
        Road {
            from: "ye".into(),
            to: "xuchang".into(),
        },
    ]);
    let short = march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap();
    assert_eq!(short.city_ids, ["pingyuan", "xiapi", "xuchang"]);
    game.roads.reverse();
    assert_eq!(
        march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap(),
        short
    );
    game.relation_mut("liu_bei", "cao_cao")
        .passage_rights
        .clear();
    let detour =
        march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap();
    assert_eq!(detour.city_ids, ["pingyuan", "ye", "xuchang"]);
    assert!(detour.distance_li > short.distance_li);
}

#[test]
fn self_and_missing_march_targets_have_no_arrival_forecast() {
    let game = game();
    for (from, to) in [
        ("pingyuan", "pingyuan"),
        ("missing", "xuchang"),
        ("pingyuan", "missing"),
    ] {
        assert!(march_forecast_for_faction(&game, "liu_bei", from, to, false).is_none());
    }
    assert_eq!(
        route_distance_li_for_faction(&game, "liu_bei", "pingyuan", "pingyuan", false),
        Some(0)
    );
}

#[test]
fn transfer_arrives_in_the_exact_forecast_months_resolution() {
    let mut game = game();
    let forecast =
        march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap();
    queue_player_command(&mut game, transfer()).unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    assert_eq!(game.army_movements[0].arrival_turn, forecast.arrival_turn);
    while game.turn < forecast.arrival_turn {
        assert!(game.officers["liu_bei"].city_id.is_none());
        resolve_command_batch(&mut game, Vec::new());
    }
    assert_eq!(
        (game.year, game.month),
        (forecast.arrival_year, forecast.arrival_month)
    );
    assert!(game.officers["liu_bei"].city_id.is_none());
    resolve_command_batch(&mut game, Vec::new());
    assert_eq!(game.officers["liu_bei"].city_id.as_deref(), Some("xuchang"));
    assert!(game.army_movements.is_empty());
}

#[test]
fn marching_technology_changes_forecast_and_actual_departure_together() {
    let mut game = game();
    let before =
        march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap();
    game.technologies
        .entry("liu_bei".into())
        .or_default()
        .completed
        .insert("scout_roads".into());
    let after = march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap();
    assert_eq!(before.distance_li, after.distance_li);
    assert_eq!(after.travel_months, 2);
    assert_eq!((after.arrival_year, after.arrival_month), (201, 1));
    resolve_command_batch(&mut game, vec![transfer()]);
    assert_eq!(game.army_movements[0].arrival_turn, after.arrival_turn);
}

#[test]
fn a_route_lost_before_execution_rejects_without_spending_reserved_cargo() {
    let mut game = game();
    queue_player_command(&mut game, transfer()).unwrap();
    game.relation_mut("liu_bei", "cao_cao")
        .passage_rights
        .clear();
    let mut control = game.clone();
    resolve_command_batch(&mut control, Vec::new());
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    assert_eq!(game.cities, control.cities);
    assert_eq!(game.officers, control.officers);
    assert!(game.army_movements.is_empty());
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("命令被拒绝"))
    );
}

#[test]
fn expedition_minimum_supply_reaches_target_and_one_less_retreats_before_arrival() {
    for enough in [false, true] {
        let mut game = game();
        game.cities.get_mut("jianye").unwrap().troops = TroopPool::default();
        let march =
            march_forecast_for_faction(&game, "liu_bei", "pingyuan", "jianye", true).unwrap();
        let supply = expedition_supply_forecast(TroopPool::new(1000, 0, 0), march.travel_months, 0);
        assert_eq!(supply.food_to_arrive, 6);
        assert_eq!(supply.recommended_food, 102);
        let food = supply.food_to_arrive - u32::from(!enough);
        assert_eq!(
            expedition_supply_forecast(TroopPool::new(1000, 0, 0), march.travel_months, food)
                .can_reach_target,
            enough
        );
        resolve_command_batch(&mut game, vec![expedition(food)]);
        while game.turn <= march.arrival_turn {
            resolve_command_batch(&mut game, Vec::new());
        }
        assert!(game.army_movements.is_empty());
        assert_eq!(game.cities["jianye"].faction_id == "liu_bei", enough);
        assert_eq!(
            game.officers["liu_bei"].city_id.as_deref(),
            Some(if enough { "jianye" } else { "pingyuan" })
        );
    }
}

#[test]
fn siege_forecast_matches_first_round_losses_and_tracks_the_attacking_formation() {
    let mut game = game();
    let source = game.cities.get_mut("pingyuan").unwrap();
    source.troops = TroopPool::new(6000, 2000, 0);
    source.training = 70;
    let target = game.cities.get_mut("jianye").unwrap();
    target.troops = TroopPool::new(0, 0, 6000);
    target.governor_id = Some("sun_quan".into());
    let defender = game.officers.get_mut("sun_quan").unwrap();
    defender.equipment = Some(EquipmentKind::DefensePlans);
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::StrategyNotes);

    let infantry_command = expedition(100);
    let infantry = expedition_siege_forecast(&game, &infantry_command).unwrap();
    let mut cavalry_command = infantry_command;
    let CommandKind::Expedition { assignments, .. } = &mut cavalry_command.kind else {
        unreachable!();
    };
    assignments[0].troop_kind = TroopKind::Cavalry;
    let snapshot = game.clone();
    let cavalry = expedition_siege_forecast(&game, &cavalry_command).unwrap();
    assert_eq!(game, snapshot);
    assert!(cavalry.attacker_loss < infantry.attacker_loss);
    assert!(cavalry.defender_loss > infantry.defender_loss);

    let march = march_forecast_for_faction(&game, "liu_bei", "pingyuan", "jianye", true).unwrap();
    queue_player_command(&mut game, cavalry_command).unwrap();
    let pending = game.pending_commands.clone();
    resolve_command_batch(&mut game, pending);
    while game.turn < march.arrival_turn {
        resolve_command_batch(&mut game, Vec::new());
    }
    let report = resolve_command_batch(&mut game, Vec::new());
    let army = game
        .army_movements
        .iter()
        .find(|army| army.commander_id == "liu_bei")
        .unwrap();
    assert_eq!(army.troops.total(), 1000 - cavalry.attacker_loss);
    assert_eq!(
        game.cities["jianye"].troops.total(),
        cavalry.defender_remaining
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("围攻 建业"))
    );
}

#[test]
fn siege_forecast_reports_an_empty_garrison_and_respects_a_truce() {
    let mut game = game();
    let command = expedition(100);
    game.cities.get_mut("jianye").unwrap().troops = TroopPool::default();
    assert_eq!(
        expedition_siege_forecast(&game, &command),
        Some(ExpeditionSiegeForecast::default())
    );
    let turn = game.turn;
    game.relation_mut("liu_bei", "sun_quan").truce_until_turn = Some(turn);
    assert!(expedition_siege_forecast(&game, &command).is_none());
}

#[test]
fn campaign_calendar_handles_past_turns_and_invalid_months() {
    let mut game = game();
    assert_eq!(campaign_date_at_turn(&game, 0), Some((200, 1)));
    assert_eq!(campaign_date_at_turn(&game, 12), Some((201, 1)));
    game.month = 0;
    assert_eq!(campaign_date_at_turn(&game, 12), None);
    game.month = 13;
    assert_eq!(campaign_date_at_turn(&game, 12), None);
}

#[test]
fn saturated_distances_still_produce_a_reconstructable_route() {
    let mut game = game();
    game.cities.get_mut("xiapi").unwrap().position.x = f32::MAX;
    let forecast =
        march_forecast_for_faction(&game, "liu_bei", "pingyuan", "xuchang", false).unwrap();
    assert_eq!(forecast.distance_li, u32::MAX);
    assert_eq!(forecast.city_ids, ["pingyuan", "xiapi", "xuchang"]);
    assert_eq!(forecast.travel_months, 3);
}

#[test]
#[ignore = "creates an isolated multi-city route fixture for native UI verification under target"]
fn generate_march_qa_fixture() {
    let mut game = game();
    for officer in game.officers.values_mut() {
        if let Some(city) = officer.city_id.as_ref().and_then(|id| game.cities.get(id))
            && officer.is_active()
            && city.faction_id != officer.faction_id
        {
            officer.city_id = game
                .cities
                .values()
                .find(|city| city.faction_id == officer.faction_id)
                .map(|city| city.id.clone());
        }
    }
    for id in ["zhang_fei", "guan_yu"] {
        let officer = game.officers.get_mut(id).unwrap();
        officer.city_id = None;
        officer.faction_id = "liu_bei".into();
        officer.status = OfficerStatus::Active;
    }
    let transfer = ArmyMovement {
        kind: ArmyMovementKind::Transfer,
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "zhang_fei".into(),
        officer_ids: vec!["zhang_fei".into()],
        troops: TroopPool::new(300, 0, 0),
        stock: Default::default(),
        stock_delivery_waiting: false,
        cargo: ResourceBundle {
            gold: 17,
            food: 23,
            materials: 7,
        },
        food_supply: 0,
        wounded_troops: TroopPool::default(),
        assignments: Vec::new(),
        siege_started_turn: None,
        training: 60,
        distance_li: 1600,
        departure_turn: 9,
        arrival_turn: 13,
    };
    let siege = ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        source_city_id: "pingyuan".into(),
        target_city_id: "jianye".into(),
        commander_id: "guan_yu".into(),
        officer_ids: vec!["guan_yu".into()],
        troops: TroopPool::new(500, 0, 0),
        cargo: ResourceBundle::default(),
        food_supply: 21,
        wounded_troops: TroopPool::new(30, 0, 0),
        assignments: vec![ExpeditionAssignment::commander(
            "guan_yu".into(),
            TroopKind::Infantry,
            500,
        )],
        siege_started_turn: Some(8),
        departure_turn: 5,
        arrival_turn: 8,
        ..transfer.clone()
    };
    let city = game.cities.get_mut("xuchang").unwrap();
    city.troops.infantry -= 300;
    city.gold -= 17;
    city.food -= 23;
    city.materials -= 7;
    let city = game.cities.get_mut("pingyuan").unwrap();
    city.troops.infantry -= 500;
    city.food -= 21;
    game.army_movements = vec![transfer, siege];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/march-qa-generated")
        .join(format!("v{SAVE_VERSION}"));
    SaveManager::new(root)
        .save_slot("qa_march", "多城行军预览验证", &game)
        .unwrap();
}
