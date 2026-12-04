use shogun::game::*;

fn game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    for city in game.cities.values_mut() {
        city.facilities.clear();
        city.governor_id = None;
    }
    for officer in game.officers.values_mut() {
        officer.office_id = None;
    }
    let city = game.cities.get_mut("xiapi").unwrap();
    city.population = 100_000;
    city.troops = TroopPool::new(1_000, 0, 0);
    city.wounded_troops = TroopPool::default();
    city.food = 20_000;
    city.order = 45;
    game
}

#[test]
fn automatic_replacements_move_people_from_civilians_to_soldiers() {
    let mut game = game();
    let before = game.cities["xiapi"].clone();
    game.cities
        .get_mut("xiapi")
        .unwrap()
        .facilities
        .push(CityFacility {
            kind: FacilityKind::Barracks,
            level: 1,
        });
    let projection = city_monthly_projection(&game, &game.cities["xiapi"]);
    let mut natural_effects = city_combined_effects(&game, "xiapi");
    let barracks = facility_monthly_effect(FacilityKind::Barracks, 1);
    natural_effects.add(barracks);
    natural_effects.troop_recovery = 0;
    let natural = project_city_monthly_change_with_effects(
        &before,
        projection.officer_salary,
        natural_effects,
    );
    assert!(projection.troop_delta > 0);
    assert_eq!(
        projection.population_delta + projection.troop_delta,
        natural.population_delta
    );
    resolve_command_batch(&mut game, vec![]);
    let after = &game.cities["xiapi"];
    assert_eq!(
        after.population,
        before
            .population
            .saturating_add_signed(projection.population_delta)
    );
    assert_eq!(
        after.troops.total(),
        before.troops.total() + projection.troop_delta as u32
    );
    assert_eq!(
        after.population + after.troops.total(),
        (before.population + before.troops.total()).saturating_add_signed(natural.population_delta)
    );
}

#[test]
fn automatic_replacement_cap_includes_wounded_and_recruit_population_cost() {
    let mut city = game().cities["xiapi"].clone();
    city.population = 10_007;
    city.troops = TroopPool::new(1_000, 0, 0);
    city.wounded_troops = TroopPool::new(1_000, 0, 0);
    assert_eq!(city.sustainable_recruitment_room(), 1);
    let projection = project_city_monthly_change_with_effects(
        &city,
        0,
        CityEconomyEffects {
            troop_recovery: 10_000,
            ..Default::default()
        },
    );
    let population_after = city
        .population
        .saturating_add_signed(projection.population_delta);
    let soldiers_after =
        city.troops.total() + city.wounded_troops.total() + projection.troop_delta as u32;
    assert!(soldiers_after * CIVILIANS_PER_GARRISON_SOLDIER <= population_after);
    assert!(population_after - soldiers_after * CIVILIANS_PER_GARRISON_SOLDIER < 6);
}

#[test]
fn oversized_legacy_garrisons_stop_growing_without_deleting_existing_soldiers() {
    let mut game = game();
    let city = game.cities.get_mut("xiapi").unwrap();
    city.population = 10_000;
    city.troops = TroopPool::new(200_000, 0, 0);
    city.facilities.push(CityFacility {
        kind: FacilityKind::Barracks,
        level: 5,
    });
    let projection = city_monthly_projection(&game, &game.cities["xiapi"]);
    assert_eq!(projection.troop_delta, 0);
    resolve_command_batch(&mut game, vec![]);
    assert_eq!(game.cities["xiapi"].troops.total(), 200_000);
}

#[test]
fn affluent_city_replacements_stop_at_standing_force_limit() {
    let mut city = game().cities["xiapi"].clone();
    city.population = 5_000_000;
    city.level = 10;
    city.troops = TroopPool::new(25_990, 0, 0);
    let projection = project_city_monthly_change_with_effects(
        &city,
        0,
        CityEconomyEffects {
            troop_recovery: 10_000,
            ..Default::default()
        },
    );
    assert_eq!(city.standing_garrison_limit(), 26_000);
    assert_eq!(city.sustainable_recruitment_room(), 10);
    assert_eq!(projection.troop_delta, 10);
    city.wounded_troops = TroopPool::new(10, 0, 0);
    assert_eq!(city.sustainable_recruitment_room(), 0);
}

#[test]
fn siege_forecast_suppresses_recruitment_and_healing_without_charging_civilians() {
    let mut game = game();
    let city = game.cities.get_mut("xiapi").unwrap();
    city.facilities.push(CityFacility {
        kind: FacilityKind::Barracks,
        level: 1,
    });
    city.wounded_troops = TroopPool::new(200, 0, 0);
    let normal = city_monthly_projection(&game, &game.cities["xiapi"]);
    assert!(normal.troop_delta > 0 && normal.wounded_recovery > 0);
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "cao_cao".into(),
        source_city_id: "xuchang".into(),
        target_city_id: "xiapi".into(),
        commander_id: "cao_cao".into(),
        officer_ids: vec!["cao_cao".into()],
        troops: TroopPool::new(1_000, 0, 0),
        wounded_troops: TroopPool::default(),
        cargo: ResourceBundle::default(),
        stock: Default::default(),
        stock_delivery_waiting: false,
        food_supply: 500,
        assignments: vec![],
        training: 60,
        distance_li: 100,
        departure_turn: game.turn,
        arrival_turn: game.turn,
        siege_started_turn: Some(game.turn),
    });
    let siege = city_monthly_projection(&game, &game.cities["xiapi"]);
    assert_eq!(siege.troop_delta, 0);
    assert_eq!(siege.wounded_recovery, 0);
    assert_eq!(
        siege.population_delta,
        normal.population_delta + normal.troop_delta
    );
    game.army_movements[0].arrival_turn += 1;
    assert_eq!(
        city_monthly_projection(&game, &game.cities["xiapi"]),
        normal
    );
}
