use shogun::game::*;

fn shortage_game() -> GameState {
    let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap();
    game.cities
        .retain(|id, _| ["pingyuan", "xiapi", "xuchang"].contains(&id.as_str()));
    game.officers
        .retain(|id, _| ["liu_bei", "guan_yu", "cao_cao"].contains(&id.as_str()));
    game.factions
        .retain(|id, _| ["liu_bei", "cao_cao"].contains(&id.as_str()));
    for city in game.cities.values_mut() {
        city.faction_id = if city.id == "xuchang" {
            "cao_cao"
        } else {
            "liu_bei"
        }
        .into();
        city.population = 100_000;
        city.governor_id = None;
    }
    for officer in game.officers.values_mut() {
        officer.status = OfficerStatus::Active;
        officer.birth_year = 175;
        officer.city_id = Some(
            if officer.id == "cao_cao" {
                "xuchang"
            } else {
                "xiapi"
            }
            .into(),
        );
    }
    game.year = 220;
    game.month = 1;
    game.last_lifecycle_year = None;
    game
}

fn annual(game: &mut GameState) {
    let mut report = TurnReport::new(game);
    apply_annual_lifecycle_with_config(
        game,
        &mut report,
        &RuleBasedChildGenerator,
        LifecycleConfig {
            birth_chance_percent: 0,
            max_death_chance_percent: 0,
            ..Default::default()
        },
    );
}

#[test]
fn annual_recommendations_are_deterministic_fictional_wild_talent_for_both_sides() {
    let mut game = shortage_game();
    let mut duplicate = game.clone();
    annual(&mut game);
    annual(&mut duplicate);
    assert_eq!(game, duplicate);
    let new: Vec<_> = game
        .officers
        .values()
        .filter(|officer| officer.status == OfficerStatus::Wild)
        .collect();
    assert_eq!(new.len(), 2);
    for talent in new {
        assert_eq!(talent.faction_id, WILD_FACTION_ID);
        assert!(talent.is_adult_at(game.year));
        assert!(talent.office_id.is_none() && talent.equipment.is_none());
        let profile = talent.profile.as_ref().unwrap();
        assert_eq!(profile.notes, "本局地方举荐生成的虚构角色，不代表史实。");
        assert!(profile.biography.contains(&talent.name));
        assert!(
            talent
                .stats
                .leadership
                .max(talent.stats.politics)
                .max(talent.stats.intelligence)
                >= 70
        );
    }
    assert!(
        game.events.iter().any(
            |event| event.faction_id.as_deref() == Some("cao_cao") && event.title == "地方举荐"
        )
    );
    assert!(
        game.events.iter().any(
            |event| event.faction_id.as_deref() == Some("liu_bei") && event.title == "地方举荐"
        )
    );
    let after = game.clone();
    annual(&mut game);
    assert_eq!(game, after);
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("talent", "地方人才", &game).unwrap();
    assert_eq!(saves.load_slot("talent").unwrap(), game);
}

#[test]
fn recommendations_respect_faction_staffing_and_do_not_pile_up_unrecruited_candidates() {
    let mut game = shortage_game();
    annual(&mut game);
    let count = game.officers.len();
    for _ in 0..3 {
        game.year += 1;
        annual(&mut game);
    }
    assert!(game.officers.len() <= count + 1); // At most one candidate per owned city.
    let mut staffed = shortage_game();
    for index in 0..5 {
        let mut officer = staffed.officers["liu_bei"].clone();
        officer.id = format!("staff_{index}");
        if index == 0 {
            officer.faction_id = "cao_cao".into();
            officer.city_id = Some("xuchang".into());
        }
        staffed.officers.insert(officer.id.clone(), officer);
    }
    let before = staffed.officers.len();
    annual(&mut staffed);
    assert_eq!(staffed.officers.len(), before);
}

