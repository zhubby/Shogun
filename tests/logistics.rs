use shogun::game::*;
use std::collections::BTreeSet;

fn game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    game.cities
        .retain(|id, _| ["pingyuan", "xiapi", "xuchang"].contains(&id.as_str()));
    game.officers.retain(|id, _| {
        [
            "liu_bei",
            "guan_yu",
            "jian_yong",
            "sun_qian",
            "zhang_fei",
            "cao_cao",
        ]
        .contains(&id.as_str())
    });
    for id in ["pingyuan", "xiapi"] {
        let city = game.cities.get_mut(id).unwrap();
        city.faction_id = "liu_bei".to_string();
        city.gold = 10_000;
        city.food = 10_000;
        city.materials = 10_000;
        city.troops = TroopPool::new(500, 0, 0);
        city.facilities.clear();
        city.governor_id = None;
    }
    game.cities.get_mut("xuchang").unwrap().faction_id = "cao_cao".to_string();
    for id in ["liu_bei", "guan_yu", "jian_yong", "sun_qian"] {
        let officer = game.officers.get_mut(id).unwrap();
        officer.faction_id = "liu_bei".to_string();
        officer.status = OfficerStatus::Active;
        officer.city_id = Some("pingyuan".to_string());
        officer.office_id = None;
    }
    let officer = game.officers.get_mut("zhang_fei").unwrap();
    officer.faction_id = "liu_bei".to_string();
    officer.status = OfficerStatus::Active;
    officer.city_id = Some("xiapi".to_string());
    officer.office_id = None;
    game.cities.get_mut("pingyuan").unwrap().governor_id = Some("guan_yu".to_string());
    let source_position = game.cities["pingyuan"].position;
    game.cities.get_mut("xiapi").unwrap().position = MapPosition {
        x: source_position.x + 20.0,
        y: source_position.y,
    };
    game.roads = vec![Road {
        from: "pingyuan".to_string(),
        to: "xiapi".to_string(),
    }];
    game
}

fn resources(gold: i32, food: i32, materials: i32) -> ResourceBundle {
    ResourceBundle {
        gold,
        food,
        materials,
    }
}

fn transfer(cargo: ResourceBundle) -> Command {
    Command {
        issuer_faction_id: "liu_bei".to_string(),
        city_id: "pingyuan".to_string(),
        officer_id: Some("jian_yong".to_string()),
        kind: CommandKind::Transfer {
            stock: StockCargo::default(),
            target_city_id: "xiapi".to_string(),
            troops: TroopPool::default(),
            officer_ids: Vec::new(),
            resources: cargo,
        },
    }
}

fn city_resources(game: &GameState, city_id: &str) -> ResourceBundle {
    let city = &game.cities[city_id];
    resources(city.gold, city.food, city.materials)
}

fn difference(a: &ResourceBundle, b: &ResourceBundle) -> ResourceBundle {
    resources(a.gold - b.gold, a.food - b.food, a.materials - b.materials)
}

fn resupply_siege(army_food: u32) -> GameState {
    let mut game = game();
    game.turn = 10;
    game.roads.push(Road {
        from: "xuchang".into(),
        to: "xiapi".into(),
    });
    game.diplomacy.clear();
    game.officers.get_mut("jian_yong").unwrap().city_id = Some("xiapi".into());
    game.officers.get_mut("zhang_fei").unwrap().city_id = None;
    let target = game.cities.get_mut("xuchang").unwrap();
    target.troops = TroopPool::new(3_000, 0, 0);
    target.governor_id = None;
    target.facilities.clear();
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "pingyuan".into(),
        target_city_id: "xuchang".into(),
        commander_id: "zhang_fei".into(),
        officer_ids: vec!["zhang_fei".into()],
        troops: TroopPool::new(500, 0, 0),
        cargo: ResourceBundle::default(),
        stock: StockCargo::default(),
        stock_delivery_waiting: false,
        food_supply: army_food,
        wounded_troops: TroopPool::default(),
        assignments: vec![ExpeditionAssignment::commander(
            "zhang_fei".into(),
            TroopKind::Infantry,
            500,
        )],
        siege_started_turn: Some(game.turn - 1),
        training: 70,
        distance_li: 100,
        departure_turn: game.turn - 2,
        arrival_turn: game.turn - 1,
    });
    game
}

