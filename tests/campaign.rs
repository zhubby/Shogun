use shogun::game::*;

struct PassiveAi;

impl AiProvider for PassiveAi {
    fn decide(&self, _: AiDecisionRequest) -> AiDecisionResponse {
        AiDecisionResponse {
            commands: Vec::new(),
            diagnostics: Vec::new(),
            official_appointments: Vec::new(),
            officer_recruitments: Vec::new(),
        }
    }
}

#[test]
fn selling_surplus_grain_reopens_development_in_single_city_liu_bei_campaigns() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for (scenario, city) in [("ad190", "pingyuan"), ("ad208", "jiangxia")] {
        let mut game = catalog.build_game(scenario, "liu_bei").unwrap();
        assert_eq!(
            game.cities
                .values()
                .filter(|city| city.faction_id == "liu_bei")
                .count(),
            1
        );
        for _ in 0..8 {
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        }
        // Exercise the low-budget recovery even when roster changes reduce monthly salaries.
        let treasury = &mut game.cities.get_mut(city).unwrap().gold;
        *treasury = (*treasury).min(79);
        let gold_before_sale = game.cities[city].gold;
        let command = |kind| Command {
            issuer_faction_id: "liu_bei".into(),
            city_id: city.into(),
            officer_id: Some("liu_bei".into()),
            kind,
        };
        let develop = command(CommandKind::Develop {
            focus: DevelopmentFocus::Commerce,
        });
        assert!(validate_command_for_state(&game, &develop).is_err());
        queue_player_command(&mut game, command(CommandKind::SellGrain { lots: 10 }))
            .unwrap_or_else(|error| {
                let besiegers: Vec<_> = game
                    .army_movements
                    .iter()
                    .filter(|army| army.target_city_id == city && army.siege_started_turn.is_some())
                    .map(|army| (&army.issuer_faction_id, &army.source_city_id))
                    .collect();
                panic!("{scenario}/{city}: {error}, besiegers: {besiegers:?}");
            });
        assert_eq!(
            available_city_resources(&game, city).unwrap().gold,
            gold_before_sale,
            "{scenario}"
        );

        let report = finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        let city_name = &game.cities[city].name;
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message == format!("{city_name} 出售余粮 1000，收入 400 金"))
        );
        assert!(
            game.cities[city].gold >= 80,
            "{scenario}/{city}: {} gold after the sale and monthly settlement",
            game.cities[city].gold
        );
        let commerce = game.cities[city].commerce;
        queue_player_command(&mut game, develop).unwrap();
        finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        assert!(game.cities[city].commerce > commerce, "{scenario}");
    }
}

fn final_siege_game(player: &str) -> GameState {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad200", player).unwrap();
    // Keep a controlled final front from catalog data to exercise the actual
    // orders, travel, siege, capture, ending and save flow in both directions.
    game.cities
        .retain(|id, _| ["xiapi", "xuchang"].contains(&id.as_str()));
    game.factions
        .retain(|id, _| ["liu_bei", "cao_cao"].contains(&id.as_str()));
    game.officers
        .retain(|id, _| ["liu_bei", "zhang_fei", "cao_cao"].contains(&id.as_str()));
    for officer in game.officers.values_mut() {
        let attacker = officer.id != "cao_cao";
        officer.faction_id = if attacker { "liu_bei" } else { "cao_cao" }.to_string();
        officer.city_id = Some(if attacker { "xiapi" } else { "xuchang" }.to_string());
        officer.status = OfficerStatus::Active;
        officer.loyalty = 100;
    }
    for city in game.cities.values_mut() {
        let attacker = city.id == "xiapi";
        city.faction_id = if attacker { "liu_bei" } else { "cao_cao" }.to_string();
        city.gold = 50_000;
        city.food = 100_000;
        city.materials = 10_000;
        city.troops = TroopPool::new(if attacker { 5_000 } else { 300 }, 0, 0);
        city.wounded_troops = TroopPool::default();
        city.training = if attacker { 100 } else { 20 };
        city.defense = 5;
        city.governor_id = None;
        city.facilities.clear();
        city.position = MapPosition {
            x: if attacker { 0.0 } else { 40.0 },
            y: 0.0,
        };
    }
    game.roads = vec![Road {
        from: "xiapi".to_string(),
        to: "xuchang".to_string(),
    }];
    game.army_movements.clear();
    game.officer_recruitments.clear();
    game.events.clear();
    game.reports.clear();
    game
}

