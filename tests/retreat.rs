use shogun::game::*;

fn game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    game.turn = 10;
    for city in game.cities.values_mut() {
        city.facilities.clear();
        city.governor_id = None;
    }
    for officer in game.officers.values_mut() {
        officer.office_id = None;
    }
    for (id, faction, x) in [
        ("pingyuan", "liu_bei", 0.0),
        ("xiapi", "liu_bei", 40.0),
        ("xuchang", "cao_cao", 80.0),
    ] {
        let city = game.cities.get_mut(id).unwrap();
        city.faction_id = faction.into();
        city.position = MapPosition { x, y: 0.0 };
        city.food = 20_000;
        city.gold = 10_000;
        city.troops = TroopPool::new(4_000, 0, 0);
        city.wounded_troops = TroopPool::default();
    }
    for id in ["liu_bei", "zhang_fei"] {
        let officer = game.officers.get_mut(id).unwrap();
        officer.city_id = None;
        officer.faction_id = "liu_bei".into();
        officer.status = OfficerStatus::Active;
    }
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::CommandBanner);
    game.roads = vec![
        Road {
            from: "xuchang".into(),
            to: "xiapi".into(),
        },
        Road {
            from: "xiapi".into(),
            to: "pingyuan".into(),
        },
    ];
    game.army_movements = vec![ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "pingyuan".into(),
        target_city_id: "xuchang".into(),
        commander_id: "liu_bei".into(),
        officer_ids: vec!["liu_bei".into(), "zhang_fei".into()],
        troops: TroopPool::new(200, 50, 50),
        wounded_troops: TroopPool::new(100, 20, 30),
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 500,
        assignments: vec![
            ExpeditionAssignment::commander("liu_bei".into(), TroopKind::Infantry, 200),
            ExpeditionAssignment::deputy("zhang_fei".into(), TroopKind::Cavalry, 50),
        ],
        training: 70,
        distance_li: 320,
        departure_turn: 5,
        arrival_turn: 6,
        siege_started_turn: Some(6),
    }];
    game
}

fn recall(city: &str) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: city.into(),
        officer_id: Some("liu_bei".into()),
        kind: CommandKind::RecallExpedition,
    }
}

fn execute(game: &mut GameState, command: Command) -> TurnReport {
    queue_player_command(game, command).unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(game, commands)
}

#[test]
fn recall_reserves_destination_and_army_without_needing_a_local_officer() {
    let mut game = game();
    for officer in game
        .officers
        .values_mut()
        .filter(|officer| officer.city_id.as_deref() == Some("xiapi"))
    {
        officer.city_id = Some("pingyuan".into());
    }
    queue_player_command(&mut game, recall("xiapi")).unwrap();
    assert_eq!(game.army_movements[0].kind, ArmyMovementKind::Expedition);
    assert!(game.pending_officer_ids().contains("liu_bei"));
    assert!(queue_player_command(&mut game, recall("pingyuan")).is_err());
    assert!(queue_player_command(&mut game, recall("xiapi")).is_err());
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    let army = &game.army_movements[0];
    assert_eq!(army.kind, ArmyMovementKind::Retreat);
    assert_eq!(army.source_city_id, "xuchang");
    assert_eq!(army.target_city_id, "xiapi");
    assert_eq!(army.siege_started_turn, None);
    assert!(game.officers["liu_bei"].city_id.is_none());
    assert!(validate_command_for_state(&game, &recall("pingyuan")).is_err());
}

#[test]
fn recall_rejects_enemy_dead_unreachable_and_marching_armies_without_mutation() {
    for case in 0..5 {
        let mut game = game();
        match case {
            0 => game.officers.get_mut("liu_bei").unwrap().faction_id = "cao_cao".into(),
            1 => game.officers.get_mut("liu_bei").unwrap().status = OfficerStatus::Dead,
            2 => game.roads.clear(),
            3 => game.army_movements[0].siege_started_turn = None,
            _ => game.army_movements[0].issuer_faction_id = "cao_cao".into(),
        }
        let before = game.clone();
        assert!(
            queue_player_command(&mut game, recall("xiapi")).is_err(),
            "case {case}"
        );
        assert_eq!(game, before);
    }
}

#[test]
fn retreat_returns_survivors_wounded_gear_and_unspent_food_after_travel() {
    let mut game = game();
    let before = game.cities["xiapi"].troops.total();
    let mut control = game.clone();
    control.army_movements.clear();
    let report = execute(&mut game, recall("xiapi"));
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("撤出"))
    );
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(game.army_movements[0].troops.total(), 300);
    assert_eq!(game.army_movements[0].wounded_troops.total(), 150);
    assert_eq!(game.cities["xiapi"].troops.total(), before);
    assert_eq!(
        game.cities["xuchang"].troops,
        control.cities["xuchang"].troops
    );
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert!(game.army_movements.is_empty());
    assert_eq!(game.officers["liu_bei"].city_id.as_deref(), Some("xiapi"));
    assert_eq!(game.officers["zhang_fei"].city_id.as_deref(), Some("xiapi"));
    assert_eq!(
        game.officers["liu_bei"].equipment,
        Some(EquipmentKind::CommandBanner)
    );
    let city = &game.cities["xiapi"];
    let other = &control.cities["xiapi"];
    assert_eq!(
        city.troops.total() + city.wounded_troops.total() - other.troops.total(),
        450
    );
    assert_eq!(city.food - other.food, 499);
}