fn resupply(food: u32) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "xiapi".into(),
        officer_id: Some("jian_yong".into()),
        kind: CommandKind::ResupplyExpedition {
            target_commander_id: "zhang_fei".into(),
            food,
        },
    }
}

fn second_resupply(game: &mut GameState, food: u32) -> Command {
    game.roads.push(Road {
        from: "pingyuan".into(),
        to: "xuchang".into(),
    });
    Command {
        city_id: "pingyuan".into(),
        officer_id: Some("sun_qian".into()),
        ..resupply(food)
    }
}

#[test]
fn resupply_sources_rank_spendable_grain_and_can_queue_their_listed_officers() {
    let mut game = resupply_siege(0);
    second_resupply(&mut game, 1);
    let tied = expedition_resupply_sources(&game, "zhang_fei");
    assert_eq!(
        tied.iter()
            .map(|source| source.city_id.as_str())
            .collect::<Vec<_>>(),
        ["pingyuan", "xiapi"]
    );

    let turn = game.turn;
    queue_player_diplomacy(
        &mut game,
        DiplomacyOrder {
            issuer_faction_id: "liu_bei".into(),
            target_faction_id: "cao_cao".into(),
            kind: DiplomacyActionKind::ImproveRelations,
            source_city_id: "pingyuan".into(),
            receive_city_id: "pingyuan".into(),
            offer: resources(0, 7_500, 0),
            request: ResourceBundle::default(),
            submitted_turn: turn,
        },
    )
    .unwrap();
    let before = game.clone();
    let sources = expedition_resupply_sources(&game, "zhang_fei");
    assert_eq!(game, before);
    assert_eq!(
        sources
            .iter()
            .map(|source| (source.city_id.as_str(), source.available_food))
            .collect::<Vec<_>>(),
        [("xiapi", 10_000), ("pingyuan", 2_500)]
    );
    assert_eq!(sources[0].officer_id, "jian_yong");

    for source in sources {
        let city_id = source.city_id.clone();
        queue_player_command(
            &mut game,
            Command {
                city_id: source.city_id,
                officer_id: Some(source.officer_id),
                ..resupply(source.available_food)
            },
        )
        .unwrap();
        assert!(
            expedition_resupply_sources(&game, "zhang_fei")
                .iter()
                .all(|remaining| remaining.city_id != city_id)
        );
    }
    assert_eq!(game.pending_commands.len(), 2);
}

#[test]
fn resupply_sources_require_grain_and_an_available_friendly_officer() {
    let game = resupply_siege(0);
    let sources = expedition_resupply_sources(&game, "zhang_fei");
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].city_id, "xiapi");

    let mut empty_granary = game.clone();
    empty_granary.cities.get_mut("xiapi").unwrap().food = 0;
    assert!(expedition_resupply_sources(&empty_granary, "zhang_fei").is_empty());

    let mut recruiting = game.clone();
    recruiting
        .officer_recruitments
        .push(OfficerRecruitmentTask {
            id: "test-recruitment".into(),
            issuer_faction_id: "liu_bei".into(),
            source_city_id: "xiapi".into(),
            recruiter_officer_id: "jian_yong".into(),
            target_officer_id: "cao_cao".into(),
            progress: 0,
            attempt_months: 0,
            started_turn: game.turn,
        });
    assert!(expedition_resupply_sources(&recruiting, "zhang_fei").is_empty());

    let mut foreign_officer = game;
    foreign_officer
        .officers
        .get_mut("jian_yong")
        .unwrap()
        .faction_id = "cao_cao".into();
    assert!(expedition_resupply_sources(&foreign_officer, "zhang_fei").is_empty());
}

