use shogun::game::*;
use std::collections::BTreeMap;
use std::fs;

const DYNAMIC_TEMPLATE_IDS: &[&str] = &[
    "famine",
    "flood",
    "locusts",
    "epidemic",
    "bandits",
    "refugees",
    "bumper_harvest",
    "merchant_caravan",
    "artisan_guild",
    "militia_volunteers",
    "border_dispute",
    "spring_fair",
    "river_trade",
    "scholar_visit",
    "summer_grain",
    "granary_surplus",
    "smith_breakthrough",
    "veterans_return",
    "healer_arrives",
    "elite_donation",
    "irrigation_clear",
    "horse_traders",
    "craft_festival",
    "temple_fair",
    "enemy_defectors",
    "tax_register",
    "youth_drill",
    "rebels",
    "tax_resistance",
    "deserters",
    "mutiny",
    "granary_fire",
    "drought",
    "cold_snap",
    "corruption",
    "smuggling",
    "road_ambush",
    "border_raid",
    "mine_collapse",
    "market_panic",
    "plague_rumor",
    "officer_feud",
];

fn sample_game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();

    // Gameplay tests exercise command rules against a compact, deterministic
    // Liu Bei fixture. The fixture is now derived from the SQLite catalog, then
    // pinned to the city/officer layout expected by these rule-level tests.
    for city_id in ["pingyuan", "xiapi"] {
        let city = game.cities.get_mut(city_id).unwrap();
        city.faction_id = "liu_bei".to_string();
        city.gold = city.gold.max(1_200);
        city.food = city.food.max(1_800);
        city.materials = city.materials.max(1_200);
    }
    game.cities.get_mut("xuchang").unwrap().faction_id = "cao_cao".to_string();
    game.cities.get_mut("jianye").unwrap().faction_id = "sun_quan".to_string();
    game.cities.get_mut("jiangxia").unwrap().faction_id = "liu_biao".to_string();
    game.cities.get_mut("jianye").unwrap().position.x += 420.0;
    let xiapi_position = game.cities["xiapi"].position;
    game.cities.get_mut("xuchang").unwrap().position = MapPosition {
        x: xiapi_position.x + 40.0,
        y: xiapi_position.y,
    };

    let fixture_officers = [
        "liu_bei",
        "guan_yu",
        "zhao_yun",
        "jian_yong",
        "sun_qian",
        "zhang_fei",
        "chen_dao",
    ];
    for officer in game.officers.values_mut() {
        if officer.faction_id == "liu_bei" && !fixture_officers.contains(&officer.id.as_str()) {
            officer.faction_id = WILD_FACTION_ID.to_string();
            officer.city_id = Some("pingyuan".to_string());
            officer.status = OfficerStatus::Wild;
            officer.office_id = None;
        }
    }

    place_test_officer(&mut game, "liu_bei", "pingyuan", 90);
    place_test_officer(&mut game, "guan_yu", "pingyuan", 88);
    place_test_officer(&mut game, "zhao_yun", "pingyuan", 84);
    place_test_officer(&mut game, "jian_yong", "pingyuan", 76);
    place_test_officer(&mut game, "sun_qian", "pingyuan", 76);
    place_test_officer(&mut game, "zhang_fei", "xiapi", 86);
    place_test_officer(&mut game, "chen_dao", "xiapi", 80);
    game.cities.get_mut("pingyuan").unwrap().governor_id = Some("guan_yu".to_string());
    game.cities.get_mut("xiapi").unwrap().governor_id = Some("zhang_fei".to_string());

    add_test_road(&mut game, "pingyuan", "xiapi");
    add_test_road(&mut game, "xiapi", "xuchang");
    add_test_road(&mut game, "jiangxia", "jianye");
    game
}

fn place_test_officer(game: &mut GameState, officer_id: &str, city_id: &str, loyalty: u8) {
    place_test_officer_for_faction(game, officer_id, city_id, "liu_bei", loyalty);
}

fn place_test_officer_for_faction(
    game: &mut GameState,
    officer_id: &str,
    city_id: &str,
    faction_id: &str,
    loyalty: u8,
) {
    let officer = game.officers.get_mut(officer_id).unwrap();
    officer.faction_id = faction_id.to_string();
    officer.city_id = Some(city_id.to_string());
    officer.status = OfficerStatus::Active;
    officer.loyalty = loyalty;
    officer.office_id = None;
}

fn add_test_road(game: &mut GameState, from: &str, to: &str) {
    if !game.are_adjacent(from, to) {
        game.roads.push(Road {
            from: from.to_string(),
            to: to.to_string(),
        });
    }
}

fn remove_test_road(game: &mut GameState, from: &str, to: &str) {
    game.roads.retain(|road| {
        !((road.from == from && road.to == to) || (road.from == to && road.to == from))
    });
}

fn event_by_kind(game: &GameState, kind: GameEventKind) -> &GameEvent {
    game.events
        .iter()
        .find(|event| event.kind == kind)
        .expect("expected event kind")
}

fn resolve_empty_turn_with_history(
    game: &mut GameState,
    catalog: &SqliteHistoricalCatalog,
) -> TurnReport {
    resolve_command_batch_with_history(game, Vec::new(), catalog)
}

fn report_messages(report: &TurnReport) -> String {
    report
        .entries
        .iter()
        .map(|entry| entry.message.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn resolve_pending_dynamic_defaults(game: &mut GameState) {
    let pending = game
        .events
        .iter()
        .filter_map(|event| match &event.resolution {
            EventResolution::PendingDecision {
                default_choice_id, ..
            } if event.template_id.is_some() => Some((event.id.clone(), default_choice_id.clone())),
            _ => None,
        })
        .collect::<Vec<_>>();
    for (event_id, choice_id) in pending {
        resolve_event_decision(game, &event_id, &choice_id).unwrap();
    }
}

fn suppress_dynamic_template(game: &mut GameState, template_id: &str) {
    for city_id in game.cities.keys() {
        game.dynamic_event_cooldowns.insert(
            format!("dynamic:target:{template_id}:{city_id}"),
            game.turn + 120,
        );
    }
}

fn suppress_all_dynamic_except(game: &mut GameState, allowed_template_id: &str) {
    for template_id in DYNAMIC_TEMPLATE_IDS {
        if *template_id != allowed_template_id {
            suppress_dynamic_template(game, template_id);
        }
    }
}

fn force_player_famine_candidate(game: &mut GameState) {
    game.events.clear();
    game.next_event_sequence = 0;
    game.dynamic_event_cooldowns.clear();
    suppress_all_dynamic_except(game, "famine");
    game.roads.clear();
    let non_pingyuan_city_ids = game
        .cities
        .keys()
        .filter(|city_id| city_id.as_str() != "pingyuan")
        .cloned()
        .collect::<Vec<_>>();
    for city_id in non_pingyuan_city_ids {
        game.dynamic_event_cooldowns
            .insert(format!("dynamic:target:famine:{city_id}"), game.turn + 120);
    }
    for city in game.cities.values_mut() {
        if city.faction_id == game.player_faction_id {
            city.food = 150;
            city.population = city.population.max(1_000_000);
            city.order = 40;
            city.agriculture = 1;
            city.commerce = 1;
            city.defense = 1;
        }
    }
}

fn command(city_id: &str, officer_id: &str, kind: CommandKind) -> Command {
    faction_command("liu_bei", city_id, officer_id, kind)
}

fn faction_command(
    issuer_faction_id: &str,
    city_id: &str,
    officer_id: &str,
    kind: CommandKind,
) -> Command {
    Command {
        issuer_faction_id: issuer_faction_id.to_string(),
        city_id: city_id.to_string(),
        officer_id: Some(officer_id.to_string()),
        kind,
    }
}

fn infantry(amount: u32) -> TroopPool {
    TroopPool::new(amount, 0, 0)
}

fn expedition_movement(
    game: &GameState,
    issuer_faction_id: &str,
    source_city_id: &str,
    target_city_id: &str,
    commander_id: &str,
    troops: TroopPool,
    siege_started_turn: Option<u32>,
) -> ArmyMovement {
    ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: issuer_faction_id.to_string(),
        source_city_id: source_city_id.to_string(),
        target_city_id: target_city_id.to_string(),
        commander_id: commander_id.to_string(),
        officer_ids: vec![commander_id.to_string()],
        troops,
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 1_000,
        wounded_troops: TroopPool::default(),
        assignments: vec![ExpeditionAssignment::commander(
            commander_id.to_string(),
            TroopKind::Infantry,
            troops.total(),
        )],
        siege_started_turn,
        training: game
            .cities
            .get(source_city_id)
            .map(|city| city.training)
            .unwrap_or_default(),
        distance_li: game
            .road_distance_li(source_city_id, target_city_id)
            .unwrap_or_default(),
        departure_turn: game.turn.saturating_sub(1),
        arrival_turn: game.turn,
    }
}

fn bundle(gold: i32, food: i32, materials: i32) -> ResourceBundle {
    ResourceBundle {
        gold,
        food,
        materials,
    }
}

fn diplomacy_order(target_faction_id: &str, kind: DiplomacyActionKind) -> DiplomacyOrder {
    DiplomacyOrder {
        issuer_faction_id: "liu_bei".to_string(),
        target_faction_id: target_faction_id.to_string(),
        kind,
        source_city_id: "pingyuan".to_string(),
        receive_city_id: "xiapi".to_string(),
        offer: ResourceBundle::default(),
        request: ResourceBundle::default(),
        submitted_turn: 0,
    }
}

fn faction_resource_totals(game: &GameState, faction_id: &str) -> ResourceBundle {
    let mut totals = ResourceBundle::default();
    for city in game
        .cities
        .values()
        .filter(|city| city.faction_id == faction_id)
    {
        totals.gold += city.gold;
        totals.food += city.food;
        totals.materials += city.materials;
    }
    totals
}

fn expedition(target_city_id: &str, officer_id: &str, kind: TroopKind, troops: u32) -> CommandKind {
    CommandKind::Expedition {
        target_city_id: target_city_id.to_string(),
        assignments: vec![ExpeditionAssignment::commander(
            officer_id.to_string(),
            kind,
            troops,
        )],
        food_supply: 1_000,
    }
}

fn resolve_until_arrival(game: &mut GameState, from: &str, to: &str) {
    let travel_months = game.travel_months_between(from, to).unwrap();
    for _ in 0..travel_months {
        resolve_command_batch(game, Vec::new());
    }
}

fn resolve_until_expedition_done(game: &mut GameState, target: &str, max_months: usize) {
    for _ in 0..max_months {
        if !game.army_movements.iter().any(|movement| {
            movement.kind == ArmyMovementKind::Expedition && movement.target_city_id == target
        }) {
            return;
        }
        resolve_command_batch(game, Vec::new());
    }
    let city = game.cities.get(target).unwrap();
    let movement = game
        .army_movements
        .iter()
        .find(|movement| {
            movement.kind == ArmyMovementKind::Expedition && movement.target_city_id == target
        })
        .unwrap();
    panic!(
        "expedition to {target} did not finish within {max_months} months; target troops {}, attacker troops {}, wounded {}, supply {}",
        city.troops.total(),
        movement.troops.total(),
        movement.wounded_troops.total(),
        movement.food_supply
    );
}

#[test]
fn one_city_gets_only_one_command_per_month() {
    let mut game = sample_game();
    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Agriculture,
            },
        ),
    )
    .unwrap();

    let result = queue_player_command(
        &mut game,
        command("pingyuan", "guan_yu", CommandKind::Train),
    );

    assert!(result.is_err());
}

#[test]
fn one_officer_gets_only_one_command_per_month() {
    let mut game = sample_game();
    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Commerce,
            },
        ),
    )
    .unwrap();

    let result = queue_player_command(&mut game, command("xiapi", "liu_bei", CommandKind::Train));

    assert!(result.is_err());
}

#[test]
fn cannot_attack_non_adjacent_city() {
    let game = sample_game();
    let result = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "guan_yu",
            expedition("jianye", "guan_yu", TroopKind::Infantry, 1000),
        ),
    );

    assert!(result.is_err());
}

#[test]
fn diplomacy_queue_does_not_reserve_city_or_officer_action() {
    let mut game = sample_game();
    let mut order = diplomacy_order("cao_cao", DiplomacyActionKind::ImproveRelations);
    order.offer = bundle(100, 0, 0);

    queue_player_diplomacy(&mut game, order).unwrap();
    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Commerce,
            },
        ),
    )
    .unwrap();

    assert_eq!(game.pending_diplomacy.len(), 1);
    assert_eq!(game.pending_commands.len(), 1);
    assert_eq!(game.pending_commands[0].city_id, "pingyuan");
}

#[test]
fn duplicate_diplomacy_target_is_rejected_for_the_month() {
    let mut game = sample_game();
    let order = diplomacy_order("cao_cao", DiplomacyActionKind::Truce);

    queue_player_diplomacy(&mut game, order.clone()).unwrap();
    let result = queue_player_diplomacy(&mut game, order);

    assert!(result.unwrap_err().to_string().contains("本月已向该势力"));
}

#[test]
fn resource_exchange_transfers_from_selected_cities() {
    let mut game = sample_game();
    game.relation_mut("liu_bei", "cao_cao").score = 20;
    let mut order = diplomacy_order("cao_cao", DiplomacyActionKind::ResourceExchange);
    order.offer = bundle(0, 0, 50);
    order.request = bundle(0, 200, 0);
    let mut baseline = game.clone();

    resolve_command_batch(&mut baseline, Vec::new());
    queue_player_diplomacy(&mut game, order).unwrap();
    resolve_command_batch(&mut game, Vec::new());

    assert_eq!(
        game.cities["pingyuan"].materials,
        baseline.cities["pingyuan"].materials - 50
    );
    assert_eq!(
        game.cities["xiapi"].food,
        baseline.cities["xiapi"].food + 200
    );
    assert_eq!(
        faction_resource_totals(&game, "cao_cao").materials,
        faction_resource_totals(&baseline, "cao_cao").materials + 50
    );
    assert_eq!(
        faction_resource_totals(&game, "cao_cao").food,
        faction_resource_totals(&baseline, "cao_cao").food - 200
    );
    assert_eq!(game.relation("liu_bei", "cao_cao").unwrap().score, 21);
}