#[test]
fn existing_ai_families_can_have_children_independent_of_player_identity() {
    let mut game = shortage_game();
    let mut mother = game.officers["cao_cao"].clone();
    mother.id = "test_mother".into();
    mother.name = "测试母亲".into();
    mother.gender = OfficerGender::Female;
    mother.birth_year = 190;
    game.officers.insert(mother.id.clone(), mother);
    game.marriages.push(Marriage::new(
        "cao_cao".into(),
        "test_mother".into(),
        215,
        1,
    ));
    let mut report = TurnReport::new(&game);
    apply_annual_lifecycle_with_config(
        &mut game,
        &mut report,
        &RuleBasedChildGenerator,
        LifecycleConfig {
            birth_chance_percent: 100,
            max_death_chance_percent: 0,
            ..Default::default()
        },
    );
    let child = game
        .officers
        .values()
        .find(|officer| officer.status == OfficerStatus::Minor)
        .unwrap();
    assert_eq!(child.faction_id, "cao_cao");
    assert!(child_ids_for_parent(&game, "cao_cao").contains(&child.id));
    assert!(child_ids_for_parent(&game, "test_mother").contains(&child.id));
}

fn army(game: &mut GameState, kind: ArmyMovementKind, deputy_kind: TroopKind, deputy_troops: u32) {
    let wounded_troops = if kind == ArmyMovementKind::Transfer {
        TroopPool::default()
    } else {
        TroopPool::new(100, 20, 30)
    };
    for id in ["guan_yu", "liu_bei"] {
        game.officers.get_mut(id).unwrap().city_id = None;
    }
    let mut troops = TroopPool::new(500, 0, 0);
    troops.add(deputy_kind, deputy_troops);
    game.army_movements.push(ArmyMovement {
        kind,
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "xiapi".into(),
        target_city_id: "xuchang".into(),
        commander_id: "guan_yu".into(),
        officer_ids: vec!["guan_yu".into(), "liu_bei".into()],
        troops,
        wounded_troops,
        stock: Default::default(),
        stock_delivery_waiting: false,
        cargo: ResourceBundle {
            gold: 70,
            food: 80,
            materials: 90,
        },
        food_supply: 700,
        assignments: vec![
            ExpeditionAssignment::commander("guan_yu".into(), TroopKind::Infantry, 500),
            ExpeditionAssignment::deputy("liu_bei".into(), deputy_kind, deputy_troops),
        ],
        training: 70,
        distance_li: 800,
        departure_turn: 0,
        arrival_turn: 3,
        siege_started_turn: None,
    });
}

#[test]
fn extinct_factions_old_ruler_reference_does_not_block_a_serving_officers_death() {
    let mut game = shortage_game();
    let mut extinct = game.factions["cao_cao"].clone();
    extinct.id = "a_extinct".into();
    extinct.ruler_id = "guan_yu".into();
    game.factions.insert(extinct.id.clone(), extinct);
    let mut report = TurnReport::new(&game);
    mark_officer_dead(&mut game, "guan_yu", &mut report, "测试").unwrap();
    assert_eq!(game.officers["guan_yu"].status, OfficerStatus::Dead);
    assert_eq!(game.factions["liu_bei"].ruler_id, "liu_bei");
    assert!(
        game.events
            .iter()
            .all(|event| event.kind != GameEventKind::Succession)
    );
    let after = game.clone();
    mark_officer_dead(&mut game, "guan_yu", &mut report, "再次记录").unwrap();
    assert_eq!(game, after);
}

#[test]
fn actual_ruler_succession_ignores_duplicate_titles_in_extinct_factions() {
    let mut game = shortage_game();
    let mut extinct = game.factions["cao_cao"].clone();
    extinct.id = "a_extinct".into();
    extinct.ruler_id = "liu_bei".into();
    game.factions.insert(extinct.id.clone(), extinct);
    let mut report = TurnReport::new(&game);
    mark_officer_dead(&mut game, "liu_bei", &mut report, "测试").unwrap();
    assert_eq!(game.factions["liu_bei"].ruler_id, "guan_yu");
    assert!(
        game.events
            .iter()
            .any(|event| event.kind == GameEventKind::Succession
                && event.faction_id.as_deref() == Some("liu_bei"))
    );
}