#[test]
fn resupply_forecast_counts_previous_deliveries_and_updates_when_an_order_is_withdrawn() {
    let mut game = resupply_siege(0);
    let second = second_resupply(&mut game, 4);
    let first = resupply(3);
    queue_player_command(&mut game, first.clone()).unwrap();
    let before = game.clone();
    let forecast = expedition_resupply_forecast(&game, &second).unwrap();
    assert_eq!(forecast.food_before, 3);
    assert_eq!(forecast.food_after, 7);
    assert_eq!(game, before);

    assert_eq!(
        withdraw_player_command(&mut game, "xiapi"),
        Some(first.clone())
    );
    assert_eq!(
        expedition_resupply_forecast(&game, &second)
            .unwrap()
            .food_before,
        0
    );
    queue_player_command(&mut game, first).unwrap();
    queue_player_command(&mut game, second).unwrap();

    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    assert_eq!(
        game.army_movements[0].food_supply,
        forecast.food_after - forecast.monthly_food
    );
}

#[test]
fn resupply_forecast_ignores_a_previous_order_that_can_no_longer_pay() {
    let mut game = resupply_siege(0);
    let second = second_resupply(&mut game, 4);
    queue_player_command(&mut game, resupply(3)).unwrap();
    game.cities.get_mut("xiapi").unwrap().food = 2;
    let forecast = expedition_resupply_forecast(&game, &second).unwrap();
    assert_eq!(forecast.food_before, 0);
    assert_eq!(forecast.food_after, 4);
}

#[test]
fn pending_siege_resupply_survives_reload_and_precedes_the_armys_monthly_food_use() {
    let mut game = resupply_siege(0);
    let mut starving = game.clone();
    let food = 10;
    let order = resupply(food);
    let first_month_food = expedition_monthly_supply_for_troops(game.army_movements[0].troops);
    let forecast = expedition_resupply_forecast(&game, &order).unwrap();
    assert_eq!(forecast.food_before, 0);
    assert_eq!(forecast.food_after, food);
    assert_eq!(forecast.monthly_food, first_month_food);
    let original_food = game.cities["xiapi"].food;

    queue_player_command(&mut game, order.clone()).unwrap();
    assert_eq!(game.cities["xiapi"].food, original_food);
    assert_eq!(
        available_city_resources(&game, "xiapi").unwrap().food,
        original_food - food as i32
    );
    assert!(game.pending_officer_ids().contains("jian_yong"));
    assert!(queue_player_command(&mut game, resupply(food)).is_err());

    let directory = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(directory.path());
    saves
        .save_slot("siege_supply", "围城待发粮令", &game)
        .unwrap();
    let mut resumed = saves.load_slot("siege_supply").unwrap();
    assert_eq!(resumed.pending_commands, [order]);
    let commands = resumed.pending_commands.clone();
    resolve_command_batch(&mut resumed, commands);
    let starving_report = resolve_command_batch(&mut starving, Vec::new());

    assert!(
        starving_report
            .entries
            .iter()
            .any(|entry| entry.message.contains("粮草耗尽"))
    );
    assert!(starving.army_movements.is_empty());
    assert_eq!(
        resumed.cities["xiapi"].food,
        starving.cities["xiapi"].food - food as i32
    );
    assert_eq!(
        resumed.officers["jian_yong"].city_id.as_deref(),
        Some("xiapi")
    );
    assert!(resumed.pending_commands.is_empty());
    assert_eq!(resumed.army_movements.len(), 1);
    let army = &resumed.army_movements[0];
    assert_eq!(army.commander_id, "zhang_fei");
    assert_eq!(army.kind, ArmyMovementKind::Expedition);
    assert!(army.siege_started_turn.is_some());
    assert_eq!(army.food_supply, food - first_month_food);

    let next_month_food = expedition_monthly_supply_for_troops(army.troops);
    resolve_command_batch(&mut resumed, Vec::new());
    assert_eq!(
        resumed.army_movements[0].food_supply,
        food - first_month_food - next_month_food
    );
}