fn resource_difference(game: &GameState, control: &GameState, city_id: &str) -> ResourceBundle {
    let city = &game.cities[city_id];
    let other = &control.cities[city_id];
    ResourceBundle {
        gold: city.gold - other.gold,
        food: city.food - other.food,
        materials: city.materials - other.materials,
    }
}

fn verify_arrival_supplies(own_target: bool) {
    let mut game = game();
    let city = game.cities.get_mut("xuchang").unwrap();
    city.troops = TroopPool::default();
    city.wounded_troops = TroopPool::default();
    if own_target {
        city.faction_id = "liu_bei".into();
    }
    let mut control = game.clone();
    // Both armies pay one food this month and reach the same outcome. Only
    // the tested army carries cargo and surplus expedition provisions.
    control.army_movements[0].food_supply = 1;
    game.army_movements[0].cargo = ResourceBundle {
        gold: 37,
        food: 29,
        materials: 11,
    };
    let expected = ResourceBundle {
        gold: 37,
        food: 528,
        materials: 11,
    };
    let report = resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert!(game.army_movements.is_empty());
    assert_eq!(game.cities["xuchang"].faction_id, "liu_bei");
    assert_eq!(
        game.cities["xuchang"].troops,
        control.cities["xuchang"].troops
    );
    assert_eq!(resource_difference(&game, &control, "xuchang"), expected);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| { entry.message.contains("37 金、528 粮、11 建材入库") })
    );
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("arrived", "远征余粮入库", &game).unwrap();
    game = saves.load_slot("arrived").unwrap();
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(resource_difference(&game, &control, "xuchang"), expected);
}

#[test]
fn conquered_city_receives_remaining_expedition_supplies_and_cargo_once() {
    verify_arrival_supplies(false);
}

#[test]
fn expedition_reaching_an_already_friendly_target_deposits_supplies_once() {
    verify_arrival_supplies(true);
}

#[test]
fn automatic_returns_preserve_surplus_and_insufficient_food_including_fallback() {
    for case in 0..4 {
        let mut game = game();
        let (destination, supply) = match case {
            0 => {
                game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(100);
                ("pingyuan", 500)
            }
            1 => {
                game.army_movements[0].troops = TroopPool::default();
                ("pingyuan", 500)
            }
            2 => {
                game.army_movements[0].troops = TroopPool::new(5_000, 0, 0);
                ("pingyuan", 3) // Three food cannot pay a ten-food month.
            }
            _ => {
                game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(100);
                for city in game.cities.values_mut() {
                    if city.faction_id == "liu_bei" && city.id != "xiapi" {
                        city.faction_id = "cao_cao".into();
                    }
                }
                ("xiapi", 500)
            }
        };
        game.army_movements[0].food_supply = supply;
        let mut control = game.clone();
        control.army_movements[0].food_supply = 0;
        game.army_movements[0].cargo = ResourceBundle {
            gold: 37,
            food: 29,
            materials: 11,
        };
        let report = resolve_command_batch(&mut game, Vec::new());
        resolve_command_batch(&mut control, Vec::new());
        assert!(game.army_movements.is_empty(), "case {case}");
        assert_eq!(
            game.officers["liu_bei"].city_id.as_deref(),
            Some(destination),
            "case {case}"
        );
        let returned_food = 29 + supply as i32;
        let expected = ResourceBundle {
            gold: 37,
            food: returned_food,
            materials: 11,
        };
        assert_eq!(resource_difference(&game, &control, destination), expected);
        assert!(report.entries.iter().any(|entry| {
            entry
                .message
                .contains(&format!("带回 37 金、{returned_food} 粮、11 建材"))
        }));
        resolve_command_batch(&mut game, Vec::new());
        resolve_command_batch(&mut control, Vec::new());
        assert_eq!(resource_difference(&game, &control, destination), expected);
    }
}