#[test]
fn annual_mortality_applies_to_marching_and_wild_officers_and_hands_over_the_army() {
    let mut game = shortage_game();
    army(
        &mut game,
        ArmyMovementKind::Expedition,
        TroopKind::Infantry,
        500,
    );
    game.officers.get_mut("guan_yu").unwrap().birth_year = 100;
    let mut wild = game.officers["guan_yu"].clone();
    wild.id = "old_wild".into();
    wild.faction_id = WILD_FACTION_ID.into();
    wild.status = OfficerStatus::Wild;
    wild.city_id = Some("pingyuan".into());
    game.officers.insert(wild.id.clone(), wild);
    let before = game.army_movements[0].clone();
    let mut report = TurnReport::new(&game);
    apply_annual_lifecycle_with_config(
        &mut game,
        &mut report,
        &RuleBasedChildGenerator,
        LifecycleConfig {
            birth_chance_percent: 0,
            death_chance_90_plus: 100,
            max_death_chance_percent: 100,
            ..Default::default()
        },
    );
    assert_eq!(game.officers["guan_yu"].status, OfficerStatus::Dead);
    assert_eq!(game.officers["old_wild"].status, OfficerStatus::Dead);
    let after = &game.army_movements[0];
    assert_eq!(after.commander_id, "liu_bei");
    assert_eq!(after.officer_ids, vec!["liu_bei"]);
    assert_eq!(after.troops, before.troops);
    assert_eq!(after.wounded_troops, before.wounded_troops);
    assert_eq!(after.cargo, before.cargo);
    assert_eq!(after.food_supply, before.food_supply);
    assert_eq!(after.arrival_turn, before.arrival_turn);
    assert_eq!(
        after.assignments,
        vec![ExpeditionAssignment::commander(
            "liu_bei".into(),
            TroopKind::Infantry,
            1_000
        )]
    );
    assert!(after.assignments[0].troops <= command_capacity_for_officer(&game.officers["liu_bei"]));
}

#[test]
fn formation_that_cannot_inherit_the_departed_officers_troops_returns_everything_to_camp() {
    for (kind, amount) in [(TroopKind::Cavalry, 500), (TroopKind::Infantry, 3_300)] {
        let mut game = shortage_game();
        game.officers.get_mut("liu_bei").unwrap().office_id = None;
        game.officers.get_mut("liu_bei").unwrap().equipment = None;
        army(&mut game, ArmyMovementKind::Expedition, kind, amount);
        let before = game.cities["xiapi"].clone();
        let movement = game.army_movements[0].clone();
        let mut report = TurnReport::new(&game);
        mark_officer_dead(&mut game, "guan_yu", &mut report, "测试").unwrap();
        assert!(game.army_movements.is_empty());
        let city = &game.cities["xiapi"];
        assert_eq!(
            city.troops.total(),
            before.troops.total() + movement.troops.total()
        );
        assert_eq!(
            city.wounded_troops.total(),
            before.wounded_troops.total() + movement.wounded_troops.total()
        );
        assert_eq!(city.gold, before.gold + 70);
        assert_eq!(city.food, before.food + 80 + 700);
        assert_eq!(city.materials, before.materials + 90);
        assert_eq!(game.officers["guan_yu"].city_id, None);
        assert_eq!(game.officers["liu_bei"].city_id.as_deref(), Some("xiapi"));
    }
}

#[test]
fn transfer_and_retreat_handover_preserve_the_destination_and_never_revive_the_dead() {
    for kind in [ArmyMovementKind::Transfer, ArmyMovementKind::Retreat] {
        let mut game = shortage_game();
        army(&mut game, kind, TroopKind::Cavalry, 500);
        let movement = &mut game.army_movements[0];
        movement.target_city_id = "pingyuan".into();
        let before = movement.clone();
        let mut report = TurnReport::new(&game);
        mark_officer_dead(&mut game, "guan_yu", &mut report, "测试").unwrap();
        let after = &game.army_movements[0];
        assert_eq!(after.commander_id, "liu_bei");
        assert_eq!(after.target_city_id, before.target_city_id);
        assert_eq!(after.arrival_turn, before.arrival_turn);
        assert_eq!(after.troops, before.troops);
        assert_eq!(after.cargo, before.cargo);
        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        saves.save_slot("handover", "交接在途", &game).unwrap();
        game = saves.load_slot("handover").unwrap();
        for _ in 0..4 {
            resolve_command_batch(&mut game, vec![]);
        }
        assert!(game.army_movements.is_empty());
        assert_eq!(game.officers["guan_yu"].status, OfficerStatus::Dead);
        assert_eq!(game.officers["guan_yu"].city_id, None);
        assert_eq!(
            game.officers["liu_bei"].city_id.as_deref(),
            Some("pingyuan")
        );
    }
}

