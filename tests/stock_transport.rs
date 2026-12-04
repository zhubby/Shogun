use std::collections::BTreeMap;

use shogun::game::*;

fn game() -> GameState {
    let mut state = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    state
        .cities
        .retain(|id, _| ["pingyuan", "xiapi", "xuchang"].contains(&id.as_str()));
    state.officers.retain(|id, _| {
        [
            "liu_bei",
            "guan_yu",
            "zhang_fei",
            "jian_yong",
            "sun_qian",
            "cao_cao",
        ]
        .contains(&id.as_str())
    });
    for city_id in ["pingyuan", "xiapi"] {
        let city = state.cities.get_mut(city_id).unwrap();
        city.faction_id = "liu_bei".into();
        city.gold = 10_000;
        city.food = 20_000;
        city.materials = 10_000;
        city.facilities.clear();
        city.governor_id = None;
        city.training = 100;
        city.order = 100;
        city.wounded_troops = TroopPool::default();
        city.troops = TroopPool::new(500, 0, 0);
    }
    for id in ["liu_bei", "guan_yu", "jian_yong", "sun_qian"] {
        let officer = state.officers.get_mut(id).unwrap();
        officer.faction_id = "liu_bei".into();
        officer.city_id = Some("pingyuan".into());
        officer.status = OfficerStatus::Active;
        officer.office_id = None;
        officer.equipment = None;
    }
    let target_officer = state.officers.get_mut("zhang_fei").unwrap();
    target_officer.faction_id = "liu_bei".into();
    target_officer.city_id = Some("xiapi".into());
    target_officer.status = OfficerStatus::Active;
    target_officer.office_id = None;
    target_officer.equipment = None;
    state.cities.get_mut("xuchang").unwrap().faction_id = "cao_cao".into();
    let source = state.cities["pingyuan"].position;
    state.cities.get_mut("xiapi").unwrap().position = MapPosition {
        x: source.x + 20.0,
        y: source.y,
    };
    state.roads = vec![Road {
        from: "pingyuan".into(),
        to: "xiapi".into(),
    }];
    state
}

fn goods() -> StockCargo {
    StockCargo {
        items: ItemKind::ALL.into_iter().map(|item| (item, 2)).collect(),
        equipment: EquipmentKind::ALL
            .into_iter()
            .map(|equipment| (equipment, 2))
            .collect(),
    }
}

fn load_source(state: &mut GameState, cargo: &StockCargo) {
    state
        .city_items
        .insert("pingyuan".into(), cargo.items.clone());
    state
        .city_equipment
        .insert("pingyuan".into(), cargo.equipment.clone());
}

fn transfer(stock: StockCargo) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("jian_yong".into()),
        kind: CommandKind::Transfer {
            target_city_id: "xiapi".into(),
            troops: TroopPool::new(100, 0, 0),
            officer_ids: vec!["sun_qian".into()],
            resources: ResourceBundle {
                gold: 100,
                food: 200,
                materials: 50,
            },
            stock,
        },
    }
}

fn settle(state: &mut GameState) -> TurnReport {
    resolve_command_batch(state, state.pending_commands.clone())
}

#[test]
fn all_depot_goods_depart_together_arrive_once_and_never_auto_activate() {
    let mut state = game();
    let cargo = goods();
    load_source(&mut state, &cargo);
    state.officers.get_mut("jian_yong").unwrap().equipment = Some(EquipmentKind::FineSword);
    queue_player_command(&mut state, transfer(cargo.clone())).unwrap();
    assert_eq!(state.city_items["pingyuan"], cargo.items);
    for item in ItemKind::ALL {
        assert_eq!(available_city_item_count(&state, "pingyuan", item), 0);
    }
    assert!(queue_player_command(&mut state, transfer(cargo.clone())).is_err());
    settle(&mut state);
    assert_eq!(state.army_movements.len(), 1);
    assert_eq!(state.army_movements[0].stock, cargo);
    for item in ItemKind::ALL {
        assert_eq!(state.item_count("pingyuan", item), 0);
        assert_eq!(state.item_count("xiapi", item), 0);
    }
    assert!(state.officers["jian_yong"].city_id.is_none());
    assert!(state.officers["sun_qian"].city_id.is_none());
    settle(&mut state);
    assert!(state.army_movements.is_empty());
    assert_eq!(state.city_items["xiapi"], cargo.items);
    assert_eq!(state.city_equipment["xiapi"], cargo.equipment);
    assert_eq!(
        state.officers["jian_yong"].equipment,
        Some(EquipmentKind::FineSword)
    );
    assert_eq!(state.officers["sun_qian"].equipment, None);
    assert_eq!(
        state.officers["jian_yong"].city_id.as_deref(),
        Some("xiapi")
    );
    settle(&mut state);
    assert_eq!(state.city_items["xiapi"], cargo.items);
    assert_eq!(state.city_equipment["xiapi"], cargo.equipment);
}

