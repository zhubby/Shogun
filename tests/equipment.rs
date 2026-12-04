use shogun::game::*;

fn game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    for id in ["liu_bei", "guan_yu", "zhang_fei"] {
        let officer = game.officers.get_mut(id).unwrap();
        officer.faction_id = "liu_bei".into();
        officer.city_id = Some("xiapi".into());
        officer.status = OfficerStatus::Active;
        officer.office_id = None;
    }
    let city = game.cities.get_mut("xiapi").unwrap();
    city.faction_id = "liu_bei".into();
    city.gold = 20_000;
    city.food = 50_000;
    city.troops = TroopPool::new(3_000, 0, 0);
    city.training = 80;
    city.order = 80;
    city.facilities.clear();
    city.governor_id = Some("liu_bei".into());
    game
}

fn outfit(equipment: EquipmentKind, action: EquipmentAction) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "xiapi".into(),
        officer_id: Some("liu_bei".into()),
        kind: CommandKind::Outfit { equipment, action },
    }
}

fn stock(game: &mut GameState, equipment: EquipmentKind, count: u32) {
    game.city_equipment
        .entry("xiapi".into())
        .or_default()
        .insert(equipment, count);
}

fn execute(game: &mut GameState, command: Command) {
    queue_player_command(game, command).unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(game, commands);
}

#[test]
fn purchase_resolves_once_at_month_end_and_reserves_actions() {
    let mut game = game();
    let mut control = game.clone();
    let item = EquipmentKind::CommandBanner;
    queue_player_command(&mut game, outfit(item, EquipmentAction::Purchase)).unwrap();
    assert_eq!(game.equipment_count("xiapi", item), 0);
    assert!(game.pending_officer_ids().contains("liu_bei"));
    assert!(queue_player_command(&mut game, outfit(item, EquipmentAction::Purchase)).is_err());
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(game.equipment_count("xiapi", item), 1);
    assert_eq!(
        control.cities["xiapi"].gold - game.cities["xiapi"].gold,
        item.price()
    );
    assert_eq!(game.officers["liu_bei"].equipment, None);
}

#[test]
fn insufficient_gold_stock_limits_and_missing_gear_reject_without_mutation() {
    let mut game = game();
    let item = EquipmentKind::FineSword;
    game.cities.get_mut("xiapi").unwrap().gold = item.price() - 1;
    let before = game.clone();
    assert!(queue_player_command(&mut game, outfit(item, EquipmentAction::Purchase)).is_err());
    assert!(queue_player_command(&mut game, outfit(item, EquipmentAction::Equip)).is_err());
    assert!(queue_player_command(&mut game, outfit(item, EquipmentAction::Unequip)).is_err());
    assert_eq!(game, before);
    game.cities.get_mut("xiapi").unwrap().gold = 20_000;
    stock(&mut game, item, EQUIPMENT_STOCK_LIMIT);
    assert!(queue_player_command(&mut game, outfit(item, EquipmentAction::Purchase)).is_err());
}

#[test]
fn every_item_can_be_equipped_and_removed_without_changing_base_stats_or_salary() {
    let mut game = game();
    let base = game.officers["liu_bei"].stats;
    let salary = officer_monthly_salary(&game.officers["liu_bei"]);
    for item in EquipmentKind::ALL {
        stock(&mut game, item, 1);
        execute(&mut game, outfit(item, EquipmentAction::Equip));
        let officer = &game.officers["liu_bei"];
        assert_eq!(officer.equipment, Some(item));
        assert_eq!(officer.stats, base);
        assert_eq!(officer_monthly_salary(officer), salary);
        assert_eq!(game.equipment_count("xiapi", item), 0);
        assert_ne!(officer.effective_stats(), base);
        assert!(validate_command_for_state(&game, &outfit(item, EquipmentAction::Equip)).is_err());
        execute(&mut game, outfit(item, EquipmentAction::Unequip));
        assert_eq!(game.officers["liu_bei"].effective_stats(), base);
        assert_eq!(game.equipment_count("xiapi", item), 1);
    }
}

