use shogun::game::*;

fn game() -> GameState {
    SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap()
}

fn order(
    game: &GameState,
    target: &str,
    kind: DiplomacyActionKind,
    offer: ResourceBundle,
) -> DiplomacyOrder {
    DiplomacyOrder {
        issuer_faction_id: game.player_faction_id.clone(),
        target_faction_id: target.into(),
        kind,
        source_city_id: "pingyuan".into(),
        receive_city_id: "pingyuan".into(),
        offer,
        request: ResourceBundle::default(),
        submitted_turn: game.turn,
    }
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

fn surrounded_cao_cao() -> GameState {
    let mut game = game();
    game.month = 3;
    for city in game.cities.values_mut() {
        let holds_out = matches!(city.id.as_str(), "xuchang" | "luoyang");
        city.faction_id = if holds_out { "cao_cao" } else { "liu_bei" }.into();
        city.troops = TroopPool::new(if holds_out { 800 } else { 8_000 }, 0, 0);
        if holds_out {
            city.governor_id = None;
            city.facilities.clear();
        }
    }
    game.relation_mut("liu_bei", "cao_cao").score = -80;
    game
}

fn surrender(game: &GameState) -> DiplomacyOrder {
    order(
        game,
        "cao_cao",
        DiplomacyActionKind::DemandSurrender,
        ResourceBundle::default(),
    )
}

#[test]
fn surrender_is_limited_to_an_overwhelming_bordering_faction() {
    let early = game();
    assert!(
        validate_diplomacy_order(&early, &surrender(&early))
            .unwrap_err()
            .to_string()
            .contains("至少 53 城")
    );
    let mut late = surrounded_cao_cao();
    let proposal = surrender(&late);
    let mut with_gold = proposal.clone();
    with_gold.offer.gold = 1;
    assert!(validate_diplomacy_order(&late, &with_gold).is_err());
    let extra_cities = ["ye", "pingyuan", "xiapi"];
    for id in extra_cities {
        late.cities.get_mut(id).unwrap().faction_id = "cao_cao".into();
    }
    let alternate = order(
        &late,
        "cao_cao",
        DiplomacyActionKind::DemandSurrender,
        ResourceBundle::default(),
    );
    let alternate = DiplomacyOrder {
        source_city_id: "jianye".into(),
        receive_city_id: "jianye".into(),
        ..alternate
    };
    assert!(
        validate_diplomacy_order(&late, &alternate)
            .unwrap_err()
            .to_string()
            .contains("最多控制 4 城")
    );
    for id in extra_cities {
        late.cities.get_mut(id).unwrap().faction_id = "liu_bei".into();
    }
    late.roads.clear();
    assert!(
        validate_diplomacy_order(&late, &proposal)
            .unwrap_err()
            .to_string()
            .contains("边境城池")
    );
}

#[test]
fn surrender_is_rechecked_at_settlement_when_enemy_troops_increase() {
    let mut game = surrounded_cao_cao();
    let proposal = surrender(&game);
    queue_player_diplomacy(&mut game, proposal).unwrap();
    game.cities.get_mut("xuchang").unwrap().troops = TroopPool::new(200_000, 0, 0);
    let mut no_proposal = game.clone();
    no_proposal.pending_diplomacy.clear();
    resolve_command_batch(&mut no_proposal, vec![]);
    let report = resolve_command_batch(&mut game, vec![]);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("对方三倍"))
    );
    assert!(game.pending_diplomacy.is_empty());
    assert_eq!(game.cities, no_proposal.cities);
    assert_eq!(game.officers, no_proposal.officers);
    assert!(game.faction_alive("cao_cao"));
}