#[test]
fn diplomacy_actions_apply_relation_treaty_and_passage_rules() {
    let mut improve = sample_game();
    improve.relation_mut("liu_bei", "cao_cao").score = 0;
    let mut improve_order = diplomacy_order("cao_cao", DiplomacyActionKind::ImproveRelations);
    improve_order.offer = bundle(200, 0, 0);
    queue_player_diplomacy(&mut improve, improve_order).unwrap();
    resolve_command_batch(&mut improve, Vec::new());
    assert_eq!(improve.relation("liu_bei", "cao_cao").unwrap().score, 9);

    let mut truce = sample_game();
    truce.relation_mut("liu_bei", "cao_cao").score = -40;
    let truce_start = truce.turn;
    queue_player_diplomacy(
        &mut truce,
        diplomacy_order("cao_cao", DiplomacyActionKind::Truce),
    )
    .unwrap();
    resolve_command_batch(&mut truce, Vec::new());
    let relation = truce.relation("liu_bei", "cao_cao").unwrap();
    assert_eq!(relation.truce_until_turn, Some(truce_start + 5));
    assert_eq!(relation.score, -35);

    let mut peace = sample_game();
    peace.relation_mut("liu_bei", "cao_cao").score = -20;
    let peace_start = peace.turn;
    queue_player_diplomacy(
        &mut peace,
        diplomacy_order("cao_cao", DiplomacyActionKind::RequestPeace),
    )
    .unwrap();
    resolve_command_batch(&mut peace, Vec::new());
    let relation = peace.relation("liu_bei", "cao_cao").unwrap();
    assert_eq!(relation.truce_until_turn, Some(peace_start + 11));
    assert_eq!(relation.score, 0);

    let mut passage = sample_game();
    passage.relation_mut("liu_bei", "cao_cao").score = 10;
    let passage_start = passage.turn;
    queue_player_diplomacy(
        &mut passage,
        diplomacy_order("cao_cao", DiplomacyActionKind::PassageRight),
    )
    .unwrap();
    resolve_command_batch(&mut passage, Vec::new());
    let relation = passage.relation("liu_bei", "cao_cao").unwrap();
    assert_eq!(
        relation.passage_rights.get("liu_bei"),
        Some(&(passage_start + 11))
    );
    assert_eq!(relation.score, 13);

    let mut war = sample_game();
    {
        let turn = war.turn;
        let relation = war.relation_mut("liu_bei", "cao_cao");
        relation.score = 30;
        relation.truce_until_turn = Some(turn + 6);
        relation
            .passage_rights
            .insert("liu_bei".to_string(), turn + 6);
    }
    queue_player_diplomacy(
        &mut war,
        diplomacy_order("cao_cao", DiplomacyActionKind::DeclareWar),
    )
    .unwrap();
    resolve_command_batch(&mut war, Vec::new());
    let relation = war.relation("liu_bei", "cao_cao").unwrap();
    assert_eq!(relation.score, -80);
    assert_eq!(relation.truce_until_turn, None);
    assert!(relation.passage_rights.is_empty());
}

#[test]
fn rejected_diplomacy_does_not_transfer_resources() {
    let mut game = sample_game();
    game.relation_mut("liu_bei", "cao_cao").score = -50;
    let mut order = diplomacy_order("cao_cao", DiplomacyActionKind::PassageRight);
    order.offer = bundle(100, 0, 0);
    let mut baseline = game.clone();

    resolve_command_batch(&mut baseline, Vec::new());
    queue_player_diplomacy(&mut game, order).unwrap();
    let report = resolve_command_batch(&mut game, Vec::new());
    let messages = report_messages(&report);

    assert!(messages.contains("拒绝"));
    assert_eq!(
        game.cities["pingyuan"].gold,
        baseline.cities["pingyuan"].gold
    );
    assert_eq!(
        faction_resource_totals(&game, "cao_cao").gold,
        faction_resource_totals(&baseline, "cao_cao").gold
    );
    assert_eq!(game.relation("liu_bei", "cao_cao").unwrap().score, -52);
}

#[test]
fn diplomacy_validates_resource_and_target_failures() {
    let mut game = sample_game();
    let mut self_order = diplomacy_order("liu_bei", DiplomacyActionKind::Truce);
    assert!(queue_player_diplomacy(&mut game, self_order.clone()).is_err());

    self_order.target_faction_id = "cao_cao".to_string();
    self_order.offer = bundle(game.cities["pingyuan"].gold + 1, 0, 0);
    assert!(queue_player_diplomacy(&mut game, self_order.clone()).is_err());

    for city in game
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "cao_cao")
    {
        city.gold = 0;
    }
    self_order.offer = ResourceBundle::default();
    self_order.request = bundle(1, 0, 0);
    assert!(queue_player_diplomacy(&mut game, self_order).is_err());
}

#[test]
fn diplomacy_resolves_before_city_commands() {
    let mut truce_game = sample_game();
    truce_game.relation_mut("liu_bei", "cao_cao").score = -40;
    queue_player_command(
        &mut truce_game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 500),
        ),
    )
    .unwrap();
    queue_player_diplomacy(
        &mut truce_game,
        diplomacy_order("cao_cao", DiplomacyActionKind::Truce),
    )
    .unwrap();
    let commands = truce_game.pending_commands.clone();
    let report = resolve_command_batch(&mut truce_game, commands);
    let messages = report_messages(&report);
    assert!(messages.contains("停战期内不能出征"));
    assert!(truce_game.army_movements.is_empty());

    let mut war_game = sample_game();
    {
        let turn = war_game.turn;
        war_game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(turn + 6);
    }
    queue_player_diplomacy(
        &mut war_game,
        diplomacy_order("cao_cao", DiplomacyActionKind::DeclareWar),
    )
    .unwrap();
    queue_player_command(
        &mut war_game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 500),
        ),
    )
    .unwrap();
    let commands = war_game.pending_commands.clone();
    resolve_command_batch(&mut war_game, commands);
    assert_eq!(war_game.army_movements.len(), 1);
}

#[test]
fn passage_right_allows_routes_through_third_party_cities() {
    let mut blocked = sample_game();
    add_test_road(&mut blocked, "xuchang", "jianye");
    let command_to_jianye = command(
        "xiapi",
        "zhang_fei",
        expedition("jianye", "zhang_fei", TroopKind::Infantry, 500),
    );
    assert!(validate_command_for_state(&blocked, &command_to_jianye).is_err());

    let mut allowed = blocked.clone();
    let turn = allowed.turn;
    allowed
        .relation_mut("liu_bei", "cao_cao")
        .passage_rights
        .insert("liu_bei".to_string(), turn + 12);
    assert!(validate_command_for_state(&allowed, &command_to_jianye).is_ok());
    assert!(route_distance_li_for_faction(&allowed, "liu_bei", "xiapi", "jianye", true).is_some());
}

#[test]
fn besieged_city_cannot_submit_expedition() {
    let mut game = sample_game();
    let siege = expedition_movement(
        &game,
        "cao_cao",
        "xuchang",
        "xiapi",
        "cao_cao",
        infantry(800),
        Some(game.turn),
    );
    game.army_movements.push(siege);

    let result = validate_command_for_state(
        &game,
        &command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 500),
        ),
    );

    let error = result.unwrap_err().to_string();
    assert!(error.contains("正被围攻"));
}

#[test]
fn transfer_can_reinforce_besieged_owned_city_through_passage_route() {
    let mut game = sample_game();
    remove_test_road(&mut game, "pingyuan", "xiapi");
    add_test_road(&mut game, "pingyuan", "xuchang");
    let turn = game.turn;
    game.relation_mut("liu_bei", "cao_cao")
        .passage_rights
        .insert("liu_bei".to_string(), turn + 12);
    let siege = expedition_movement(
        &game,
        "sun_quan",
        "jianye",
        "xiapi",
        "sun_quan",
        infantry(800),
        Some(game.turn),
    );
    game.army_movements.push(siege);

    let relief = command(
        "pingyuan",
        "liu_bei",
        CommandKind::Transfer {
            stock: StockCargo::default(),
            target_city_id: "xiapi".to_string(),
            troops: infantry(300),
            officer_ids: vec!["jian_yong".to_string()],
            resources: ResourceBundle::default(),
        },
    );

    assert!(validate_command_for_state(&game, &relief).is_ok());
    assert!(route_distance_li_for_faction(&game, "liu_bei", "pingyuan", "xiapi", false).is_some());
}

#[test]
fn besieged_city_rejects_other_siege_faction_but_allows_same_faction_reinforcement() {
    let mut game = sample_game();
    let siege = expedition_movement(
        &game,
        "liu_bei",
        "xiapi",
        "xuchang",
        "zhang_fei",
        infantry(1_000),
        Some(game.turn),
    );
    game.army_movements.push(siege);
    place_test_officer_for_faction(&mut game, "sun_quan", "jianye", "sun_quan", 90);
    {
        let city = game.cities.get_mut("jianye").unwrap();
        city.troops = TroopPool::new(4_000, 0, 0);
        city.food = city.food.max(2_000);
    }
    add_test_road(&mut game, "jianye", "xuchang");

    let other_faction = faction_command(
        "sun_quan",
        "jianye",
        "sun_quan",
        expedition("xuchang", "sun_quan", TroopKind::Infantry, 500),
    );
    let error = validate_command_for_state(&game, &other_faction)
        .unwrap_err()
        .to_string();
    assert!(error.contains("已被其他势力围攻"));

    let same_faction = command(
        "pingyuan",
        "guan_yu",
        expedition("xuchang", "guan_yu", TroopKind::Infantry, 500),
    );
    assert!(validate_command_for_state(&game, &same_faction).is_ok());
}

#[test]
fn all_friendly_besiegers_enter_when_the_last_army_takes_the_city() {
    let mut game = sample_game();
    let target = game.cities.get_mut("xuchang").unwrap();
    target.troops = infantry(200);
    target.training = 0;
    target.defense = 0;
    target.governor_id = None;
    target.facilities.clear();
    for (officer, source, troops) in [("zhang_fei", "xiapi", 100), ("guan_yu", "pingyuan", 3_300)] {
        game.officers.get_mut(officer).unwrap().city_id = None;
        let movement = expedition_movement(
            &game,
            "liu_bei",
            source,
            "xuchang",
            officer,
            infantry(troops),
            Some(game.turn),
        );
        game.army_movements.push(movement);
    }

    let report = resolve_command_batch(&mut game, Vec::new());
    assert!(report_messages(&report).contains("关羽 攻下 许昌"));
    assert_eq!(game.cities["xuchang"].faction_id, "liu_bei");
    assert!(game.army_movements.is_empty());
    assert_eq!(
        game.officers["zhang_fei"].city_id.as_deref(),
        Some("xuchang")
    );
    assert_eq!(game.officers["guan_yu"].city_id.as_deref(), Some("xuchang"));
    assert!(report_messages(&report).contains("出征队进入 许昌"));
    assert_eq!(
        city_management_summary(&game, "xuchang")
            .unwrap()
            .besieging_armies,
        0
    );
}

#[test]
fn later_expedition_besieges_after_capture_and_processed_allies_enter() {
    let mut game = sample_game();
    place_test_officer_for_faction(&mut game, "sun_quan", "jianye", "sun_quan", 90);
    let target = game.cities.get_mut("xuchang").unwrap();
    target.troops = infantry(200);
    target.training = 0;
    target.defense = 0;
    target.governor_id = None;
    target.facilities.clear();
    for (faction, officer, source, troops, siege_started_turn) in [
        ("liu_bei", "zhang_fei", "xiapi", 100, Some(game.turn)),
        ("liu_bei", "guan_yu", "pingyuan", 3_300, Some(game.turn)),
        ("sun_quan", "sun_quan", "jianye", 1_200, None),
        ("liu_bei", "zhao_yun", "pingyuan", 500, Some(game.turn)),
    ] {
        game.officers.get_mut(officer).unwrap().city_id = None;
        let movement = expedition_movement(
            &game,
            faction,
            source,
            "xuchang",
            officer,
            infantry(troops),
            siege_started_turn,
        );
        game.army_movements.push(movement);
    }

    let report = resolve_command_batch(&mut game, Vec::new());
    let messages = report_messages(&report);
    let capture = messages.find("关羽 攻下 许昌").unwrap();
    let first_entry = messages.find("出征队进入 许昌").unwrap();
    let counter_siege = messages.find("孙权 抵达 许昌，开始围攻").unwrap();
    let last_entry = messages.rfind("出征队进入 许昌").unwrap();

    assert!(capture < first_entry && first_entry < counter_siege && counter_siege < last_entry);
    assert_eq!(game.cities["xuchang"].faction_id, "liu_bei");
    for officer in ["zhang_fei", "guan_yu", "zhao_yun"] {
        assert_eq!(game.officers[officer].city_id.as_deref(), Some("xuchang"));
    }
    assert_eq!(game.army_movements.len(), 1);
    let siege = &game.army_movements[0];
    assert_eq!(siege.issuer_faction_id, "sun_quan");
    assert_eq!(siege.target_city_id, "xuchang");
    assert!(siege.siege_started_turn.is_some());
}