#[test]
fn full_destination_unloads_people_once_so_an_arriving_officer_can_free_stock_room() {
    let mut state = game();
    let cargo = StockCargo {
        items: BTreeMap::from([(ItemKind::Medicine, 1)]),
        equipment: BTreeMap::from([(EquipmentKind::FineSword, 1)]),
    };
    load_source(&mut state, &cargo);
    state.city_items.insert(
        "xiapi".into(),
        BTreeMap::from([(ItemKind::Medicine, ITEM_STACK_LIMIT)]),
    );
    state.city_equipment.insert(
        "xiapi".into(),
        BTreeMap::from([(EquipmentKind::FineSword, EQUIPMENT_STOCK_LIMIT)]),
    );
    state.officers.get_mut("zhang_fei").unwrap().city_id = None;
    queue_player_command(&mut state, transfer(cargo.clone())).unwrap();
    settle(&mut state);
    settle(&mut state);
    assert!(state.army_movements[0].stock_delivery_waiting);
    let waiting = state.army_movements[0].clone();
    assert!(waiting.officer_ids.is_empty());
    assert!(waiting.troops.is_empty());
    assert!(waiting.cargo.is_empty());
    assert_eq!(
        state.officers["jian_yong"].city_id.as_deref(),
        Some("xiapi")
    );
    let mut control = state.clone();
    control.army_movements.clear();
    let sell = |kind| Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "xiapi".into(),
        officer_id: Some("jian_yong".into()),
        kind,
    };
    queue_player_command(
        &mut state,
        sell(CommandKind::Provision {
            item: ItemKind::Medicine,
            action: ItemAction::Sell,
        }),
    )
    .unwrap();
    let commands = state.pending_commands.clone();
    resolve_command_batch(&mut control, commands);
    settle(&mut state);
    assert_eq!(state.army_movements[0].stock, cargo);
    assert_eq!(state.army_movements[0].cargo, waiting.cargo);
    assert_eq!(state.cities, control.cities);
    assert_eq!(
        state.officers["jian_yong"].city_id.as_deref(),
        Some("xiapi")
    );
    assert_eq!(state.item_count("xiapi", ItemKind::Medicine), 8);
    let sale = sell(CommandKind::Outfit {
        equipment: EquipmentKind::FineSword,
        action: EquipmentAction::Sell,
    });
    queue_player_command(&mut state, sale.clone()).unwrap();
    resolve_command_batch(&mut control, vec![sale]);
    settle(&mut state);
    assert!(state.army_movements.is_empty());
    assert_eq!(state.item_count("xiapi", ItemKind::Medicine), 9);
    assert_eq!(state.equipment_count("xiapi", EquipmentKind::FineSword), 9);
    assert_eq!(state.cities["xiapi"].gold - control.cities["xiapi"].gold, 0);
    assert_eq!(
        state.officers["jian_yong"].city_id.as_deref(),
        Some("xiapi")
    );
}

#[test]
fn simultaneous_deliveries_share_real_capacity_without_losing_goods() {
    let mut state = game();
    let cargo = StockCargo {
        items: BTreeMap::from([(ItemKind::Medicine, 1)]),
        ..Default::default()
    };
    load_source(&mut state, &cargo);
    queue_player_command(&mut state, transfer(cargo.clone())).unwrap();
    settle(&mut state);
    state
        .city_items
        .insert("xiapi".into(), BTreeMap::from([(ItemKind::Medicine, 8)]));
    let mut second = state.army_movements[0].clone();
    second.commander_id = "guan_yu".into();
    second.officer_ids = vec!["guan_yu".into()];
    state.officers.get_mut("guan_yu").unwrap().city_id = None;
    state.army_movements.push(second);
    settle(&mut state);
    assert_eq!(state.item_count("xiapi", ItemKind::Medicine), 9);
    assert_eq!(state.army_movements.len(), 1);
    assert_eq!(state.army_movements[0].commander_id, "guan_yu");
    assert_eq!(state.army_movements[0].stock, cargo);
    assert!(state.army_movements[0].stock_delivery_waiting);
}