#[test]
fn army_without_a_friendly_camp_reports_all_unspent_supplies_as_lost() {
    let mut game = game();
    for city in game.cities.values_mut() {
        if city.faction_id == "liu_bei" {
            city.faction_id = "cao_cao".into();
        }
    }
    game.army_movements[0].troops = TroopPool::new(5_000, 0, 0);
    game.army_movements[0].food_supply = 3;
    game.army_movements[0].cargo.food = 29;
    let mut control = game.clone();
    control.army_movements[0].food_supply = 0;
    control.army_movements[0].cargo.food = 0;
    let report = resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert!(game.army_movements.is_empty());
    assert!(matches!(game.status, GameStatus::Defeat { .. }));
    assert!(report.entries.iter().any(|entry| {
        entry.message.contains("无己方城池可退")
            && entry.message.contains("遗失 0 金、32 粮、0 建材")
    }));
    assert_eq!(game.cities, control.cities);
}

#[test]
fn destination_capture_rejects_pending_recall_and_preserves_an_in_transit_retreat() {
    let mut pending = game();
    queue_player_command(&mut pending, recall("xiapi")).unwrap();
    pending.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
    let commands = pending.pending_commands.clone();
    let report = resolve_command_batch(&mut pending, commands);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("命令被拒绝"))
    );
    assert!(
        pending
            .army_movements
            .iter()
            .all(|army| army.kind == ArmyMovementKind::Expedition)
    );
    let mut game = game();
    execute(&mut game, recall("xiapi"));
    game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
    let report = resolve_command_batch(&mut game, Vec::new());
    assert!(game.army_movements.is_empty());
    assert_eq!(
        game.officers["liu_bei"].city_id.as_deref(),
        Some("pingyuan")
    );
    assert_eq!(
        game.officers["zhang_fei"].city_id.as_deref(),
        Some("pingyuan")
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("接应城池已失守"))
    );
}

#[test]
fn pending_and_travelling_recall_survive_save_load() {
    let mut game = game();
    queue_player_command(&mut game, recall("xiapi")).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("recall", "撤军待发", &game).unwrap();
    let mut loaded = saves.load_slot("recall").unwrap();
    assert_eq!(loaded, game);
    let commands = loaded.pending_commands.clone();
    resolve_command_batch(&mut loaded, commands);
    saves.save_slot("returning", "撤军途中", &loaded).unwrap();
    let mut resumed = saves.load_slot("returning").unwrap();
    assert_eq!(resumed.army_movements, loaded.army_movements);
    resolve_command_batch(&mut resumed, Vec::new());
    assert!(resumed.army_movements.is_empty());
    assert_eq!(
        resumed.officers["liu_bei"].city_id.as_deref(),
        Some("xiapi")
    );
}

#[test]
fn ai_recalls_exhausted_armies_but_keeps_a_winning_combined_siege() {
    let game = game();
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.kind == CommandKind::RecallExpedition)
        .unwrap();
    assert_eq!(command.city_id, "pingyuan");
    assert_eq!(command.officer_id.as_deref(), Some("liu_bei"));
    for command in &response.commands {
        validate_command_for_state(&game, command).unwrap();
    }
    let mut winning = game.clone();
    let mut reinforcement = winning.army_movements[0].clone();
    reinforcement.commander_id = "guan_yu".into();
    reinforcement.troops = TroopPool::new(9_000, 0, 0);
    winning.army_movements.push(reinforcement);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&winning, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| command.kind == CommandKind::RecallExpedition)
    );
}

#[test]
fn rear_ai_moves_troop_reserves_to_the_front_through_legal_transfers() {
    let mut game = game();
    game.army_movements.clear();
    for (id, city) in [
        ("liu_bei", "pingyuan"),
        ("guan_yu", "pingyuan"),
        ("zhang_fei", "xiapi"),
    ] {
        let officer = game.officers.get_mut(id).unwrap();
        officer.city_id = Some(city.into());
        officer.faction_id = "liu_bei".into();
        officer.status = OfficerStatus::Active;
    }
    game.officers.retain(|id, officer| {
        ["liu_bei", "guan_yu", "zhang_fei"].contains(&id.as_str())
            || officer.faction_id != "liu_bei"
    });
    game.cities.get_mut("pingyuan").unwrap().troops = TroopPool::new(8_000, 2_000, 2_000);
    game.cities.get_mut("xiapi").unwrap().troops = TroopPool::new(800, 0, 0);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    let CommandKind::Transfer {
        target_city_id,
        troops,
        ..
    } = &command.kind
    else {
        panic!("expected reinforcements: {command:?}");
    };
    assert_eq!(target_city_id, "xiapi");
    assert!(troops.total() > 0);
    assert!(12_000 - troops.total() >= 4_000);
    assert!(troops.cavalry > 0 && troops.archers > 0);
    assert_ne!(command.officer_id.as_deref(), Some("liu_bei"));
    validate_command_for_state(&game, command).unwrap();
    resolve_command_batch(&mut game, vec![command.clone()]);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(!response.commands.iter().any(|command| matches!(&command.kind, CommandKind::Transfer { target_city_id, troops, .. } if target_city_id == "xiapi" && !troops.is_empty())));
}
