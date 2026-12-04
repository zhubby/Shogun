use shogun::game::*;

fn game() -> GameState {
    SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap()
}

fn template(id: &str) -> DynamicEventTemplate {
    SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .dynamic_event_templates()
        .unwrap()
        .into_iter()
        .find(|t| t.id == id)
        .unwrap()
}

fn record(state: &mut GameState, template: &DynamicEventTemplate) -> String {
    let turn = state.turn;
    let choices = template
        .choices
        .iter()
        .map(|c| EventChoice {
            id: c.id.clone(),
            label: c.label.clone(),
            description: c.description.clone(),
            outcome_text: c.outcome_text.clone(),
            requirements: c.requirements.clone(),
            effects: c.effects.clone(),
        })
        .collect();
    record_game_event_with_metadata(
        state,
        GameEventDraft {
            kind: template.kind.clone(),
            severity: template.severity.clone(),
            scope: GameEventScope::Player,
            title: template.title.clone(),
            summary: template.summary.clone(),
            detail: template.detail.clone(),
            city_id: Some("pingyuan".into()),
            faction_id: Some("liu_bei".into()),
            officer_id: None,
            resolution: EventResolution::PendingDecision {
                deadline_turn: turn,
                default_choice_id: template
                    .choices
                    .iter()
                    .find(|c| c.is_default)
                    .unwrap()
                    .id
                    .clone(),
                choices,
            },
        },
        Some(template.id.clone()),
        Some("cao_cao".into()),
    )
}

fn command(kind: CommandKind) -> Command {
    Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "pingyuan".into(),
        officer_id: Some("liu_bei".into()),
        kind,
    }
}

fn stock(state: &mut GameState, item: ItemKind, count: u32) {
    state
        .city_items
        .entry("pingyuan".into())
        .or_default()
        .insert(item, count);
}

#[test]
fn new_local_story_choices_apply_once_and_record_their_distinct_outcomes() {
    for (template_id, choice_id, gold, order, training, commerce, silk, relief) in [
        ("winter_clothing", "cloth", -120, 5, 4, 0, 1, 0),
        ("winter_clothing", "relief", 0, 8, 0, 0, 0, 1),
        ("winter_clothing", "mutual", 0, 1, -2, 0, 0, 0),
        ("public_accounts", "audit", -80, 6, 0, 4, 0, 0),
        ("public_accounts", "hearing", 0, 2, 0, -1, 0, 0),
        ("public_accounts", "custom", 0, 0, 0, 0, 0, 0),
    ] {
        let mut game = game();
        stock(&mut game, ItemKind::SilkGift, 1);
        stock(&mut game, ItemKind::ReliefSupplies, 1);
        let before = game.cities["pingyuan"].clone();
        let template = template(template_id);
        let expected_outcome = template
            .choices
            .iter()
            .find(|choice| choice.id == choice_id)
            .unwrap()
            .outcome_text
            .clone();
        let id = record(&mut game, &template);
        resolve_event_decision(&mut game, &id, choice_id).unwrap();
        let after = &game.cities["pingyuan"];
        assert_eq!(after.gold, before.gold + gold);
        assert_eq!(i32::from(after.order), i32::from(before.order) + order);
        assert_eq!(
            i32::from(after.training),
            i32::from(before.training) + training
        );
        assert_eq!(
            i32::from(after.commerce),
            i32::from(before.commerce) + commerce
        );
        assert_eq!(after.troops, before.troops);
        assert_eq!(after.population, before.population);
        assert_eq!(game.item_count("pingyuan", ItemKind::SilkGift), 1 - silk);
        assert_eq!(
            game.item_count("pingyuan", ItemKind::ReliefSupplies),
            1 - relief
        );
        assert_eq!(game.events.last().unwrap().outcome_text, expected_outcome);
        let completed = game.clone();
        assert!(resolve_event_decision(&mut game, &id, choice_id).is_err());
        assert_eq!(game, completed);
        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        saves.save_slot("story", "地方见闻后续", &game).unwrap();
        assert_eq!(saves.load_slot("story").unwrap(), game);
    }
}

#[test]
fn new_story_defaults_cost_nothing_and_failed_payments_do_not_record_a_false_outcome() {
    for template_id in ["winter_clothing", "public_accounts"] {
        let mut game = game();
        game.cities.get_mut("pingyuan").unwrap().gold = 0;
        let template = template(template_id);
        let id = record(&mut game, &template);
        let paid = if template_id == "winter_clothing" {
            "cloth"
        } else {
            "audit"
        };
        let before = game.clone();
        assert!(resolve_event_decision(&mut game, &id, paid).is_err());
        assert_eq!(game, before);
        expire_due_event_decisions(&mut game);
        assert!(matches!(
            game.events.last().unwrap().resolution,
            EventResolution::Expired { .. }
        ));
        assert!(!game.events.last().unwrap().outcome_text.is_empty());
        assert_eq!(game.cities["pingyuan"].gold, 0);
    }
}