#[test]
fn missing_stock_carried_equipment_and_blockade_reject_without_mutation() {
    let original = game();
    for cargo in [
        goods(),
        StockCargo {
            items: BTreeMap::from([(ItemKind::Medicine, u32::MAX)]),
            ..Default::default()
        },
        StockCargo {
            equipment: BTreeMap::from([(EquipmentKind::FineSword, 1)]),
            ..Default::default()
        },
    ] {
        let mut state = original.clone();
        state.officers.get_mut("jian_yong").unwrap().equipment = Some(EquipmentKind::FineSword);
        let before = state.clone();
        assert!(queue_player_command(&mut state, transfer(cargo)).is_err());
        assert_eq!(state, before);
    }
    let mut state = original;
    load_source(&mut state, &goods());
    // A real expedition is not needed to execute the blockade check: this is an existing besieging army.
    state.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(1, 0, 0),
        cargo: ResourceBundle::default(),
        stock: StockCargo::default(),
        stock_delivery_waiting: false,
        food_supply: 100,
        wounded_troops: TroopPool::default(),
        assignments: vec![],
        siege_started_turn: Some(state.turn),
        training: 50,
        distance_li: 100,
        departure_turn: state.turn,
        arrival_turn: state.turn,
    });
    let before = state.clone();
    let mut stock_only = transfer(goods());
    if let CommandKind::Transfer { resources, .. } = &mut stock_only.kind {
        *resources = ResourceBundle::default();
    }
    assert!(
        queue_player_command(&mut state, stock_only)
            .unwrap_err()
            .to_string()
            .contains("被围")
    );
    assert_eq!(state, before);
}

#[test]
fn departure_rechecks_inventory_and_never_partially_deducts() {
    for lose_city in [false, true] {
        let mut state = game();
        let cargo = goods();
        load_source(&mut state, &cargo);
        queue_player_command(&mut state, transfer(cargo)).unwrap();
        if lose_city {
            state.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".into();
        } else {
            state
                .city_equipment
                .get_mut("pingyuan")
                .unwrap()
                .insert(EquipmentKind::FineSword, 0);
        }
        let items = state.city_items.clone();
        let equipment = state.city_equipment.clone();
        let report = settle(&mut state);
        assert!(state.army_movements.is_empty());
        assert_eq!(state.city_items, items);
        assert_eq!(state.city_equipment, equipment);
        assert_eq!(
            state.officers["jian_yong"].city_id.as_deref(),
            Some("pingyuan")
        );
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("拒绝"))
        );
    }
}

#[test]
fn lost_destination_preserves_stock_even_when_the_fallback_depot_is_full() {
    for lose_origin in [false, true] {
        let mut state = game();
        let cargo = goods();
        load_source(&mut state, &cargo);
        queue_player_command(&mut state, transfer(cargo.clone())).unwrap();
        settle(&mut state);
        state.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
        let fallback = if lose_origin {
            state.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".into();
            state.cities.get_mut("xuchang").unwrap().faction_id = "liu_bei".into();
            "xuchang"
        } else {
            "pingyuan"
        };
        state
            .city_items
            .insert(fallback.into(), BTreeMap::from([(ItemKind::Medicine, 9)]));
        settle(&mut state);
        assert_eq!(state.army_movements.len(), 1);
        assert_eq!(state.army_movements[0].target_city_id, fallback);
        assert_eq!(state.army_movements[0].stock, cargo);
        assert!(state.army_movements[0].stock_delivery_waiting);
        assert_eq!(state.item_count("xiapi", ItemKind::Medicine), 0);
        state
            .city_items
            .get_mut(fallback)
            .unwrap()
            .insert(ItemKind::Medicine, 7);
        settle(&mut state);
        assert!(state.army_movements.is_empty());
        assert_eq!(state.item_count(fallback, ItemKind::Medicine), 9);
        assert_eq!(state.equipment_count(fallback, EquipmentKind::FineSword), 2);
        assert_eq!(
            state.officers["jian_yong"].city_id.as_deref(),
            Some(fallback)
        );
    }
}

