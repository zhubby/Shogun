use shogun::game::*;
use std::collections::BTreeMap;

fn game() -> GameState {
    let mut state = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    let officer = state.officers.get_mut("liu_bei").unwrap();
    officer.city_id = Some("pingyuan".into());
    officer.equipment = Some(EquipmentKind::FineSword);
    officer.loyalty = 100;
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.gold = 10_000;
    city.food = 20_000;
    city.order = 100;
    city.training = 100;
    city.wounded_troops = TroopPool::default();
    state
}

fn command(kind: CommandKind) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("liu_bei".into()),
        kind,
    }
}

fn item_sale(item: ItemKind) -> Command {
    command(CommandKind::Provision {
        item,
        action: ItemAction::Sell,
    })
}

fn equipment_sale(equipment: EquipmentKind) -> Command {
    command(CommandKind::Outfit {
        equipment,
        action: EquipmentAction::Sell,
    })
}

#[test]
fn grain_sale_reserves_food_and_roundtrips_a_pending_order() {
    let mut state = game();
    let sale = command(CommandKind::SellGrain { lots: 3 });
    let before = state.cities["pingyuan"].clone();
    queue_player_command(&mut state, sale.clone()).unwrap();
    assert_eq!(state.cities["pingyuan"], before);
    let budget = available_city_resources(&state, "pingyuan").unwrap();
    assert_eq!(budget.food, before.food - 300);
    assert_eq!(budget.gold, before.gold);
    assert!(state.pending_officer_ids().contains("liu_bei"));
    assert!(queue_player_command(&mut state, sale).is_err());

    let dir = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(dir.path());
    saves.save_slot("sale", "待售余粮", &state).unwrap();
    let mut loaded = saves.load_slot("sale").unwrap();
    assert_eq!(loaded, state);

    let pending = loaded.pending_commands.clone();
    let report = resolve_command_batch(&mut loaded, pending);
    resolve_command_batch(&mut state, Vec::new());
    assert!(loaded.pending_commands.is_empty());
    assert_eq!(
        loaded.cities["pingyuan"].gold,
        state.cities["pingyuan"].gold + 120
    );
    assert_eq!(
        loaded.cities["pingyuan"].food,
        state.cities["pingyuan"].food - 300
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message == "平原 出售余粮 300，收入 120 金")
    );
}

#[test]
fn grain_sale_rechecks_the_local_reserve_and_blockade() {
    let mut state = game();
    let sale = command(CommandKind::SellGrain { lots: 1 });
    for lots in [0, GRAIN_SALE_MAX_LOTS + 1] {
        assert!(
            validate_command_for_state(&state, &command(CommandKind::SellGrain { lots })).is_err()
        );
    }
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.troops = TroopPool::new(6_000, 0, 0);
    city.wounded_troops = TroopPool::new(1_001, 0, 0);
    city.food = 801;
    assert_eq!(
        grain_sale_preview(&state, "pingyuan").unwrap().reserve_food,
        701
    );
    queue_player_command(&mut state, sale.clone()).unwrap();

    for besieged in [false, true] {
        let mut changed = state.clone();
        if besieged {
            siege(&mut changed);
        } else {
            changed.cities.get_mut("pingyuan").unwrap().food -= 1;
        }
        let mut control = changed.clone();
        let report = resolve_command_batch(&mut changed, vec![sale.clone()]);
        resolve_command_batch(&mut control, Vec::new());
        assert_eq!(changed.cities["pingyuan"], control.cities["pingyuan"]);
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("命令被拒绝"))
        );
    }

    let mut full = state.clone();
    full.cities.get_mut("pingyuan").unwrap().gold = i32::MAX;
    assert!(validate_command_for_state(&full, &sale).is_err());
}