#[test]
fn decisions_preserve_city_order_and_diplomatic_resource_reservations() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 200;
    queue_player_command(
        &mut game,
        command(CommandKind::Develop {
            focus: DevelopmentFocus::Commerce,
        }),
    )
    .unwrap();
    let turn = game.turn;
    queue_player_diplomacy(
        &mut game,
        DiplomacyOrder {
            issuer_faction_id: "liu_bei".into(),
            target_faction_id: "cao_cao".into(),
            kind: DiplomacyActionKind::ImproveRelations,
            source_city_id: "pingyuan".into(),
            receive_city_id: "pingyuan".into(),
            offer: ResourceBundle {
                gold: 100,
                ..Default::default()
            },
            request: ResourceBundle::default(),
            submitted_turn: turn,
        },
    )
    .unwrap();
    let id = record(&mut game, &template("famine"));
    let before = game.clone();
    assert!(validate_event_decision(&game, &id, "relief").is_err());
    assert!(resolve_event_decision(&mut game, &id, "relief").is_err());
    assert_eq!(game, before);
    game.pending_commands.clear();
    game.pending_diplomacy.clear();
    resolve_event_decision(&mut game, &id, "relief").unwrap();
    assert_eq!(game.cities["pingyuan"].gold, 80);
    assert!(
        queue_player_command(
            &mut game,
            command(CommandKind::Develop {
                focus: DevelopmentFocus::Commerce
            })
        )
        .is_ok()
    );
}

#[test]
fn revised_copy_matches_tax_working_capital_and_general_reinforcement_rules() {
    let mut state = game();
    state.cities.get_mut("pingyuan").unwrap().gold = 39;
    let tax = template("tax_register");
    let id = record(&mut state, &tax);
    let before = state.clone();
    assert!(resolve_event_decision(&mut state, &id, "audit").is_err());
    assert_eq!(state, before);
    state.cities.get_mut("pingyuan").unwrap().gold = 40;
    let population = state.cities["pingyuan"].population;
    resolve_event_decision(&mut state, &id, "audit").unwrap();
    assert_eq!(state.cities["pingyuan"].gold, 160);
    assert_eq!(state.cities["pingyuan"].population, population + 200);

    let mut state = game();
    let horse = template("horse_traders");
    assert_eq!(horse.title, "军需商队");
    let buy = horse.choices.iter().find(|c| c.id == "buy").unwrap();
    assert_eq!(buy.label, "购械募勇");
    assert!(buy.description.contains("按现有兵种比例"));
    let before = state.cities["pingyuan"].clone();
    let mut expected_troops = before.troops;
    expected_troops.add_total_preserving_ratio(350);
    let id = record(&mut state, &horse);
    resolve_event_decision(&mut state, &id, "buy").unwrap();
    assert_eq!(state.cities["pingyuan"].troops, expected_troops);
    assert_eq!(state.cities["pingyuan"].population, before.population);
    assert_eq!(state.cities["pingyuan"].gold, before.gold - 80);

    let mut state = game();
    let festival = template("craft_festival");
    let before = state.cities["pingyuan"].clone();
    let id = record(&mut state, &festival);
    resolve_event_decision(&mut state, &id, "prize").unwrap();
    assert_eq!(state.cities["pingyuan"].gold, before.gold);
    assert_eq!(state.cities["pingyuan"].materials, before.materials + 50);
    assert_eq!(state.cities["pingyuan"].order, before.order + 3);
}

#[test]
fn an_event_cannot_consume_a_supply_reserved_by_a_use_order() {
    let mut game = game();
    stock(&mut game, ItemKind::GrainVoucher, 1);
    queue_player_command(
        &mut game,
        command(CommandKind::Provision {
            item: ItemKind::GrainVoucher,
            action: ItemAction::Use,
        }),
    )
    .unwrap();
    let id = record(&mut game, &template("famine"));
    assert_eq!(
        available_city_item_count(&game, "pingyuan", ItemKind::GrainVoucher),
        0
    );
    let before = game.clone();
    assert!(resolve_event_decision(&mut game, &id, "reserve_grain").is_err());
    assert_eq!(game, before);
    game.pending_commands.clear();
    let food = game.cities["pingyuan"].food;
    resolve_event_decision(&mut game, &id, "reserve_grain").unwrap();
    assert_eq!(game.item_count("pingyuan", ItemKind::GrainVoucher), 0);
    assert_eq!(game.cities["pingyuan"].food, food + 800);
}