#[test]
fn accepted_surrender_transfers_cities_and_recalls_siegers_before_victory() {
    let mut game = surrounded_cao_cao();
    let governor = game.officers.get_mut("xun_yu").unwrap();
    governor.faction_id = "cao_cao".into();
    governor.city_id = Some("xuchang".into());
    governor.status = OfficerStatus::Active;
    game.cities.get_mut("xuchang").unwrap().governor_id = Some("xun_yu".into());
    let commander = game.officers.get_mut("cao_cao").unwrap();
    commander.city_id = None;
    commander.office_id = Some("grand_general".into());
    let turn = game.turn;
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(1_000, 0, 0),
        cargo: ResourceBundle::default(),
        stock: StockCargo::default(),
        stock_delivery_waiting: false,
        food_supply: 700,
        wounded_troops: TroopPool::new(100, 0, 0),
        assignments: vec![ExpeditionAssignment::commander(
            "cao_cao".into(),
            TroopKind::Infantry,
            1_000,
        )],
        siege_started_turn: Some(turn),
        training: 70,
        distance_li: 400,
        departure_turn: turn.saturating_sub(1),
        arrival_turn: turn,
    });
    game.city_items
        .entry("xuchang".into())
        .or_default()
        .insert(ItemKind::Medicine, 2);
    let proposal = surrender(&game);
    queue_player_diplomacy(&mut game, proposal).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(directory.path());
    saves.save_slot("surrender", "劝降前", &game).unwrap();
    game = saves.load_slot("surrender").unwrap();
    assert!(game.faction_alive("cao_cao"));
    let report = resolve_command_batch(&mut game, vec![]);
    assert!(matches!(game.status, GameStatus::Victory { .. }));
    assert!(game.army_movements.is_empty());
    assert!(game.pending_diplomacy.is_empty());
    assert!(game.relation("liu_bei", "cao_cao").is_none());
    assert_eq!(
        game.cities["xuchang"].governor_id.as_deref(),
        Some("xun_yu")
    );
    assert_eq!(game.officers["cao_cao"].faction_id, "liu_bei");
    assert_eq!(game.officers["cao_cao"].city_id.as_deref(), Some("xuchang"));
    assert_eq!(game.officers["cao_cao"].office_id, None);
    assert_eq!(game.item_count("xuchang", ItemKind::Medicine), 2);
    assert!(game.cities["xuchang"].troops.total() >= 1_800);
    assert!(game.cities["xuchang"].wounded_troops.total() > 0);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("接受"))
    );
    assert!(game.events.iter().any(|event| event.title == "势力归降"));
    saves.save_slot("victory", "劝降后", &game).unwrap();
    let mut victory = saves.load_slot("victory").unwrap();
    resolve_command_batch(&mut victory, vec![]);
    assert_eq!(victory, game);
}

#[test]
fn arrival_after_surrender_ignores_the_new_owners_former_siege() {
    let mut game = surrounded_cao_cao();
    game.turn = 10;
    game.cities.get_mut("jianye").unwrap().faction_id = "sun_quan".into();
    let turn = game.turn;
    for (faction, commander, source, siege_started_turn) in [
        ("sun_quan", "sun_quan", "jianye", None),
        ("liu_bei", "zhang_fei", "xiapi", Some(turn - 1)),
    ] {
        let officer = game.officers.get_mut(commander).unwrap();
        officer.faction_id = faction.into();
        officer.status = OfficerStatus::Active;
        officer.city_id = None;
        game.army_movements.push(ArmyMovement {
            kind: ArmyMovementKind::Expedition,
            issuer_faction_id: faction.into(),
            source_city_id: source.into(),
            target_city_id: "xuchang".into(),
            commander_id: commander.into(),
            officer_ids: vec![commander.into()],
            troops: TroopPool::new(1_000, 0, 0),
            cargo: ResourceBundle::default(),
            stock: StockCargo::default(),
            stock_delivery_waiting: false,
            food_supply: 700,
            wounded_troops: TroopPool::default(),
            assignments: vec![ExpeditionAssignment::commander(
                commander.into(),
                TroopKind::Infantry,
                1_000,
            )],
            siege_started_turn,
            training: 70,
            distance_li: 400,
            departure_turn: turn - 2,
            arrival_turn: siege_started_turn.unwrap_or(turn),
        });
    }
    let proposal = surrender(&game);
    queue_player_diplomacy(&mut game, proposal).unwrap();

    let report = resolve_command_batch(&mut game, Vec::new());
    let siege_round = report
        .entries
        .iter()
        .position(|entry| entry.message.contains("孙权 抵达 许昌，开始围攻"))
        .unwrap();
    let friendly_entry = report
        .entries
        .iter()
        .position(|entry| entry.message.contains("出征队进入 许昌"))
        .unwrap();

    assert!(siege_round < friendly_entry);
    assert_eq!(game.status, GameStatus::Running);
    assert_eq!(game.cities["xuchang"].faction_id, "liu_bei");
    assert_eq!(
        game.officers["zhang_fei"].city_id.as_deref(),
        Some("xuchang")
    );
    assert_eq!(game.officers["sun_quan"].city_id, None);
    assert_eq!(game.army_movements.len(), 1);
    let siege = &game.army_movements[0];
    assert_eq!(siege.commander_id, "sun_quan");
    assert_eq!(siege.target_city_id, "xuchang");
    assert_eq!(siege.siege_started_turn, Some(turn));
}