#[test]
fn swapping_conserves_both_items_and_rejects_a_full_return_store() {
    let mut game = game();
    let old = EquipmentKind::FineSword;
    let new = EquipmentKind::StrategyNotes;
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(old);
    stock(&mut game, old, EQUIPMENT_STOCK_LIMIT);
    stock(&mut game, new, 1);
    let before = game.clone();
    assert!(queue_player_command(&mut game, outfit(new, EquipmentAction::Equip)).is_err());
    assert!(queue_player_command(&mut game, outfit(old, EquipmentAction::Unequip)).is_err());
    assert_eq!(game, before);
    stock(&mut game, old, EQUIPMENT_STOCK_LIMIT - 1);
    execute(&mut game, outfit(new, EquipmentAction::Equip));
    assert_eq!(game.equipment_count("xiapi", old), EQUIPMENT_STOCK_LIMIT);
    assert_eq!(game.equipment_count("xiapi", new), 0);
    assert_eq!(game.officers["liu_bei"].equipment, Some(new));
}

#[test]
fn equipment_caps_stats_and_banner_increases_capacity_without_an_office() {
    let mut officer = game().officers["liu_bei"].clone();
    officer.stats = OfficerStats {
        leadership: 99,
        strength: 99,
        intelligence: 99,
        politics: 99,
        charm: 99,
    };
    let base = officer.stats;
    let capacity = command_capacity_for_officer(&officer);
    for item in EquipmentKind::ALL {
        officer.equipment = Some(item);
        let stats = officer.effective_stats();
        for value in [
            stats.leadership,
            stats.strength,
            stats.intelligence,
            stats.politics,
            stats.charm,
        ] {
            assert!((99..=100).contains(&value));
        }
        assert_eq!(
            command_capacity_for_officer(&officer),
            capacity + item.command_capacity_bonus()
        );
        officer.equipment = None;
        assert_eq!(officer.effective_stats(), base);
    }
}

#[test]
fn governor_equipment_matches_monthly_projection_and_never_creates_healed_soldiers() {
    for item in [
        EquipmentKind::AdministrativeLedger,
        EquipmentKind::HealerKit,
    ] {
        let mut game = game();
        game.cities.get_mut("xiapi").unwrap().wounded_troops = TroopPool::new(300, 200, 100);
        let mut control = game.clone();
        game.officers.get_mut("liu_bei").unwrap().equipment = Some(item);
        let effects = city_official_effects(&game, "xiapi");
        assert_eq!(effects.gold_income, item.governor_gold());
        assert_eq!(effects.wounded_recovery, item.wounded_recovery());
        assert_eq!(effects.troop_recovery, 0);
        let projection =
            project_city_monthly_change_with_effects(&game.cities["xiapi"], 0, effects);
        let other = project_city_monthly_change_with_effects(
            &control.cities["xiapi"],
            0,
            CityEconomyEffects::default(),
        );
        resolve_command_batch(&mut game, Vec::new());
        resolve_command_batch(&mut control, Vec::new());
        assert_eq!(
            game.cities["xiapi"].gold - control.cities["xiapi"].gold,
            projection.net_gold - other.net_gold
        );
        let city = &game.cities["xiapi"];
        let other_city = &control.cities["xiapi"];
        assert_eq!(
            city.troops.total() - other_city.troops.total(),
            item.wounded_recovery() as u32
        );
        assert_eq!(
            city.troops.total() + city.wounded_troops.total(),
            other_city.troops.total() + other_city.wounded_troops.total()
        );
        game.cities.get_mut("xiapi").unwrap().governor_id = Some("guan_yu".into());
        assert_eq!(
            city_official_effects(&game, "xiapi"),
            CityEconomyEffects::default()
        );
    }
    let mut game = game();
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::HealerKit);
    let mut control = game.clone();
    control.officers.get_mut("liu_bei").unwrap().equipment = None;
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(game.cities["xiapi"].troops, control.cities["xiapi"].troops);
}