#[test]
fn every_supply_opens_its_event_alternative_and_is_consumed_exactly_once() {
    for (event, choice, item) in [
        ("famine", "reserve_grain", ItemKind::GrainVoucher),
        ("epidemic", "reserve_medicine", ItemKind::Medicine),
        ("flood", "reserve_tools", ItemKind::ToolCrate),
        ("bandits", "reserve_relief", ItemKind::ReliefSupplies),
        ("youth_drill", "reserve_manual", ItemKind::DrillManual),
        ("officer_feud", "reserve_silk", ItemKind::SilkGift),
    ] {
        let mut game = game();
        let id = record(&mut game, &template(event));
        let before = game.clone();
        assert!(
            resolve_event_decision(&mut game, &id, choice).is_err(),
            "{event}"
        );
        assert_eq!(game, before);
        stock(&mut game, item, 1);
        let gold = game.cities["pingyuan"].gold;
        resolve_event_decision(&mut game, &id, choice).unwrap();
        assert_eq!(game.item_count("pingyuan", item), 0);
        assert_eq!(game.cities["pingyuan"].gold, gold);
        let resolved = game.clone();
        assert!(resolve_event_decision(&mut game, &id, choice).is_err());
        assert_eq!(game, resolved);
        assert!(game.pending_commands.is_empty());
    }
}

#[test]
fn supply_rewards_pay_once_and_check_capacity_before_spending_gold() {
    let mut game = game();
    let id = record(&mut game, &template("supply_cooperative"));
    stock(&mut game, ItemKind::ToolCrate, ITEM_STACK_LIMIT);
    let before = game.clone();
    assert!(resolve_event_decision(&mut game, &id, "tools").is_err());
    assert_eq!(game, before);
    stock(&mut game, ItemKind::ToolCrate, ITEM_STACK_LIMIT - 1);
    let gold = game.cities["pingyuan"].gold;
    resolve_event_decision(&mut game, &id, "tools").unwrap();
    assert_eq!(game.cities["pingyuan"].gold, gold - 120);
    assert_eq!(
        game.item_count("pingyuan", ItemKind::ToolCrate),
        ITEM_STACK_LIMIT
    );
    let after = game.clone();
    assert!(resolve_event_decision(&mut game, &id, "tools").is_err());
    assert_eq!(game, after);
}

#[test]
fn besieged_cities_can_use_reserves_but_cannot_receive_supply_rewards() {
    let mut game = game();
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "ye".into(),
        target_city_id: "pingyuan".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(1000, 0, 0),
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 100,
        wounded_troops: TroopPool::default(),
        assignments: vec![],
        siege_started_turn: Some(game.turn),
        training: 50,
        distance_li: 100,
        departure_turn: game.turn,
        arrival_turn: game.turn,
    });
    let id = record(&mut game, &template("supply_cooperative"));
    let before = game.clone();
    assert!(resolve_event_decision(&mut game, &id, "tools").is_err());
    assert_eq!(game, before);
    stock(&mut game, ItemKind::GrainVoucher, 1);
    let famine = record(&mut game, &template("famine"));
    resolve_event_decision(&mut game, &famine, "reserve_grain").unwrap();
    assert_eq!(game.item_count("pingyuan", ItemKind::GrainVoucher), 0);
}

#[test]
fn an_event_reward_keeps_capacity_for_an_already_queued_purchase() {
    let mut game = game();
    stock(&mut game, ItemKind::ToolCrate, ITEM_STACK_LIMIT - 1);
    queue_player_command(
        &mut game,
        command(CommandKind::Provision {
            item: ItemKind::ToolCrate,
            action: ItemAction::Purchase,
        }),
    )
    .unwrap();
    let id = record(&mut game, &template("supply_cooperative"));
    let before = game.clone();
    assert!(resolve_event_decision(&mut game, &id, "tools").is_err());
    assert_eq!(game, before);
    game.pending_commands.clear();
    resolve_event_decision(&mut game, &id, "tools").unwrap();
    assert_eq!(
        game.item_count("pingyuan", ItemKind::ToolCrate),
        ITEM_STACK_LIMIT
    );
}