#[test]
fn a_siege_resupply_order_shares_its_city_grain_with_diplomacy() {
    let mut game = resupply_siege(0);
    let original_food = game.cities["xiapi"].food;
    let order = resupply(10);
    let proposal = DiplomacyOrder {
        issuer_faction_id: "liu_bei".into(),
        target_faction_id: "cao_cao".into(),
        kind: DiplomacyActionKind::ImproveRelations,
        source_city_id: "xiapi".into(),
        receive_city_id: "xiapi".into(),
        offer: resources(0, original_food - 9, 0),
        request: ResourceBundle::default(),
        submitted_turn: game.turn,
    };

    let mut supply_first = game.clone();
    queue_player_command(&mut supply_first, order.clone()).unwrap();
    assert!(queue_player_diplomacy(&mut supply_first, proposal.clone()).is_err());
    queue_player_diplomacy(&mut game, proposal).unwrap();
    assert_eq!(available_city_resources(&game, "xiapi").unwrap().food, 9);
    assert!(queue_player_command(&mut game, order).is_err());
}

#[test]
fn siege_resupply_requires_an_adjacent_friendly_staging_city_and_an_active_siege() {
    let game = resupply_siege(0);
    let order = resupply(10);
    let adjacent = expedition_resupply_targets(&game, "xiapi");
    assert_eq!(adjacent.len(), 1);
    assert_eq!(adjacent[0].commander_id, "zhang_fei");
    assert!(expedition_resupply_targets(&game, "pingyuan").is_empty());

    let mut distant_order = order.clone();
    distant_order.city_id = "pingyuan".into();
    distant_order.officer_id = Some("sun_qian".into());
    assert!(validate_command_for_state(&game, &distant_order).is_err());
    assert!(validate_command_for_state(&game, &resupply(0)).is_err());

    let mut marching = game.clone();
    marching.army_movements[0].siege_started_turn = None;
    marching.army_movements[0].arrival_turn = game.turn + 1;
    assert!(expedition_resupply_targets(&marching, "xiapi").is_empty());
    assert!(validate_command_for_state(&marching, &order).is_err());

    let mut blockaded = game.clone();
    let mut enemy = game.army_movements[0].clone();
    enemy.issuer_faction_id = "cao_cao".into();
    enemy.source_city_id = "xuchang".into();
    enemy.target_city_id = "xiapi".into();
    enemy.commander_id = "cao_cao".into();
    enemy.officer_ids = vec!["cao_cao".into()];
    blockaded.army_movements.push(enemy);
    assert!(validate_command_for_state(&blockaded, &order).is_err());
}

#[test]
fn stale_siege_resupply_leaves_city_and_army_food_as_in_a_month_without_the_order() {
    let food = 10;
    for target_removed in [false, true] {
        let mut game = resupply_siege(5);
        queue_player_command(&mut game, resupply(food)).unwrap();
        if target_removed {
            game.army_movements.clear();
        } else {
            game.cities.get_mut("xiapi").unwrap().food = food as i32 - 1;
        }
        let mut control = game.clone();
        let commands = game.pending_commands.clone();
        control.pending_commands.clear();
        let report = resolve_command_batch(&mut game, commands);
        resolve_command_batch(&mut control, Vec::new());

        assert!(report.entries.iter().any(|entry| {
            entry.severity == ReportSeverity::Warning && entry.message.contains("命令被拒绝")
        }));
        assert_eq!(game.cities, control.cities);
        assert_eq!(game.army_movements, control.army_movements);
        assert!(game.pending_commands.is_empty());
    }
}