#[test]
fn pending_in_transit_and_waiting_deliveries_round_trip_and_resume_once() {
    let mut state = game();
    let cargo = goods();
    load_source(&mut state, &cargo);
    queue_player_command(&mut state, transfer(cargo.clone())).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    for stage in ["pending", "travel", "waiting"] {
        saves.save_slot(stage, stage, &state).unwrap();
        let loaded = saves.load_slot(stage).unwrap();
        assert_eq!(loaded.pending_commands, state.pending_commands);
        assert_eq!(loaded.army_movements, state.army_movements);
        state = loaded;
        if stage == "travel" {
            state.city_equipment.insert(
                "xiapi".into(),
                BTreeMap::from([(EquipmentKind::FineSword, 9)]),
            );
        }
        if stage != "waiting" {
            settle(&mut state);
        }
    }
    assert!(state.army_movements[0].stock_delivery_waiting);
    state
        .city_equipment
        .get_mut("xiapi")
        .unwrap()
        .insert(EquipmentKind::FineSword, 7);
    settle(&mut state);
    assert!(state.army_movements.is_empty());
    saves.save_slot("delivered", "完成交付", &state).unwrap();
    let mut loaded = saves.load_slot("delivered").unwrap();
    settle(&mut loaded);
    assert_eq!(loaded.city_items["xiapi"], cargo.items);
    assert_eq!(loaded.equipment_count("xiapi", EquipmentKind::FineSword), 9);
}

#[test]
fn ai_shares_surplus_goods_preserving_last_reserves_and_avoiding_duplicate_convoys() {
    let mut state = game();
    load_source(&mut state, &goods());
    state.cities.get_mut("xiapi").unwrap().wounded_troops = TroopPool::new(500, 0, 0);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&state, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    let CommandKind::Transfer {
        stock,
        target_city_id,
        ..
    } = &command.kind
    else {
        panic!("expected a stock convoy");
    };
    assert_eq!(target_city_id, "xiapi");
    assert_eq!(stock.item_count(ItemKind::Medicine), 1);
    assert_eq!(stock.item_count(ItemKind::DrillManual), 0);
    assert_eq!(stock.equipment_count(EquipmentKind::FineSword), 1);
    validate_command_for_state(&state, command).unwrap();
    resolve_command_batch(&mut state, vec![command.clone()]);
    let next = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&state, "liu_bei"));
    assert!(!next.commands.iter().any(|command| matches!(&command.kind, CommandKind::Transfer { target_city_id, .. } if target_city_id == "xiapi")));
    assert_eq!(state.item_count("pingyuan", ItemKind::Medicine), 1);
}

#[test]
fn events_cannot_spend_outgoing_goods_or_use_their_space_before_departure() {
    for delta in [-1, 1] {
        let mut state = game();
        let cargo = StockCargo {
            items: BTreeMap::from([(ItemKind::Medicine, 9)]),
            ..Default::default()
        };
        load_source(&mut state, &cargo);
        queue_player_command(&mut state, transfer(cargo)).unwrap();
        let event = record_game_event(
            &mut state,
            GameEventDraft {
                kind: GameEventKind::Economy,
                severity: GameEventSeverity::Info,
                scope: GameEventScope::Player,
                title: "交割检查".into(),
                summary: "检查运输预留".into(),
                detail: String::new(),
                city_id: Some("pingyuan".into()),
                faction_id: Some("liu_bei".into()),
                officer_id: None,
                resolution: EventResolution::PendingDecision {
                    deadline_turn: 5,
                    default_choice_id: "wait".into(),
                    choices: vec![
                        EventChoice {
                            id: "change".into(),
                            label: "交割".into(),
                            description: String::new(),
                            outcome_text: String::new(),
                            requirements: EventChoiceRequirements::default(),
                            effects: EventChoiceEffects {
                                city_items: BTreeMap::from([(ItemKind::Medicine, delta)]),
                                ..Default::default()
                            },
                        },
                        EventChoice {
                            id: "wait".into(),
                            label: "暂缓".into(),
                            description: String::new(),
                            outcome_text: String::new(),
                            requirements: EventChoiceRequirements::default(),
                            effects: EventChoiceEffects::default(),
                        },
                    ],
                },
            },
        );
        let before = state.clone();
        assert!(resolve_event_decision(&mut state, &event, "change").is_err());
        assert_eq!(state, before);
        state.pending_commands.clear();
        if delta < 0 {
            resolve_event_decision(&mut state, &event, "change").unwrap();
            assert_eq!(state.item_count("pingyuan", ItemKind::Medicine), 8);
        } else {
            assert!(resolve_event_decision(&mut state, &event, "change").is_err());
        }
    }
}