#[test]
fn new_default_choices_can_resolve_with_no_treasury_or_supplies() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for template in catalog.dynamic_event_templates().unwrap() {
        let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.gold = 0;
        city.food = 0;
        city.materials = 0;
        let id = record(&mut game, &template);
        expire_due_event_decisions(&mut game);
        assert!(
            matches!(
                &game.events.iter().find(|e| e.id == id).unwrap().resolution,
                EventResolution::Expired { .. }
            ),
            "{}",
            template.id
        );
        assert_eq!(pending_event_count(&game), 0);
    }
}

#[test]
fn unaffordable_defaults_are_cancelled_at_the_deadline() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().gold = 0;
    let mut legacy = template("bandits");
    for choice in &mut legacy.choices {
        choice.is_default = choice.id == "appease";
    }
    let id = record(&mut game, &legacy);
    expire_due_event_decisions(&mut game);
    let event = game.events.iter().find(|e| e.id == id).unwrap();
    assert!(
        matches!(&event.resolution, EventResolution::Cancelled { reason, .. } if reason.contains("默认处理"))
    );
    assert!(event.viewed && !event.popup_pending);
    let before = game.clone();
    expire_due_event_decisions(&mut game);
    assert_eq!(game, before);
}

#[test]
fn lost_cities_cancel_decisions_without_consuming_the_previous_owners_supplies() {
    let mut game = game();
    stock(&mut game, ItemKind::GrainVoucher, 1);
    let id = record(&mut game, &template("famine"));
    game.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".into();
    assert!(validate_event_decision(&game, &id, "reserve_grain").is_err());
    resolve_event_decision(&mut game, &id, "reserve_grain").unwrap();
    assert_eq!(game.item_count("pingyuan", ItemKind::GrainVoucher), 1);
    assert!(matches!(
        game.events.last().unwrap().resolution,
        EventResolution::Cancelled { .. }
    ));
}

#[test]
fn disaster_losses_still_happen_when_resources_are_reserved() {
    let mut game = game();
    game.cities.get_mut("pingyuan").unwrap().food = 300;
    let turn = game.turn;
    queue_player_diplomacy(
        &mut game,
        DiplomacyOrder {
            issuer_faction_id: "liu_bei".into(),
            target_faction_id: "cao_cao".into(),
            kind: DiplomacyActionKind::ImproveRelations,
            source_city_id: "pingyuan".into(),
            receive_city_id: "pingyuan".into(),
            offer: ResourceBundle {
                food: 200,
                ..Default::default()
            },
            request: ResourceBundle::default(),
            submitted_turn: turn,
        },
    )
    .unwrap();
    let id = record(&mut game, &template("locusts"));
    resolve_event_decision(&mut game, &id, "endure").unwrap();
    assert_eq!(game.cities["pingyuan"].food, 80);
    assert_eq!(available_city_resources(&game, "pingyuan").unwrap().food, 0);
    let report = resolve_command_batch(&mut game, vec![]);
    assert!(
        report
            .entries
            .iter()
            .any(|e| e.message.contains("外交被拒绝"))
    );
}

#[test]
fn pending_supply_choices_and_reservations_survive_save_load() {
    let mut game = game();
    stock(&mut game, ItemKind::GrainVoucher, 2);
    queue_player_command(
        &mut game,
        command(CommandKind::Provision {
            item: ItemKind::GrainVoucher,
            action: ItemAction::Use,
        }),
    )
    .unwrap();
    let id = record(&mut game, &template("famine"));
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("supplies", "事件物资", &game).unwrap();
    let mut loaded = saves.load_slot("supplies").unwrap();
    assert_eq!(loaded, game);
    resolve_event_decision(&mut loaded, &id, "reserve_grain").unwrap();
    assert_eq!(loaded.item_count("pingyuan", ItemKind::GrainVoucher), 1);
    let commands = loaded.pending_commands.clone();
    let report = resolve_command_batch(&mut loaded, commands);
    assert_eq!(loaded.item_count("pingyuan", ItemKind::GrainVoucher), 0);
    assert!(
        !report
            .entries
            .iter()
            .any(|e| e.message.contains("命令被拒绝"))
    );
}

#[test]
fn finished_games_stay_frozen_when_event_decisions_are_attempted() {
    let mut game = game();
    let id = record(&mut game, &template("supply_cooperative"));
    game.status = GameStatus::Victory {
        reason: "测试终局".into(),
    };
    let before = game.clone();
    assert!(validate_event_decision(&game, &id, "tools").is_err());
    assert!(resolve_event_decision(&mut game, &id, "tools").is_err());
    expire_due_event_decisions(&mut game);
    assert_eq!(game, before);
}
