use shogun::game::*;

fn stats(value: u8) -> OfficerStats {
    OfficerStats {
        leadership: value,
        strength: value,
        intelligence: value,
        politics: value,
        charm: value,
    }
}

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
        officer.equipment = None;
        officer.study_bonus = OfficerStats::default();
        officer.birth_year = 170;
    }
    game.officers.get_mut("guan_yu").unwrap().stats = stats(60);
    let city = game.cities.get_mut("xiapi").unwrap();
    city.faction_id = "liu_bei".into();
    city.gold = 20_000;
    city.food = 50_000;
    city.order = 80;
    city.governor_id = Some("liu_bei".into());
    game
}

fn study(focus: StudyFocus) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "xiapi".into(),
        officer_id: Some("guan_yu".into()),
        kind: CommandKind::Study { focus },
    }
}

fn execute(game: &mut GameState, command: Command) -> TurnReport {
    queue_player_command(game, command).unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(game, commands)
}

fn siege(game: &mut GameState) {
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "xiapi".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(1_000, 0, 0),
        cargo: ResourceBundle::default(),
        stock: StockCargo::default(),
        stock_delivery_waiting: false,
        food_supply: 500,
        wounded_troops: TroopPool::default(),
        assignments: vec![],
        siege_started_turn: Some(game.turn),
        training: 80,
        distance_li: 100,
        departure_turn: game.turn,
        arrival_turn: game.turn,
    });
}

#[test]
fn every_focus_reserves_money_and_actions_then_improves_once_at_month_end() {
    for focus in StudyFocus::ALL {
        let mut game = game();
        let mut control = game.clone();
        let base = game.officers["guan_yu"].stats;
        let profile = game.officers["guan_yu"].profile.clone();
        let salary = officer_monthly_salary(&game.officers["guan_yu"]);
        let command = study(focus);
        let cost = command_resource_cost(&game, &command).unwrap();
        assert_eq!(cost.gold, OFFICER_STUDY_GOLD);
        queue_player_command(&mut game, command.clone()).unwrap();
        assert_eq!(focus.value(game.officers["guan_yu"].effective_stats()), 60);
        assert_eq!(game.cities["xiapi"].gold, control.cities["xiapi"].gold);
        assert_eq!(
            available_city_resources(&game, "xiapi").unwrap().gold,
            20_000 - OFFICER_STUDY_GOLD
        );
        assert!(game.pending_officer_ids().contains("guan_yu"));
        assert!(queue_player_command(&mut game, command).is_err());
        let commands = game.pending_commands.clone();
        let report = resolve_command_batch(&mut game, commands);
        resolve_command_batch(&mut control, vec![]);
        let officer = &game.officers["guan_yu"];
        assert_eq!(officer.stats, base);
        assert_eq!(officer.profile, profile);
        assert_eq!(focus.value(officer.study_bonus), 1);
        assert_eq!(focus.value(officer.effective_stats()), 61);
        assert_eq!(officer_monthly_salary(officer), salary);
        assert_eq!(
            control.cities["xiapi"].gold - game.cities["xiapi"].gold,
            OFFICER_STUDY_GOLD
        );
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("完成") && entry.message.contains("研修"))
        );
        assert!(game.pending_commands.is_empty());
        resolve_command_batch(&mut game, vec![]);
        assert_eq!(focus.value(game.officers["guan_yu"].study_bonus), 1);
    }
}

#[test]
fn study_caps_each_focus_without_lowering_existing_expert_stats() {
    for focus in StudyFocus::ALL {
        let mut game = game();
        for _ in 0..OFFICER_STUDY_LIMIT {
            execute(&mut game, study(focus));
        }
        assert_eq!(focus.value(game.officers["guan_yu"].unassisted_stats()), 70);
        let before = game.clone();
        assert!(queue_player_command(&mut game, study(focus)).is_err());
        assert_eq!(game, before);
        game.officers.get_mut("guan_yu").unwrap().stats = stats(94);
        game.officers.get_mut("guan_yu").unwrap().study_bonus = stats(0);
        execute(&mut game, study(focus));
        assert_eq!(focus.value(game.officers["guan_yu"].unassisted_stats()), 95);
        assert!(queue_player_command(&mut game, study(focus)).is_err());
        for base in [95, 99, 100] {
            let officer = game.officers.get_mut("guan_yu").unwrap();
            officer.stats = stats(base);
            officer.study_bonus = stats(0);
            assert_eq!(focus.value(officer.unassisted_stats()), base);
            assert!(officer_study_forecast(officer, focus).is_err());
        }
    }
}