#[test]
fn grain_sale_and_diplomatic_offers_share_the_same_available_grain() {
    let mut state = game();
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.food = 1_000;
    city.troops = TroopPool::new(5_000, 0, 0);
    let offer = DiplomacyOrder {
        issuer_faction_id: "liu_bei".into(),
        target_faction_id: "cao_cao".into(),
        kind: DiplomacyActionKind::ImproveRelations,
        source_city_id: "pingyuan".into(),
        receive_city_id: "pingyuan".into(),
        offer: ResourceBundle {
            food: 401,
            ..Default::default()
        },
        request: ResourceBundle::default(),
        submitted_turn: state.turn,
    };
    let sale = command(CommandKind::SellGrain { lots: 1 });
    queue_player_diplomacy(&mut state, offer.clone()).unwrap();
    let preview = grain_sale_preview(&state, "pingyuan").unwrap();
    assert_eq!(preview.available_food, 599);
    assert_eq!(preview.reserve_food, 500);
    assert!(queue_player_command(&mut state, sale).is_err());

    state.pending_diplomacy.clear();
    queue_player_command(&mut state, command(CommandKind::SellGrain { lots: 5 })).unwrap();
    let mut offer = offer;
    offer.offer.food = 501;
    assert!(queue_player_diplomacy(&mut state, offer).is_err());
}

fn siege(state: &mut GameState) {
    state.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(1, 0, 0),
        wounded_troops: TroopPool::default(),
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 100,
        assignments: Vec::new(),
        siege_started_turn: Some(state.turn),
        training: 50,
        distance_li: 100,
        departure_turn: state.turn,
        arrival_turn: state.turn,
    });
}