#[test]
fn six_month_truce_covers_six_settlements_including_the_signing_month() {
    let mut game = game();
    game.relation_mut("liu_bei", "cao_cao").score = -40;
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::Truce,
        ResourceBundle::default(),
    );
    queue_player_diplomacy(&mut game, proposal).unwrap();
    for month in 0..6 {
        if month > 0 {
            assert!(
                game.relation("liu_bei", "cao_cao")
                    .unwrap()
                    .has_active_truce(game.turn)
            );
        }
        resolve_command_batch(&mut game, vec![]);
    }
    assert!(
        !game
            .relation("liu_bei", "cao_cao")
            .unwrap()
            .has_active_truce(game.turn)
    );
}

#[test]
fn shorter_truce_does_not_shorten_an_existing_peace() {
    let mut game = game();
    let until = game.turn + 20;
    let relation = game.relation_mut("liu_bei", "cao_cao");
    relation.score = 0;
    relation.truce_until_turn = Some(until);
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::Truce,
        ResourceBundle::default(),
    );
    queue_player_diplomacy(&mut game, proposal).unwrap();
    resolve_command_batch(&mut game, vec![]);
    assert_eq!(
        game.relation("liu_bei", "cao_cao")
            .unwrap()
            .truce_until_turn,
        Some(until)
    );
}

#[test]
fn truce_and_peace_end_ongoing_expeditions_in_both_directions() {
    for kind in [
        DiplomacyActionKind::Truce,
        DiplomacyActionKind::RequestPeace,
    ] {
        let mut game = game();
        game.turn = 10;
        game.relation_mut("liu_bei", "cao_cao").score = 0;
        for (commander, faction, source, target, besieging) in [
            ("zhang_fei", "liu_bei", "xiapi", "xuchang", true),
            ("cao_cao", "cao_cao", "xuchang", "xiapi", false),
            ("sun_quan", "sun_quan", "jianye", "xiapi", false),
        ] {
            game.officers.get_mut(commander).unwrap().city_id = None;
            game.army_movements.push(ArmyMovement {
                kind: ArmyMovementKind::Expedition,
                issuer_faction_id: faction.into(),
                source_city_id: source.into(),
                target_city_id: target.into(),
                commander_id: commander.into(),
                officer_ids: vec![commander.into()],
                troops: TroopPool::new(1_000, 0, 0),
                cargo: ResourceBundle::default(),
                stock: StockCargo::default(),
                stock_delivery_waiting: false,
                food_supply: 700,
                wounded_troops: TroopPool::new(100, 0, 0),
                assignments: vec![ExpeditionAssignment::commander(
                    commander.into(),
                    TroopKind::Infantry,
                    1_000,
                )],
                training: 70,
                distance_li: 500,
                departure_turn: game.turn - 1,
                arrival_turn: if besieging {
                    game.turn - 1
                } else {
                    game.turn + 13
                },
                siege_started_turn: besieging.then_some(game.turn - 1),
            });
        }
        let proposal = order(&game, "cao_cao", kind, ResourceBundle::default());
        queue_player_diplomacy(&mut game, proposal).unwrap();
        let report = resolve_command_batch(&mut game, Vec::new());

        assert_eq!(game.army_movements.len(), 1);
        assert_eq!(game.army_movements[0].commander_id, "sun_quan");
        assert_eq!(game.officers["zhang_fei"].city_id.as_deref(), Some("xiapi"));
        assert_eq!(game.officers["cao_cao"].city_id.as_deref(), Some("xuchang"));
        assert_eq!(
            report
                .entries
                .iter()
                .filter(|entry| {
                    entry
                        .message
                        .contains("保全 1000 兵、100 伤兵，带回 0 金、700 粮")
                })
                .count(),
            2
        );
        assert!(
            game.relation("liu_bei", "cao_cao")
                .unwrap()
                .has_active_truce(game.turn)
        );
    }
}

