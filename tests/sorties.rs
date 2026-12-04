use shogun::game::*;

fn game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    game.turn = 10;
    game.diplomacy.clear();
    for city in game.cities.values_mut() {
        city.facilities.clear();
        city.governor_id = None;
    }
    for officer in game.officers.values_mut() {
        officer.office_id = None;
    }
    for (id, faction) in [
        ("pingyuan", "liu_bei"),
        ("xiapi", "liu_bei"),
        ("xuchang", "cao_cao"),
    ] {
        let city = game.cities.get_mut(id).unwrap();
        city.faction_id = faction.into();
        city.food = 20_000;
        city.gold = 10_000;
        city.order = 80;
        city.training = 70;
        city.troops = TroopPool::new(6000, 1000, 0);
        city.wounded_troops = TroopPool::default();
    }
    for (id, city) in [("liu_bei", Some("pingyuan")), ("cao_cao", None)] {
        let officer = game.officers.get_mut(id).unwrap();
        officer.city_id = city.map(str::to_string);
        officer.status = OfficerStatus::Active;
        officer.equipment = None;
        officer.stats.leadership = 80;
        officer.stats.strength = 80;
    }
    game.army_movements = vec![ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(3000, 0, 0),
        wounded_troops: TroopPool::new(100, 20, 30),
        stock: Default::default(),
        stock_delivery_waiting: false,
        cargo: ResourceBundle {
            gold: 37,
            food: 29,
            materials: 11,
        },
        food_supply: 500,
        assignments: vec![ExpeditionAssignment::commander(
            "cao_cao".into(),
            TroopKind::Infantry,
            3000,
        )],
        training: 70,
        distance_li: 320,
        departure_turn: 5,
        arrival_turn: 6,
        siege_started_turn: Some(6),
    }];
    game
}

fn sortie(amount: u32) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("liu_bei".into()),
        kind: CommandKind::Sortie {
            target_commander_id: "cao_cao".into(),
            kind: TroopKind::Infantry,
            amount,
        },
    }
}

fn set_enemy(game: &mut GameState, amount: u32) {
    game.army_movements[0].troops = TroopPool::new(amount, 0, 0);
    game.army_movements[0].assignments[0].troops = amount;
}

#[test]
fn sortie_reserves_city_officer_and_food_without_charging_before_resolution() {
    let mut game = game();
    let before = game.cities["pingyuan"].food;
    let command = sortie(3000);
    assert_eq!(command_resource_cost(&game, &command).unwrap().food, 40);
    queue_player_command(&mut game, command.clone()).unwrap();
    assert_eq!(game.cities["pingyuan"].food, before);
    assert_eq!(
        available_city_resources(&game, "pingyuan").unwrap().food,
        before - 40
    );
    assert!(game.pending_officer_ids().contains("liu_bei"));
    assert!(!game.pending_officer_ids().contains("cao_cao"));
    assert!(queue_player_command(&mut game, command).is_err());
}

#[test]
fn invalid_sorties_reject_without_mutating_gameplay() {
    for case in 0..15 {
        let mut game = game();
        let mut command = sortie(3000);
        match case {
            0 => command = sortie(0),
            1 => command = sortie(6001),
            2 => {
                game.cities.get_mut("pingyuan").unwrap().troops.infantry = 100_000;
                command = sortie(100_000);
            }
            3 => game.army_movements[0].siege_started_turn = None,
            4 => game.army_movements[0].arrival_turn = game.turn + 1,
            5 => game.army_movements[0].target_city_id = "xiapi".into(),
            6 => game.army_movements[0].issuer_faction_id = "liu_bei".into(),
            7 => game.army_movements[0].kind = ArmyMovementKind::Retreat,
            8 => game.army_movements.push(game.army_movements[0].clone()),
            9 => game.cities.get_mut("pingyuan").unwrap().food = 39,
            10 => command.officer_id = Some("cao_cao".into()),
            11 => game.officers.get_mut("liu_bei").unwrap().status = OfficerStatus::Dead,
            12 => game.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".into(),
            13 => game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(game.turn + 5),
            _ => game.army_movements[0].troops = TroopPool::default(),
        }
        let before = game.clone();
        assert!(
            queue_player_command(&mut game, command).is_err(),
            "case {case}"
        );
        assert_eq!(game, before, "case {case}");
    }
}