#[test]
fn farming_manual_adds_food_once_for_the_resident_governor_and_matches_projection() {
    let mut game = game();
    let mut control = game.clone();
    for id in ["liu_bei", "guan_yu"] {
        game.officers.get_mut(id).unwrap().equipment = Some(EquipmentKind::FarmingManual);
    }
    let bonus = EquipmentKind::FarmingManual.governor_food();
    assert_eq!(city_official_effects(&game, "xiapi").food_income, bonus);
    let projection = city_monthly_projection(&game, &game.cities["xiapi"]);
    let other = city_monthly_projection(&control, &control.cities["xiapi"]);
    assert_eq!(projection.net_food - other.net_food, bonus);
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(
        game.cities["xiapi"].food - control.cities["xiapi"].food,
        bonus
    );

    let original = game.clone();
    for invalid in ["away", "inactive", "other faction", "not governor"] {
        let mut changed = original.clone();
        let officer = changed.officers.get_mut("liu_bei").unwrap();
        match invalid {
            "away" => officer.city_id = Some("pingyuan".into()),
            "inactive" => officer.status = OfficerStatus::Wild,
            "other faction" => officer.faction_id = "cao_cao".into(),
            _ => changed.cities.get_mut("xiapi").unwrap().governor_id = Some("zhang_fei".into()),
        }
        assert_eq!(
            city_official_effects(&changed, "xiapi").food_income,
            0,
            "{invalid}"
        );
    }
    stock(&mut game, EquipmentKind::AdministrativeLedger, 1);
    execute(
        &mut game,
        outfit(EquipmentKind::AdministrativeLedger, EquipmentAction::Equip),
    );
    assert_eq!(city_official_effects(&game, "xiapi").food_income, 0);
    assert_eq!(
        game.equipment_count("xiapi", EquipmentKind::FarmingManual),
        1
    );
}

#[test]
fn new_governor_equipment_survives_pending_save_load_and_removal() {
    for equipment in [EquipmentKind::FarmingManual, EquipmentKind::DefensePlans] {
        let mut game = game();
        stock(&mut game, equipment, 1);
        queue_player_command(&mut game, outfit(equipment, EquipmentAction::Equip)).unwrap();
        let temp = tempfile::tempdir().unwrap();
        let manager = SaveManager::new(temp.path());
        manager.save_slot("new_gear", "太守器具", &game).unwrap();
        let mut loaded = manager.load_slot("new_gear").unwrap();
        assert_eq!(loaded, game);
        let commands = loaded.pending_commands.clone();
        resolve_command_batch(&mut loaded, commands);
        assert_eq!(loaded.officers["liu_bei"].equipment, Some(equipment));
        assert_eq!(loaded.equipment_count("xiapi", equipment), 0);
        execute(&mut loaded, outfit(equipment, EquipmentAction::Unequip));
        assert_eq!(loaded.officers["liu_bei"].equipment, None);
        assert_eq!(loaded.equipment_count("xiapi", equipment), 1);
        assert_eq!(
            loaded.officers["liu_bei"].effective_stats(),
            game.officers["liu_bei"].stats
        );
    }
}

#[test]
fn jade_increases_recruitment_progress_and_busy_recruiter_cannot_swap() {
    let mut game = game();
    let mut wild = game.officers["guan_yu"].clone();
    wild.id = "wild_equipment_test".into();
    wild.faction_id = WILD_FACTION_ID.into();
    wild.status = OfficerStatus::Wild;
    game.officers.insert(wild.id.clone(), wild);
    start_officer_recruitment(
        &mut game,
        "liu_bei",
        "xiapi",
        "liu_bei",
        "wild_equipment_test",
    )
    .unwrap();
    let task = &game.officer_recruitments[0];
    let before = officer_recruitment_progress_gain(&game, task).unwrap();
    let mut control = game.clone();
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::EnvoyJade);
    let after = officer_recruitment_progress_gain(&game, &game.officer_recruitments[0]).unwrap();
    assert!(after >= before + EquipmentKind::EnvoyJade.recruitment_bonus());
    assert!(
        queue_player_command(
            &mut game,
            outfit(EquipmentKind::EnvoyJade, EquipmentAction::Unequip)
        )
        .is_err()
    );
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert!(game.officer_recruitments[0].progress > control.officer_recruitments[0].progress);
}