#[test]
fn diplomatic_gifts_accumulate_during_a_siege_and_can_secure_a_truce() {
    let mut game = game();
    game.turn = 10;
    game.relation_mut("liu_bei", "cao_cao").score = 0;
    game.cities.get_mut("pingyuan").unwrap().troops = TroopPool::new(8_000, 0, 0);
    game.officers.get_mut("cao_cao").unwrap().city_id = None;
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(6_000, 0, 0),
        cargo: ResourceBundle::default(),
        stock: StockCargo::default(),
        stock_delivery_waiting: false,
        food_supply: 1_000,
        wounded_troops: TroopPool::default(),
        assignments: vec![ExpeditionAssignment::commander(
            "cao_cao".into(),
            TroopKind::Infantry,
            6_000,
        )],
        training: 70,
        distance_li: 500,
        departure_turn: 9,
        arrival_turn: 10,
        siege_started_turn: None,
    });

    resolve_command_batch(&mut game, Vec::new());
    assert_eq!(game.relation("liu_bei", "cao_cao").unwrap().score, -80);
    assert_eq!(game.army_movements[0].siege_started_turn, Some(10));

    for expected_score in [-68, -56, -44, -32] {
        let offer = ResourceBundle {
            food: 1_600,
            ..Default::default()
        };
        let proposal = order(
            &game,
            "cao_cao",
            DiplomacyActionKind::ImproveRelations,
            offer,
        );
        game.cities.get_mut("pingyuan").unwrap().food = 3_000;
        assert!(game.cities["pingyuan"].troops.total() > 0);
        let before = game.army_movements[0].food_supply;
        queue_player_diplomacy(&mut game, proposal).unwrap();
        resolve_command_batch(&mut game, Vec::new());
        assert_eq!(
            game.relation("liu_bei", "cao_cao").unwrap().score,
            expected_score
        );
        assert!(game.army_movements[0].food_supply < before);
        assert_eq!(game.army_movements[0].siege_started_turn, Some(10));
    }

    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::Truce,
        ResourceBundle::default(),
    );
    assert!(diplomacy_order_would_succeed(&game, &proposal).unwrap());
    queue_player_diplomacy(&mut game, proposal).unwrap();
    resolve_command_batch(&mut game, Vec::new());
    assert!(game.army_movements.is_empty());
    assert!(
        game.relation("liu_bei", "cao_cao")
            .unwrap()
            .has_active_truce(game.turn)
    );
}

#[test]
fn diplomatic_offers_cannot_promise_the_same_city_gold_twice() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 150;
    let offer = ResourceBundle {
        gold: 100,
        ..Default::default()
    };
    let first = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ImproveRelations,
        offer.clone(),
    );
    let second = order(
        &game,
        "sun_quan",
        DiplomacyActionKind::ImproveRelations,
        offer,
    );
    queue_player_diplomacy(&mut game, first).unwrap();
    let before = game.clone();
    assert!(queue_player_diplomacy(&mut game, second).is_err());
    assert_eq!(game, before);
}

#[test]
fn diplomatic_offer_reserves_funds_before_a_city_order_is_queued() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 150;
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ImproveRelations,
        ResourceBundle {
            gold: 100,
            ..Default::default()
        },
    );
    queue_player_diplomacy(&mut game, proposal).unwrap();
    assert!(queue_player_command(&mut game, develop()).is_err());
    assert_eq!(game.cities["pingyuan"].gold, 150);
    game.pending_diplomacy.clear();
    queue_player_command(&mut game, develop()).unwrap();
}