#[test]
fn competing_expeditions_to_same_target_leave_only_first_siege_faction() {
    let mut game = sample_game();
    place_test_officer_for_faction(&mut game, "sun_quan", "jianye", "sun_quan", 90);
    {
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(20_000, 0, 0);
        target.training = 100;
        target.defense = 100;
        target.governor_id = None;
        target.facilities.clear();
    }
    game.officers.get_mut("zhang_fei").unwrap().city_id = None;
    game.officers.get_mut("sun_quan").unwrap().city_id = None;
    let first = expedition_movement(
        &game,
        "liu_bei",
        "xiapi",
        "xuchang",
        "zhang_fei",
        infantry(1_200),
        None,
    );
    let second = expedition_movement(
        &game,
        "sun_quan",
        "jianye",
        "xuchang",
        "sun_quan",
        infantry(1_200),
        None,
    );
    game.army_movements.push(first);
    game.army_movements.push(second);
    assert_eq!(
        competing_expedition_before_arrival(&game, "liu_bei", "xuchang", game.turn)
            .map(|army| army.issuer_faction_id.as_str()),
        Some("sun_quan")
    );
    assert!(
        competing_expedition_before_arrival(&game, "liu_bei", "xuchang", game.turn - 1).is_none()
    );

    let report = resolve_command_batch(&mut game, Vec::new());
    let messages = report_messages(&report);
    let target_movements = game
        .army_movements
        .iter()
        .filter(|movement| movement.target_city_id == "xuchang")
        .collect::<Vec<_>>();

    assert!(messages.contains("已被其他势力围攻，出征队撤回"));
    assert_eq!(target_movements.len(), 1);
    assert_eq!(target_movements[0].issuer_faction_id, "liu_bei");
    assert!(target_movements[0].siege_started_turn.is_some());
    assert_eq!(game.officers["sun_quan"].city_id.as_deref(), Some("jianye"));
}

fn expedition_arriving_after_starving_siege() -> GameState {
    let mut game = sample_game();
    place_test_officer_for_faction(&mut game, "sun_quan", "jianye", "sun_quan", 90);
    let target = game.cities.get_mut("xuchang").unwrap();
    target.troops = infantry(20_000);
    target.training = 100;
    target.defense = 100;
    target.governor_id = None;
    target.facilities.clear();
    game.officers.get_mut("zhang_fei").unwrap().city_id = None;
    game.officers.get_mut("sun_quan").unwrap().city_id = None;
    let mut starving = expedition_movement(
        &game,
        "liu_bei",
        "xiapi",
        "xuchang",
        "zhang_fei",
        infantry(1_200),
        Some(game.turn - 1),
    );
    starving.food_supply = 0;
    let arriving = expedition_movement(
        &game,
        "sun_quan",
        "jianye",
        "xuchang",
        "sun_quan",
        infantry(1_200),
        None,
    );
    game.army_movements.extend([starving, arriving]);
    game
}

#[test]
fn later_expedition_can_besiege_after_the_last_besieger_runs_out_of_food() {
    let mut game = expedition_arriving_after_starving_siege();
    let turn = game.turn;

    let report = resolve_command_batch(&mut game, Vec::new());

    assert!(report_messages(&report).contains("粮草耗尽"));
    assert_eq!(game.officers["zhang_fei"].city_id.as_deref(), Some("xiapi"));
    assert_eq!(game.officers["sun_quan"].city_id, None);
    assert_eq!(game.army_movements.len(), 1);
    let siege = &game.army_movements[0];
    assert_eq!(siege.issuer_faction_id, "sun_quan");
    assert_eq!(siege.target_city_id, "xuchang");
    assert_eq!(siege.siege_started_turn, Some(turn));
}

#[test]
fn later_expedition_withdraws_if_an_existing_besieger_still_remains() {
    let mut game = expedition_arriving_after_starving_siege();
    game.officers.get_mut("guan_yu").unwrap().city_id = None;
    let continued_siege = expedition_movement(
        &game,
        "liu_bei",
        "pingyuan",
        "xuchang",
        "guan_yu",
        infantry(1_200),
        Some(game.turn - 1),
    );
    game.army_movements.push(continued_siege);

    let report = resolve_command_batch(&mut game, Vec::new());
    let messages = report_messages(&report);

    assert!(messages.contains("粮草耗尽"));
    assert!(messages.contains("已被其他势力围攻，出征队撤回"));
    assert_eq!(game.officers["sun_quan"].city_id.as_deref(), Some("jianye"));
    assert_eq!(game.army_movements.len(), 1);
    assert_eq!(game.army_movements[0].commander_id, "guan_yu");
}

#[test]
fn expedition_marks_relation_hostile_and_clears_treaties() {
    let mut game = sample_game();
    {
        let turn = game.turn;
        let relation = game.relation_mut("liu_bei", "cao_cao");
        relation.score = 30;
        relation.truce_until_turn = turn.checked_sub(1);
        relation
            .passage_rights
            .insert("liu_bei".to_string(), turn + 12);
        relation
            .passage_rights
            .insert("cao_cao".to_string(), turn + 12);
    }

    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 500),
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    let relation = game.relation("liu_bei", "cao_cao").unwrap();

    assert!(relation.is_hostile(game.turn));
    assert_eq!(relation.score, -80);
    assert_eq!(relation.truce_until_turn, None);
    assert!(relation.passage_rights.is_empty());
}

#[test]
fn expedition_requires_one_commander_and_at_most_two_deputies() {
    let game = sample_game();
    let no_commander = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "guan_yu",
            CommandKind::Expedition {
                target_city_id: "ye".to_string(),
                assignments: vec![ExpeditionAssignment::deputy(
                    "zhao_yun".to_string(),
                    TroopKind::Infantry,
                    500,
                )],
                food_supply: 200,
            },
        ),
    );
    let too_many = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "guan_yu",
            CommandKind::Expedition {
                target_city_id: "ye".to_string(),
                assignments: vec![
                    ExpeditionAssignment::commander(
                        "guan_yu".to_string(),
                        TroopKind::Infantry,
                        500,
                    ),
                    ExpeditionAssignment::deputy("zhao_yun".to_string(), TroopKind::Infantry, 500),
                    ExpeditionAssignment::deputy("liu_bei".to_string(), TroopKind::Archers, 500),
                    ExpeditionAssignment::deputy("sun_qian".to_string(), TroopKind::Archers, 500),
                ],
                food_supply: 200,
            },
        ),
    );
    let duplicate = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "guan_yu",
            CommandKind::Expedition {
                target_city_id: "ye".to_string(),
                assignments: vec![
                    ExpeditionAssignment::commander(
                        "guan_yu".to_string(),
                        TroopKind::Infantry,
                        500,
                    ),
                    ExpeditionAssignment::deputy("guan_yu".to_string(), TroopKind::Archers, 500),
                ],
                food_supply: 200,
            },
        ),
    );

    assert!(no_commander.is_err());
    assert!(too_many.is_err());
    assert!(duplicate.is_err());
}

#[test]
fn expedition_rejects_officer_capacity_and_troop_kind_stock_overages() {
    let game = sample_game();
    let over_capacity = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "guan_yu",
            expedition("ye", "guan_yu", TroopKind::Infantry, 5_000),
        ),
    );
    let over_stock = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "guan_yu",
            expedition("ye", "guan_yu", TroopKind::Cavalry, 3_300),
        ),
    );

    assert!(over_capacity.is_err());
    assert!(over_stock.is_err());
}

#[test]
fn cannot_command_enemy_city() {
    let game = sample_game();
    let result = validate_command_for_state(
        &game,
        &Command {
            issuer_faction_id: "liu_bei".to_string(),
            city_id: "xuchang".to_string(),
            officer_id: Some("guan_yu".to_string()),
            kind: CommandKind::Train,
        },
    );

    assert!(result.is_err());
}

#[test]
fn development_changes_city_values() {
    let mut game = sample_game();
    let before = game.cities["pingyuan"].agriculture;
    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Agriculture,
            },
        ),
    )
    .unwrap();

    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);

    assert!(game.cities["pingyuan"].agriculture > before);
}

#[test]
fn rejected_development_report_uses_chinese_focus_label() {
    let mut game = sample_game();
    game.cities.get_mut("pingyuan").unwrap().gold = 79;

    let report = resolve_command_batch(
        &mut game,
        vec![command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Commerce,
            },
        )],
    );
    let messages = report_messages(&report);

    assert!(messages.contains("命令被拒绝: 开发 商业 (开发需要至少 80 金)"));
    assert!(!messages.contains("Commerce"));
}

#[test]
fn city_core_upgrade_consumes_resources_and_unlocks_growth() {
    let mut game = sample_game();
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.gold = 2_000;
        city.food = 2_000;
        city.materials = 2_000;
        city.order = 80;
    }
    let before = game.cities["pingyuan"].clone();
    queue_player_command(
        &mut game,
        command("pingyuan", "liu_bei", CommandKind::UpgradeCityCore),
    )
    .unwrap();

    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);

    let city = &game.cities["pingyuan"];
    assert_eq!(city.level, before.level + 1);
    assert!(city.facility_slots() >= before.facility_slots());
    assert!(city.gold < before.gold);
    assert!(city.materials < before.materials);
    let event = event_by_kind(&game, GameEventKind::CityDevelopment);
    assert_eq!(event.city_id.as_deref(), Some("pingyuan"));
    assert!(event.summary.contains("城镇核心"));
}

#[test]
fn build_facility_adds_or_upgrades_facility() {
    let mut game = sample_game();
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.level = 4;
        city.gold = 2_000;
        city.food = 2_000;
        city.materials = 2_000;
        city.facilities = vec![CityFacility {
            kind: FacilityKind::Farmland,
            level: 1,
        }];
    }

    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::BuildFacility {
                kind: FacilityKind::Market,
            },
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    let messages = report_messages(&report);

    assert_eq!(
        game.cities["pingyuan"]
            .facility(FacilityKind::Market)
            .map(|facility| facility.level),
        Some(1)
    );
    assert!(messages.contains("市场"));
    assert!(!messages.contains("Market"));
    assert!(game.events.iter().any(
        |event| event.kind == GameEventKind::CityDevelopment && event.summary.contains("市场")
    ));
    assert_eq!(
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::BuildFacility {
                kind: FacilityKind::Barracks,
            },
        )
        .summary(),
        "建设设施 兵营"
    );

    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::BuildFacility {
                kind: FacilityKind::Farmland,
            },
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    let messages = report_messages(&report);

    assert_eq!(
        game.cities["pingyuan"]
            .facility(FacilityKind::Farmland)
            .map(|facility| facility.level),
        Some(2)
    );
    assert!(messages.contains("农田"));
    assert!(!messages.contains("Farmland"));
}

#[test]
fn facility_construction_respects_slots_and_level_caps() {
    let mut game = sample_game();
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.level = 1;
        city.gold = 2_000;
        city.food = 2_000;
        city.materials = 2_000;
        city.facilities = vec![
            CityFacility {
                kind: FacilityKind::Farmland,
                level: 1,
            },
            CityFacility {
                kind: FacilityKind::Granary,
                level: 1,
            },
        ];
    }

    let no_slot = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "liu_bei",
            CommandKind::BuildFacility {
                kind: FacilityKind::Market,
            },
        ),
    );
    assert!(no_slot.is_err());

    game.cities.get_mut("pingyuan").unwrap().facilities.pop();
    let over_city_level = validate_command_for_state(
        &game,
        &command(
            "pingyuan",
            "liu_bei",
            CommandKind::BuildFacility {
                kind: FacilityKind::Farmland,
            },
        ),
    );
    assert!(over_city_level.is_err());
}

#[test]
fn medical_facility_increases_wounded_recovery_and_food_shortage_blocks_it() {
    let mut baseline = sample_game();
    let mut medical = sample_game();
    for game in [&mut baseline, &mut medical] {
        let city = game.cities.get_mut("xiapi").unwrap();
        city.troops = TroopPool::default();
        city.wounded_troops = TroopPool::new(1_000, 0, 0);
        city.food = 2_000;
        city.facilities.clear();
    }
    medical
        .cities
        .get_mut("xiapi")
        .unwrap()
        .facilities
        .push(CityFacility {
            kind: FacilityKind::Medical,
            level: 2,
        });

    resolve_command_batch(&mut baseline, Vec::new());
    resolve_command_batch(&mut medical, Vec::new());

    assert!(medical.cities["xiapi"].troops.total() > baseline.cities["xiapi"].troops.total());
    assert!(
        medical.cities["xiapi"].wounded_troops.total()
            < baseline.cities["xiapi"].wounded_troops.total()
    );

    let mut starving = sample_game();
    {
        let city = starving.cities.get_mut("xiapi").unwrap();
        city.troops = TroopPool::new(10_000, 0, 0);
        city.wounded_troops = TroopPool::new(1_000, 0, 0);
        city.food = 0;
        city.population = 0;
        city.agriculture = 0;
        city.level = 1;
        city.facilities.clear();
        city.facilities.push(CityFacility {
            kind: FacilityKind::Medical,
            level: 2,
        });
    }
    resolve_command_batch(&mut starving, Vec::new());

    assert_eq!(starving.cities["xiapi"].wounded_troops.total(), 1_000);
}

#[test]
fn monthly_economy_applies_facilities_upkeep_growth_and_salaries() {
    let mut game = sample_game();
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.gold = 1_000;
        city.food = 1_000;
        city.materials = 500;
        city.facilities = vec![
            CityFacility {
                kind: FacilityKind::Market,
                level: 2,
            },
            CityFacility {
                kind: FacilityKind::Workshop,
                level: 2,
            },
            CityFacility {
                kind: FacilityKind::Barracks,
                level: 1,
            },
        ];
    }
    let before = game.cities["pingyuan"].clone();
    let salary = game
        .officers_in_city("pingyuan")
        .into_iter()
        .map(officer_monthly_salary)
        .sum();
    let projection = project_city_monthly_change(&before, salary);

    let report = resolve_command_batch(&mut game, Vec::new());

    let city = &game.cities["pingyuan"];
    assert_eq!(city.gold, before.gold + projection.net_gold);
    assert_eq!(city.food, before.food + projection.net_food);
    assert_eq!(city.materials, before.materials + projection.net_materials);
    assert_eq!(
        city.population,
        before.population + projection.population_delta as u32
    );
    assert!(city.troops.total() > before.troops.total());
    assert!(projection.officer_salary > 0);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("月度经济结算"))
    );
}

#[test]
fn technology_research_pays_full_cost_up_front() {
    let mut game = sample_game();
    let before_total = faction_total_gold(&game, "liu_bei");

    let outcome = start_research(&mut game, "liu_bei", "militia_drill").unwrap();

    assert_eq!(outcome.cost_paid, 90);
    assert_eq!(faction_total_gold(&game, "liu_bei"), before_total - 90);
    let state = faction_technology_state(&game, "liu_bei").unwrap();
    assert_eq!(state.active.as_deref(), Some("militia_drill"));
    assert!(state.funded.contains("militia_drill"));
}