#[test]
fn equipped_officer_carries_gear_in_transit_and_returns_it_to_destination_store() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().faction_id = "liu_bei".into();
    game.roads = vec![Road {
        from: "xiapi".into(),
        to: "pingyuan".into(),
    }];
    let item = EquipmentKind::CommandBanner;
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(item);
    execute(
        &mut game,
        Command {
            kind: CommandKind::Transfer {
                stock: StockCargo::default(),
                target_city_id: "pingyuan".into(),
                troops: TroopPool::default(),
                officer_ids: Vec::new(),
                resources: ResourceBundle::default(),
            },
            ..outfit(item, EquipmentAction::Equip)
        },
    );
    assert_eq!(game.officers["liu_bei"].equipment, Some(item));
    assert!(validate_command_for_state(&game, &outfit(item, EquipmentAction::Unequip)).is_err());
    for _ in 0..MAX_TRAVEL_MONTHS + 1 {
        resolve_command_batch(&mut game, Vec::new());
    }
    assert_eq!(
        game.officers["liu_bei"].city_id.as_deref(),
        Some("pingyuan")
    );
    execute(
        &mut game,
        Command {
            city_id: "pingyuan".into(),
            ..outfit(item, EquipmentAction::Unequip)
        },
    );
    assert_eq!(game.equipment_count("xiapi", item), 0);
    assert_eq!(game.equipment_count("pingyuan", item), 1);
}

#[test]
fn city_owner_change_preserves_stock_and_invalidates_former_owners_order() {
    let mut game = game();
    let item = EquipmentKind::FineSword;
    stock(&mut game, item, 2);
    queue_player_command(&mut game, outfit(item, EquipmentAction::Equip)).unwrap();
    game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    assert_eq!(game.equipment_count("xiapi", item), 2);
    assert_eq!(game.officers["liu_bei"].equipment, None);
    let officer = game.officers.get_mut("cao_cao").unwrap();
    officer.city_id = Some("xiapi".into());
    officer.status = OfficerStatus::Active;
    let command = Command {
        issuer_faction_id: "cao_cao".into(),
        officer_id: Some("cao_cao".into()),
        ..outfit(item, EquipmentAction::Equip)
    };
    validate_command_for_state(&game, &command).unwrap();
    resolve_command_batch(&mut game, vec![command]);
    assert_eq!(game.officers["cao_cao"].equipment, Some(item));
    assert_eq!(game.equipment_count("xiapi", item), 1);
}

#[test]
fn gear_inventory_and_pending_orders_survive_saves() {
    let mut game = game();
    game.officers.get_mut("liu_bei").unwrap().equipment = Some(EquipmentKind::FineSword);
    stock(&mut game, EquipmentKind::StrategyNotes, 2);
    queue_player_command(
        &mut game,
        outfit(EquipmentKind::StrategyNotes, EquipmentAction::Equip),
    )
    .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    manager.save_slot("gear", "器具", &game).unwrap();
    let mut loaded = manager.load_slot("gear").unwrap();
    assert_eq!(loaded, game);
    let commands = loaded.pending_commands.clone();
    resolve_command_batch(&mut loaded, commands);
    assert_eq!(
        loaded.officers["liu_bei"].equipment,
        Some(EquipmentKind::StrategyNotes)
    );
}

#[test]
fn ai_equips_once_and_keeps_reserves_without_delaying_an_attack() {
    let mut game = game();
    game.roads.clear();
    let item = EquipmentKind::AdministrativeLedger;
    for action in [EquipmentAction::Purchase, EquipmentAction::Equip] {
        let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
        let command = response
            .commands
            .iter()
            .find(|command| command.city_id == "xiapi")
            .unwrap();
        assert_eq!(command.officer_id.as_deref(), Some("liu_bei"));
        assert_eq!(
            command.kind,
            CommandKind::Outfit {
                equipment: item,
                action
            }
        );
        validate_command_for_state(&game, command).unwrap();
        resolve_command_batch(&mut game, vec![command.clone()]);
    }
    for officer in game
        .officers
        .values_mut()
        .filter(|officer| officer.city_id.as_deref() == Some("xiapi"))
    {
        officer.equipment = Some(EquipmentKind::FineSword);
    }
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| command.city_id == "xiapi"
                && matches!(command.kind, CommandKind::Outfit { .. }))
    );
    game.officers.get_mut("liu_bei").unwrap().equipment = None;
    game.cities.get_mut("xiapi").unwrap().gold = item.price() + 599;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| command.city_id == "xiapi"
                && matches!(command.kind, CommandKind::Outfit { .. }))
    );
    game.cities.get_mut("xiapi").unwrap().gold = 20_000;
    let target = game.cities.get_mut("xuchang").unwrap();
    target.troops = TroopPool::new(100, 0, 0);
    target.defense = 0;
    target.training = 0;
    game.roads.push(Road {
        from: "xiapi".into(),
        to: "xuchang".into(),
    });
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        response
            .commands
            .iter()
            .any(|command| command.city_id == "xiapi"
                && matches!(command.kind, CommandKind::Expedition { .. }))
    );
    for command in &response.commands {
        validate_command_for_state(&game, command).unwrap();
    }
}