#[test]
fn equal_field_forces_lose_twenty_percent_each_and_ignore_city_fortifications() {
    let mut game = game();
    let command = sortie(3000);
    let before = game.clone();
    let forecast = sortie_forecast(&game, &command).unwrap();
    assert_eq!(forecast.sortie_losses.total(), 600);
    assert_eq!(forecast.enemy_losses.total(), 600);
    assert_eq!(forecast.sortie_wounded.total(), 360);
    assert_eq!(game, before);
    let city = game.cities.get_mut("pingyuan").unwrap();
    city.defense = 999;
    city.order = 100;
    city.governor_id = Some("guan_yu".into());
    assert_eq!(sortie_forecast(&game, &command).unwrap(), forecast);
}

#[test]
fn tiny_sorties_cannot_convert_officer_stats_into_mass_casualties() {
    let mut game = game();
    set_enemy(&mut game, 100_000);
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::FineSword);
    for amount in [1, 2, 10, 100] {
        let forecast = sortie_forecast(&game, &sortie(amount)).unwrap();
        assert!(forecast.enemy_losses.total() <= amount);
        assert!(forecast.sortie_losses.total() <= amount);
        assert_eq!(forecast.sortie_losses.cavalry, 0);
        assert_eq!(forecast.sortie_losses.archers, 0);
    }
}

fn apply_forecast(game: &mut GameState, forecast: &SortieForecast) {
    let city = game.cities.get_mut("pingyuan").unwrap();
    city.food -= forecast.food_cost;
    city.troops.saturating_sub_pool(forecast.sortie_losses);
    city.wounded_troops.add_pool(forecast.sortie_wounded);
    let enemy = &mut game.army_movements[0];
    enemy.troops.saturating_sub_pool(forecast.enemy_losses);
    enemy.wounded_troops.add_pool(forecast.enemy_wounded);
    enemy.assignments[0].troops = enemy.troops.infantry;
}

#[test]
fn preview_matches_resolution_then_surviving_besiegers_continue_their_siege() {
    for enemy in [1000, 3000, 9000] {
        let mut game = game();
        set_enemy(&mut game, enemy);
        let command = sortie(3000);
        let forecast = sortie_forecast(&game, &command).unwrap();
        assert!(forecast.enemy_remaining > 0);
        let mut expected = game.clone();
        apply_forecast(&mut expected, &forecast);
        resolve_command_batch(&mut expected, Vec::new());
        queue_player_command(&mut game, command).unwrap();
        let commands = game.pending_commands.clone();
        let report = resolve_command_batch(&mut game, commands);
        assert_eq!(game.cities, expected.cities);
        assert_eq!(game.army_movements, expected.army_movements);
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("出城迎击"))
        );
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("围攻 平原"))
        );
        assert_eq!(
            game.officers["liu_bei"].city_id.as_deref(),
            Some("pingyuan")
        );
    }
}

#[test]
fn defeated_besiegers_return_wounded_officers_equipment_and_cargo_once() {
    let mut game = game();
    set_enemy(&mut game, 100);
    game.officers.get_mut("cao_cao").unwrap().equipment = Some(EquipmentKind::CommandBanner);
    let command = sortie(3000);
    let forecast = sortie_forecast(&game, &command).unwrap();
    assert_eq!(forecast.enemy_remaining, 0);
    let mut expected = game.clone();
    apply_forecast(&mut expected, &forecast);
    let army = expected.army_movements.remove(0);
    let city = expected.cities.get_mut("xuchang").unwrap();
    city.wounded_troops.add_pool(army.wounded_troops);
    city.gold += army.cargo.gold;
    city.food += army.cargo.food + army.food_supply as i32;
    city.materials += army.cargo.materials;
    expected.officers.get_mut("cao_cao").unwrap().city_id = Some("xuchang".into());
    resolve_command_batch(&mut expected, Vec::new());
    queue_player_command(&mut game, command).unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    assert_eq!(game.cities, expected.cities);
    assert!(game.army_movements.is_empty());
    assert_eq!(game.officers["cao_cao"].city_id.as_deref(), Some("xuchang"));
    assert_eq!(
        game.officers["cao_cao"].equipment,
        Some(EquipmentKind::CommandBanner)
    );
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut expected, Vec::new());
    assert_eq!(game.cities, expected.cities);
}