#[test]
fn technology_research_rejects_insufficient_gold_without_progress() {
    let mut game = sample_game();
    for city in game
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "liu_bei")
    {
        city.gold = 0;
    }

    let result = start_research(&mut game, "liu_bei", "militia_drill");

    assert!(matches!(
        result,
        Err(TechnologyError::InsufficientGold {
            required: 90,
            available: 0
        })
    ));
    let state = faction_technology_state(&game, "liu_bei").unwrap();
    assert!(state.active.is_none());
    assert!(state.funded.is_empty());
    assert!(state.progress.is_empty());
}

#[test]
fn funded_technology_can_resume_without_repaying() {
    let mut game = sample_game();
    start_research(&mut game, "liu_bei", "militia_drill").unwrap();
    start_research(&mut game, "liu_bei", "arsenal_logistics").unwrap();
    let after_two_projects = faction_total_gold(&game, "liu_bei");

    let outcome = start_research(&mut game, "liu_bei", "militia_drill").unwrap();

    assert!(outcome.resumed);
    assert_eq!(outcome.cost_paid, 0);
    assert_eq!(faction_total_gold(&game, "liu_bei"), after_two_projects);
    assert_eq!(
        faction_technology_state(&game, "liu_bei")
            .unwrap()
            .active
            .as_deref(),
        Some("militia_drill")
    );
}

#[test]
fn technology_completes_after_required_turns() {
    let mut game = sample_game();
    start_research(&mut game, "liu_bei", "militia_drill").unwrap();

    resolve_command_batch(&mut game, Vec::new());
    assert!(
        !faction_technology_state(&game, "liu_bei")
            .unwrap()
            .completed
            .contains("militia_drill")
    );
    let report = resolve_command_batch(&mut game, Vec::new());

    let state = faction_technology_state(&game, "liu_bei").unwrap();
    assert!(state.completed.contains("militia_drill"));
    assert!(state.active.is_none());
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("完成太学研习：乡勇操练"))
    );
}

#[test]
fn technology_prerequisites_are_enforced() {
    let mut game = sample_game();

    let result = start_research(&mut game, "liu_bei", "iron_weapons");

    assert!(matches!(
        result,
        Err(TechnologyError::MissingPrerequisite(name)) if name == "军械整备"
    ));
}

#[test]
fn completed_technology_affects_training_recruitment_and_income() {
    let mut game = sample_game();
    {
        let state = faction_technology_state_mut(&mut game, "liu_bei");
        state.completed.insert("militia_drill".to_string());
        state.completed.insert("arsenal_logistics".to_string());
        state.completed.insert("household_registers".to_string());
    }

    let discounted = recruit_cost_for_faction(&game, "liu_bei", 500);
    assert!(discounted.gold < recruit_cost(500).gold);

    let before_training = game.cities["xiapi"].training;
    queue_player_command(&mut game, command("xiapi", "zhang_fei", CommandKind::Train)).unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    assert!(game.cities["xiapi"].training >= before_training + 10);

    let before_population = game.cities["pingyuan"].population;
    resolve_command_batch(&mut game, Vec::new());
    assert!(game.cities["pingyuan"].population > before_population);
}

#[test]
fn completed_scout_roads_reduces_travel_months() {
    let mut game = sample_game();
    let baseline = game.travel_months_between("jiangxia", "jianye").unwrap();
    faction_technology_state_mut(&mut game, "sun_quan")
        .completed
        .insert("scout_roads".to_string());
    let distance = game.road_distance_li("jiangxia", "jianye").unwrap();

    assert_eq!(
        travel_months_for_faction(&game, "sun_quan", distance),
        baseline.saturating_sub(1).max(1)
    );
}

#[test]
fn completed_domestic_technologies_affect_development_and_research_cost() {
    let mut baseline = sample_game();
    let mut boosted = sample_game();
    {
        let state = faction_technology_state_mut(&mut boosted, "liu_bei");
        state.completed.insert("irrigation_survey".to_string());
        state.completed.insert("commandery_reviews".to_string());
        state.completed.insert("ministry_of_finance".to_string());
    }

    assert_eq!(
        effective_technology_cost(&baseline, "liu_bei", "militia_drill").unwrap(),
        90
    );
    assert_eq!(
        effective_technology_cost(&boosted, "liu_bei", "militia_drill").unwrap(),
        81
    );

    let baseline_before = baseline.cities["pingyuan"].agriculture;
    queue_player_command(
        &mut baseline,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Agriculture,
            },
        ),
    )
    .unwrap();
    let commands = baseline.pending_commands.clone();
    resolve_command_batch(&mut baseline, commands);
    let baseline_gain = baseline.cities["pingyuan"].agriculture - baseline_before;

    let boosted_before = boosted.cities["pingyuan"].agriculture;
    queue_player_command(
        &mut boosted,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Agriculture,
            },
        ),
    )
    .unwrap();
    let commands = boosted.pending_commands.clone();
    resolve_command_batch(&mut boosted, commands);
    let boosted_gain = boosted.cities["pingyuan"].agriculture - boosted_before;

    assert!(boosted_gain >= baseline_gain + 5);
}

#[test]
fn completed_military_technologies_affect_siege_pressure_and_losses() {
    let mut baseline = sample_game();
    let mut boosted = sample_game();
    for game in [&mut baseline, &mut boosted] {
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(10_000, 0, 0);
        source.training = 80;
        source.food = 5_000;
        source.facilities.clear();
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(0, 24_000, 0);
        target.training = 80;
        target.defense = 160;
        target.order = 80;
        target.governor_id = None;
        target.facilities.clear();
    }
    {
        let state = faction_technology_state_mut(&mut boosted, "liu_bei");
        state.completed.insert("iron_weapons".to_string());
        state.completed.insert("gate_fire_tactics".to_string());
        state.completed.insert("supply_escort".to_string());
    }

    for game in [&mut baseline, &mut boosted] {
        queue_player_command(
            game,
            command(
                "xiapi",
                "zhang_fei",
                expedition("xuchang", "zhang_fei", TroopKind::Infantry, 3_000),
            ),
        )
        .unwrap();
        let commands = game.pending_commands.clone();
        resolve_command_batch(game, commands);
        resolve_until_arrival(game, "xiapi", "xuchang");
    }

    let baseline_movement = baseline
        .army_movements
        .iter()
        .find(|movement| movement.target_city_id == "xuchang")
        .unwrap();
    let boosted_movement = boosted
        .army_movements
        .iter()
        .find(|movement| movement.target_city_id == "xuchang")
        .unwrap();

    assert!(boosted.cities["xuchang"].troops.total() < baseline.cities["xuchang"].troops.total());
    assert!(boosted_movement.troops.total() > baseline_movement.troops.total());
}

#[test]
fn strict_discipline_converts_more_attacker_losses_to_wounded() {
    let mut baseline = sample_game();
    let mut disciplined = sample_game();
    for game in [&mut baseline, &mut disciplined] {
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(8_000, 0, 0);
        source.training = 70;
        source.food = 5_000;
        source.facilities.clear();
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(0, 20_000, 0);
        target.training = 85;
        target.defense = 150;
        target.order = 80;
        target.governor_id = None;
        target.facilities.clear();
    }
    faction_technology_state_mut(&mut disciplined, "liu_bei")
        .completed
        .insert("strict_discipline".to_string());

    for game in [&mut baseline, &mut disciplined] {
        queue_player_command(
            game,
            command(
                "xiapi",
                "zhang_fei",
                expedition("xuchang", "zhang_fei", TroopKind::Infantry, 3_000),
            ),
        )
        .unwrap();
        let commands = game.pending_commands.clone();
        resolve_command_batch(game, commands);
        resolve_until_arrival(game, "xiapi", "xuchang");
    }

    let baseline_movement = baseline
        .army_movements
        .iter()
        .find(|movement| movement.target_city_id == "xuchang")
        .unwrap();
    let disciplined_movement = disciplined
        .army_movements
        .iter()
        .find(|movement| movement.target_city_id == "xuchang")
        .unwrap();

    assert_eq!(
        disciplined_movement.troops.total(),
        baseline_movement.troops.total()
    );
    assert!(disciplined_movement.wounded_troops.total() > baseline_movement.wounded_troops.total());
}

#[test]
fn officer_without_office_uses_ability_salary() {
    let game = sample_game();
    let officer = &game.officers["liu_bei"];
    let expected = 10
        + (i32::from(officer.stats.leadership)
            + i32::from(officer.stats.strength)
            + i32::from(officer.stats.intelligence)
            + i32::from(officer.stats.politics)
            + i32::from(officer.stats.charm))
            / 50;

    assert_eq!(officer_base_monthly_salary(officer), expected);
    assert_eq!(officer_monthly_salary(officer), expected);
}

#[test]
fn official_post_increases_salary_and_affects_monthly_city_economy() {
    let mut game = sample_game();
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.gold = 1_000;
        city.food = 1_000;
        city.materials = 500;
        city.facilities.clear();
    }
    let base_salary = officer_monthly_salary(&game.officers["liu_bei"]);
    appoint_official_post(&mut game, "liu_bei", "liu_bei", "taifu").unwrap();
    let appointed_salary = officer_monthly_salary(&game.officers["liu_bei"]);
    assert_eq!(
        appointed_salary,
        base_salary + official_rank_salary_bonus(OfficialRank::WanShi)
    );

    let before = game.cities["pingyuan"].clone();
    let salary = game
        .officers_in_city("pingyuan")
        .into_iter()
        .map(officer_monthly_salary)
        .sum();
    let projection = project_city_monthly_change_with_effects(
        &before,
        salary,
        city_official_effects(&game, "pingyuan"),
    );

    resolve_command_batch(&mut game, Vec::new());

    assert_eq!(
        game.cities["pingyuan"].gold,
        before.gold + projection.net_gold
    );
    assert_eq!(
        game.cities["pingyuan"].order,
        (i32::from(before.order) + projection.order_delta).clamp(0, 100) as u8
    );
}

#[test]
fn official_posts_are_unique_within_faction() {
    let mut game = sample_game();

    appoint_official_post(&mut game, "liu_bei", "liu_bei", "taifu").unwrap();
    let liu_bei_loyalty = game.officers["liu_bei"].loyalty;
    appoint_official_post(&mut game, "liu_bei", "guan_yu", "taifu").unwrap();

    assert_eq!(game.officers["liu_bei"].office_id, None);
    assert_eq!(game.officers["guan_yu"].office_id.as_deref(), Some("taifu"));
    assert!(game.officers["liu_bei"].loyalty < liu_bei_loyalty);
}

#[test]
fn official_posts_reject_enemy_dead_and_unavailable_officers() {
    let mut game = sample_game();
    assert!(appoint_official_post(&mut game, "liu_bei", "cao_cao", "taifu").is_err());

    game.officers.get_mut("zhao_yun").unwrap().status = OfficerStatus::Dead;
    assert!(appoint_official_post(&mut game, "liu_bei", "zhao_yun", "taifu").is_err());

    game.officers.get_mut("jian_yong").unwrap().status = OfficerStatus::Unavailable;
    assert!(appoint_official_post(&mut game, "liu_bei", "jian_yong", "taifu").is_err());
}

#[test]
fn dismiss_official_post_restores_base_salary() {
    let mut game = sample_game();
    appoint_official_post(&mut game, "liu_bei", "liu_bei", "taifu").unwrap();
    assert!(game.officers["liu_bei"].office_id.is_some());

    dismiss_official_post(&mut game, "liu_bei", "liu_bei").unwrap();

    let officer = &game.officers["liu_bei"];
    assert_eq!(officer.office_id, None);
    assert_eq!(
        officer_monthly_salary(officer),
        officer_base_monthly_salary(officer)
    );
}

#[test]
fn appointing_official_post_increases_loyalty_by_rank() {
    let mut game = sample_game();
    game.officers.get_mut("jian_yong").unwrap().loyalty = 70;

    appoint_official_post(&mut game, "liu_bei", "jian_yong", "taifu").unwrap();

    assert_eq!(game.officers["jian_yong"].loyalty, 80);
}

#[test]
fn promotion_and_demotion_adjust_loyalty() {
    let mut game = sample_game();
    game.officers.get_mut("jian_yong").unwrap().loyalty = 70;

    appoint_official_post(&mut game, "liu_bei", "jian_yong", "zhubu").unwrap();
    let after_first_post = game.officers["jian_yong"].loyalty;
    appoint_official_post(&mut game, "liu_bei", "jian_yong", "taifu").unwrap();
    let after_promotion = game.officers["jian_yong"].loyalty;
    appoint_official_post(&mut game, "liu_bei", "jian_yong", "zhubu").unwrap();

    assert_eq!(after_first_post, 72);
    assert!(after_promotion > after_first_post);
    assert!(game.officers["jian_yong"].loyalty < after_promotion);
}

#[test]
fn dismissal_decreases_loyalty_by_rank_bonus() {
    let mut game = sample_game();
    game.officers.get_mut("jian_yong").unwrap().loyalty = 70;
    appoint_official_post(&mut game, "liu_bei", "jian_yong", "taifu").unwrap();
    let after_appointment = game.officers["jian_yong"].loyalty;

    dismiss_official_post(&mut game, "liu_bei", "jian_yong").unwrap();

    assert_eq!(after_appointment, 80);
    assert_eq!(game.officers["jian_yong"].loyalty, 70);
}

#[test]
fn recruit_consumes_resources_and_adds_troops() {
    let mut game = sample_game();
    let before_troops = game.cities["xiapi"].troops;
    let before_gold = game.cities["xiapi"].gold;
    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            CommandKind::Recruit {
                kind: TroopKind::Infantry,
                amount: 500,
            },
        ),
    )
    .unwrap();

    let commands = game.pending_commands.clone();
    let report = resolve_command_batch(&mut game, commands);
    let messages = report_messages(&report);

    assert!(game.cities["xiapi"].troops.total() > before_troops.total());
    assert!(game.cities["xiapi"].gold < before_gold);
    assert!(messages.contains("征募 步兵 500"));
    assert!(!messages.contains("Infantry"));
    assert_eq!(
        command(
            "xiapi",
            "zhang_fei",
            CommandKind::Recruit {
                kind: TroopKind::Infantry,
                amount: 800,
            },
        )
        .summary(),
        "征兵 步兵 800"
    );
}