#[test]
fn ai_prepares_farming_or_defense_equipment_for_the_citys_actual_need() {
    for equipment in [EquipmentKind::FarmingManual, EquipmentKind::DefensePlans] {
        let mut game = game();
        game.roads.clear();
        if equipment == EquipmentKind::FarmingManual {
            let city = game.cities.get_mut("xiapi").unwrap();
            city.food = 1_500;
            city.agriculture = 0;
            city.population = 10_000;
            city.level = 1;
        } else {
            game.cities.get_mut("xuchang").unwrap().troops = TroopPool::new(30_000, 0, 0);
            game.roads.push(Road {
                from: "xiapi".into(),
                to: "xuchang".into(),
            });
            game.diplomacy.clear();
        }
        for action in [EquipmentAction::Purchase, EquipmentAction::Equip] {
            let response =
                RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
            let command = response
                .commands
                .iter()
                .find(|command| command.city_id == "xiapi")
                .unwrap();
            assert_eq!(command.officer_id.as_deref(), Some("liu_bei"));
            assert_eq!(command.kind, CommandKind::Outfit { equipment, action });
            validate_command_for_state(&game, command).unwrap();
            resolve_command_batch(&mut game, vec![command.clone()]);
        }
        assert_eq!(game.officers["liu_bei"].equipment, Some(equipment));
    }
}

fn siege_round(
    attacker_gear: Option<EquipmentKind>,
    governor_gear: Option<EquipmentKind>,
) -> GameState {
    let mut game = game();
    game.officers.get_mut("liu_bei").unwrap().equipment = attacker_gear;
    let governor = game.officers.get_mut("cao_cao").unwrap();
    governor.equipment = governor_gear;
    governor.city_id = Some("xuchang".into());
    governor.status = OfficerStatus::Active;
    let source_position = game.cities["xiapi"].position;
    let target = game.cities.get_mut("xuchang").unwrap();
    target.faction_id = "cao_cao".into();
    target.governor_id = Some("cao_cao".into());
    target.troops = TroopPool::new(8_000, 0, 0);
    target.training = 80;
    target.defense = 100;
    target.food = 50_000;
    target.facilities.clear();
    target.position = MapPosition {
        x: source_position.x + 20.0,
        y: source_position.y,
    };
    game.roads = vec![Road {
        from: "xiapi".into(),
        to: "xuchang".into(),
    }];
    execute(
        &mut game,
        Command {
            kind: CommandKind::Expedition {
                target_city_id: "xuchang".into(),
                assignments: vec![ExpeditionAssignment::commander(
                    "liu_bei".into(),
                    TroopKind::Infantry,
                    2_500,
                )],
                food_supply: 5_000,
            },
            ..outfit(EquipmentKind::FineSword, EquipmentAction::Equip)
        },
    );
    for _ in 0..MAX_TRAVEL_MONTHS + 1 {
        if game.army_movements[0].siege_started_turn.is_some() {
            return game;
        }
        resolve_command_batch(&mut game, Vec::new());
    }
    panic!("army did not start its siege");
}

#[test]
fn sword_and_strategy_notes_change_real_siege_casualties() {
    let control = siege_round(None, None);
    for item in [EquipmentKind::FineSword, EquipmentKind::StrategyNotes] {
        let equipped = siege_round(Some(item), None);
        assert!(
            equipped.army_movements[0].troops.total() > control.army_movements[0].troops.total(),
            "{item:?}"
        );
        assert!(
            equipped.cities["xuchang"].troops.total() < control.cities["xuchang"].troops.total(),
            "{item:?}"
        );
    }
    let defender = siege_round(None, Some(EquipmentKind::FineSword));
    assert!(defender.army_movements[0].troops.total() < control.army_movements[0].troops.total());
    assert!(defender.cities["xuchang"].troops.total() > control.cities["xuchang"].troops.total());
}