#[test]
fn commander_handover_and_unstaffed_return_preserve_depot_goods_through_full_stock() {
    let mut state = game();
    let cargo = goods();
    load_source(&mut state, &cargo);
    queue_player_command(&mut state, transfer(cargo.clone())).unwrap();
    settle(&mut state);
    let mut report = TurnReport::new(&state);
    mark_officer_dead(&mut state, "jian_yong", &mut report, "运输交接测试").unwrap();
    assert_eq!(state.army_movements[0].commander_id, "sun_qian");
    assert_eq!(state.army_movements[0].stock, cargo);
    state
        .city_items
        .get_mut("pingyuan")
        .unwrap()
        .insert(ItemKind::Medicine, 9);
    mark_officer_dead(&mut state, "sun_qian", &mut report, "运输回营测试").unwrap();
    assert_eq!(state.army_movements.len(), 1);
    assert_eq!(state.army_movements[0].target_city_id, "pingyuan");
    assert!(state.army_movements[0].officer_ids.is_empty());
    assert!(state.army_movements[0].stock_delivery_waiting);
    assert_eq!(state.army_movements[0].stock, cargo);
    state
        .city_items
        .get_mut("pingyuan")
        .unwrap()
        .insert(ItemKind::Medicine, 7);
    settle(&mut state);
    assert_eq!(state.army_movements[0].stock, cargo);
    settle(&mut state);
    assert!(state.army_movements.is_empty());
    assert_eq!(state.item_count("pingyuan", ItemKind::Medicine), 9);
    assert_eq!(
        state.equipment_count("pingyuan", EquipmentKind::FineSword),
        2
    );
    for officer_id in ["jian_yong", "sun_qian"] {
        assert_eq!(state.officers[officer_id].status, OfficerStatus::Dead);
        assert!(state.officers[officer_id].city_id.is_none());
    }
}

#[test]
#[ignore = "generates a separate stock transport save under target for native UI verification"]
fn generate_stock_transport_gui_fixture() {
    let mut state = game();
    state.officers.get_mut("zhang_fei").unwrap().city_id = None;
    let source = state.cities["pingyuan"].position;
    state.cities.get_mut("xiapi").unwrap().position = MapPosition {
        x: source.x + 80.0,
        y: source.y,
    };
    let stock = StockCargo {
        items: BTreeMap::from([(ItemKind::Medicine, 2)]),
        equipment: BTreeMap::from([(EquipmentKind::FineSword, 2)]),
    };
    load_source(&mut state, &stock);
    state
        .city_items
        .insert("xiapi".into(), BTreeMap::from([(ItemKind::Medicine, 9)]));
    let saves = SaveManager::new(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/stock-transport-qa-generated")
            .join(format!("v{SAVE_VERSION}")),
    );
    saves
        .save_slot("qa_stock_transport", "府库运输验收专用", &state)
        .unwrap();
}

#[test]
fn parked_goods_remain_at_destination_after_the_original_courier_dies() {
    let mut state = game();
    let cargo = StockCargo {
        items: BTreeMap::from([(ItemKind::Medicine, 1)]),
        ..Default::default()
    };
    load_source(&mut state, &cargo);
    state
        .city_items
        .insert("xiapi".into(), BTreeMap::from([(ItemKind::Medicine, 9)]));
    queue_player_command(&mut state, transfer(cargo.clone())).unwrap();
    settle(&mut state);
    settle(&mut state);
    assert!(state.army_movements[0].stock_delivery_waiting);
    let mut report = TurnReport::new(&state);
    mark_officer_dead(&mut state, "jian_yong", &mut report, "交付后离场测试").unwrap();
    assert_eq!(state.army_movements[0].target_city_id, "xiapi");
    assert_eq!(state.army_movements[0].stock, cargo);
    state
        .city_items
        .get_mut("xiapi")
        .unwrap()
        .insert(ItemKind::Medicine, 8);
    settle(&mut state);
    assert!(state.army_movements.is_empty());
    assert_eq!(state.item_count("xiapi", ItemKind::Medicine), 9);
    assert_eq!(state.officers["jian_yong"].status, OfficerStatus::Dead);
    assert!(state.officers["jian_yong"].city_id.is_none());
}