fn add_wild_officer(game: &mut GameState, officer_id: &str, city_id: &str, charm: u8) {
    let mut officer = game.officers["jian_yong"].clone();
    officer.id = officer_id.to_string();
    officer.name = "在野士人".to_string();
    officer.faction_id = WILD_FACTION_ID.to_string();
    officer.city_id = Some(city_id.to_string());
    officer.status = OfficerStatus::Wild;
    officer.birth_year = game.year - 30;
    officer.stats.charm = charm;
    officer.loyalty = 75;
    officer.office_id = None;
    game.officers.insert(officer.id.clone(), officer);
}

#[test]
fn wild_officer_cannot_execute_city_command_but_can_be_recruited() {
    let mut game = sample_game();
    add_wild_officer(&mut game, "wild_xun", "pingyuan", 60);

    let command_error =
        validate_command_for_state(&game, &command("pingyuan", "wild_xun", CommandKind::Train))
            .unwrap_err();
    assert_eq!(command_error.to_string(), "在野士人 不是己方武将");

    start_officer_recruitment(&mut game, "liu_bei", "pingyuan", "liu_bei", "wild_xun").unwrap();

    assert_eq!(game.officer_recruitments.len(), 1);
    assert_eq!(game.officer_recruitments[0].target_officer_id, "wild_xun");
}

#[test]
fn officer_recruitment_locks_recruiter_but_not_city_command_slot() {
    let mut game = sample_game();
    add_wild_officer(&mut game, "wild_xun", "pingyuan", 60);
    start_officer_recruitment(&mut game, "liu_bei", "pingyuan", "liu_bei", "wild_xun").unwrap();

    let same_officer_error = queue_player_command(
        &mut game,
        command("pingyuan", "liu_bei", CommandKind::Train),
    )
    .unwrap_err();
    assert_eq!(same_officer_error.to_string(), "武将 liu_bei 本月已经行动");

    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "guan_yu",
            CommandKind::Develop {
                focus: DevelopmentFocus::Agriculture,
            },
        ),
    )
    .unwrap();

    assert_eq!(game.pending_commands.len(), 1);
}

#[test]
fn officer_recruitment_progresses_across_months_and_can_succeed() {
    let mut game = sample_game();
    add_wild_officer(&mut game, "wild_xun", "pingyuan", 20);
    game.officers.get_mut("liu_bei").unwrap().stats.charm = 100;
    game.officers.get_mut("liu_bei").unwrap().stats.politics = 100;
    start_officer_recruitment(&mut game, "liu_bei", "pingyuan", "liu_bei", "wild_xun").unwrap();

    for _ in 0..6 {
        if game.officer_recruitments.is_empty() {
            break;
        }
        resolve_command_batch(&mut game, Vec::new());
    }

    assert!(game.officer_recruitments.is_empty());
    let officer = &game.officers["wild_xun"];
    assert_eq!(officer.status, OfficerStatus::Active);
    assert_eq!(officer.faction_id, "liu_bei");
    assert_eq!(officer.city_id.as_deref(), Some("pingyuan"));
    assert!((70..=95).contains(&officer.loyalty));
}

#[test]
fn officer_recruitment_can_end_with_refusal() {
    let mut game = sample_game();
    game.scenario_id = "refusal-seed".to_string();
    add_wild_officer(&mut game, "wild_xun", "pingyuan", 100);
    game.officers.get_mut("liu_bei").unwrap().stats.charm = 1;
    game.officers.get_mut("liu_bei").unwrap().stats.politics = 1;
    start_officer_recruitment(&mut game, "liu_bei", "pingyuan", "liu_bei", "wild_xun").unwrap();

    for _ in 0..12 {
        if game.officer_recruitments.is_empty() {
            break;
        }
        resolve_command_batch(&mut game, Vec::new());
    }

    assert!(game.officer_recruitments.is_empty());
    let officer = &game.officers["wild_xun"];
    assert_eq!(officer.status, OfficerStatus::Wild);
    assert_eq!(officer.faction_id, WILD_FACTION_ID);
}

#[test]
fn wild_officers_move_between_adjacent_cities_but_recruitment_target_stays_put() {
    let mut game = sample_game();
    game.scenario_id = "wild-move-seed".to_string();
    add_wild_officer(&mut game, "wild_mover", "pingyuan", 60);
    add_wild_officer(&mut game, "wild_target", "pingyuan", 60);
    start_officer_recruitment(&mut game, "liu_bei", "pingyuan", "liu_bei", "wild_target").unwrap();
    let target_before = game.officers["wild_target"].city_id.clone();

    for _ in 0..8 {
        resolve_command_batch(&mut game, Vec::new());
        if game.officers["wild_mover"].city_id.as_deref() != Some("pingyuan") {
            break;
        }
    }

    let moved_to = game.officers["wild_mover"].city_id.as_deref().unwrap();
    assert!(game.are_adjacent("pingyuan", moved_to));
    assert_eq!(game.officers["wild_target"].city_id, target_before);
}

#[test]
fn train_increases_training() {
    let mut game = sample_game();
    let before = game.cities["xiapi"].training;
    queue_player_command(&mut game, command("xiapi", "zhang_fei", CommandKind::Train)).unwrap();

    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);

    assert!(game.cities["xiapi"].training > before);
}

#[test]
fn appoint_governor_updates_city() {
    let mut game = sample_game();
    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::AppointGovernor {
                target_officer_id: "zhao_yun".to_string(),
            },
        ),
    )
    .unwrap();

    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);

    assert_eq!(
        game.cities["pingyuan"].governor_id.as_deref(),
        Some("zhao_yun")
    );
}

#[test]
fn transfer_moves_troops_between_adjacent_owned_cities() {
    let mut game = sample_game();
    game.cities.get_mut("pingyuan").unwrap().facilities.clear();
    game.cities.get_mut("xiapi").unwrap().facilities.clear();
    let before_source = game.cities["pingyuan"].troops;
    let before_target = game.cities["xiapi"].troops;
    let travel_months = game.travel_months_between("pingyuan", "xiapi").unwrap();
    queue_player_command(
        &mut game,
        command(
            "pingyuan",
            "liu_bei",
            CommandKind::Transfer {
                stock: StockCargo::default(),
                target_city_id: "xiapi".to_string(),
                troops: infantry(700),
                officer_ids: Vec::new(),
                resources: ResourceBundle::default(),
            },
        ),
    )
    .unwrap();

    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);

    let mut expected_source = before_source;
    expected_source.saturating_sub_pool(infantry(700));
    assert_eq!(game.cities["pingyuan"].troops, expected_source);
    assert_eq!(game.cities["xiapi"].troops, before_target);
    assert_eq!(game.officers["liu_bei"].city_id, None);
    assert_eq!(game.army_movements.len(), 1);

    for _ in 0..travel_months {
        resolve_command_batch(&mut game, Vec::new());
    }

    let mut expected_target = before_target;
    expected_target.add_pool(infantry(700));
    assert_eq!(game.cities["xiapi"].troops, expected_target);
    assert_eq!(game.officers["liu_bei"].city_id.as_deref(), Some("xiapi"));
    assert!(game.army_movements.is_empty());
}

#[test]
fn pending_expedition_reserves_deputy_officers() {
    let mut game = sample_game();
    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            CommandKind::Expedition {
                target_city_id: "xuchang".to_string(),
                assignments: vec![
                    ExpeditionAssignment::commander(
                        "zhang_fei".to_string(),
                        TroopKind::Infantry,
                        1_000,
                    ),
                    ExpeditionAssignment::deputy("chen_dao".to_string(), TroopKind::Archers, 800),
                ],
                food_supply: 200,
            },
        ),
    )
    .unwrap();

    let pending_officers = game.pending_officer_ids();
    assert!(pending_officers.contains("zhang_fei"));
    assert!(pending_officers.contains("chen_dao"));
}

#[test]
fn withdrawing_one_city_order_releases_only_its_reservations() {
    let mut game = sample_game();
    let remaining_order = command(
        "pingyuan",
        "liu_bei",
        CommandKind::Develop {
            focus: DevelopmentFocus::Agriculture,
        },
    );
    let expedition = command(
        "xiapi",
        "zhang_fei",
        CommandKind::Expedition {
            target_city_id: "xuchang".into(),
            assignments: vec![
                ExpeditionAssignment::commander("zhang_fei".into(), TroopKind::Infantry, 1_000),
                ExpeditionAssignment::deputy("chen_dao".into(), TroopKind::Archers, 800),
            ],
            food_supply: 200,
        },
    );
    let xiapi_before = available_city_resources(&game, "xiapi").unwrap();
    queue_player_command(&mut game, remaining_order.clone()).unwrap();
    queue_player_command(&mut game, expedition.clone()).unwrap();
    let pingyuan_available = available_city_resources(&game, "pingyuan").unwrap();
    assert_eq!(
        available_city_resources(&game, "xiapi").unwrap().food,
        xiapi_before.food - 200
    );
    assert!(game.pending_officer_ids().contains("chen_dao"));

    assert_eq!(
        withdraw_player_command(&mut game, "xiapi"),
        Some(expedition.clone())
    );
    assert_eq!(game.pending_commands.as_slice(), &[remaining_order]);
    assert_eq!(
        available_city_resources(&game, "xiapi").unwrap(),
        xiapi_before
    );
    assert_eq!(
        available_city_resources(&game, "pingyuan").unwrap(),
        pingyuan_available
    );
    assert_eq!(
        game.pending_officer_ids(),
        ["liu_bei"].into_iter().collect()
    );
    assert!(withdraw_player_command(&mut game, "xiapi").is_none());
    queue_player_command(&mut game, expedition).unwrap();
}

#[test]
fn withdrawing_an_order_requires_a_running_game_and_the_player_issuer() {
    let mut game = sample_game();
    let mut foreign_order = command("xuchang", "cao_cao", CommandKind::Train);
    foreign_order.issuer_faction_id = "cao_cao".into();
    game.pending_commands.push(foreign_order.clone());
    assert!(withdraw_player_command(&mut game, "xuchang").is_none());
    game.pending_commands.clear();

    let order = command("pingyuan", "liu_bei", CommandKind::Train);
    queue_player_command(&mut game, order.clone()).unwrap();
    game.status = GameStatus::Victory {
        reason: String::new(),
    };
    assert!(withdraw_player_command(&mut game, "pingyuan").is_none());
    assert_eq!(game.pending_commands, vec![order]);
}

#[test]
fn expedition_food_supply_is_required_and_spent_on_departure() {
    let mut game = sample_game();
    let before_food = game.cities["xiapi"].food;
    let without_supply = validate_command_for_state(
        &game,
        &command(
            "xiapi",
            "zhang_fei",
            CommandKind::Expedition {
                target_city_id: "xuchang".to_string(),
                assignments: vec![ExpeditionAssignment::commander(
                    "zhang_fei".to_string(),
                    TroopKind::Infantry,
                    500,
                )],
                food_supply: 0,
            },
        ),
    );
    assert!(without_supply.is_err());

    let too_much_supply = validate_command_for_state(
        &game,
        &command(
            "xiapi",
            "zhang_fei",
            CommandKind::Expedition {
                target_city_id: "xuchang".to_string(),
                assignments: vec![ExpeditionAssignment::commander(
                    "zhang_fei".to_string(),
                    TroopKind::Infantry,
                    500,
                )],
                food_supply: before_food as u32 + 1,
            },
        ),
    );
    assert!(too_much_supply.is_err());

    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            CommandKind::Expedition {
                target_city_id: "xuchang".to_string(),
                assignments: vec![ExpeditionAssignment::commander(
                    "zhang_fei".to_string(),
                    TroopKind::Infantry,
                    500,
                )],
                food_supply: 500,
            },
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);

    assert!(game.cities["xiapi"].food < before_food);
    assert_eq!(game.army_movements[0].food_supply, 500);
}

#[test]
fn expedition_arrival_starts_siege_without_instant_capture() {
    let mut game = sample_game();
    {
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(12_000, 0, 0);
        source.training = 100;
        source.food = 4_000;
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(4_000, 0, 0);
        target.training = 40;
        target.defense = 40;
        target.governor_id = None;
        target.facilities.clear();
    }
    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 3_000),
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    resolve_until_arrival(&mut game, "xiapi", "xuchang");

    assert_eq!(game.cities["xuchang"].faction_id, "cao_cao");
    assert!(game.army_movements.iter().any(|movement| {
        movement.kind == ArmyMovementKind::Expedition && movement.target_city_id == "xuchang"
    }));
    assert!(game.cities["xuchang"].troops.total() < 4_000);
    assert!(game.cities["xuchang"].wounded_troops.total() > 0);
}

#[test]
fn strong_expedition_can_capture_city() {
    let mut game = sample_game();
    {
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(20_000, 5_000, 5_000);
        source.training = 100;
        source.food = 10_000;
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(4_000, 1_000, 1_000);
        target.training = 35;
        target.defense = 30;
        target.governor_id = None;
        target.facilities.clear();
    }
    appoint_official_post(&mut game, "liu_bei", "zhang_fei", "da_jiangjun").unwrap();
    appoint_official_post(&mut game, "liu_bei", "chen_dao", "taiwei").unwrap();
    let travel_months = game.travel_months_between("xiapi", "xuchang").unwrap();
    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            CommandKind::Expedition {
                target_city_id: "xuchang".to_string(),
                assignments: vec![
                    ExpeditionAssignment::commander(
                        "zhang_fei".to_string(),
                        TroopKind::Infantry,
                        15_000,
                    ),
                    ExpeditionAssignment::deputy("chen_dao".to_string(), TroopKind::Cavalry, 5_000),
                ],
                food_supply: 5_000,
            },
        ),
    )
    .unwrap();

    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);

    assert_eq!(game.cities["xuchang"].faction_id, "cao_cao");
    assert_eq!(game.officers["zhang_fei"].city_id, None);
    assert_eq!(game.army_movements.len(), 1);

    resolve_until_expedition_done(&mut game, "xuchang", travel_months as usize + 120);

    assert_eq!(game.cities["xuchang"].faction_id, "liu_bei");
    assert!(game.cities["xuchang"].wounded_troops.total() > 0);
    assert_eq!(
        game.officers["zhang_fei"].city_id.as_deref(),
        Some("xuchang")
    );
    assert_eq!(
        game.officers["chen_dao"].city_id.as_deref(),
        Some("xuchang")
    );
    assert!(game.army_movements.is_empty());
    assert!(
        game.events
            .iter()
            .any(|event| event.kind == GameEventKind::Battle
                && event.summary.contains("攻下")
                && event.city_id.as_deref() == Some("xuchang"))
    );
    assert!(
        game.events
            .iter()
            .any(|event| event.kind == GameEventKind::CityCaptured
                && event.city_id.as_deref() == Some("xuchang"))
    );
}