#[test]
fn a_healthy_ai_garrison_does_not_postpone_war_for_minor_wounds() {
    let mut game = final_siege_game("liu_bei");
    game.cities.get_mut("xiapi").unwrap().wounded_troops = TroopPool::new(500, 0, 0);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        response
            .commands
            .iter()
            .any(|command| matches!(command.kind, CommandKind::Expedition { .. }))
    );
    for command in &response.commands {
        validate_command_for_state(&game, command).unwrap();
    }
}

#[test]
fn an_overwhelming_siege_can_capture_a_city_that_recruits_every_month() {
    let mut game = final_siege_game("cao_cao");
    game.cities.get_mut("xiapi").unwrap().troops = TroopPool::new(20_000, 0, 0);
    let target = game.cities.get_mut("xuchang").unwrap();
    target.troops = TroopPool::new(4_000, 0, 0);
    target.training = 40;
    target.defense = 40;
    appoint_official_post(&mut game, "liu_bei", "zhang_fei", "da_jiangjun").unwrap();
    let troops = command_capacity_for_officer(&game.officers["zhang_fei"]).min(15_000);
    let command = Command {
        issuer_faction_id: "liu_bei".to_string(),
        city_id: "xiapi".to_string(),
        officer_id: Some("zhang_fei".to_string()),
        kind: CommandKind::Expedition {
            target_city_id: "xuchang".to_string(),
            assignments: vec![ExpeditionAssignment::commander(
                "zhang_fei".to_string(),
                TroopKind::Infantry,
                troops,
            )],
            food_supply: 5_000,
        },
    };
    validate_command_for_state(&game, &command).unwrap();
    resolve_command_batch(&mut game, vec![command]);
    for _ in 0..12 {
        if game.status != GameStatus::Running {
            break;
        }
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "cao_cao".to_string(),
                city_id: "xuchang".to_string(),
                officer_id: Some("cao_cao".to_string()),
                kind: CommandKind::Recruit {
                    kind: TroopKind::Infantry,
                    amount: 800,
                },
            },
        )
        .unwrap();
        finish_turn_with_ai(&mut game, &PassiveAi);
    }
    assert!(matches!(game.status, GameStatus::Defeat { .. }));
    assert_eq!(game.cities["xuchang"].faction_id, "liu_bei");
}

#[test]
fn ai_reinforces_a_weak_siege_and_waits_for_marching_or_sufficient_armies() {
    let mut game = final_siege_game("liu_bei");
    let command = Command {
        issuer_faction_id: "liu_bei".to_string(),
        city_id: "xiapi".to_string(),
        officer_id: Some("zhang_fei".to_string()),
        kind: CommandKind::Expedition {
            target_city_id: "xuchang".to_string(),
            assignments: vec![ExpeditionAssignment::commander(
                "zhang_fei".to_string(),
                TroopKind::Infantry,
                3_000,
            )],
            food_supply: 1_000,
        },
    };
    resolve_command_batch(&mut game, vec![command]);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| matches!(command.kind, CommandKind::Expedition { .. }))
    );

    let army = &mut game.army_movements[0];
    army.siege_started_turn = Some(game.turn);
    army.arrival_turn = game.turn;
    army.troops = TroopPool::new(100, 0, 0);
    army.assignments[0].troops = 100;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(response.commands.iter().any(|command| matches!(&command.kind, CommandKind::Expedition { target_city_id, .. } if target_city_id == "xuchang")));
    for command in &response.commands {
        validate_command_for_state(&game, command).unwrap();
    }

    game.army_movements[0].troops = TroopPool::new(2_000, 0, 0);
    game.army_movements[0].assignments[0].troops = 2_000;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| matches!(command.kind, CommandKind::Expedition { .. }))
    );
}