#[test]
fn recall_and_resupply_resolve_in_order_without_losing_grain() {
    let game = resupply_siege(5);
    let recall = Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("zhang_fei".into()),
        kind: CommandKind::RecallExpedition,
    };
    let supply = resupply(10);
    let mut draft_game = game.clone();
    queue_player_command(&mut draft_game, recall.clone()).unwrap();
    assert!(expedition_resupply_sources(&draft_game, "zhang_fei").is_empty());
    assert!(
        expedition_resupply_forecast(&draft_game, &supply)
            .unwrap_err()
            .to_string()
            .contains("撤军令排在前面")
    );
    assert!(queue_player_command(&mut draft_game, supply.clone()).is_err());
    assert_eq!(draft_game.pending_commands, [recall.clone()]);
    withdraw_player_command(&mut draft_game, "pingyuan").unwrap();
    assert_eq!(
        expedition_resupply_sources(&draft_game, "zhang_fei").len(),
        1
    );
    queue_player_command(&mut draft_game, supply.clone()).unwrap();
    queue_player_command(&mut draft_game, recall.clone()).unwrap();

    let mut control = game.clone();
    resolve_command_batch(&mut control, vec![recall.clone()]);

    let mut recalled_first = game.clone();
    let report = resolve_command_batch(&mut recalled_first, vec![recall.clone(), supply.clone()]);
    assert_eq!(recalled_first.cities, control.cities);
    assert_eq!(recalled_first.army_movements, control.army_movements);
    assert!(report.entries.iter().any(|entry| {
        entry.severity == ReportSeverity::Warning && entry.message.contains("命令被拒绝")
    }));

    let mut supplied_first = game;
    resolve_command_batch(&mut supplied_first, vec![supply, recall]);
    assert_eq!(
        supplied_first.cities["xiapi"].food,
        control.cities["xiapi"].food - 10
    );
    let army = &supplied_first.army_movements[0];
    assert_eq!(army.kind, ArmyMovementKind::Retreat);
    assert_eq!(army.food_supply, 15);
}

#[test]
fn a_truce_ends_the_siege_before_a_waiting_resupply_order_can_deduct_food() {
    let mut game = resupply_siege(5);
    queue_player_command(&mut game, resupply(10)).unwrap();
    let turn = game.turn;
    game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(turn + 5);
    let mut control = game.clone();
    resolve_command_batch(&mut control, Vec::new());
    let order = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, order);
    assert!(game.army_movements.is_empty());
    assert_eq!(game.cities, control.cities);
    assert!(report.entries.iter().any(|entry| {
        entry.severity == ReportSeverity::Warning && entry.message.contains("命令被拒绝")
    }));
}

#[test]
fn resupply_forecast_accounts_for_a_due_decision_changing_truce_acceptance() {
    let mut game = resupply_siege(5);
    game.relation_mut("liu_bei", "cao_cao").score = -41;
    let turn = game.turn;
    queue_player_diplomacy(
        &mut game,
        DiplomacyOrder {
            issuer_faction_id: "liu_bei".into(),
            target_faction_id: "cao_cao".into(),
            kind: DiplomacyActionKind::Truce,
            source_city_id: "pingyuan".into(),
            receive_city_id: "pingyuan".into(),
            offer: ResourceBundle::default(),
            request: ResourceBundle::default(),
            submitted_turn: turn,
        },
    )
    .unwrap();
    let supply = resupply(10);
    assert_eq!(
        expedition_resupply_forecast(&game, &supply)
            .unwrap()
            .food_after,
        15
    );
    let decision = record_game_event_with_metadata(
        &mut game,
        GameEventDraft {
            kind: GameEventKind::Military,
            severity: GameEventSeverity::Info,
            scope: GameEventScope::Player,
            title: "释放降卒".into(),
            summary: String::new(),
            detail: String::new(),
            city_id: Some("pingyuan".into()),
            faction_id: Some("liu_bei".into()),
            officer_id: None,
            resolution: EventResolution::PendingDecision {
                deadline_turn: turn,
                default_choice_id: "release".into(),
                choices: vec![EventChoice {
                    id: "release".into(),
                    label: "释放".into(),
                    description: String::new(),
                    outcome_text: String::new(),
                    requirements: EventChoiceRequirements::default(),
                    effects: EventChoiceEffects {
                        dynamic: vec![DynamicEventEffect {
                            kind: DynamicEventEffectKind::DiplomaticScore,
                            amount: 2,
                        }],
                        ..Default::default()
                    },
                }],
            },
        },
        None,
        Some("cao_cao".into()),
    );
    assert!(
        expedition_resupply_forecast(&game, &supply)
            .unwrap_err()
            .to_string()
            .contains("预计先达成停战")
    );
    assert!(queue_player_command(&mut game, supply).is_err());
    assert_eq!(game.army_movements[0].food_supply, 5);
    assert!(expedition_resupply_sources(&game, "zhang_fei").is_empty());
    resolve_command_batch(&mut game, Vec::new());
    assert!(game.army_movements.is_empty());
    assert!(game.events.iter().any(|event| {
        event.id == decision && matches!(event.resolution, EventResolution::Expired { .. })
    }));
}

