use shogun::game::*;
use std::collections::BTreeMap;

fn game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    let city_id = game.cities_for_faction("liu_bei")[0].id.clone();
    let officer = game.officers.get_mut("liu_bei").unwrap();
    officer.city_id = Some(city_id.clone());
    officer.status = OfficerStatus::Active;
    let city = game.cities.get_mut(&city_id).unwrap();
    city.gold = 10_000;
    city.food = 10_000;
    game
}

fn provision(game: &GameState, item: ItemKind, action: ItemAction) -> Command {
    Command {
        issuer_faction_id: "liu_bei".to_string(),
        city_id: game.officers["liu_bei"].city_id.clone().unwrap(),
        officer_id: Some("liu_bei".to_string()),
        kind: CommandKind::Provision { item, action },
    }
}

fn stock(game: &mut GameState, item: ItemKind, count: u32) -> String {
    let city_id = game.officers["liu_bei"].city_id.clone().unwrap();
    game.city_items
        .entry(city_id.clone())
        .or_default()
        .insert(item, count);
    city_id
}

#[test]
fn purchases_resolve_at_month_end_and_reserve_city_and_officer() {
    let mut game = game();
    let command = provision(&game, ItemKind::Medicine, ItemAction::Purchase);
    let city_id = command.city_id.clone();
    let mut control = game.clone();
    queue_player_command(&mut game, command.clone()).unwrap();
    assert_eq!(game.item_count(&city_id, ItemKind::Medicine), 0);
    assert!(game.pending_officer_ids().contains("liu_bei"));
    assert!(queue_player_command(&mut game, command).is_err());
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    resolve_command_batch(&mut control, Vec::new());
    assert_eq!(game.item_count(&city_id, ItemKind::Medicine), 1);
    assert_eq!(
        control.cities[&city_id].gold - game.cities[&city_id].gold,
        ItemKind::Medicine.price()
    );
    assert!(game.pending_commands.is_empty());
}

#[test]
fn purchase_checks_gold_and_stack_limit_without_spending_resources() {
    let mut game = game();
    let command = provision(&game, ItemKind::SilkGift, ItemAction::Purchase);
    game.cities.get_mut(&command.city_id).unwrap().gold = ItemKind::SilkGift.price() - 1;
    let before = game.clone();
    assert!(queue_player_command(&mut game, command.clone()).is_err());
    assert_eq!(game, before);
    game.cities.get_mut(&command.city_id).unwrap().gold = 10_000;
    stock(&mut game, ItemKind::SilkGift, ITEM_STACK_LIMIT);
    assert!(queue_player_command(&mut game, command).is_err());
}

#[test]
fn cannot_use_missing_or_useless_supplies() {
    let mut game = game();
    let command = provision(&game, ItemKind::Medicine, ItemAction::Use);
    assert!(queue_player_command(&mut game, command.clone()).is_err());
    stock(&mut game, ItemKind::Medicine, 1);
    game.cities
        .get_mut(&command.city_id)
        .unwrap()
        .wounded_troops = TroopPool::default();
    assert!(queue_player_command(&mut game, command).is_err());
    stock(&mut game, ItemKind::SilkGift, 1);
    game.officers.get_mut("liu_bei").unwrap().loyalty = 100;
    let command = provision(&game, ItemKind::SilkGift, ItemAction::Use);
    assert!(queue_player_command(&mut game, command).is_err());
    assert_eq!(
        game.item_count(
            &game.officers["liu_bei"].city_id.clone().unwrap(),
            ItemKind::SilkGift
        ),
        1
    );
}

#[test]
fn medicine_preserves_troop_types_and_only_consumes_one_item() {
    let mut game = game();
    let city_id = stock(&mut game, ItemKind::Medicine, 2);
    game.cities.get_mut(&city_id).unwrap().wounded_troops = TroopPool::new(180, 90, 30);
    let before = game.cities[&city_id].troops;
    let command = provision(&game, ItemKind::Medicine, ItemAction::Use);
    let report = resolve_command_batch(&mut game, vec![command]);
    let city = &game.cities[&city_id];
    assert!(city.wounded_troops.is_empty());
    assert!(city.troops.infantry >= before.infantry + 180);
    assert!(city.troops.cavalry >= before.cavalry + 90);
    assert!(city.troops.archers >= before.archers + 30);
    assert_eq!(game.item_count(&city_id, ItemKind::Medicine), 1);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("300 名伤兵归队"))
    );
}

#[test]
fn each_supply_applies_its_effect_with_bounded_stats() {
    for item in [
        ItemKind::DrillManual,
        ItemKind::GrainVoucher,
        ItemKind::ToolCrate,
        ItemKind::ReliefSupplies,
        ItemKind::SilkGift,
    ] {
        let mut game = game();
        let city_id = stock(&mut game, item, 1);
        let city = game.cities.get_mut(&city_id).unwrap();
        city.training = 95;
        city.order = 50;
        city.troops = TroopPool::new(1_000, 0, 0);
        game.officers.get_mut("liu_bei").unwrap().loyalty = 95;
        let mut control = game.clone();
        let command = provision(&game, item, ItemAction::Use);
        resolve_command_batch(&mut game, vec![command]);
        resolve_command_batch(&mut control, Vec::new());
        assert_eq!(game.item_count(&city_id, item), 0);
        let city = &game.cities[&city_id];
        let other = &control.cities[&city_id];
        match item {
            ItemKind::DrillManual => assert_eq!(city.training, 100),
            ItemKind::GrainVoucher => {
                assert_eq!(city.food - other.food, item.effect_amount() as i32)
            }
            ItemKind::ToolCrate => assert_eq!(
                city.materials - other.materials,
                item.effect_amount() as i32
            ),
            ItemKind::ReliefSupplies => {
                assert_eq!(city.order - other.order, item.effect_amount() as u8)
            }
            ItemKind::SilkGift => assert_eq!(game.officers["liu_bei"].loyalty, 100),
            ItemKind::Medicine => unreachable!(),
        }
    }
}