#[test]
fn clearing_one_besieger_does_not_remove_other_armies() {
    let mut game = game();
    set_enemy(&mut game, 100);
    let mut other = game.army_movements[0].clone();
    other.commander_id = "xiahou_dun".into();
    other.officer_ids = vec!["xiahou_dun".into()];
    other.troops = TroopPool::new(3000, 0, 0);
    other.assignments = vec![ExpeditionAssignment::commander(
        "xiahou_dun".into(),
        TroopKind::Infantry,
        3000,
    )];
    game.officers.get_mut("xiahou_dun").unwrap().city_id = None;
    game.army_movements.push(other);
    let report = resolve_command_batch(&mut game, vec![sortie(3000)]);
    assert_eq!(game.army_movements.len(), 1);
    assert_eq!(game.army_movements[0].commander_id, "xiahou_dun");
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("围攻 平原"))
    );
}

#[test]
fn recalled_targets_and_new_truces_reject_queued_sorties_without_spending_food() {
    for truce in [false, true] {
        let mut game = game();
        queue_player_command(&mut game, sortie(3000)).unwrap();
        if truce {
            game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(game.turn + 5);
        } else {
            game.army_movements[0].kind = ArmyMovementKind::Retreat;
            game.army_movements[0].target_city_id = "xuchang".into();
            game.army_movements[0].arrival_turn = game.turn + 2;
            game.army_movements[0].siege_started_turn = None;
        }
        let mut control = game.clone();
        resolve_command_batch(&mut control, Vec::new());
        let commands = game.pending_commands.clone();
        let report = resolve_command_batch(&mut game, commands);
        assert_eq!(game.cities, control.cities);
        assert_eq!(game.army_movements, control.army_movements);
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("命令被拒绝"))
        );
    }
}

#[test]
fn pending_sorties_and_forecasts_survive_a_save_roundtrip() {
    let mut game = game();
    queue_player_command(&mut game, sortie(3000)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("sortie", "迎击待命", &game).unwrap();
    let restored = saves.load_slot("sortie").unwrap();
    assert_eq!(restored, game);
    assert_eq!(
        sortie_forecast(&restored, &restored.pending_commands[0]).unwrap(),
        sortie_forecast(&game, &game.pending_commands[0]).unwrap()
    );
}

#[test]
fn sortie_food_cannot_spend_a_diplomatic_offer_and_is_released_on_cancellation() {
    let mut game = game();
    let command = sortie(3000);
    queue_player_command(&mut game, command.clone()).unwrap();
    game.pending_commands.clear();
    assert_eq!(
        available_city_resources(&game, "pingyuan").unwrap().food,
        20_000
    );
    game.pending_diplomacy.push(DiplomacyOrder {
        issuer_faction_id: "liu_bei".into(),
        target_faction_id: "cao_cao".into(),
        kind: DiplomacyActionKind::ImproveRelations,
        source_city_id: "pingyuan".into(),
        receive_city_id: "pingyuan".into(),
        offer: ResourceBundle {
            gold: 0,
            food: 19_961,
            materials: 0,
        },
        request: ResourceBundle::default(),
        submitted_turn: game.turn,
    });
    let before = game.clone();
    assert!(queue_player_command(&mut game, command).is_err());
    assert_eq!(game, before);
}

#[test]
fn rule_ai_selects_favorable_sorties_and_avoids_overwhelming_enemies() {
    for enemy in [100, 30_000] {
        let mut game = game();
        set_enemy(&mut game, enemy);
        let request = AiDecisionRequest::from_state(&game, "liu_bei");
        assert!(!request.sortie_offers.is_empty());
        let response = RuleBasedAiProvider.decide(request);
        let selected = response
            .commands
            .iter()
            .find(|command| command.city_id == "pingyuan");
        assert_eq!(
            selected.is_some_and(|command| matches!(command.kind, CommandKind::Sortie { .. })),
            enemy == 100
        );
        if enemy == 100 {
            validate_command_for_state(&game, selected.unwrap()).unwrap();
        }
    }
}

#[test]
fn field_training_battle_gear_and_loss_reduction_affect_sorties_but_siege_gear_does_not() {
    let mut game = game();
    let command = sortie(3000);
    let base = sortie_forecast(&game, &command).unwrap();
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::StrategyNotes);
    assert_eq!(sortie_forecast(&game, &command).unwrap(), base);
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::FineSword);
    let armed = sortie_forecast(&game, &command).unwrap();
    assert!(armed.enemy_losses.total() > base.enemy_losses.total());
    assert!(armed.sortie_losses.total() < base.sortie_losses.total());
    game.officers.get_mut("liu_bei").unwrap().equipment = None;
    game.cities.get_mut("pingyuan").unwrap().training = 100;
    assert!(
        sortie_forecast(&game, &command)
            .unwrap()
            .enemy_losses
            .total()
            > base.enemy_losses.total()
    );
    game.cities.get_mut("pingyuan").unwrap().training = 70;
    game.technologies
        .entry("liu_bei".into())
        .or_default()
        .completed
        .insert("supply_escort".into());
    let protected = sortie_forecast(&game, &command).unwrap();
    assert!(protected.sortie_losses.total() < base.sortie_losses.total());
    assert_eq!(protected.enemy_losses, base.enemy_losses);
}