#[test]
fn a_new_diplomatic_offer_preserves_an_already_queued_city_order_budget() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 150;
    queue_player_command(&mut game, develop()).unwrap();
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ImproveRelations,
        ResourceBundle {
            gold: 100,
            ..Default::default()
        },
    );
    let before = game.clone();
    assert!(queue_player_diplomacy(&mut game, proposal).is_err());
    assert_eq!(game, before);
}

#[test]
fn peace_and_passage_cover_twelve_settlements_and_renew_without_shortening() {
    for kind in [
        DiplomacyActionKind::RequestPeace,
        DiplomacyActionKind::PassageRight,
    ] {
        let mut game = game();
        game.relation_mut("liu_bei", "cao_cao").score = 20;
        let start = game.turn;
        let proposal = order(&game, "cao_cao", kind, ResourceBundle::default());
        assert_eq!(
            diplomacy_forecast(&game, &proposal).treaty_until_turn,
            Some(start + 11)
        );
        queue_player_diplomacy(&mut game, proposal).unwrap();
        for month in 0..12 {
            if month > 0 {
                let relation = game.relation("liu_bei", "cao_cao").unwrap();
                assert!(if kind == DiplomacyActionKind::PassageRight {
                    relation.has_passage_right("liu_bei", game.turn)
                } else {
                    relation.has_active_truce(game.turn)
                });
            }
            resolve_command_batch(&mut game, vec![]);
        }
        let relation = game.relation("liu_bei", "cao_cao").unwrap();
        assert_eq!(relation.truce_until_turn, None);
        assert!(relation.passage_rights.is_empty());

        let until = game.turn + 30;
        let relation = game.relation_mut("liu_bei", "cao_cao");
        if kind == DiplomacyActionKind::PassageRight {
            relation.passage_rights.insert("liu_bei".into(), until);
        } else {
            relation.truce_until_turn = Some(until);
        }
        let proposal = order(&game, "cao_cao", kind, ResourceBundle::default());
        assert_eq!(
            diplomacy_forecast(&game, &proposal).treaty_until_turn,
            Some(until)
        );
        queue_player_diplomacy(&mut game, proposal).unwrap();
        resolve_command_batch(&mut game, vec![]);
        let relation = game.relation("liu_bei", "cao_cao").unwrap();
        assert!(if kind == DiplomacyActionKind::PassageRight {
            relation.passage_rights.get("liu_bei") == Some(&until)
        } else {
            relation.truce_until_turn == Some(until)
        });
    }
}

#[test]
fn treaty_notices_happen_once_at_the_last_month_and_expiry_across_save_load() {
    let mut game = game();
    let start = game.turn;
    let relation = game.relation_mut("liu_bei", "cao_cao");
    relation.truce_until_turn = Some(start + 2);
    relation.passage_rights.insert("liu_bei".into(), start + 2);
    let unrelated = game.relation_mut("sun_quan", "cao_cao");
    unrelated.truce_until_turn = Some(start + 2);
    for _ in 0..2 {
        resolve_command_batch(&mut game, vec![]);
    }
    assert_eq!(
        game.events
            .iter()
            .filter(|e| e.title == "条约即将到期")
            .count(),
        2
    );
    assert_eq!(
        game.events.iter().filter(|e| e.title == "条约到期").count(),
        0
    );
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("treaty", "条约末月", &game).unwrap();
    let mut loaded = saves.load_slot("treaty").unwrap();
    resolve_command_batch(&mut loaded, vec![]);
    resolve_command_batch(&mut loaded, vec![]);
    let notices: Vec<_> = loaded
        .events
        .iter()
        .filter(|e| e.title == "条约到期")
        .collect();
    assert_eq!(notices.len(), 2);
    assert!(
        notices
            .iter()
            .all(|e| e.related_faction_id.as_deref() == Some("cao_cao")
                && e.turn == start + 3
                && e.resolution == EventResolution::NoneRequired)
    );
    assert_eq!(
        loaded
            .events
            .iter()
            .filter(|e| e.title == "条约即将到期")
            .count(),
        2
    );
    let relation = loaded.relation("liu_bei", "cao_cao").unwrap();
    assert_eq!(relation.truce_until_turn, None);
    assert!(relation.passage_rights.is_empty());
    assert_eq!(
        loaded
            .relation("sun_quan", "cao_cao")
            .unwrap()
            .truce_until_turn,
        None
    );
}