#[test]
fn cargo_is_deducted_on_departure_and_delivered_once_after_travel() {
    let mut game = game();
    let mut control = game.clone();
    let cargo = resources(300, 600, 240);
    queue_player_command(&mut game, transfer(cargo.clone())).unwrap();
    assert_eq!(game.cities["pingyuan"].gold, 10_000);
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    resolve_command_batch(&mut control, vec![transfer(ResourceBundle::default())]);
    assert_eq!(game.army_movements[0].cargo, cargo);
    assert_eq!(
        difference(
            &city_resources(&control, "pingyuan"),
            &city_resources(&game, "pingyuan")
        ),
        cargo
    );
    assert_eq!(
        city_resources(&game, "xiapi"),
        city_resources(&control, "xiapi")
    );
    assert_eq!(game.officers["jian_yong"].city_id, None);
    let report = resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert!(game.army_movements.is_empty());
    assert_eq!(game.officers["jian_yong"].city_id.as_deref(), Some("xiapi"));
    assert_eq!(
        difference(
            &city_resources(&game, "xiapi"),
            &city_resources(&control, "xiapi")
        ),
        cargo
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("300 金、600 粮、240 建材入库"))
    );
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(
        difference(
            &city_resources(&game, "xiapi"),
            &city_resources(&control, "xiapi")
        ),
        cargo
    );
}

#[test]
fn officers_can_relocate_without_troops_or_resources_and_departing_governor_is_cleared() {
    let mut game = game();
    let mut command = transfer(ResourceBundle::default());
    if let CommandKind::Transfer { officer_ids, .. } = &mut command.kind {
        officer_ids.push("guan_yu".to_string());
    }
    queue_player_command(&mut game, command).unwrap();
    assert!(game.pending_officer_ids().contains("jian_yong"));
    assert!(game.pending_officer_ids().contains("guan_yu"));
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    assert!(report.entries.iter().any(|entry| {
        entry.severity == ReportSeverity::Warning && entry.message.contains("太守职位空缺")
    }));
    assert!(game.cities["pingyuan"].governor_id.is_none());
    assert!(game.officers["guan_yu"].city_id.is_none());
    assert_eq!(game.army_movements[0].officer_ids.len(), 2);
    resolve_command_batch(&mut game, Vec::new());
    assert_eq!(game.officers["guan_yu"].city_id.as_deref(), Some("xiapi"));
}

#[test]
fn transport_rejects_negative_cargo_and_every_resource_shortage() {
    let mut game = game();
    for cargo in [
        resources(-1, 0, 0),
        resources(0, -1, 0),
        resources(0, 0, -1),
        resources(10_001, 0, 0),
        resources(0, 10_001, 0),
        resources(0, 0, 10_001),
    ] {
        let before = game.clone();
        assert!(queue_player_command(&mut game, transfer(cargo)).is_err());
        assert_eq!(game, before);
    }
}

#[test]
fn transport_is_revalidated_if_resources_are_spent_before_resolution() {
    let mut game = game();
    queue_player_command(&mut game, transfer(resources(500, 100, 100))).unwrap();
    game.cities.get_mut("pingyuan").unwrap().gold = 0;
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    assert!(game.army_movements.is_empty());
    assert_eq!(
        game.officers["jian_yong"].city_id.as_deref(),
        Some("pingyuan")
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("命令被拒绝"))
    );
}