#[test]
fn ai_expedition_uses_deputies_and_supplies_to_complete_a_defended_siege() {
    let mut game = final_siege_game("liu_bei");
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response.commands.first().unwrap();
    let CommandKind::Expedition {
        assignments,
        food_supply,
        ..
    } = &command.kind
    else {
        panic!("expected a prepared expedition: {:?}", response);
    };
    assert_eq!(assignments.len(), 2);
    let troops = assignments
        .iter()
        .map(|assignment| assignment.troops)
        .sum::<u32>();
    assert!(troops <= 3_750);
    assert!(
        *food_supply >= expedition_monthly_supply_for_troops(TroopPool::new(troops, 0, 0)) * 36
    );
    validate_command_for_state(&game, command).unwrap();
    resolve_command_batch(&mut game, response.commands);
    for _ in 0..100 {
        if game.status != GameStatus::Running {
            break;
        }
        finish_turn_with_ai(&mut game, &PassiveAi);
    }
    assert!(matches!(game.status, GameStatus::Victory { .. }));
    assert!(game.army_movements.is_empty());
}

#[test]
fn final_city_siege_reaches_victory_or_defeat_and_preserves_ending_after_reload() {
    for player in ["liu_bei", "cao_cao"] {
        let mut game = final_siege_game(player);
        let command = Command {
            issuer_faction_id: "liu_bei".to_string(),
            city_id: "xiapi".to_string(),
            officer_id: Some("zhang_fei".to_string()),
            kind: CommandKind::Expedition {
                target_city_id: "xuchang".to_string(),
                assignments: vec![ExpeditionAssignment::commander(
                    "zhang_fei".to_string(),
                    TroopKind::Infantry,
                    3_000,
                )],
                food_supply: 20_000,
            },
        };
        validate_command_for_state(&game, &command).unwrap();
        if player == "liu_bei" {
            queue_player_command(&mut game, command).unwrap();
            finish_turn_with_ai(&mut game, &PassiveAi);
        } else {
            resolve_command_batch(&mut game, vec![command]);
        }
        assert!(!game.army_movements.is_empty());
        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        saves.save_slot("siege", "最后一战途中", &game).unwrap();
        game = saves.load_slot("siege").unwrap();
        for _ in 0..100 {
            if game.status != GameStatus::Running {
                break;
            }
            finish_turn_with_ai(&mut game, &PassiveAi);
        }
        assert_eq!(game.cities["xuchang"].faction_id, "liu_bei");
        assert!(game.army_movements.is_empty());
        if player == "liu_bei" {
            assert!(matches!(game.status, GameStatus::Victory { .. }));
        } else {
            assert!(matches!(game.status, GameStatus::Defeat { .. }));
        }
        assert_eq!(
            game.events
                .iter()
                .filter(|event| event.kind == GameEventKind::GameStatus)
                .count(),
            1
        );
        assert!(
            game.events
                .iter()
                .any(|event| event.kind == GameEventKind::CityCaptured)
        );
        saves.save_slot("ending", "终局", &game).unwrap();
        let mut loaded = saves.load_slot("ending").unwrap();
        assert_eq!(loaded, game);
        finish_turn_with_ai(&mut loaded, &PassiveAi);
        assert_eq!(loaded, game);
    }
}

#[test]
fn rule_ai_commands_are_legal_for_every_selectable_starting_faction() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in catalog.scenarios().unwrap() {
        for faction in catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .filter(|faction| faction.selectable)
        {
            let game = catalog.build_game(&scenario.id, &faction.id).unwrap();
            let response =
                RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, &faction.id));
            assert!(
                !response.commands.is_empty(),
                "{} {} has no playable opening order",
                scenario.id,
                faction.id
            );
            for command in response.commands {
                assert_eq!(command.issuer_faction_id, faction.id);
                assert!(
                    validate_command_for_state(&game, &command).is_ok(),
                    "{} {}: {:?}",
                    scenario.id,
                    faction.id,
                    command
                );
            }
        }
    }
}