#[test]
fn equipment_can_hide_a_study_gain_and_unequipping_retains_it() {
    let mut game = game();
    let officer = game.officers.get_mut("guan_yu").unwrap();
    officer.stats.intelligence = 92;
    officer.equipment = Some(EquipmentKind::StrategyNotes);
    let forecast = officer_study_forecast(officer, StudyFocus::Intelligence).unwrap();
    assert_eq!(
        (forecast.unassisted_before, forecast.unassisted_after),
        (92, 93)
    );
    assert_eq!(
        (forecast.effective_before, forecast.effective_after),
        (100, 100)
    );
    execute(&mut game, study(StudyFocus::Intelligence));
    let mut command = study(StudyFocus::Intelligence);
    command.kind = CommandKind::Outfit {
        equipment: EquipmentKind::StrategyNotes,
        action: EquipmentAction::Unequip,
    };
    execute(&mut game, command);
    let officer = &game.officers["guan_yu"];
    assert_eq!(officer.stats.intelligence, 92);
    assert_eq!(officer.study_bonus.intelligence, 1);
    assert_eq!(officer.effective_stats().intelligence, 93);
    assert_eq!(
        game.equipment_count("xiapi", EquipmentKind::StrategyNotes),
        1
    );
    for equipment in EquipmentKind::ALL {
        let mut changed = officer.clone();
        changed.equipment = Some(equipment);
        assert_eq!(changed.study_bonus, officer.study_bonus);
        assert!(changed.effective_stats().intelligence <= 100);
        changed.equipment = None;
        assert_eq!(changed.effective_stats(), officer.unassisted_stats());
    }
}

#[test]
fn study_rejects_unavailable_people_sieges_and_insufficient_money_without_mutation() {
    let mutations: Vec<fn(&mut GameState)> = vec![
        |g| g.cities.get_mut("xiapi").unwrap().gold = OFFICER_STUDY_GOLD - 1,
        |g| g.officers.get_mut("guan_yu").unwrap().status = OfficerStatus::Minor,
        |g| g.officers.get_mut("guan_yu").unwrap().status = OfficerStatus::Dead,
        |g| g.officers.get_mut("guan_yu").unwrap().status = OfficerStatus::Wild,
        |g| g.officers.get_mut("guan_yu").unwrap().city_id = None,
        |g| g.officers.get_mut("guan_yu").unwrap().city_id = Some("pingyuan".into()),
        |g| g.officers.get_mut("guan_yu").unwrap().faction_id = "cao_cao".into(),
        |g| g.officers.get_mut("guan_yu").unwrap().birth_year = g.year - 10,
        siege,
    ];
    for mutate in mutations {
        let mut game = game();
        mutate(&mut game);
        let before = game.clone();
        assert!(queue_player_command(&mut game, study(StudyFocus::Politics)).is_err());
        assert_eq!(game, before);
    }
}

#[test]
fn month_end_rechecks_money_ownership_location_and_study_cap() {
    let mutations: Vec<fn(&mut GameState)> = vec![
        |g| g.cities.get_mut("xiapi").unwrap().gold = 0,
        |g| g.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into(),
        |g| g.officers.get_mut("guan_yu").unwrap().city_id = None,
        |g| g.officers.get_mut("guan_yu").unwrap().status = OfficerStatus::Dead,
        |g| g.officers.get_mut("guan_yu").unwrap().study_bonus.politics = OFFICER_STUDY_LIMIT,
    ];
    for mutate in mutations {
        let mut game = game();
        queue_player_command(&mut game, study(StudyFocus::Politics)).unwrap();
        mutate(&mut game);
        let mut control = game.clone();
        control.pending_commands.clear();
        let commands = game.pending_commands.clone();
        let report = resolve_command_batch(&mut game, commands);
        resolve_command_batch(&mut control, vec![]);
        assert_eq!(
            game.officers["guan_yu"].study_bonus,
            control.officers["guan_yu"].study_bonus
        );
        assert_eq!(game.cities["xiapi"].gold, control.cities["xiapi"].gold);
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("命令被拒绝"))
        );
    }
}