#[test]
fn expired_entries_cannot_hide_hostility_before_the_next_settlement() {
    let mut relation = DiplomaticRelation::new("liu_bei".into(), "cao_cao".into());
    relation.score = -80;
    relation.truce_until_turn = Some(5);
    relation.passage_rights.insert("liu_bei".into(), 6);
    assert!(!relation.is_hostile(5));
    assert!(!relation.is_hostile(6));
    assert!(relation.is_hostile(7));
}

#[test]
fn exact_budget_can_be_shared_and_canceling_orders_releases_only_their_reservation() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 180;
    queue_player_command(&mut game, develop()).unwrap();
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ImproveRelations,
        ResourceBundle {
            gold: 100,
            ..Default::default()
        },
    );
    queue_player_diplomacy(&mut game, proposal).unwrap();
    assert_eq!(available_city_resources(&game, "pingyuan").unwrap().gold, 0);
    assert_eq!(game.cities["pingyuan"].gold, 180);
    game.pending_commands.clear();
    assert_eq!(
        available_city_resources(&game, "pingyuan").unwrap().gold,
        80
    );
    game.pending_diplomacy.clear();
    assert_eq!(
        available_city_resources(&game, "pingyuan").unwrap().gold,
        180
    );
}

#[test]
fn outgoing_food_and_materials_are_held_for_transport_in_either_submission_order() {
    for gift_first in [true, false] {
        let mut game = game();
        game.cities.get_mut("xiapi").unwrap().faction_id = "liu_bei".into();
        let source = game.cities.get_mut("pingyuan").unwrap();
        source.food = 500;
        source.materials = 300;
        game.roads.push(Road {
            from: "pingyuan".into(),
            to: "xiapi".into(),
        });
        let mut command = develop();
        command.kind = CommandKind::Transfer {
            stock: StockCargo::default(),
            target_city_id: "xiapi".into(),
            troops: TroopPool::default(),
            officer_ids: vec![],
            resources: ResourceBundle {
                gold: 0,
                food: 300,
                materials: 200,
            },
        };
        let proposal = order(
            &game,
            "cao_cao",
            DiplomacyActionKind::ImproveRelations,
            ResourceBundle {
                gold: 0,
                food: 250,
                materials: 150,
            },
        );
        if gift_first {
            queue_player_diplomacy(&mut game, proposal).unwrap();
            assert!(queue_player_command(&mut game, command).is_err());
            let available = available_city_resources(&game, "pingyuan").unwrap();
            assert_eq!((available.food, available.materials), (250, 150));
        } else {
            queue_player_command(&mut game, command).unwrap();
            assert!(queue_player_diplomacy(&mut game, proposal).is_err());
            let available = available_city_resources(&game, "pingyuan").unwrap();
            assert_eq!((available.food, available.materials), (200, 100));
        }
    }
}

#[test]
fn research_cannot_spend_held_gold_but_can_use_uncommitted_gold_in_other_cities() {
    let mut game = game();
    for city in game
        .cities
        .values_mut()
        .filter(|c| c.faction_id == "liu_bei")
    {
        city.gold = 0;
    }
    game.cities.get_mut("pingyuan").unwrap().gold = 180;
    queue_player_command(&mut game, develop()).unwrap();
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ImproveRelations,
        ResourceBundle {
            gold: 100,
            ..Default::default()
        },
    );
    queue_player_diplomacy(&mut game, proposal).unwrap();
    assert_eq!(faction_available_gold(&game, "liu_bei"), 0);
    let before = game.clone();
    assert!(matches!(
        start_research(&mut game, "liu_bei", "militia_drill"),
        Err(TechnologyError::InsufficientGold {
            required: 90,
            available: 0
        })
    ));
    assert_eq!(game, before);
    let other = game
        .cities
        .values_mut()
        .find(|c| c.faction_id == "liu_bei" && c.id != "pingyuan")
        .unwrap();
    other.gold = 90;
    assert_eq!(faction_available_gold(&game, "liu_bei"), 90);
    assert_eq!(
        start_research(&mut game, "liu_bei", "militia_drill")
            .unwrap()
            .cost_paid,
        90
    );
    assert_eq!(game.cities["pingyuan"].gold, 180);
    assert_eq!(faction_total_gold(&game, "liu_bei"), 180);
    assert_eq!(faction_available_gold(&game, "liu_bei"), 0);
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    assert!(!report.entries.iter().any(|e| e.message.contains("被拒绝")));
}