fn event_with_stock_change(state: &mut GameState, delta: i32) -> String {
    record_game_event(
        state,
        GameEventDraft {
            kind: GameEventKind::Economy,
            severity: GameEventSeverity::Info,
            scope: GameEventScope::Player,
            title: "府库交割检查".into(),
            summary: "测试库货归属".into(),
            detail: "测试库货归属".into(),
            city_id: Some("pingyuan".into()),
            faction_id: Some("liu_bei".into()),
            officer_id: None,
            resolution: EventResolution::PendingDecision {
                deadline_turn: state.turn + 5,
                default_choice_id: "wait".into(),
                choices: vec![
                    EventChoice {
                        id: "stock".into(),
                        label: "交割".into(),
                        description: String::new(),
                        outcome_text: String::new(),
                        requirements: EventChoiceRequirements::default(),
                        effects: EventChoiceEffects {
                            city_items: BTreeMap::from([(ItemKind::GrainVoucher, delta)]),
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
    )
}

#[test]
fn every_supply_sale_credits_half_price_at_month_end_without_using_the_supply() {
    for item in ItemKind::ALL {
        let mut state = game();
        state
            .city_items
            .entry("pingyuan".into())
            .or_default()
            .insert(item, 2);
        let mut control = state.clone();
        let sale = item_sale(item);
        queue_player_command(&mut state, sale.clone()).unwrap();
        assert_eq!(state.cities["pingyuan"].gold, 10_000);
        assert_eq!(state.item_count("pingyuan", item), 2);
        assert_eq!(available_city_item_count(&state, "pingyuan", item), 1);
        assert!(state.pending_officer_ids().contains("liu_bei"));
        assert!(queue_player_command(&mut state, sale.clone()).is_err());
        let report = resolve_command_batch(&mut state, vec![sale.clone(), sale]);
        resolve_command_batch(&mut control, Vec::new());
        let mut expected = control.cities["pingyuan"].clone();
        expected.gold += item.sale_price();
        assert_eq!(state.cities["pingyuan"], expected, "{item:?}");
        assert_eq!(state.item_count("pingyuan", item), 1);
        assert_eq!(state.officers["liu_bei"], control.officers["liu_bei"]);
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("出售") && entry.message.contains("收入"))
        );
        assert!(
            report
                .entries
                .iter()
                .any(|entry| entry.message.contains("命令被拒绝"))
        );
        assert_eq!(item.sale_price() * 2, item.price());
        resolve_command_batch(&mut state, Vec::new());
        resolve_command_batch(&mut control, Vec::new());
        assert_eq!(
            state.cities["pingyuan"].gold - control.cities["pingyuan"].gold,
            item.sale_price()
        );
    }
}

#[test]
fn every_equipment_sale_uses_only_unassigned_stock_and_keeps_carried_gear() {
    for equipment in EquipmentKind::ALL {
        let mut state = game();
        state
            .city_equipment
            .entry("pingyuan".into())
            .or_default()
            .insert(equipment, 2);
        let mut control = state.clone();
        queue_player_command(&mut state, equipment_sale(equipment)).unwrap();
        assert_eq!(state.equipment_count("pingyuan", equipment), 2);
        assert_eq!(state.cities["pingyuan"].gold, 10_000);
        let pending = state.pending_commands.clone();
        resolve_command_batch(&mut state, pending);
        resolve_command_batch(&mut control, Vec::new());
        let mut expected = control.cities["pingyuan"].clone();
        expected.gold += equipment.sale_price();
        assert_eq!(state.cities["pingyuan"], expected, "{equipment:?}");
        assert_eq!(state.equipment_count("pingyuan", equipment), 1);
        assert_eq!(state.officers["liu_bei"], control.officers["liu_bei"]);
        assert_eq!(equipment.sale_price() * 2, equipment.price());
    }
    let mut state = game();
    let before = state.clone();
    assert!(queue_player_command(&mut state, equipment_sale(EquipmentKind::FineSword)).is_err());
    assert_eq!(state, before);
}

#[test]
fn sales_reject_missing_stock_blockades_and_gold_overflow_without_partial_changes() {
    for gear in [false, true] {
        for condition in ["missing", "siege", "overflow"] {
            let mut state = game();
            let sale = if gear {
                state
                    .city_equipment
                    .entry("pingyuan".into())
                    .or_default()
                    .insert(
                        EquipmentKind::CommandBanner,
                        u32::from(condition != "missing"),
                    );
                equipment_sale(EquipmentKind::CommandBanner)
            } else {
                state
                    .city_items
                    .entry("pingyuan".into())
                    .or_default()
                    .insert(ItemKind::Medicine, u32::from(condition != "missing"));
                item_sale(ItemKind::Medicine)
            };
            if condition == "siege" {
                siege(&mut state);
            }
            if condition == "overflow" {
                state.cities.get_mut("pingyuan").unwrap().gold = i32::MAX;
            }
            let before = state.clone();
            assert!(
                queue_player_command(&mut state, sale).is_err(),
                "{gear}/{condition}"
            );
            assert_eq!(state, before);
        }
    }
}

#[test]
fn sale_proceeds_cannot_fund_diplomacy_or_research_before_settlement() {
    let mut state = game();
    for city in state
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "liu_bei")
    {
        city.gold = 0;
    }
    state
        .city_items
        .entry("pingyuan".into())
        .or_default()
        .insert(ItemKind::GrainVoucher, 1);
    queue_player_command(&mut state, item_sale(ItemKind::GrainVoucher)).unwrap();
    assert_eq!(
        available_city_resources(&state, "pingyuan").unwrap().gold,
        0
    );
    assert_eq!(faction_available_gold(&state, "liu_bei"), 0);
    let before = state.clone();
    let turn = state.turn;
    assert!(
        queue_player_diplomacy(
            &mut state,
            DiplomacyOrder {
                issuer_faction_id: "liu_bei".into(),
                target_faction_id: "cao_cao".into(),
                kind: DiplomacyActionKind::ImproveRelations,
                source_city_id: "pingyuan".into(),
                receive_city_id: "pingyuan".into(),
                offer: ResourceBundle {
                    gold: 1,
                    ..Default::default()
                },
                request: ResourceBundle::default(),
                submitted_turn: turn,
            }
        )
        .is_err()
    );
    assert_eq!(state, before);
}

#[test]
fn events_cannot_spend_reserved_sales_or_use_capacity_before_goods_are_sold() {
    let mut state = game();
    state
        .city_items
        .entry("pingyuan".into())
        .or_default()
        .insert(ItemKind::GrainVoucher, 1);
    queue_player_command(&mut state, item_sale(ItemKind::GrainVoucher)).unwrap();
    let id = event_with_stock_change(&mut state, -1);
    let before = state.clone();
    assert!(resolve_event_decision(&mut state, &id, "stock").is_err());
    assert_eq!(state, before);
    state.pending_commands.clear();
    resolve_event_decision(&mut state, &id, "stock").unwrap();
    assert_eq!(state.item_count("pingyuan", ItemKind::GrainVoucher), 0);

    let mut state = game();
    state
        .city_items
        .entry("pingyuan".into())
        .or_default()
        .insert(ItemKind::GrainVoucher, ITEM_STACK_LIMIT);
    queue_player_command(&mut state, item_sale(ItemKind::GrainVoucher)).unwrap();
    let id = event_with_stock_change(&mut state, 1);
    assert!(resolve_event_decision(&mut state, &id, "stock").is_err());
    let pending = state.pending_commands.clone();
    resolve_command_batch(&mut state, pending);
    resolve_event_decision(&mut state, &id, "stock").unwrap();
    assert_eq!(
        state.item_count("pingyuan", ItemKind::GrainVoucher),
        ITEM_STACK_LIMIT
    );
}

#[test]
fn pending_sales_revalidate_stock_ownership_and_blockade_at_month_end() {
    for gear in [false, true] {
        for change in ["stock", "owner", "siege"] {
            let mut state = game();
            state
                .city_items
                .entry("pingyuan".into())
                .or_default()
                .insert(ItemKind::Medicine, 1);
            state
                .city_equipment
                .entry("pingyuan".into())
                .or_default()
                .insert(EquipmentKind::CommandBanner, 1);
            let sale = if gear {
                equipment_sale(EquipmentKind::CommandBanner)
            } else {
                item_sale(ItemKind::Medicine)
            };
            queue_player_command(&mut state, sale).unwrap();
            match change {
                "stock" => {
                    state.city_items.clear();
                    state.city_equipment.clear();
                }
                "owner" => state.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".into(),
                "siege" => siege(&mut state),
                _ => unreachable!(),
            }
            let pending = state.pending_commands.clone();
            let report = resolve_command_batch(&mut state, pending);
            assert!(
                report
                    .entries
                    .iter()
                    .any(|entry| entry.message.contains("命令被拒绝"))
            );
            assert!(
                !report
                    .entries
                    .iter()
                    .any(|entry| entry.message.contains("出售") && entry.message.contains("收入"))
            );
            if change != "stock" {
                assert_eq!(state.item_count("pingyuan", ItemKind::Medicine), 1);
                assert_eq!(
                    state.equipment_count("pingyuan", EquipmentKind::CommandBanner),
                    1
                );
            }
        }
    }
}

#[test]
fn selling_full_stock_frees_room_to_unload_carried_equipment_next_month() {
    let mut state = game();
    state
        .city_equipment
        .entry("pingyuan".into())
        .or_default()
        .insert(EquipmentKind::FineSword, EQUIPMENT_STOCK_LIMIT);
    let unload = command(CommandKind::Outfit {
        equipment: EquipmentKind::FineSword,
        action: EquipmentAction::Unequip,
    });
    assert!(validate_command_for_state(&state, &unload).is_err());
    queue_player_command(&mut state, equipment_sale(EquipmentKind::FineSword)).unwrap();
    let pending = state.pending_commands.clone();
    resolve_command_batch(&mut state, pending);
    queue_player_command(&mut state, unload).unwrap();
    let pending = state.pending_commands.clone();
    resolve_command_batch(&mut state, pending);
    assert_eq!(
        state.equipment_count("pingyuan", EquipmentKind::FineSword),
        EQUIPMENT_STOCK_LIMIT
    );
    assert_eq!(state.officers["liu_bei"].equipment, None);
}

#[test]
fn pending_sales_survive_save_load_and_resolve_without_replaying() {
    for gear in [false, true] {
        let mut state = game();
        state
            .city_items
            .entry("pingyuan".into())
            .or_default()
            .insert(ItemKind::SilkGift, 1);
        state
            .city_equipment
            .entry("pingyuan".into())
            .or_default()
            .insert(EquipmentKind::EnvoyJade, 1);
        queue_player_command(
            &mut state,
            if gear {
                equipment_sale(EquipmentKind::EnvoyJade)
            } else {
                item_sale(ItemKind::SilkGift)
            },
        )
        .unwrap();
        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        saves.save_slot("trade", "出售军令", &state).unwrap();
        let mut loaded = saves.load_slot("trade").unwrap();
        assert_eq!(loaded, state);
        let pending = loaded.pending_commands.clone();
        resolve_command_batch(&mut loaded, pending);
        assert!(loaded.pending_commands.is_empty());
        saves.save_slot("trade", "成交", &loaded).unwrap();
        assert_eq!(saves.load_slot("trade").unwrap(), loaded);
        assert_eq!(
            loaded.item_count("pingyuan", ItemKind::SilkGift),
            u32::from(gear)
        );
        assert_eq!(
            loaded.equipment_count("pingyuan", EquipmentKind::EnvoyJade),
            u32::from(!gear)
        );
    }
}

#[test]
fn ai_sells_only_surplus_when_poor_and_keeps_emergency_and_last_reserves() {
    let mut state = game();
    state
        .cities
        .retain(|id, _| ["pingyuan", "xuchang"].contains(&id.as_str()));
    state
        .officers
        .retain(|id, _| ["liu_bei", "cao_cao"].contains(&id.as_str()));
    state.roads.clear();
    let city = state.cities.get_mut("pingyuan").unwrap();
    city.gold = 0;
    city.facilities.clear();
    city.governor_id = Some("liu_bei".into());
    state
        .city_equipment
        .entry("pingyuan".into())
        .or_default()
        .insert(EquipmentKind::CommandBanner, 2);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&state, "liu_bei"));
    let sale = response
        .commands
        .iter()
        .find(|c| c.city_id == "pingyuan")
        .unwrap();
    assert_eq!(sale.kind, equipment_sale(EquipmentKind::CommandBanner).kind);
    validate_command_for_state(&state, sale).unwrap();
    state
        .city_equipment
        .get_mut("pingyuan")
        .unwrap()
        .insert(EquipmentKind::CommandBanner, 1);
    for item in ItemKind::ALL {
        state
            .city_items
            .entry("pingyuan".into())
            .or_default()
            .insert(item, 1);
    }
    for item in [
        ItemKind::Medicine,
        ItemKind::GrainVoucher,
        ItemKind::ReliefSupplies,
    ] {
        state
            .city_items
            .get_mut("pingyuan")
            .unwrap()
            .insert(item, 5);
    }
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&state, "liu_bei"));
    assert!(!response.commands.iter().any(|c| matches!(
        c.kind,
        CommandKind::Outfit {
            action: EquipmentAction::Sell,
            ..
        } | CommandKind::Provision {
            action: ItemAction::Sell,
            ..
        }
    )));
    state
        .city_items
        .get_mut("pingyuan")
        .unwrap()
        .insert(ItemKind::ToolCrate, 2);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&state, "liu_bei"));
    let sale = response
        .commands
        .iter()
        .find(|c| c.city_id == "pingyuan")
        .unwrap();
    assert_eq!(sale.kind, item_sale(ItemKind::ToolCrate).kind);
    validate_command_for_state(&state, sale).unwrap();
    siege(&mut state);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&state, "liu_bei"));
    assert!(!response.commands.iter().any(|c| matches!(
        c.kind,
        CommandKind::Outfit {
            action: EquipmentAction::Sell,
            ..
        } | CommandKind::Provision {
            action: ItemAction::Sell,
            ..
        }
    )));
}