#[test]
fn study_and_diplomatic_offers_share_the_city_budget_in_both_orders() {
    for diplomacy_first in [false, true] {
        let mut game = game();
        game.cities.get_mut("xiapi").unwrap().gold = 200;
        let order = DiplomacyOrder {
            issuer_faction_id: "liu_bei".into(),
            target_faction_id: "cao_cao".into(),
            kind: DiplomacyActionKind::ImproveRelations,
            source_city_id: "xiapi".into(),
            receive_city_id: "xiapi".into(),
            offer: ResourceBundle {
                gold: 100,
                ..Default::default()
            },
            request: ResourceBundle::default(),
            submitted_turn: game.turn,
        };
        if diplomacy_first {
            queue_player_diplomacy(&mut game, order).unwrap();
            assert!(queue_player_command(&mut game, study(StudyFocus::Politics)).is_err());
        } else {
            queue_player_command(&mut game, study(StudyFocus::Politics)).unwrap();
            assert!(queue_player_diplomacy(&mut game, order).is_err());
            game.pending_commands.clear();
            assert_eq!(available_city_resources(&game, "xiapi").unwrap().gold, 200);
        }
        assert_eq!(game.cities["xiapi"].gold, 200);
        assert_eq!(game.officers["guan_yu"].study_bonus, stats(0));
    }
}

#[test]
fn learned_politics_improves_a_real_development_order() {
    let mut game = game();
    game.officers.get_mut("guan_yu").unwrap().stats.politics = 79;
    let mut control = game.clone();
    execute(&mut game, study(StudyFocus::Politics));
    resolve_command_batch(&mut control, vec![]);
    let mut command = study(StudyFocus::Politics);
    command.kind = CommandKind::Develop {
        focus: DevelopmentFocus::Agriculture,
    };
    execute(&mut game, command.clone());
    execute(&mut control, command);
    assert_eq!(
        game.cities["xiapi"].agriculture,
        control.cities["xiapi"].agriculture + 1
    );
    assert_eq!(game.officers["guan_yu"].stats.politics, 79);
}

#[test]
fn pending_and_completed_study_survive_saves() {
    let mut game = game();
    let temporary = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temporary.path());
    queue_player_command(&mut game, study(StudyFocus::Politics)).unwrap();
    saves.save_slot("study", "研修待发", &game).unwrap();
    let mut loaded = saves.load_slot("study").unwrap();
    assert_eq!(loaded, game);
    let commands = loaded.pending_commands.clone();
    resolve_command_batch(&mut loaded, commands);
    saves.save_slot("study", "研修完成", &loaded).unwrap();
    let mut restored = saves.load_slot("study").unwrap();
    assert_eq!(restored.officers["guan_yu"].study_bonus.politics, 1);
    resolve_command_batch(&mut restored, vec![]);
    assert_eq!(restored.officers["guan_yu"].study_bonus.politics, 1);
    assert_eq!(restored.version, SAVE_VERSION);
}

#[test]
fn study_gains_remain_with_the_officer_after_transfer_and_death() {
    let mut game = game();
    execute(&mut game, study(StudyFocus::Politics));
    game.roads.push(Road {
        from: "xiapi".into(),
        to: "pingyuan".into(),
    });
    let mut transfer = study(StudyFocus::Politics);
    transfer.kind = CommandKind::Transfer {
        target_city_id: "pingyuan".into(),
        troops: TroopPool::default(),
        officer_ids: vec![],
        resources: ResourceBundle::default(),
        stock: StockCargo::default(),
    };
    execute(&mut game, transfer);
    for _ in 0..12 {
        if game.army_movements.is_empty() {
            break;
        }
        resolve_command_batch(&mut game, vec![]);
    }
    assert_eq!(
        game.officers["guan_yu"].city_id.as_deref(),
        Some("pingyuan")
    );
    assert_eq!(game.officers["guan_yu"].study_bonus.politics, 1);
    let mut report = TurnReport::new(&game);
    mark_officer_dead(&mut game, "guan_yu", &mut report, "验收用离场").unwrap();
    assert_eq!(game.officers["guan_yu"].study_bonus.politics, 1);
    assert_eq!(game.officers["guan_yu"].status, OfficerStatus::Dead);
}

fn quiet_ai_game() -> GameState {
    let mut game = game();
    game.turn = 3;
    game.month = 3;
    game.roads.clear();
    game.cities.retain(|id, _| id == "xiapi" || id == "xuchang");
    game.officers
        .retain(|id, _| id == "liu_bei" || id == "guan_yu" || id == "cao_cao");
    game.officers.get_mut("liu_bei").unwrap().stats = stats(65);
    game.officers.get_mut("guan_yu").unwrap().stats = stats(60);
    for officer in game.officers.values_mut() {
        officer.equipment = Some(EquipmentKind::AdministrativeLedger);
    }
    let city = game.cities.get_mut("xiapi").unwrap();
    city.level = CITY_MAX_LEVEL;
    city.agriculture = 999;
    city.commerce = 999;
    city.defense = 999;
    city.order = 100;
    city.training = 100;
    city.population = 500_000;
    city.troops = TroopPool::new(26_000, 0, 0);
    city.facilities = ALL_FACILITY_KINDS
        .into_iter()
        .map(|kind| CityFacility {
            kind,
            level: FACILITY_MAX_LEVEL,
        })
        .collect();
    game
}