#[test]
fn supplies_can_reinforce_a_siege_but_cannot_leave_a_blockaded_source() {
    let mut game = game();
    resolve_command_batch(&mut game, vec![transfer(ResourceBundle::default())]);
    let mut siege = game.army_movements[0].clone();
    siege.kind = ArmyMovementKind::Expedition;
    siege.issuer_faction_id = "cao_cao".to_string();
    siege.commander_id = "cao_cao".to_string();
    siege.officer_ids = vec!["cao_cao".to_string()];
    siege.source_city_id = "xuchang".to_string();
    siege.siege_started_turn = Some(game.turn);
    game.army_movements = vec![siege];
    let mut command = transfer(resources(100, 200, 50));
    command.officer_id = Some("sun_qian".to_string());
    validate_command_for_state(&game, &command).unwrap();
    game.army_movements[0].target_city_id = "pingyuan".to_string();
    assert!(queue_player_command(&mut game, command.clone()).is_err());
    if let CommandKind::Transfer { resources, .. } = &mut command.kind {
        *resources = ResourceBundle::default();
    }
    // Personnel and troops can still withdraw under the existing transfer rules.
    validate_command_for_state(&game, &command).unwrap();
}

#[test]
fn a_governor_leading_an_expedition_no_longer_defends_the_source_city() {
    let mut game = game();
    game.roads.push(Road {
        from: "pingyuan".to_string(),
        to: "xuchang".to_string(),
    });
    let command = Command {
        issuer_faction_id: "liu_bei".to_string(),
        city_id: "pingyuan".to_string(),
        officer_id: Some("guan_yu".to_string()),
        kind: CommandKind::Expedition {
            target_city_id: "xuchang".to_string(),
            assignments: vec![ExpeditionAssignment::commander(
                "guan_yu".to_string(),
                TroopKind::Infantry,
                100,
            )],
            food_supply: 100,
        },
    };
    queue_player_command(&mut game, command).unwrap();
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    assert!(report.entries.iter().any(|entry| {
        entry.severity == ReportSeverity::Warning && entry.message.contains("太守职位空缺")
    }));
    assert!(game.cities["pingyuan"].governor_id.is_none());
    assert!(game.officers["guan_yu"].city_id.is_none());
}

#[test]
fn cargo_returns_to_source_if_destination_falls_in_transit() {
    let mut game = game();
    let mut control = game.clone();
    let cargo = resources(300, 600, 240);
    resolve_command_batch(&mut game, vec![transfer(cargo.clone())]);
    resolve_command_batch(&mut control, vec![transfer(ResourceBundle::default())]);
    game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".to_string();
    control.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".to_string();
    let report = resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert!(game.army_movements.is_empty());
    assert_eq!(
        game.officers["jian_yong"].city_id.as_deref(),
        Some("pingyuan")
    );
    assert_eq!(
        city_resources(&game, "pingyuan"),
        city_resources(&control, "pingyuan")
    );
    assert_eq!(
        city_resources(&game, "xiapi"),
        city_resources(&control, "xiapi")
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("带回 300 金、600 粮、240 建材"))
    );
}

#[test]
fn cargo_reroutes_to_remaining_friendly_city_when_both_endpoints_fall() {
    let mut game = game();
    let mut control = game.clone();
    let cargo = resources(300, 600, 240);
    resolve_command_batch(&mut game, vec![transfer(cargo.clone())]);
    resolve_command_batch(&mut control, vec![transfer(ResourceBundle::default())]);
    for state in [&mut game, &mut control] {
        state.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".to_string();
        state.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".to_string();
        state.cities.get_mut("xuchang").unwrap().faction_id = "liu_bei".to_string();
    }
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(
        game.officers["jian_yong"].city_id.as_deref(),
        Some("xuchang")
    );
    assert_eq!(
        difference(
            &city_resources(&game, "xuchang"),
            &city_resources(&control, "xuchang")
        ),
        cargo
    );
    assert_eq!(
        city_resources(&game, "xiapi"),
        city_resources(&control, "xiapi")
    );
}

#[test]
fn pending_and_in_transit_cargo_survive_save_load() {
    let mut game = game();
    let cargo = resources(300, 600, 240);
    queue_player_command(&mut game, transfer(cargo.clone())).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("pending", "运输待发", &game).unwrap();
    let mut loaded = saves.load_slot("pending").unwrap();
    assert_eq!(game.pending_commands, loaded.pending_commands);
    let commands = loaded.pending_commands.clone();
    resolve_command_batch(&mut loaded, commands);
    saves.save_slot("travel", "运输途中", &loaded).unwrap();
    let mut resumed = saves.load_slot("travel").unwrap();
    assert_eq!(resumed.army_movements[0].cargo, cargo);
    assert_eq!(resumed.cities, loaded.cities);
    resolve_command_batch(&mut resumed, Vec::new());
    assert!(resumed.army_movements.is_empty());
    assert_eq!(
        resumed.officers["jian_yong"].city_id.as_deref(),
        Some("xiapi")
    );
}

