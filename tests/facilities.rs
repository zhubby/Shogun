use shogun::game::*;

fn game() -> GameState {
    SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap()
}

fn demolish(kind: FacilityKind) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("liu_bei".into()),
        kind: CommandKind::DemolishFacility { kind },
    }
}

#[test]
fn bankrupt_city_can_dismantle_and_monthly_projection_matches_settlement() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 0;
    let before = game.cities["pingyuan"].clone();
    let preview = facility_demolition_preview(&game, "pingyuan", FacilityKind::Barracks).unwrap();
    assert_eq!(preview.recovered_materials, 180); // 120 + 240 materials invested, half recovered.
    assert!(preview.after.net_gold > preview.before.net_gold);
    assert!(preview.after.order_delta > preview.before.order_delta);
    assert_eq!(preview.after.troop_delta, 0);
    queue_player_command(&mut game, demolish(FacilityKind::Barracks)).unwrap();
    assert_eq!(game.cities["pingyuan"], before);
    assert!(queue_player_command(&mut game, demolish(FacilityKind::Farmland)).is_err());
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    let city = &game.cities["pingyuan"];
    assert!(!city.has_facility(FacilityKind::Barracks));
    assert_eq!(city.troops, before.troops);
    assert_eq!(city.wounded_troops, before.wounded_troops);
    assert_eq!(
        city.materials,
        before.materials + 180 + preview.after.net_materials
    );
    assert_eq!(city.food, before.food + preview.after.net_food);
    assert_eq!(
        city.population,
        (before.population as i32 + preview.after.population_delta) as u32
    );
    assert_eq!(city.gold, 0);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("回收 180 建材"))
    );
    let state = game.clone();
    assert!(queue_player_command(&mut game, demolish(FacilityKind::Barracks)).is_err());
    assert_eq!(game, state);
}

#[test]
fn demolition_frees_a_full_slot_and_does_not_refund_gold_or_food() {
    let mut game = game();
    let city = game.cities.get_mut("pingyuan").unwrap();
    city.gold = 5000;
    city.facilities.push(CityFacility {
        kind: FacilityKind::Market,
        level: 1,
    });
    assert_eq!(city.facilities.len(), city.facility_slots());
    let mut build = demolish(FacilityKind::Barracks);
    build.kind = CommandKind::BuildFacility {
        kind: FacilityKind::Administration,
    };
    assert!(validate_command_for_state(&game, &build).is_err());
    let before = game.cities["pingyuan"].clone();
    let projection = facility_demolition_preview(&game, "pingyuan", FacilityKind::Barracks)
        .unwrap()
        .after;
    resolve_command_batch(&mut game, vec![demolish(FacilityKind::Barracks)]);
    assert_eq!(
        game.cities["pingyuan"].gold,
        before.gold + projection.net_gold
    );
    assert_eq!(
        game.cities["pingyuan"].food,
        before.food + projection.net_food
    );
    queue_player_command(&mut game, build).unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    assert!(game.cities["pingyuan"].has_facility(FacilityKind::Administration));
}

#[test]
fn demolition_preview_shows_lost_healing_and_defenses_and_preserves_wounded() {
    let mut game = game();
    let city = game.cities.get_mut("pingyuan").unwrap();
    city.wounded_troops = TroopPool::new(900, 0, 0);
    city.facilities = vec![
        CityFacility {
            kind: FacilityKind::Medical,
            level: 2,
        },
        CityFacility {
            kind: FacilityKind::Walls,
            level: 3,
        },
    ];
    let hospital = facility_demolition_preview(&game, "pingyuan", FacilityKind::Medical).unwrap();
    assert!(hospital.before.wounded_recovery > 0);
    assert!(hospital.after.wounded_recovery < hospital.before.wounded_recovery);
    let walls = facility_demolition_preview(&game, "pingyuan", FacilityKind::Walls).unwrap();
    assert!(walls.after.defense_delta < walls.before.defense_delta);
    assert!(walls.after.order_delta < walls.before.order_delta);
    resolve_command_batch(&mut game, vec![demolish(FacilityKind::Medical)]);
    assert_eq!(
        game.cities["pingyuan"].wounded_troops.total(),
        900 - hospital.after.wounded_recovery as u32
    );
    assert_eq!(
        game.cities["pingyuan"].troops.total() + game.cities["pingyuan"].wounded_troops.total(),
        6000
    );
}