#[test]
fn every_selectable_start_survives_eight_idle_months_with_known_treasury_pressure() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut tested_starts = 0;
    let mut empty_treasuries = Vec::new();
    for scenario in catalog.scenarios().unwrap() {
        for faction in catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .filter(|faction| faction.selectable)
        {
            let mut game = catalog.build_game(&scenario.id, &faction.id).unwrap();
            let starting_cities: Vec<_> = game
                .cities_for_faction(&faction.id)
                .into_iter()
                .map(|city| city.id.clone())
                .collect();
            for _ in 0..8 {
                finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            }
            assert_eq!(game.turn, 9, "{}/{}", scenario.id, faction.id);
            assert_eq!(
                game.status,
                GameStatus::Running,
                "{}/{}",
                scenario.id,
                faction.id
            );
            for city in starting_cities {
                if game.cities[&city].faction_id == faction.id && game.cities[&city].gold == 0 {
                    if scenario.id == "ad220" && faction.id == "liu_bei" && city == "zitong" {
                        let mut recovery = game.clone();
                        queue_player_command(
                            &mut recovery,
                            Command {
                                issuer_faction_id: faction.id.clone(),
                                city_id: city.clone(),
                                officer_id: Some("ctk_5f20_7ffc".into()),
                                kind: CommandKind::SellGrain { lots: 10 },
                            },
                        )
                        .unwrap();
                        finish_turn_with_ai_with_history(
                            &mut recovery,
                            &RuleBasedAiProvider,
                            &catalog,
                        );
                        assert!(recovery.cities[&city].gold >= 80);
                    }
                    empty_treasuries.push((scenario.id.clone(), faction.id.clone(), city));
                }
            }
            tested_starts += 1;
        }
    }
    assert_eq!(tested_starts, 44);
    assert_eq!(
        empty_treasuries,
        [
            ("ad220".into(), "liu_bei".into(), "jiangzhou".into()),
            ("ad220".into(), "liu_bei".into(), "zitong".into()),
            ("ad234".into(), "liu_bei".into(), "chengdu".into()),
        ]
    );
}

#[test]
fn every_scenario_road_network_allows_reaching_all_cities() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in catalog.scenarios().unwrap() {
        let faction = catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .find(|faction| faction.selectable)
            .unwrap();
        let game = catalog.build_game(&scenario.id, &faction.id).unwrap();
        let mut frontier = vec![game.cities.keys().next().unwrap().clone()];
        let mut reached = std::collections::BTreeSet::new();
        while let Some(city_id) = frontier.pop() {
            if !reached.insert(city_id.clone()) {
                continue;
            }
            for road in &game.roads {
                assert!(game.cities.contains_key(&road.from));
                assert!(game.cities.contains_key(&road.to));
                if road.from == city_id {
                    frontier.push(road.to.clone());
                }
                if road.to == city_id {
                    frontier.push(road.from.clone());
                }
            }
        }
        assert_eq!(
            reached.len(),
            game.cities.len(),
            "{} has unreachable cities: {:?}",
            scenario.id,
            game.cities
                .keys()
                .filter(|city_id| !reached.contains(*city_id))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn every_scenario_can_advance_two_years_with_history_ai_and_a_midcampaign_reload() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in catalog.scenarios().unwrap() {
        let factions = catalog.selectable_factions(&scenario.id).unwrap();
        let faction = factions.first().unwrap();
        let mut game = catalog.build_game(&scenario.id, &faction.id).unwrap();
        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        for month in 0..24 {
            if game.status != GameStatus::Running {
                break;
            }
            // A passive player exercises opponents, historical life events,
            // annual succession and dynamic incident expiry.
            let previous_turn = game.turn;
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            assert!(
                game.pending_commands.is_empty(),
                "{} month {month}",
                scenario.id
            );
            if game.status == GameStatus::Running {
                assert_eq!(game.turn, previous_turn + 1);
                assert!((1..=12).contains(&game.month));
            }
            for city in game.cities.values() {
                assert!(
                    city.gold >= 0 && city.food >= 0 && city.materials >= 0,
                    "{} {} month {month}",
                    scenario.id,
                    city.id
                );
                assert!(city.order <= 100 && city.training <= 100);
            }
            for officer in game.officers.values() {
                assert!(officer.loyalty <= 100);
                if officer.is_active() {
                    assert!(game.factions.contains_key(&officer.faction_id));
                    if let Some(city_id) = &officer.city_id {
                        assert!(game.cities.contains_key(city_id));
                    }
                }
            }
            if month == 11 {
                saves.save_slot("campaign", "长局验证", &game).unwrap();
                let loaded = saves.load_slot("campaign").unwrap();
                assert_eq!(loaded.turn, game.turn);
                assert_eq!(loaded.cities, game.cities);
                assert_eq!(loaded.officers, game.officers);
                assert_eq!(loaded.city_items, game.city_items);
                assert_eq!(loaded.scenario_briefing, game.scenario_briefing);
                assert_eq!(loaded.pending_commands, game.pending_commands);
                game = loaded;
            }
        }
        assert!(
            !game.reports.is_empty(),
            "{} produced no turns",
            scenario.id
        );
    }
}

#[test]
fn historical_ai_campaign_sustains_war_and_captures_cities() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad220", "cao_cao").unwrap();
    for faction in game.factions.values_mut() {
        faction.controlled_by = Controller::RuleAi;
    }
    let capture_count = |game: &GameState| {
        game.events
            .iter()
            .filter(|event| event.kind == GameEventKind::CityCaptured)
            .count()
    };
    let mut captures_at_five_years = 0;
    for month in 0..120 {
        if game.status != GameStatus::Running {
            break;
        }
        finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        if month == 59 {
            captures_at_five_years = capture_count(&game);
        }
        for city in game.cities.values() {
            assert!(city.gold >= 0 && city.food >= 0 && city.materials >= 0);
        }
    }
    assert!(
        capture_count(&game) > 0,
        "historical AI factions could not capture any city over ten years"
    );
    assert!(
        game.status != GameStatus::Running || capture_count(&game) > captures_at_five_years,
        "historical AI war stalled during the final five years"
    );
}