#[test]
fn rule_ai_studies_in_a_safe_prosperous_city_through_normal_validation() {
    let mut game = quiet_ai_game();
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .into_iter()
        .find(|command| matches!(command.kind, CommandKind::Study { .. }))
        .expect("AI should invest in an available officer");
    assert_eq!(command.officer_id.as_deref(), Some("liu_bei"));
    assert!(matches!(
        command.kind,
        CommandKind::Study {
            focus: StudyFocus::Politics
        }
    ));
    execute(&mut game, command);
    assert_eq!(game.officers["liu_bei"].study_bonus.politics, 1);
}

#[test]
fn rule_ai_keeps_emergency_resources_and_does_not_study_near_enemies_or_at_cap() {
    let changes: Vec<fn(&mut GameState)> = vec![
        |g| g.cities.get_mut("xiapi").unwrap().gold = 1_119,
        |g| g.cities.get_mut("xiapi").unwrap().food = 0,
        |g| g.cities.get_mut("xiapi").unwrap().order = 30,
        |g| g.turn = 4,
        |g| {
            g.roads.push(Road {
                from: "xiapi".into(),
                to: "xuchang".into(),
            })
        },
        |g| {
            for officer in g.officers.values_mut() {
                officer.study_bonus = stats(OFFICER_STUDY_LIMIT);
            }
        },
        siege,
    ];
    for change in changes {
        let mut game = quiet_ai_game();
        change(&mut game);
        let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
        assert!(
            !response
                .commands
                .iter()
                .any(|command| matches!(command.kind, CommandKind::Study { .. }))
        );
    }
}

#[test]
fn a_recruiter_cannot_study_and_a_finished_campaign_cannot_grant_growth() {
    let mut game = game();
    let mut candidate = game.officers["zhang_fei"].clone();
    candidate.id = "study_wild".into();
    candidate.faction_id = WILD_FACTION_ID.into();
    candidate.status = OfficerStatus::Wild;
    game.officers.insert(candidate.id.clone(), candidate);
    start_officer_recruitment(&mut game, "liu_bei", "xiapi", "guan_yu", "study_wild").unwrap();
    let before = game.clone();
    assert!(queue_player_command(&mut game, study(StudyFocus::Politics)).is_err());
    assert_eq!(game, before);
    for status in [
        GameStatus::Victory {
            reason: "完成".into(),
        },
        GameStatus::Defeat {
            reason: "失败".into(),
        },
    ] {
        let mut terminal = game.clone();
        terminal.status = status;
        let before = terminal.clone();
        assert!(queue_player_command(&mut terminal, study(StudyFocus::Politics)).is_err());
        resolve_command_batch(&mut terminal, vec![study(StudyFocus::Politics)]);
        assert_eq!(terminal, before);
    }
}

#[test]
fn out_of_range_saved_study_never_exceeds_the_bonus_or_ability_cap() {
    let mut officer = game().officers["guan_yu"].clone();
    officer.study_bonus = stats(u8::MAX);
    assert_eq!(officer.unassisted_stats(), stats(70));
    officer.stats = stats(94);
    assert_eq!(officer.unassisted_stats(), stats(95));
    for focus in StudyFocus::ALL {
        assert!(officer_study_forecast(&officer, focus).is_err());
    }
    officer.stats = stats(100);
    assert_eq!(officer.unassisted_stats(), stats(100));
}

#[test]
#[ignore = "generates an isolated study save under target for native UI inspection"]
fn generate_officer_study_gui_fixture() {
    let mut game = game();
    game.roads.clear();
    for city in game.cities.values_mut() {
        if city.id != "xiapi" {
            city.faction_id = "cao_cao".into();
        }
    }
    game.officers.get_mut("guan_yu").unwrap().stats.politics = 79;
    let saves = SaveManager::new(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/officer-study-qa-generated")
            .join(format!("v{SAVE_VERSION}")),
    );
    saves
        .save_slot("qa_officer_study", "武将研修验收专用", &game)
        .unwrap();
}