#[test]
fn enemy_missing_or_besieged_facilities_cannot_be_demolished() {
    let mut game = game();
    let mut foreign = demolish(FacilityKind::Barracks);
    foreign.city_id = "xuchang".into();
    assert!(queue_player_command(&mut game, foreign).is_err());
    assert!(queue_player_command(&mut game, demolish(FacilityKind::Medical)).is_err());
    game.army_movements.push(ArmyMovement {
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        kind: ArmyMovementKind::Expedition,
        troops: TroopPool::new(1000, 0, 0),
        wounded_troops: TroopPool::default(),
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 1000,
        assignments: vec![],
        siege_started_turn: Some(game.turn),
        training: 60,
        distance_li: 100,
        departure_turn: game.turn - 1,
        arrival_turn: game.turn,
    });
    assert!(
        queue_player_command(&mut game, demolish(FacilityKind::Barracks))
            .unwrap_err()
            .to_string()
            .contains("围城")
    );
}

#[test]
fn pending_demolition_survives_slots_and_revalidates_changed_ownership() {
    let mut game = game();
    queue_player_command(&mut game, demolish(FacilityKind::Barracks)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("before", "待拆除", &game).unwrap();
    let mut loaded = saves.load_slot("before").unwrap();
    assert_eq!(loaded, game);
    let orders = loaded.pending_commands.clone();
    resolve_command_batch(&mut loaded, orders);
    saves.save_slot("after", "已拆除", &loaded).unwrap();
    assert_eq!(saves.load_slot("before").unwrap(), game);
    assert_eq!(saves.load_slot("after").unwrap(), loaded);
    let city = game.cities.get_mut("pingyuan").unwrap();
    city.faction_id = "cao_cao".into();
    let orders = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, orders);
    assert!(game.cities["pingyuan"].has_facility(FacilityKind::Barracks));
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("命令被拒绝"))
    );
}

#[test]
fn ai_restructures_bankrupt_peacetime_city_but_preserves_a_threatened_garrison() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 0;
    let other_factions: Vec<_> = game
        .factions
        .keys()
        .filter(|id| *id != "liu_bei")
        .cloned()
        .collect();
    for id in other_factions {
        game.relation_mut("liu_bei", &id).truce_until_turn = Some(20);
    }
    let request = AiDecisionRequest::from_state(&game, "liu_bei");
    assert_eq!(
        request.city_monthly_projections["pingyuan"],
        city_monthly_projection(&game, &game.cities["pingyuan"])
    );
    let response = RuleBasedAiProvider.decide(request.clone());
    assert!(
        response
            .commands
            .iter()
            .any(|command| command.city_id == "pingyuan"
                && matches!(
                    command.kind,
                    CommandKind::DemolishFacility {
                        kind: FacilityKind::Barracks
                    }
                ))
    );
    for command in response.commands {
        validate_command_for_state(&game, &command).unwrap();
    }
    let mut threatened = request;
    threatened.diplomacy.clear();
    assert!(
        !RuleBasedAiProvider
            .decide(threatened)
            .commands
            .iter()
            .any(|command| command.city_id == "pingyuan"
                && matches!(command.kind, CommandKind::DemolishFacility { .. }))
    );
    let mut legacy = serde_json::to_value(AiDecisionRequest::from_state(&game, "liu_bei")).unwrap();
    legacy
        .as_object_mut()
        .unwrap()
        .remove("city_monthly_projections");
    let request: AiDecisionRequest = serde_json::from_value(legacy).unwrap();
    assert!(request.city_monthly_projections.is_empty());
}