#[test]
fn city_capture_preserves_stock_and_rejects_former_owners_queued_order() {
    let mut game = game();
    let city_id = stock(&mut game, ItemKind::GrainVoucher, 2);
    let other_city_id = game
        .cities
        .keys()
        .find(|id| **id != city_id)
        .unwrap()
        .clone();
    game.cities.get_mut(&other_city_id).unwrap().faction_id = "liu_bei".to_string();
    let command = provision(&game, ItemKind::GrainVoucher, ItemAction::Use);
    queue_player_command(&mut game, command.clone()).unwrap();
    game.cities.get_mut(&city_id).unwrap().faction_id = "cao_cao".to_string();
    resolve_command_batch(&mut game, vec![command]);
    assert_eq!(game.item_count(&city_id, ItemKind::GrainVoucher), 2);
    let officer = game.officers.get_mut("cao_cao").unwrap();
    officer.city_id = Some(city_id.clone());
    officer.status = OfficerStatus::Active;
    let command = Command {
        issuer_faction_id: "cao_cao".to_string(),
        city_id: city_id.clone(),
        officer_id: Some("cao_cao".to_string()),
        kind: CommandKind::Provision {
            item: ItemKind::GrainVoucher,
            action: ItemAction::Use,
        },
    };
    assert!(validate_command_for_state(&game, &command).is_ok());
    resolve_command_batch(&mut game, vec![command]);
    assert_eq!(game.item_count(&city_id, ItemKind::GrainVoucher), 1);
}

#[test]
fn inventory_and_pending_item_commands_survive_save_load_and_slots_stay_separate() {
    let mut game = game();
    let city_id = stock(&mut game, ItemKind::Medicine, 3);
    let command = provision(&game, ItemKind::Medicine, ItemAction::Purchase);
    queue_player_command(&mut game, command).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("supplies", "府库", &game).unwrap();
    saves.save_autosave(&game).unwrap();
    let loaded = saves.load_slot("supplies").unwrap();
    assert_eq!(loaded.city_items, game.city_items);
    assert_eq!(loaded.pending_commands, game.pending_commands);
    assert_eq!(saves.load_autosave().unwrap().city_items, game.city_items);
    let mut empty = game.clone();
    empty.city_items.clear();
    saves.save_slot("empty", "空库", &empty).unwrap();
    assert_eq!(
        saves
            .load_slot("supplies")
            .unwrap()
            .item_count(&city_id, ItemKind::Medicine),
        3
    );
    assert_eq!(
        saves
            .load_slot("empty")
            .unwrap()
            .item_count(&city_id, ItemKind::Medicine),
        0
    );
}

#[test]
fn ai_buys_and_uses_food_supplies_through_the_same_rules() {
    let mut game = game();
    let city_id = game.officers["liu_bei"].city_id.clone().unwrap();
    game.cities.get_mut(&city_id).unwrap().food = 50;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .into_iter()
        .find(|command| command.city_id == city_id)
        .unwrap();
    assert_eq!(
        command.kind,
        CommandKind::Provision {
            item: ItemKind::GrainVoucher,
            action: ItemAction::Purchase
        }
    );
    validate_command_for_state(&game, &command).unwrap();
    resolve_command_batch(&mut game, vec![command]);
    game.cities.get_mut(&city_id).unwrap().food = 50;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .into_iter()
        .find(|command| command.city_id == city_id)
        .unwrap();
    assert_eq!(
        command.kind,
        CommandKind::Provision {
            item: ItemKind::GrainVoucher,
            action: ItemAction::Use
        }
    );
    validate_command_for_state(&game, &command).unwrap();
    resolve_command_batch(&mut game, vec![command]);
    assert_eq!(game.item_count(&city_id, ItemKind::GrainVoucher), 0);
    assert!(game.cities[&city_id].food > 50);
}

#[test]
fn purchases_are_blocked_by_a_siege_but_stored_supplies_remain_usable() {
    let mut game = game();
    let city_id = stock(&mut game, ItemKind::GrainVoucher, 1);
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".to_string(),
        source_city_id: "xuchang".to_string(),
        target_city_id: city_id,
        commander_id: "cao_cao".to_string(),
        officer_ids: vec!["cao_cao".to_string()],
        troops: TroopPool::new(1_000, 0, 0),
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 100,
        wounded_troops: TroopPool::default(),
        assignments: Vec::new(),
        siege_started_turn: Some(game.turn),
        training: 60,
        distance_li: 100,
        departure_turn: game.turn,
        arrival_turn: game.turn,
    });
    let buy = provision(&game, ItemKind::GrainVoucher, ItemAction::Purchase);
    assert!(queue_player_command(&mut game, buy).is_err());
    let use_item = provision(&game, ItemKind::GrainVoucher, ItemAction::Use);
    queue_player_command(&mut game, use_item).unwrap();
}

#[test]
fn old_ai_requests_default_to_empty_inventory() {
    let game = game();
    let request = AiDecisionRequest::from_state(&game, "liu_bei");
    let mut json = serde_json::to_value(request).unwrap();
    json.as_object_mut().unwrap().remove("city_items");
    let loaded: AiDecisionRequest = serde_json::from_value(json).unwrap();
    assert_eq!(loaded.city_items, BTreeMap::new());
}