#[test]
fn troop_kind_matchups_change_battle_outcome() {
    let mut cavalry_game = sample_game();
    let mut infantry_game = sample_game();
    for game in [&mut cavalry_game, &mut infantry_game] {
        appoint_official_post(game, "liu_bei", "zhang_fei", "da_jiangjun").unwrap();
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(8_000, 8_000, 0);
        source.training = 100;
        source.facilities.clear();
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(0, 0, 8_500);
        target.training = 40;
        target.defense = 20;
        target.order = 60;
        target.governor_id = None;
        target.facilities.clear();
    }

    queue_player_command(
        &mut cavalry_game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Cavalry, 6_000),
        ),
    )
    .unwrap();
    let commands = cavalry_game.pending_commands.clone();
    resolve_command_batch(&mut cavalry_game, commands);
    resolve_until_expedition_done(&mut cavalry_game, "xuchang", 120);

    queue_player_command(
        &mut infantry_game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 6_000),
        ),
    )
    .unwrap();
    let commands = infantry_game.pending_commands.clone();
    resolve_command_batch(&mut infantry_game, commands);
    resolve_until_arrival(&mut infantry_game, "xiapi", "xuchang");
    for _ in 0..8 {
        resolve_command_batch(&mut infantry_game, Vec::new());
    }

    assert_eq!(cavalry_game.cities["xuchang"].faction_id, "liu_bei");
    assert_eq!(infantry_game.cities["xuchang"].faction_id, "cao_cao");
}

#[test]
fn defending_governor_can_prevent_borderline_capture() {
    let mut no_governor_game = sample_game();
    let mut governor_game = sample_game();
    for game in [&mut no_governor_game, &mut governor_game] {
        appoint_official_post(game, "liu_bei", "zhang_fei", "da_jiangjun").unwrap();
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(5_000, 0, 0);
        source.training = 100;
        source.facilities.clear();
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(0, 7_500, 0);
        target.training = 50;
        target.defense = 50;
        target.order = 70;
        target.facilities.clear();
    }
    no_governor_game
        .cities
        .get_mut("xuchang")
        .unwrap()
        .governor_id = None;
    governor_game.cities.get_mut("xuchang").unwrap().governor_id = Some("cao_cao".to_string());
    {
        let governor = governor_game.officers.get_mut("cao_cao").unwrap();
        governor.stats.leadership = 100;
        governor.stats.strength = 100;
    }

    for game in [&mut no_governor_game, &mut governor_game] {
        queue_player_command(
            game,
            command(
                "xiapi",
                "zhang_fei",
                expedition("xuchang", "zhang_fei", TroopKind::Infantry, 3_200),
            ),
        )
        .unwrap();
        let commands = game.pending_commands.clone();
        resolve_command_batch(game, commands);
    }
    resolve_until_expedition_done(&mut no_governor_game, "xuchang", 120);
    resolve_until_arrival(&mut governor_game, "xiapi", "xuchang");
    for _ in 0..8 {
        resolve_command_batch(&mut governor_game, Vec::new());
    }

    assert_eq!(no_governor_game.cities["xuchang"].faction_id, "liu_bei");
    assert_eq!(governor_game.cities["xuchang"].faction_id, "cao_cao");
}

#[test]
fn faction_destroyed_event_is_recorded_once() {
    let mut game = sample_game();
    for city in game
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "cao_cao" && city.id != "xuchang")
    {
        city.faction_id = "liu_bei".to_string();
    }
    {
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(20_000, 5_000, 5_000);
        source.training = 100;
        source.facilities.clear();
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(100, 0, 0);
        target.training = 1;
        target.defense = 1;
        target.facilities.clear();
    }
    appoint_official_post(&mut game, "liu_bei", "zhang_fei", "da_jiangjun").unwrap();
    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 8_000),
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    resolve_until_expedition_done(&mut game, "xuchang", 120);
    resolve_command_batch(&mut game, Vec::new());

    let destroyed_events = game
        .events
        .iter()
        .filter(|event| {
            event.kind == GameEventKind::FactionDestroyed
                && event.faction_id.as_deref() == Some("cao_cao")
        })
        .count();
    assert_eq!(destroyed_events, 1);
}

#[test]
fn failed_expedition_returns_surviving_troop_pool_and_officers() {
    let mut game = sample_game();
    {
        let source = game.cities.get_mut("xiapi").unwrap();
        source.troops = TroopPool::new(2_000, 0, 0);
        source.training = 40;
        source.facilities.clear();
        let target = game.cities.get_mut("xuchang").unwrap();
        target.troops = TroopPool::new(12_000, 0, 0);
        target.training = 80;
        target.defense = 200;
        target.facilities.clear();
    }
    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            expedition("xuchang", "zhang_fei", TroopKind::Infantry, 1_000),
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    assert_eq!(game.officers["zhang_fei"].city_id, None);

    resolve_until_expedition_done(&mut game, "xuchang", 60);

    assert_eq!(game.cities["xuchang"].faction_id, "cao_cao");
    assert_eq!(game.officers["zhang_fei"].city_id.as_deref(), Some("xiapi"));
    assert!(game.cities["xiapi"].troops.total() > 0);
    assert!(game.cities["xiapi"].troops.infantry > 0);
    assert!(game.cities["xiapi"].wounded_troops.total() > 0);
    assert!(
        game.events
            .iter()
            .any(|event| event.kind == GameEventKind::Battle
                && event.summary.contains("围攻")
                && event.city_id.as_deref() == Some("xuchang"))
    );
}

#[test]
fn adjacent_city_distance_controls_travel_months() {
    let game = sample_game();
    let short_distance = game.road_distance_li("xiapi", "xuchang").unwrap();
    let long_distance = game.road_distance_li("jiangxia", "jianye").unwrap();
    let short_months = game.travel_months_between("xiapi", "xuchang").unwrap();
    let long_months = game.travel_months_between("jiangxia", "jianye").unwrap();

    assert!(short_distance < long_distance);
    assert!(short_months < long_months);
    assert!(game.road_distance_li("pingyuan", "jianye").is_none());
}

#[test]
fn ai_json_provider_rejects_invalid_json_without_commands() {
    let provider = MockAiProvider {
        scripted: BTreeMap::from([("cao_cao".to_string(), "{not json".to_string())]),
    };
    let request = AiDecisionRequest::from_state(&sample_game(), "cao_cao");

    let response = provider.decide(request);

    assert!(response.commands.is_empty());
    assert_eq!(response.diagnostics.len(), 1);
}

#[test]
fn rule_ai_outputs_legal_commands_for_current_state() {
    let game = sample_game();
    let provider = RuleBasedAiProvider;
    let response = provider.decide(AiDecisionRequest::from_state(&game, "cao_cao"));

    assert!(!response.commands.is_empty());
    assert_eq!(
        legal_ai_commands(&game, &response).len(),
        response.commands.len()
    );
}

#[test]
fn save_manager_round_trips_multiple_slots() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    manager.save_slot("slot1", "第一档", &game).unwrap();
    game.year = 201;
    manager.save_slot("slot2", "第二档", &game).unwrap();

    let slots = manager.list_slots().unwrap();
    assert_eq!(slots.len(), 2);

    let loaded = manager.load_slot("slot2").unwrap();
    assert_eq!(loaded.year, 201);

    manager.delete_slot("slot1").unwrap();
    assert_eq!(manager.list_slots().unwrap().len(), 1);
}

#[test]
fn autosave_round_trips_without_occupying_slot_manifest() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    game.year = 201;
    game.month = 5;
    game.turn = 7;

    let meta = manager.save_autosave(&game).unwrap();

    assert_eq!(meta.slot_id, "autosave");
    assert_eq!(meta.year, 201);
    assert_eq!(meta.month, 5);
    assert_eq!(meta.turn, 7);
    assert!(manager.list_slots().unwrap().is_empty());

    let loaded = manager.load_autosave().unwrap();
    assert_eq!(loaded.year, 201);
    assert_eq!(loaded.month, 5);
    assert_eq!(loaded.turn, 7);
}

#[test]
fn autosave_keeps_only_latest_state() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    manager.save_autosave(&game).unwrap();

    game.year = 202;
    game.month = 9;
    game.turn = 12;
    manager.save_autosave(&game).unwrap();

    let meta = manager.autosave_meta().unwrap().unwrap();
    assert_eq!(meta.year, 202);
    assert_eq!(meta.month, 9);
    assert_eq!(meta.turn, 12);

    let loaded = manager.load_autosave().unwrap();
    assert_eq!(loaded.year, 202);
    assert_eq!(loaded.month, 9);
    assert_eq!(loaded.turn, 12);
}

#[test]
fn autosave_delete_removes_autosave_without_touching_slots() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let game = sample_game();
    manager.save_autosave(&game).unwrap();
    manager.save_slot("slot1", "第一档", &game).unwrap();

    manager.delete_autosave().unwrap();

    assert_eq!(manager.autosave_meta().unwrap(), None);
    assert_eq!(manager.list_slots().unwrap().len(), 1);
}

#[test]
fn save_load_preserves_wounded_and_expedition_supply_state() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    queue_player_command(
        &mut game,
        command(
            "xiapi",
            "zhang_fei",
            CommandKind::Expedition {
                target_city_id: "xuchang".to_string(),
                assignments: vec![ExpeditionAssignment::commander(
                    "zhang_fei".to_string(),
                    TroopKind::Infantry,
                    500,
                )],
                food_supply: 150,
            },
        ),
    )
    .unwrap();
    let commands = game.pending_commands.clone();
    resolve_command_batch(&mut game, commands);
    game.cities.get_mut("xiapi").unwrap().wounded_troops = TroopPool::new(300, 20, 10);
    game.army_movements[0].wounded_troops = TroopPool::new(40, 0, 0);
    game.army_movements[0].siege_started_turn = Some(game.turn);

    manager.save_slot("wounded", "伤兵", &game).unwrap();
    let loaded = manager.load_slot("wounded").unwrap();

    assert_eq!(
        loaded.cities["xiapi"].wounded_troops,
        TroopPool::new(300, 20, 10)
    );
    assert_eq!(loaded.army_movements[0].food_supply, 150);
    assert_eq!(
        loaded.army_movements[0].wounded_troops,
        TroopPool::new(40, 0, 0)
    );
    assert_eq!(loaded.army_movements[0].siege_started_turn, Some(game.turn));
}

#[test]
fn save_load_preserves_official_post_assignment() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    appoint_official_post(&mut game, "liu_bei", "guan_yu", "taifu").unwrap();

    manager.save_slot("official_post", "官职", &game).unwrap();
    let loaded = manager.load_slot("official_post").unwrap();

    assert_eq!(
        loaded.officers["guan_yu"].office_id.as_deref(),
        Some("taifu")
    );
}

#[test]
fn invalid_save_can_be_discarded() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let game = sample_game();
    manager.save_slot("slot1", "旧档", &game).unwrap();

    let slot_path = manager.base_dir().join("slots").join("slot1.json");
    let mut save_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&slot_path).unwrap()).unwrap();
    save_json["version"] = serde_json::json!(SAVE_VERSION - 1);
    fs::write(
        &slot_path,
        serde_json::to_string_pretty(&save_json).unwrap(),
    )
    .unwrap();

    assert!(manager.load_slot("slot1").is_err());
    manager.delete_slot("slot1").unwrap();
    assert!(manager.list_slots().unwrap().is_empty());
}

#[test]
fn save_load_preserves_officer_profile_extensions_and_dynamic_loyalty() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    let officer = game.officers.get_mut("liu_bei").unwrap();
    officer.loyalty = 41;
    officer.gender = OfficerGender::Male;
    officer.profile = Some(OfficerProfile {
        id: "liu_bei".to_string(),
        name: "刘备".to_string(),
        courtesy_name: Some("玄德".to_string()),
        native_place: Some("涿郡涿县".to_string()),
        birth_year: Some(161),
        death_year: Some(223),
        birth_year_estimated: false,
        death_year_estimated: false,
        gender: OfficerGender::Male,
        stats: officer.stats,
        tags: vec!["role:ruler".to_string()],
        confidence: SourceConfidence::High,
        biography: String::new(),
        relationships: Vec::new(),
        notes: String::new(),
    });
    let profile = officer.profile.as_mut().unwrap();
    profile.gender = OfficerGender::Male;
    profile.biography = "刘备详细生平摘要".to_string();
    profile.relationships = vec![OfficerRelationship {
        target_id: "guan_yu".to_string(),
        target_name: "关羽".to_string(),
        kind: OfficerRelationshipKind::SwornSibling,
        confidence: SourceConfidence::Medium,
        notes: "桃园结义".to_string(),
        source: "test".to_string(),
    }];

    manager
        .save_slot("profile_fields", "资料字段", &game)
        .unwrap();
    let loaded = manager.load_slot("profile_fields").unwrap();
    let loaded_officer = &loaded.officers["liu_bei"];
    let loaded_profile = loaded_officer.profile.as_ref().unwrap();

    assert_eq!(loaded_officer.loyalty, 41);
    assert_eq!(loaded_officer.gender, OfficerGender::Male);
    assert_eq!(loaded_profile.gender, OfficerGender::Male);
    assert_eq!(loaded_profile.biography, "刘备详细生平摘要");
    assert_eq!(loaded_profile.relationships.len(), 1);
    assert_eq!(
        loaded_profile.relationships[0].kind,
        OfficerRelationshipKind::SwornSibling
    );
}