#[test]
fn departed_officers_release_recruitment_and_queued_command_reservations() {
    for target_dies in [true, false] {
        let mut game = shortage_game();
        let mut target = game.officers["guan_yu"].clone();
        target.id = "candidate".into();
        target.status = OfficerStatus::Wild;
        target.faction_id = WILD_FACTION_ID.into();
        game.officers.insert(target.id.clone(), target);
        start_officer_recruitment(&mut game, "liu_bei", "xiapi", "guan_yu", "candidate").unwrap();
        let mut report = TurnReport::new(&game);
        mark_officer_dead(
            &mut game,
            if target_dies { "candidate" } else { "guan_yu" },
            &mut report,
            "测试",
        )
        .unwrap();
        assert!(game.officer_recruitments.is_empty());
        assert!(!game.pending_officer_ids().contains("guan_yu"));
    }
    let mut game = shortage_game();
    queue_player_command(
        &mut game,
        Command {
            issuer_faction_id: "liu_bei".into(),
            city_id: "xiapi".into(),
            officer_id: Some("liu_bei".into()),
            kind: CommandKind::AppointGovernor {
                target_officer_id: "guan_yu".into(),
            },
        },
    )
    .unwrap();
    assert!(game.pending_officer_ids().contains("guan_yu"));
    let mut report = TurnReport::new(&game);
    mark_officer_dead(&mut game, "guan_yu", &mut report, "测试").unwrap();
    assert!(game.pending_commands.is_empty());
    assert!(!game.pending_officer_ids().contains("liu_bei"));
}

#[test]
fn a_historical_appearance_cannot_resurrect_a_person_who_already_died_in_this_campaign() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let events = catalog.life_events_until(400, 12).unwrap();
    let event = events
        .iter()
        .find(|event| event.officer_id == "guan_yu" && event.kind != LifeEventKind::Die)
        .unwrap();
    let mut game = shortage_game();
    game.year = event.year;
    game.month = event.month;
    game.applied_event_ids = events
        .iter()
        .filter(|candidate| candidate.id != event.id)
        .map(|event| event.id.clone())
        .collect();
    let mut report = TurnReport::new(&game);
    mark_officer_dead(&mut game, "guan_yu", &mut report, "测试").unwrap();
    let report = resolve_command_batch_with_history(&mut game, vec![], &catalog);
    assert_eq!(game.officers["guan_yu"].status, OfficerStatus::Dead);
    assert!(game.applied_event_ids.contains(&event.id));
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("后续履历仅作资料记录"))
    );
    let report = resolve_command_batch_with_history(&mut game, vec![], &catalog);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| !entry.message.contains("后续履历仅作资料记录"))
    );
}

#[test]
fn an_army_with_no_surviving_officer_returns_without_reviving_its_commander() {
    let mut game = shortage_game();
    army(
        &mut game,
        ArmyMovementKind::Expedition,
        TroopKind::Infantry,
        500,
    );
    let movement = &mut game.army_movements[0];
    movement.officer_ids.retain(|id| id == "guan_yu");
    movement
        .assignments
        .retain(|assignment| assignment.officer_id == "guan_yu");
    movement.troops = TroopPool::new(500, 0, 0);
    game.officers.get_mut("liu_bei").unwrap().city_id = Some("pingyuan".into());
    let before = game.cities["xiapi"].clone();
    let mut report = TurnReport::new(&game);
    mark_officer_dead(&mut game, "guan_yu", &mut report, "测试").unwrap();
    assert!(game.army_movements.is_empty());
    assert_eq!(
        game.cities["xiapi"].troops.total(),
        before.troops.total() + 500
    );
    assert_eq!(
        game.cities["xiapi"].wounded_troops.total(),
        before.wounded_troops.total() + 150
    );
    assert_eq!(game.cities["xiapi"].food, before.food + 780);
    assert_eq!(game.officers["guan_yu"].city_id, None);
    assert_eq!(game.officers["guan_yu"].status, OfficerStatus::Dead);
}