#[test]
fn mixed_enemy_assignments_keep_troop_counts_after_sortie_and_siege() {
    let mut game = game();
    let enemy = &mut game.army_movements[0];
    enemy.troops = TroopPool::new(1000, 1000, 1000);
    enemy.officer_ids.push("xiahou_dun".into());
    enemy.assignments = vec![
        ExpeditionAssignment::commander("cao_cao".into(), TroopKind::Infantry, 1000),
        ExpeditionAssignment::deputy("xiahou_dun".into(), TroopKind::Cavalry, 1000),
        ExpeditionAssignment::deputy("xiahou_yuan".into(), TroopKind::Archers, 1000),
    ];
    game.officers.get_mut("xiahou_dun").unwrap().city_id = None;
    game.officers.get_mut("xiahou_yuan").unwrap().city_id = None;
    resolve_command_batch(&mut game, vec![sortie(3000)]);
    let enemy = &game.army_movements[0];
    for kind in TroopKind::ALL {
        assert_eq!(
            enemy
                .assignments
                .iter()
                .filter(|a| a.troop_kind == kind)
                .map(|a| a.troops)
                .sum::<u32>(),
            enemy.troops.get(kind)
        );
        assert!(enemy.wounded_troops.get(kind) > 0);
    }
}

#[test]
fn old_ai_requests_without_sortie_offers_remain_readable() {
    let request = AiDecisionRequest::from_state(&game(), "liu_bei");
    let mut json = serde_json::to_value(&request).unwrap();
    json.as_object_mut().unwrap().remove("sortie_offers");
    let old: AiDecisionRequest = serde_json::from_value(json).unwrap();
    assert!(old.sortie_offers.is_empty());
    assert!(!RuleBasedAiProvider.decide(old).commands.is_empty());
}

#[test]
#[ignore = "creates an isolated fixture for native sortie UI verification under target"]
fn generate_sortie_qa_fixture() {
    let mut game = game();
    game.month = 11;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/sortie-qa-generated")
        .join(format!("v{SAVE_VERSION}"));
    let saves = SaveManager::new(&root);
    saves.save_slot("qa_sortie", "迎击界面验证", &game).unwrap();
    let expected = sortie_forecast(&game, &sortie(3000)).unwrap();
    std::fs::write(
        root.join("forecast.json"),
        serde_json::to_vec_pretty(&expected).unwrap(),
    )
    .unwrap();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    queue_player_command(&mut game, sortie(3000)).unwrap();
    finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
    std::fs::write(
        root.join("expected-after-turn.json"),
        serde_json::to_vec_pretty(&game).unwrap(),
    )
    .unwrap();
}