#[test]
fn save_load_preserves_scenario_briefing() {
    let game = sample_game();
    assert!(!game.scenario_briefing.background_zh.is_empty());
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    manager.save_slot("briefing", "剧本指引", &game).unwrap();

    let loaded = manager.load_slot("briefing").unwrap();

    assert_eq!(loaded.scenario_briefing, game.scenario_briefing);
}

#[test]
fn save_load_preserves_officer_recruitment_state() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    add_wild_officer(&mut game, "wild_xun", "pingyuan", 60);
    start_officer_recruitment(&mut game, "liu_bei", "pingyuan", "liu_bei", "wild_xun").unwrap();

    manager
        .save_slot("officer_recruitment", "登用", &game)
        .unwrap();
    let loaded = manager.load_slot("officer_recruitment").unwrap();

    assert_eq!(loaded.officer_recruitments.len(), 1);
    assert_eq!(loaded.officer_recruitments[0].target_officer_id, "wild_xun");
}

#[test]
fn save_load_preserves_event_state() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.food = 0;
        city.gold = 200;
    }
    force_player_famine_candidate(&mut game);
    resolve_empty_turn_with_history(&mut game, &catalog);
    assert_eq!(pending_event_count(&game), 1);

    manager.save_slot("events", "事件", &game).unwrap();
    let loaded = manager.load_slot("events").unwrap();

    assert_eq!(pending_event_count(&loaded), 1);
    assert_eq!(loaded.events[0].kind, GameEventKind::Famine);
    assert_eq!(loaded.events[0].template_id.as_deref(), Some("famine"));
    assert_eq!(loaded.next_event_sequence, 1);
    assert!(!loaded.dynamic_event_cooldowns.is_empty());
}

#[test]
fn monthly_incident_no_longer_triggers_famine_without_starvation() {
    let mut game = sample_game();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    for _ in 0..8 {
        for city in game.cities.values_mut() {
            if city.faction_id == game.player_faction_id {
                city.food = city.food.max(5_000);
            }
        }
        resolve_empty_turn_with_history(&mut game, &catalog);
        resolve_pending_dynamic_defaults(&mut game);
    }

    assert!(
        !game
            .events
            .iter()
            .any(|event| event.kind == GameEventKind::Famine)
    );
}

#[test]
fn player_dynamic_events_are_throttled_over_two_years() {
    let mut game = sample_game();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    for _ in 0..24 {
        resolve_empty_turn_with_history(&mut game, &catalog);
        resolve_pending_dynamic_defaults(&mut game);
    }

    let player_dynamic_events = game
        .events
        .iter()
        .filter(|event| event.template_id.is_some() && event.scope == GameEventScope::Player)
        .count();
    assert!(
        (2..=6).contains(&player_dynamic_events),
        "unexpected dynamic event count {player_dynamic_events}"
    );
    assert_eq!(pending_event_count(&game), 0);
}

#[test]
fn unresolved_dynamic_event_blocks_new_player_incidents() {
    let mut game = sample_game();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    force_player_famine_candidate(&mut game);

    resolve_empty_turn_with_history(&mut game, &catalog);
    assert_eq!(pending_event_count(&game), 1);
    let event_count = game.events.len();
    game.dynamic_event_cooldowns.clear();

    resolve_empty_turn_with_history(&mut game, &catalog);

    assert_eq!(pending_event_count(&game), 1);
    assert_eq!(game.events.len(), event_count);
}

#[test]
fn dynamic_effects_apply_city_and_diplomacy_changes() {
    let mut game = sample_game();
    let deadline_turn = game.turn + 1;
    let event_id = record_game_event_with_metadata(
        &mut game,
        GameEventDraft {
            kind: GameEventKind::Opportunity,
            severity: GameEventSeverity::Important,
            scope: GameEventScope::Player,
            title: "测试事件".to_string(),
            summary: "测试动态效果".to_string(),
            detail: "测试动态效果".to_string(),
            city_id: Some("pingyuan".to_string()),
            faction_id: Some("liu_bei".to_string()),
            officer_id: None,
            resolution: EventResolution::PendingDecision {
                deadline_turn,
                default_choice_id: "apply".to_string(),
                choices: vec![EventChoice {
                    id: "apply".to_string(),
                    label: "应用".to_string(),
                    description: "应用动态效果".to_string(),
                    outcome_text: String::new(),
                    requirements: EventChoiceRequirements::default(),
                    effects: EventChoiceEffects {
                        dynamic: vec![
                            DynamicEventEffect {
                                kind: DynamicEventEffectKind::CityTraining,
                                amount: 5,
                            },
                            DynamicEventEffect {
                                kind: DynamicEventEffectKind::CityDefense,
                                amount: 12,
                            },
                            DynamicEventEffect {
                                kind: DynamicEventEffectKind::CityTroops,
                                amount: 300,
                            },
                            DynamicEventEffect {
                                kind: DynamicEventEffectKind::CityPopulationPercent,
                                amount: -2,
                            },
                            DynamicEventEffect {
                                kind: DynamicEventEffectKind::DiplomaticScore,
                                amount: 7,
                            },
                        ],
                        ..EventChoiceEffects::default()
                    },
                }],
            },
        },
        Some("test_dynamic".to_string()),
        Some("cao_cao".to_string()),
    );
    let before = game.cities["pingyuan"].clone();
    let before_relation = game
        .relation("liu_bei", "cao_cao")
        .map(|relation| relation.score)
        .unwrap_or_default();

    resolve_event_decision(&mut game, &event_id, "apply").unwrap();

    let city = &game.cities["pingyuan"];
    assert_eq!(city.training, before.training + 5);
    assert_eq!(city.defense, before.defense + 12);
    assert_eq!(city.troops.total(), before.troops.total() + 300);
    assert_eq!(
        city.population,
        before.population - before.population * 2 / 100
    );
    assert_eq!(
        game.relation("liu_bei", "cao_cao").unwrap().score,
        before_relation + 7
    );
}

#[test]
fn save_load_preserves_dynamic_event_metadata_and_cooldowns() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    let deadline_turn = game.turn + 1;
    let event_id = record_game_event_with_metadata(
        &mut game,
        GameEventDraft {
            kind: GameEventKind::Diplomacy,
            severity: GameEventSeverity::Important,
            scope: GameEventScope::Player,
            title: "边境纠纷".to_string(),
            summary: "测试边境纠纷".to_string(),
            detail: "测试边境纠纷".to_string(),
            city_id: Some("pingyuan".to_string()),
            faction_id: Some("liu_bei".to_string()),
            officer_id: None,
            resolution: EventResolution::PendingDecision {
                deadline_turn,
                default_choice_id: "mobilize".to_string(),
                choices: vec![EventChoice {
                    id: "mobilize".to_string(),
                    label: "整兵示威".to_string(),
                    description: "关系 -8。".to_string(),
                    outcome_text: String::new(),
                    requirements: EventChoiceRequirements::default(),
                    effects: EventChoiceEffects {
                        dynamic: vec![DynamicEventEffect {
                            kind: DynamicEventEffectKind::DiplomaticScore,
                            amount: -8,
                        }],
                        ..EventChoiceEffects::default()
                    },
                }],
            },
        },
        Some("border_dispute".to_string()),
        Some("cao_cao".to_string()),
    );
    game.dynamic_event_cooldowns
        .insert("dynamic:player:global".to_string(), game.turn + 4);

    manager
        .save_slot("dynamic_events", "动态事件", &game)
        .unwrap();
    let loaded = manager.load_slot("dynamic_events").unwrap();
    let event = loaded.events.iter().find(|event| event.id == event_id).unwrap();

    assert_eq!(event.template_id.as_deref(), Some("border_dispute"));
    assert_eq!(event.related_faction_id.as_deref(), Some("cao_cao"));
    assert_eq!(
        loaded
            .dynamic_event_cooldowns
            .get("dynamic:player:global")
            .copied(),
        Some(game.turn + 4)
    );
    let EventResolution::PendingDecision { choices, .. } = &event.resolution else {
        panic!("expected pending decision");
    };
    assert_eq!(choices[0].effects.dynamic.len(), 1);
    assert_eq!(
        choices[0].effects.dynamic[0].kind,
        DynamicEventEffectKind::DiplomaticScore
    );
}

#[test]
fn save_load_preserves_technology_state() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    start_research(&mut game, "liu_bei", "militia_drill").unwrap();
    resolve_command_batch(&mut game, Vec::new());

    manager.save_slot("technology", "科技", &game).unwrap();
    let loaded = manager.load_slot("technology").unwrap();
    let state = faction_technology_state(&loaded, "liu_bei").unwrap();

    assert_eq!(state.active.as_deref(), Some("militia_drill"));
    assert!(state.funded.contains("militia_drill"));
    assert_eq!(technology_progress(state, "militia_drill"), 1);
    assert_eq!(loaded.technology_catalog.len(), 28);
}

#[test]
fn technology_completion_records_player_event() {
    let mut game = sample_game();
    start_research(&mut game, "liu_bei", "militia_drill").unwrap();
    resolve_command_batch(&mut game, Vec::new());
    resolve_command_batch(&mut game, Vec::new());

    assert!(
        game.events
            .iter()
            .any(|event| event.kind == GameEventKind::TechnologyCompleted
                && event.summary.contains("乡勇操练"))
    );
}

#[test]
fn famine_relief_spends_gold_and_resolves_event() {
    let mut game = sample_game();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    force_player_famine_candidate(&mut game);
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.food = 2_000;
        city.gold = 200;
        city.population = 1_000_000;
        city.order = 40;
    }
    resolve_empty_turn_with_history(&mut game, &catalog);
    let event_id = event_by_kind(&game, GameEventKind::Famine).id.clone();
    let before_gold = game.cities["pingyuan"].gold;
    let before_order = game.cities["pingyuan"].order;

    resolve_event_decision(&mut game, &event_id, "relief").unwrap();

    assert_eq!(game.cities["pingyuan"].gold, before_gold - 120);
    assert_eq!(game.cities["pingyuan"].order, before_order + 6);
    assert_eq!(pending_event_count(&game), 0);
    assert!(matches!(
        game.events
            .iter()
            .find(|event| event.id == event_id)
            .unwrap()
            .resolution,
        EventResolution::Resolved { .. }
    ));
}

#[test]
fn famine_expiry_applies_default_choice() {
    let mut game = sample_game();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    force_player_famine_candidate(&mut game);
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.food = 150;
        city.gold = 200;
        city.order = 40;
    }
    resolve_empty_turn_with_history(&mut game, &catalog);
    let event_id = event_by_kind(&game, GameEventKind::Famine).id.clone();
    let before_population = game.cities["pingyuan"].population;
    let before_order = game.cities["pingyuan"].order;

    game.turn += 1;
    expire_due_event_decisions(&mut game);

    assert_eq!(
        game.cities["pingyuan"].population,
        before_population - before_population / 100
    );
    assert_eq!(game.cities["pingyuan"].order, before_order - 10);
    assert!(matches!(
        game.events
            .iter()
            .find(|event| event.id == event_id)
            .unwrap()
            .resolution,
        EventResolution::Expired { .. }
    ));
}

#[test]
fn famine_decision_cancels_if_city_is_no_longer_player_owned() {
    let mut game = sample_game();
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    force_player_famine_candidate(&mut game);
    {
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.food = 150;
        city.gold = 200;
    }
    resolve_empty_turn_with_history(&mut game, &catalog);
    let event_id = event_by_kind(&game, GameEventKind::Famine).id.clone();
    game.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".to_string();

    resolve_event_decision(&mut game, &event_id, "relief").unwrap();

    assert!(matches!(
        game.events
            .iter()
            .find(|event| event.id == event_id)
            .unwrap()
            .resolution,
        EventResolution::Cancelled { .. }
    ));
}

#[test]
fn player_can_play_several_months_with_ai() {
    let mut game = sample_game();
    let provider = RuleBasedAiProvider;
    for _ in 0..3 {
        if let Some(city_id) = first_available_player_city(&game) {
            let officer_id = game.officers_in_city(&city_id).first().unwrap().id.clone();
            queue_player_command(
                &mut game,
                command(
                    &city_id,
                    &officer_id,
                    CommandKind::Develop {
                        focus: DevelopmentFocus::Commerce,
                    },
                ),
            )
            .unwrap();
        }
        finish_turn_with_ai(&mut game, &provider);
    }

    assert!(game.turn >= 4);
    assert!(!game.reports.is_empty());
}

#[test]
fn turn_report_includes_monthly_and_state_summaries() {
    let mut game = sample_game();

    let report = resolve_command_batch(&mut game, Vec::new());

    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("本月处理军令 0 条"))
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("月度经济结算"))
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("玩家控制"))
    );
}

#[test]
fn turn_report_sums_city_grain_above_the_per_city_integer_limit() {
    let mut game = sample_game();
    for id in ["pingyuan", "xiapi"] {
        game.cities.get_mut(id).unwrap().food = 1_200_000_000;
    }

    let report = resolve_command_batch(&mut game, Vec::new());
    let grain = game
        .cities_for_faction("liu_bei")
        .iter()
        .map(|city| i64::from(city.food))
        .sum::<i64>();
    assert!(grain > i64::from(i32::MAX));
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("玩家控制")
                && entry.message.contains(&format!("粮 {grain}，")))
    );
}

#[test]
fn owning_all_cities_triggers_victory() {
    let mut game = sample_game();
    for city in game.cities.values_mut() {
        city.faction_id = "liu_bei".to_string();
    }

    resolve_command_batch(&mut game, Vec::new());

    assert!(matches!(game.status, GameStatus::Victory { .. }));
}