#[test]
fn defense_plans_protect_the_city_without_improving_expeditions_or_sorties() {
    let control = siege_round(None, None);
    let defense = siege_round(None, Some(EquipmentKind::DefensePlans));
    assert!(defense.army_movements[0].troops.total() < control.army_movements[0].troops.total());
    assert!(defense.cities["xuchang"].troops.total() > control.cities["xuchang"].troops.total());
    let attacking = siege_round(Some(EquipmentKind::DefensePlans), None);
    assert_eq!(
        attacking.army_movements[0].troops,
        control.army_movements[0].troops
    );
    assert_eq!(
        attacking.cities["xuchang"].troops,
        control.cities["xuchang"].troops
    );

    let mut game = control;
    let command = Command {
        issuer_faction_id: "cao_cao".into(),
        city_id: "xuchang".into(),
        officer_id: Some("cao_cao".into()),
        kind: CommandKind::Sortie {
            target_commander_id: "liu_bei".into(),
            kind: TroopKind::Infantry,
            amount: 1_000,
        },
    };
    let before = sortie_forecast(&game, &command).unwrap();
    game.officers.get_mut("cao_cao").unwrap().equipment = Some(EquipmentKind::DefensePlans);
    assert_eq!(sortie_forecast(&game, &command).unwrap(), before);
}

#[test]
fn siege_blocks_purchases_but_allows_stored_equipment_and_does_not_heal_wounded() {
    let mut game = siege_round(None, None);
    game.player_faction_id = "cao_cao".into();
    let item = EquipmentKind::HealerKit;
    game.city_equipment
        .entry("xuchang".into())
        .or_default()
        .insert(item, 1);
    let command = Command {
        issuer_faction_id: "cao_cao".into(),
        city_id: "xuchang".into(),
        officer_id: Some("cao_cao".into()),
        kind: CommandKind::Outfit {
            equipment: item,
            action: EquipmentAction::Purchase,
        },
    };
    assert!(validate_command_for_state(&game, &command).is_err());
    let mut control = game.clone();
    execute(
        &mut game,
        Command {
            kind: CommandKind::Outfit {
                equipment: item,
                action: EquipmentAction::Equip,
            },
            ..command
        },
    );
    assert_eq!(game.officers["cao_cao"].equipment, Some(item));
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(
        game.cities["xuchang"].wounded_troops,
        control.cities["xuchang"].wounded_troops
    );
    assert_eq!(
        game.cities["xuchang"].troops,
        control.cities["xuchang"].troops
    );
    let ai = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "cao_cao"));
    assert!(
        !ai.commands
            .iter()
            .any(|command| command.city_id == "xuchang"
                && matches!(command.kind, CommandKind::Outfit { .. }))
    );
}

#[test]
fn a_deputy_without_surviving_troops_does_not_add_a_siege_book_bonus() {
    let mut game = siege_round(None, None);
    game.army_movements[0]
        .assignments
        .push(ExpeditionAssignment::deputy(
            "guan_yu".into(),
            TroopKind::Infantry,
            0,
        ));
    let mut control = game.clone();
    game.officers.get_mut("guan_yu").unwrap().equipment = Some(EquipmentKind::StrategyNotes);
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(
        game.army_movements[0].troops,
        control.army_movements[0].troops
    );
    assert_eq!(
        game.cities["xuchang"].troops,
        control.cities["xuchang"].troops
    );
}

#[test]
fn legacy_ai_request_defaults_to_empty_equipment_stock() {
    let game = game();
    let mut json = serde_json::to_value(AiDecisionRequest::from_state(&game, "liu_bei")).unwrap();
    json.as_object_mut().unwrap().remove("city_equipment");
    for officer in json["officers"].as_array_mut().unwrap() {
        officer.as_object_mut().unwrap().remove("equipment");
    }
    let request: AiDecisionRequest = serde_json::from_value(json).unwrap();
    assert!(request.city_equipment.is_empty());
    let response = RuleBasedAiProvider.decide(request);
    for command in &response.commands {
        validate_command_for_state(&game, command).unwrap();
    }
}