#[test]
fn ai_staffs_empty_cities_without_sending_its_ruler_or_governor() {
    let mut game = game();
    game.officers.get_mut("zhang_fei").unwrap().city_id = None;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    validate_command_for_state(&game, command).unwrap();
    assert!(
        matches!(&command.kind, CommandKind::Transfer { target_city_id, .. } if target_city_id == "xiapi")
    );
    let mut moving = BTreeSet::new();
    command.collect_officer_ids(&mut moving);
    assert_eq!(moving.len(), 2);
    assert!(!moving.contains("liu_bei"));
    assert!(!moving.contains("guan_yu"));
    resolve_command_batch(&mut game, response.commands);
    resolve_command_batch(&mut game, Vec::new());
    assert!(game.officers_in_city("xiapi").len() >= 2);
}

#[test]
fn ai_can_staff_a_distant_city_through_friendly_intermediate_cities() {
    let mut game = game();
    let target = game.cities.get_mut("xuchang").unwrap();
    target.faction_id = "liu_bei".to_string();
    target.governor_id = None;
    game.officers.get_mut("cao_cao").unwrap().city_id = None;
    game.roads.push(Road {
        from: "xiapi".to_string(),
        to: "xuchang".to_string(),
    });
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    assert!(
        matches!(&command.kind, CommandKind::Transfer { target_city_id, .. } if target_city_id == "xuchang")
    );
    validate_command_for_state(&game, command).unwrap();

    // An enemy-controlled intermediate city must stop the staff convoy.
    game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".to_string();
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(!response.commands.iter().any(|command| matches!(&command.kind, CommandKind::Transfer { target_city_id, .. } if target_city_id == "xuchang")));
}

#[test]
fn ai_relief_cargo_cannot_empty_the_donors_coffers() {
    let mut game = game();
    game.cities.get_mut("xiapi").unwrap().gold = 20;
    game.cities.get_mut("pingyuan").unwrap().gold = 1_500;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    if let CommandKind::Transfer {
        target_city_id,
        resources,
        ..
    } = &command.kind
    {
        assert_eq!(target_city_id, "xiapi");
        assert!(resources.gold > 0 && resources.gold <= 1_100);
    } else {
        panic!("expected relief convoy");
    }
    validate_command_for_state(&game, command).unwrap();
}

#[test]
fn ai_avoids_repeated_dispatches_and_busy_officers() {
    let mut game = game();
    game.officers.get_mut("zhang_fei").unwrap().city_id = None;
    resolve_command_batch(&mut game, vec![transfer(ResourceBundle::default())]);
    let mut request = AiDecisionRequest::from_state(&game, "liu_bei");
    request.busy_officer_ids.insert("sun_qian".to_string());
    let response = RuleBasedAiProvider.decide(request);
    assert!(!response.commands.iter().any(|command| matches!(&command.kind, CommandKind::Transfer { target_city_id, .. } if target_city_id == "xiapi")));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| command.officer_id.as_deref() == Some("sun_qian"))
    );
    for command in response.commands {
        validate_command_for_state(&game, &command).unwrap();
    }
}

#[test]
fn ai_does_not_recruit_or_develop_when_it_cannot_pay() {
    let mut game = game();
    for city in game.cities.values_mut() {
        city.gold = 90;
        city.food = 260;
    }
    game.cities.get_mut("pingyuan").unwrap().training = 100;
    game.cities.get_mut("xiapi").unwrap().training = 100;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| matches!(command.kind, CommandKind::Recruit { .. }))
    );
    for command in response.commands {
        validate_command_for_state(&game, &command).unwrap();
    }
    for city in game.cities.values_mut() {
        city.gold = 0;
    }
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| matches!(command.kind, CommandKind::Develop { .. }))
    );
}