#[test]
#[ignore = "long campaign diagnosis; writes a generated state under target"]
fn diagnose_full_map_campaign_progress() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad220", "cao_cao").unwrap();
    for faction in game.factions.values_mut() {
        faction.controlled_by = Controller::RuleAi;
    }
    for month in 0..600 {
        if game.status != GameStatus::Running {
            break;
        }
        let report = finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        let rejections = report
            .entries
            .iter()
            .filter(|entry| entry.message.contains("命令被拒绝"))
            .count();
        if month % 24 == 0 || game.status != GameStatus::Running {
            let mut cities = std::collections::BTreeMap::new();
            for city in game.cities.values() {
                *cities.entry(city.faction_id.clone()).or_insert(0) += 1;
            }
            let active = game
                .officers
                .values()
                .filter(|officer| officer.is_active())
                .count();
            let captures = game
                .events
                .iter()
                .filter(|event| event.kind == GameEventKind::CityCaptured)
                .count();
            println!(
                "month={} year={} status={:?} active={} armies={} captures={} rejected={} cities={:?}",
                month + 1,
                game.year,
                game.status,
                active,
                game.army_movements.len(),
                captures,
                rejections,
                cities
            );
        }
        for city in game.cities.values() {
            assert!(city.gold >= 0 && city.food >= 0 && city.materials >= 0);
        }
    }
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/campaign-probe-state.json");
    serde_json::to_writer(std::fs::File::create(path).unwrap(), &game).unwrap();
    println!("final turn={} status={:?}", game.turn, game.status);
}

#[test]
#[ignore = "five long campaigns; writes generated states under target"]
fn diagnose_all_scenarios_long_campaigns() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in catalog.scenarios().unwrap() {
        let mut game = catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .filter(|faction| faction.selectable)
            .map(|faction| catalog.build_game(&scenario.id, &faction.id).unwrap())
            .max_by_key(|game| game.cities_for_faction(&game.player_faction_id).len())
            .unwrap();
        for faction in game.factions.values_mut() {
            faction.controlled_by = Controller::RuleAi;
        }
        for month in 0..600 {
            if game.status != GameStatus::Running {
                break;
            }
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            if month % 96 == 0 || game.status != GameStatus::Running {
                println!(
                    "scenario={} month={} year={} status={:?} cities={} active={} armies={} captures={}",
                    scenario.id,
                    month + 1,
                    game.year,
                    game.status,
                    game.cities_for_faction(&game.player_faction_id).len(),
                    game.officers
                        .values()
                        .filter(|officer| officer.is_active())
                        .count(),
                    game.army_movements.len(),
                    game.events
                        .iter()
                        .filter(|event| event.kind == GameEventKind::CityCaptured)
                        .count()
                );
            }
            assert!(
                game.cities
                    .values()
                    .all(|city| city.gold >= 0 && city.food >= 0 && city.materials >= 0)
            );
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/campaign-probe-{}-lifecycle.json",
            scenario.id
        ));
        serde_json::to_writer(std::fs::File::create(path).unwrap(), &game).unwrap();
        println!(
            "scenario={} final_turn={} status={:?}",
            scenario.id, game.turn, game.status
        );
    }
}