#[test]
fn forecast_extra_value_is_the_exact_acceptance_boundary_including_negative_division() {
    let mut game = game();
    for score in [-41, -40, -39] {
        game.relation_mut("liu_bei", "cao_cao").score = score;
        for net in [-201, -100, -99, 0, 99, 100] {
            let mut proposal = order(
                &game,
                "cao_cao",
                DiplomacyActionKind::Truce,
                ResourceBundle {
                    gold: net.max(0),
                    ..Default::default()
                },
            );
            proposal.request.gold = (-net).max(0);
            let extra = diplomacy_forecast(&game, &proposal).additional_offer_value;
            let accepted_now = diplomacy_order_would_succeed(&game, &proposal).unwrap();
            assert_eq!(extra == 0, accepted_now, "score {score}, net {net}");
            if extra > 0 {
                proposal.offer.gold += i32::try_from(extra - 1).unwrap();
                assert!(!diplomacy_order_would_succeed(&game, &proposal).unwrap());
                proposal.offer.gold += 1;
                assert!(diplomacy_order_would_succeed(&game, &proposal).unwrap());
            }
        }
    }
    assert_eq!(
        ResourceBundle {
            gold: i32::MAX,
            food: i32::MAX,
            materials: i32::MAX
        }
        .value(),
        i64::from(i32::MAX) * 3 + i64::from(i32::MAX) / 2
    );
}

#[test]
fn pending_gift_survives_save_load_without_early_or_duplicate_deduction() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 1180;
    queue_player_command(&mut game, develop()).unwrap();
    let mut control = game.clone();
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ImproveRelations,
        ResourceBundle {
            gold: 100,
            ..Default::default()
        },
    );
    queue_player_diplomacy(&mut game, proposal).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("pending", "待发外交", &game).unwrap();
    let mut loaded = saves.load_slot("pending").unwrap();
    assert_eq!(loaded.cities["pingyuan"].gold, 1180);
    assert_eq!(
        available_city_resources(&loaded, "pingyuan").unwrap().gold,
        1000
    );
    let commands = loaded.pending_commands.clone();
    let report = resolve_command_batch(&mut loaded, commands.clone());
    resolve_command_batch(&mut control, commands);
    assert!(!report.entries.iter().any(|e| e.message.contains("被拒绝")));
    assert_eq!(
        control.cities["pingyuan"].gold - loaded.cities["pingyuan"].gold,
        100
    );
    assert!(loaded.pending_diplomacy.is_empty());
    resolve_command_batch(&mut loaded, vec![]);
    resolve_command_batch(&mut control, vec![]);
    assert_eq!(
        control.cities["pingyuan"].gold - loaded.cities["pingyuan"].gold,
        100
    );
}

#[test]
fn exchange_rejects_receiver_overflow_without_mutating_stock() {
    let mut game = game();
    game.relation_mut("liu_bei", "cao_cao").score = 100;
    game.cities.get_mut("pingyuan").unwrap().materials = i32::MAX;
    let mut proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ResourceExchange,
        ResourceBundle::default(),
    );
    proposal.request.materials = 1;
    let before = game.clone();
    assert!(queue_player_diplomacy(&mut game, proposal).is_err());
    assert_eq!(game, before);
    game.cities.get_mut("xuchang").unwrap().materials = i32::MAX;
    let proposal = order(
        &game,
        "cao_cao",
        DiplomacyActionKind::ImproveRelations,
        ResourceBundle {
            materials: 1,
            ..Default::default()
        },
    );
    let before = game.clone();
    assert!(queue_player_diplomacy(&mut game, proposal).is_err());
    assert_eq!(game, before);
}