#[test]
fn finished_games_do_not_resolve_commands_income_research_or_events_again() {
    struct UnexpectedAi;
    impl AiProvider for UnexpectedAi {
        fn decide(&self, _: AiDecisionRequest) -> AiDecisionResponse {
            panic!("AI must not run after the game ends");
        }
    }

    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for status in [
        GameStatus::Victory {
            reason: "统一天下".to_string(),
        },
        GameStatus::Defeat {
            reason: "失去全部城池".to_string(),
        },
    ] {
        let mut game = sample_game();
        game.status = status;
        game.technologies.clear();
        game.pending_commands
            .push(command("pingyuan", "liu_bei", CommandKind::Train));
        let before = game.clone();
        let commands = game.pending_commands.clone();
        let report = resolve_command_batch(&mut game, commands.clone());
        assert!(report_messages(&report).contains("游戏已经结束"));
        assert_eq!(game, before);
        resolve_command_batch_with_history(&mut game, commands, &catalog);
        assert_eq!(game, before);
        finish_turn_with_ai(&mut game, &UnexpectedAi);
        assert_eq!(game, before);
        finish_turn_with_ai_with_history(&mut game, &UnexpectedAi, &catalog);
        assert_eq!(game, before);
        finish_turn_with_ai_with_generation(&mut game, &UnexpectedAi, &RuleBasedChildGenerator);
        assert_eq!(game, before);
        finish_turn_with_ai_with_history_and_generation(
            &mut game,
            &UnexpectedAi,
            &catalog,
            &RuleBasedChildGenerator,
        );
        assert_eq!(game, before);
    }
}

#[test]
fn minor_officer_matures_at_eighteen_and_can_act() {
    let mut game = sample_game();
    game.year = 217;
    game.month = 12;
    let mut child = game.officers["liu_bei"].clone();
    child.id = "liu_an".to_string();
    child.name = "刘安".to_string();
    child.birth_year = 200;
    child.status = OfficerStatus::Minor;
    child.city_id = Some("pingyuan".to_string());
    game.officers.insert(child.id.clone(), child);

    assert_eq!(
        validate_command_for_state(&game, &command("pingyuan", "liu_an", CommandKind::Train))
            .unwrap_err()
            .to_string(),
        "刘安 当前不可行动"
    );

    resolve_command_batch(&mut game, Vec::new());

    assert_eq!(game.officers["liu_an"].status, OfficerStatus::Active);
    assert_eq!(game.officers["liu_an"].faction_id, "liu_bei");
    assert_eq!(game.officers["liu_an"].city_id.as_deref(), Some("pingyuan"));
    assert!(game.officers["liu_an"].is_adult_at(game.year));
}

#[test]
fn minor_officer_becomes_wild_when_faction_has_no_city_at_adulthood() {
    let mut game = sample_game();
    game.year = 217;
    game.month = 12;
    game.player_faction_id = "cao_cao".to_string();
    for city in game.cities.values_mut() {
        if city.faction_id == "liu_bei" {
            city.faction_id = "cao_cao".to_string();
        }
    }
    let mut child = game.officers["liu_bei"].clone();
    child.id = "liu_an".to_string();
    child.name = "刘安".to_string();
    child.birth_year = 200;
    child.status = OfficerStatus::Minor;
    child.city_id = Some("pingyuan".to_string());
    game.officers.insert(child.id.clone(), child);

    resolve_command_batch(&mut game, Vec::new());

    assert_eq!(game.officers["liu_an"].status, OfficerStatus::Wild);
    assert_eq!(game.officers["liu_an"].faction_id, WILD_FACTION_ID);
    assert_eq!(game.officers["liu_an"].city_id.as_deref(), Some("pingyuan"));
    assert!(game.officers["liu_an"].is_adult_at(game.year));
}

#[test]
fn marriage_allows_multiple_spouses_and_rejects_invalid_pairs() {
    let mut game = sample_game();
    let mut lady_gan = game.officers["liu_bei"].clone();
    lady_gan.id = "lady_gan".to_string();
    lady_gan.name = "甘夫人".to_string();
    lady_gan.birth_year = 178;
    lady_gan.gender = OfficerGender::Female;
    lady_gan.city_id = Some("pingyuan".to_string());
    game.officers.insert(lady_gan.id.clone(), lady_gan);
    let mut lady_mi = game.officers["liu_bei"].clone();
    lady_mi.id = "lady_mi".to_string();
    lady_mi.name = "糜夫人".to_string();
    lady_mi.birth_year = 180;
    lady_mi.gender = OfficerGender::Female;
    lady_mi.city_id = Some("xiapi".to_string());
    game.officers.insert(lady_mi.id.clone(), lady_mi);

    marry_officers(&mut game, "liu_bei", "liu_bei", "lady_gan").unwrap();
    marry_officers(&mut game, "liu_bei", "liu_bei", "lady_mi").unwrap();

    assert_eq!(spouse_ids_for_officer(&game, "liu_bei").len(), 2);
    assert!(marry_officers(&mut game, "liu_bei", "guan_yu", "zhang_fei").is_err());
    assert!(marry_officers(&mut game, "liu_bei", "liu_bei", "lady_gan").is_err());

    game.family_relationships.push(FamilyRelationship {
        parent_id: "liu_bei".to_string(),
        child_id: "lady_mi".to_string(),
    });
    assert!(marry_officers(&mut game, "liu_bei", "liu_bei", "lady_mi").is_err());
}

#[test]
fn divorce_removes_dynamic_marriage_without_removing_children() {
    let mut game = sample_game();
    let mut lady_gan = game.officers["liu_bei"].clone();
    lady_gan.id = "lady_gan_test".to_string();
    lady_gan.name = "甘夫人".to_string();
    lady_gan.birth_year = 178;
    lady_gan.gender = OfficerGender::Female;
    lady_gan.city_id = Some("pingyuan".to_string());
    game.officers.insert(lady_gan.id.clone(), lady_gan);
    marry_officers(&mut game, "liu_bei", "liu_bei", "lady_gan_test").unwrap();
    game.family_relationships.push(FamilyRelationship {
        parent_id: "liu_bei".to_string(),
        child_id: "zhao_yun".to_string(),
    });
    game.family_relationships.push(FamilyRelationship {
        parent_id: "lady_gan_test".to_string(),
        child_id: "zhao_yun".to_string(),
    });

    divorce_officers(&mut game, "liu_bei", "liu_bei", "lady_gan_test").unwrap();

    assert!(game.marriages.is_empty());
    assert!(child_ids_for_parent(&game, "liu_bei").contains(&"zhao_yun".to_string()));
    assert!(child_ids_for_parent(&game, "lady_gan_test").contains(&"zhao_yun".to_string()));
}

#[test]
fn divorce_removes_historical_spouse_relationships_from_profiles() {
    let mut game = sample_game();
    let liu_stats = game.officers["liu_bei"].stats;
    game.officers
        .get_mut("liu_bei")
        .unwrap()
        .profile
        .as_mut()
        .unwrap()
        .relationships
        .push(OfficerRelationship {
            target_id: "lady_static".to_string(),
            target_name: "静夫人".to_string(),
            kind: OfficerRelationshipKind::Spouse,
            confidence: SourceConfidence::High,
            notes: "test".to_string(),
            source: "test".to_string(),
        });
    let mut lady = game.officers["liu_bei"].clone();
    lady.id = "lady_static".to_string();
    lady.name = "静夫人".to_string();
    lady.birth_year = 178;
    lady.gender = OfficerGender::Female;
    lady.profile = Some(OfficerProfile {
        id: "lady_static".to_string(),
        name: "静夫人".to_string(),
        courtesy_name: None,
        native_place: None,
        birth_year: Some(178),
        death_year: None,
        birth_year_estimated: false,
        death_year_estimated: false,
        gender: OfficerGender::Female,
        stats: liu_stats,
        tags: Vec::new(),
        confidence: SourceConfidence::High,
        biography: String::new(),
        relationships: vec![OfficerRelationship {
            target_id: "liu_bei".to_string(),
            target_name: "刘备".to_string(),
            kind: OfficerRelationshipKind::Spouse,
            confidence: SourceConfidence::High,
            notes: "test".to_string(),
            source: "test".to_string(),
        }],
        notes: String::new(),
    });
    game.officers.insert(lady.id.clone(), lady);

    assert!(
        game.officers["liu_bei"]
            .profile
            .as_ref()
            .unwrap()
            .relationships
            .iter()
            .any(|relationship| relationship.target_id == "lady_static"
                && relationship.kind == OfficerRelationshipKind::Spouse)
    );

    divorce_officers(&mut game, "liu_bei", "liu_bei", "lady_static").unwrap();

    assert!(
        !game.officers["liu_bei"]
            .profile
            .as_ref()
            .unwrap()
            .relationships
            .iter()
            .any(|relationship| relationship.target_id == "lady_static"
                && relationship.kind == OfficerRelationshipKind::Spouse)
    );
    assert!(
        !game.officers["lady_static"]
            .profile
            .as_ref()
            .unwrap()
            .relationships
            .iter()
            .any(|relationship| relationship.target_id == "liu_bei"
                && relationship.kind == OfficerRelationshipKind::Spouse)
    );
}

#[test]
fn annual_birth_creates_minor_child_with_parent_relationships() {
    let mut game = sample_game();
    game.year = 200;
    game.month = 1;
    game.last_lifecycle_year = None;
    let mut mother = game.officers["liu_bei"].clone();
    mother.id = "lady_gan".to_string();
    mother.name = "甘夫人".to_string();
    mother.birth_year = 178;
    mother.gender = OfficerGender::Female;
    mother.city_id = Some("pingyuan".to_string());
    game.officers.insert(mother.id.clone(), mother);
    marry_officers(&mut game, "liu_bei", "liu_bei", "lady_gan").unwrap();
    let mut report = TurnReport::new(&game);

    apply_annual_lifecycle_with_config(
        &mut game,
        &mut report,
        &RuleBasedChildGenerator,
        LifecycleConfig {
            birth_chance_percent: 100,
            max_death_chance_percent: 0,
            ..LifecycleConfig::default()
        },
    );

    let mother_children = child_ids_for_parent(&game, "lady_gan");
    let child_id = child_ids_for_parent(&game, "liu_bei")
        .into_iter()
        .find(|id| mother_children.contains(id) && game.officers[id].birth_year == 200)
        .unwrap();
    let child = &game.officers[&child_id];
    assert_eq!(child.status, OfficerStatus::Minor);
    assert!(child.name.starts_with('刘'));
    assert_eq!(child.birth_year, 200);
    assert!(child.stats.leadership >= 1 && child.stats.leadership <= 100);
    assert!(child_ids_for_parent(&game, "liu_bei").contains(&child.id));
    assert!(child_ids_for_parent(&game, "lady_gan").contains(&child.id));
}

#[test]
fn ruler_death_records_succession_decision_and_choice_updates_ruler() {
    let mut game = sample_game();
    game.year = 200;
    set_default_heir(&mut game, "liu_bei", "guan_yu").unwrap();
    let mut report = TurnReport::new(&game);

    mark_officer_dead(&mut game, "liu_bei", &mut report, "测试").unwrap();

    assert_eq!(game.officers["liu_bei"].status, OfficerStatus::Dead);
    assert_eq!(game.factions["liu_bei"].ruler_id, "guan_yu");
    let event = event_by_kind(&game, GameEventKind::Succession);
    let choices = match &event.resolution {
        EventResolution::PendingDecision { choices, .. } => choices,
        _ => panic!("expected succession decision"),
    };
    assert!(choices.iter().any(|choice| choice.id == "zhang_fei"));
    let event_id = event.id.clone();

    resolve_event_decision(&mut game, &event_id, "zhang_fei").unwrap();

    assert_eq!(game.factions["liu_bei"].ruler_id, "zhang_fei");
}

#[test]
fn abdication_updates_ruler_and_keeps_old_ruler_active() {
    let mut game = sample_game();
    let old_city = game.officers["liu_bei"].city_id.clone();

    abdicate_ruler(&mut game, "liu_bei", "guan_yu").unwrap();

    assert_eq!(game.factions["liu_bei"].ruler_id, "guan_yu");
    assert_eq!(game.factions["liu_bei"].heir_id.as_deref(), Some("guan_yu"));
    assert_eq!(game.officers["liu_bei"].status, OfficerStatus::Active);
    assert_eq!(game.officers["liu_bei"].city_id, old_city);
}

#[test]
fn abdication_rejects_invalid_successors() {
    let mut game = sample_game();
    let mut child = game.officers["zhao_yun"].clone();
    child.id = "liu_child".to_string();
    child.name = "刘安".to_string();
    child.birth_year = game.year - 10;
    child.status = OfficerStatus::Active;
    game.officers.insert(child.id.clone(), child);
    game.officers.get_mut("jian_yong").unwrap().status = OfficerStatus::Unavailable;

    assert!(abdicate_ruler(&mut game, "liu_bei", "liu_bei").is_err());
    assert!(abdicate_ruler(&mut game, "liu_bei", "cao_cao").is_err());
    assert!(abdicate_ruler(&mut game, "liu_bei", "liu_child").is_err());
    assert!(abdicate_ruler(&mut game, "liu_bei", "jian_yong").is_err());
}

#[test]
fn save_load_preserves_personnel_state() {
    let temp = tempfile::tempdir().unwrap();
    let manager = SaveManager::new(temp.path());
    let mut game = sample_game();
    game.factions.get_mut("liu_bei").unwrap().heir_id = Some("guan_yu".to_string());
    game.next_generated_officer_sequence = 3;
    game.last_lifecycle_year = Some(201);
    game.marriages.push(Marriage::new(
        "liu_bei".to_string(),
        "lady_gan".to_string(),
        200,
        1,
    ));
    game.family_relationships.push(FamilyRelationship {
        parent_id: "liu_bei".to_string(),
        child_id: "liu_an".to_string(),
    });

    manager.save_slot("personnel", "人事", &game).unwrap();
    let loaded = manager.load_slot("personnel").unwrap();

    assert_eq!(
        loaded.factions["liu_bei"].heir_id.as_deref(),
        Some("guan_yu")
    );
    assert_eq!(loaded.marriages.len(), 1);
    assert_eq!(loaded.family_relationships.len(), 1);
    assert_eq!(loaded.next_generated_officer_sequence, 3);
    assert_eq!(loaded.last_lifecycle_year, Some(201));
}

fn first_available_player_city(game: &GameState) -> Option<String> {
    game.cities
        .values()
        .find(|city| city.faction_id == game.player_faction_id)
        .map(|city| city.id.clone())
}
