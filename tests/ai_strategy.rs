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
        ["liu_bei", "guan_yu", "zhang_fei", "jian_yong", "cao_cao"].contains(&id.as_str())
    });
    for faction in game.factions.values_mut() {
        faction.controlled_by = Controller::Player;
    }
    game.factions.get_mut("liu_bei").unwrap().controlled_by = Controller::RuleAi;
    for city in game.cities.values_mut() {
        city.faction_id = if city.id == "xuchang" {
            "cao_cao"
        } else {
            "liu_bei"
        }
        .into();
        city.gold = 5_000;
        city.food = 50_000;
        city.troops = TroopPool::new(20_000, 0, 0);
        city.training = 80;
        city.order = 80;
        city.facilities.clear();
        city.governor_id = None;
    }
    for officer in game.officers.values_mut() {
        officer.office_id = None;
        officer.status = OfficerStatus::Active;
        officer.city_id = Some(
            if officer.id == "cao_cao" {
                "xuchang"
            } else {
                "xiapi"
            }
            .into(),
        );
        officer.faction_id = if officer.id == "cao_cao" {
            "cao_cao"
        } else {
            "liu_bei"
        }
        .into();
    }
    game.roads = vec![
        Road {
            from: "pingyuan".into(),
            to: "xiapi".into(),
        },
        Road {
            from: "xiapi".into(),
            to: "xuchang".into(),
        },
    ];
    game
}

#[test]
fn ai_sends_one_legal_delivery_to_a_viable_siege_before_starvation() {
    let mut game = game();
    game.diplomacy.clear();
    game.roads.push(Road {
        from: "pingyuan".into(),
        to: "xuchang".into(),
    });
    game.turn = 3;
    game.officers.get_mut("jian_yong").unwrap().city_id = Some("pingyuan".into());
    game.officers.get_mut("guan_yu").unwrap().city_id = None;
    game.cities.get_mut("xuchang").unwrap().troops = TroopPool::from_total(2_000);
    let troops = TroopPool::from_total(4_000);
    game.army_movements.push(ArmyMovement {
        kind: ArmyMovementKind::Expedition,
        issuer_faction_id: "liu_bei".into(),
        source_city_id: "xiapi".into(),
        target_city_id: "xuchang".into(),
        commander_id: "guan_yu".into(),
        officer_ids: vec!["guan_yu".into()],
        troops,
        cargo: ResourceBundle::default(),
        stock: StockCargo::default(),
        stock_delivery_waiting: false,
        food_supply: 0,
        wounded_troops: TroopPool::default(),
        assignments: vec![ExpeditionAssignment::commander(
            "guan_yu".into(),
            TroopKind::Infantry,
            troops.total(),
        )],
        siege_started_turn: Some(2),
        training: 80,
        distance_li: 300,
        departure_turn: 1,
        arrival_turn: 2,
    });

    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let deliveries: Vec<_> = response
        .commands
        .iter()
        .filter(|command| matches!(&command.kind, CommandKind::ResupplyExpedition { .. }))
        .collect();
    assert_eq!(deliveries.len(), 1);
    let delivery = deliveries[0];
    let forecast = expedition_resupply_forecast(&game, delivery).unwrap();
    assert_eq!(forecast.food_after, forecast.monthly_food * 3);
    validate_command_for_state(&game, delivery).unwrap();

    let starving = game.clone();
    let report = finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("送达"))
    );
    assert!(
        game.army_movements
            .iter()
            .any(|army| army.commander_id == "guan_yu")
            || game.cities["xuchang"].faction_id == "liu_bei"
    );

    let mut undersupplied = starving;
    for id in ["pingyuan", "xiapi"] {
        undersupplied.cities.get_mut(id).unwrap().food = 800;
    }
    let response =
        RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&undersupplied, "liu_bei"));
    assert!(
        response
            .commands
            .iter()
            .all(|command| !matches!(command.kind, CommandKind::ResupplyExpedition { .. }))
    );
}

#[test]
fn ai_appoints_distinct_frontline_commanders_through_the_existing_personnel_rules() {
    let mut game = game();
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(!response.official_appointments.is_empty());
    let mut offices = BTreeSet::new();
    let mut officers = BTreeSet::new();
    for plan in &response.official_appointments {
        assert!(offices.insert(&plan.office_id));
        assert!(officers.insert(&plan.officer_id));
        assert_eq!(game.officers[&plan.officer_id].faction_id, "liu_bei");
        assert!(game.officers[&plan.officer_id].effective_stats().leadership >= 60);
    }
    let before = game.clone();
    let report = finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    for plan in &response.official_appointments {
        let officer = &game.officers[&plan.officer_id];
        assert_eq!(officer.office_id.as_deref(), Some(plan.office_id.as_str()));
        assert!(
            command_capacity_for_officer(officer)
                > command_capacity_for_officer(&before.officers[&plan.officer_id])
        );
        assert!(
            officer_monthly_salary(officer)
                > officer_monthly_salary(&before.officers[&plan.officer_id])
        );
    }
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("获任"))
    );
    assert_eq!(game.reports.last(), Some(&report));
    assert!(
        RuleBasedAiProvider
            .decide(AiDecisionRequest::from_state(&game, "liu_bei"))
            .official_appointments
            .is_empty()
    );
}

#[test]
fn ai_keeps_existing_officeholders_and_avoids_unaffordable_appointments() {
    let mut game = game();
    appoint_official_post(&mut game, "liu_bei", "guan_yu", "da_jiangjun").unwrap();
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        response
            .official_appointments
            .iter()
            .all(|plan| plan.office_id != "da_jiangjun" && plan.officer_id != "guan_yu")
    );
    for city in game.cities.values_mut() {
        city.gold = 300;
    }
    assert!(
        RuleBasedAiProvider
            .decide(AiDecisionRequest::from_state(&game, "liu_bei"))
            .official_appointments
            .is_empty()
    );
}

#[test]
fn invalid_ai_personnel_requests_are_rejected_and_recorded_in_the_saved_report() {
    let mut game = game();
    let mut provider = MockAiProvider::default();
    provider.scripted.insert(
        "liu_bei".into(),
        serde_json::json!({
            "commands": [], "diagnostics": [], "official_appointments": [
                { "officer_id": "cao_cao", "office_id": "da_jiangjun" },
                { "officer_id": "liu_bei", "office_id": "missing_office" }
            ]
        })
        .to_string(),
    );
    let report = finish_turn_with_ai(&mut game, &provider);
    assert_eq!(game.officers["cao_cao"].office_id, None);
    assert_eq!(game.officers["liu_bei"].office_id, None);
    assert_eq!(
        report
            .entries
            .iter()
            .filter(|entry| entry.message.contains("AI 任官被拒绝"))
            .count(),
        2
    );
    assert_eq!(game.reports.last(), Some(&report));
    let old = AiDecisionResponse::from_json_str(r#"{"commands":[],"diagnostics":[]}"#);
    assert!(old.official_appointments.is_empty());
    assert!(old.officer_recruitments.is_empty());
}

#[test]
fn frontier_staffing_sends_a_general_ahead_of_a_civilian_without_moving_the_ruler_or_governor() {
    let mut game = game();
    for officer in game
        .officers
        .values_mut()
        .filter(|officer| officer.faction_id == "liu_bei")
    {
        officer.city_id = Some("pingyuan".into());
    }
    game.cities.get_mut("pingyuan").unwrap().governor_id = Some("zhang_fei".into());
    let general = game.officers.get_mut("guan_yu").unwrap();
    general.stats.leadership = 95;
    general.stats.politics = 40;
    let civilian = game.officers.get_mut("jian_yong").unwrap();
    civilian.stats.leadership = 30;
    civilian.stats.politics = 99;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    let CommandKind::Transfer {
        target_city_id,
        officer_ids,
        ..
    } = &command.kind
    else {
        panic!("expected staffing transfer");
    };
    assert_eq!(target_city_id, "xiapi");
    assert_eq!(command.officer_id.as_deref(), Some("guan_yu"));
    assert!(
        !officer_ids
            .iter()
            .any(|id| id == "liu_bei" || id == "zhang_fei")
    );
    validate_command_for_state(&game, command).unwrap();
}

#[test]
fn ai_gathers_strength_instead_of_sending_a_tiny_force_against_a_fortress() {
    let mut game = game();
    game.cities.get_mut("xiapi").unwrap().troops = TroopPool::new(1_200, 0, 0);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        !response
            .commands
            .iter()
            .any(|command| command.city_id == "xiapi"
                && matches!(command.kind, CommandKind::Expedition { .. }))
    );
    for command in &response.commands {
        validate_command_for_state(&game, command).unwrap();
    }
}

#[test]
fn neighboring_friendly_armies_can_launch_a_coordinated_attack() {
    let mut game = game();
    game.officers.get_mut("liu_bei").unwrap().city_id = Some("pingyuan".into());
    for id in ["pingyuan", "xiapi"] {
        game.cities.get_mut(id).unwrap().troops = TroopPool::new(3_000, 0, 0);
    }
    let target = game.cities.get_mut("xuchang").unwrap();
    target.troops = TroopPool::new(8_000, 0, 0);
    target.defense = 0;
    game.roads.push(Road {
        from: "pingyuan".into(),
        to: "xuchang".into(),
    });
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let attacks: Vec<_> = response.commands.iter().filter(|command| matches!(&command.kind, CommandKind::Expedition { target_city_id, .. } if target_city_id == "xuchang")).collect();
    assert_eq!(attacks.len(), 2);
    for command in attacks {
        validate_command_for_state(&game, command).unwrap();
    }
}

#[test]
fn ai_restores_order_before_peacetime_construction_and_recruitment() {
    let mut game = game();
    game.cities.get_mut("xiapi").unwrap().order = 45;
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "xiapi")
        .unwrap();
    assert!(matches!(
        command.kind,
        CommandKind::Develop {
            focus: DevelopmentFocus::Order
        }
    ));
    validate_command_for_state(&game, command).unwrap();
}

#[test]
fn ai_does_not_keep_drafting_an_oversized_garrison() {
    let mut game = game();
    game.roads.clear();
    let city = game.cities.get_mut("xiapi").unwrap();
    city.population = 10_000;
    city.training = 100;
    city.level = CITY_MAX_LEVEL;
    city.materials = 0;
    for officer in game.officers.values_mut() {
        officer.equipment = Some(EquipmentKind::FineSword);
    }
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert!(
        response
            .commands
            .iter()
            .all(|command| !matches!(command.kind, CommandKind::Recruit { .. }))
    );
    for command in &response.commands {
        validate_command_for_state(&game, command).unwrap();
    }
}

#[test]
fn ai_recruits_wild_talent_without_double_booking_the_recruiter() {
    let mut game = game();
    game.roads.clear();
    let mut target = game.officers["guan_yu"].clone();
    target.id = "local_candidate".into();
    target.status = OfficerStatus::Wild;
    target.faction_id = WILD_FACTION_ID.into();
    target.city_id = Some("pingyuan".into());
    game.officers.insert(target.id.clone(), target);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert_eq!(response.officer_recruitments.len(), 1);
    let plan = &response.officer_recruitments[0];
    assert_eq!(plan.target_officer_id, "local_candidate");
    assert!(
        response
            .commands
            .iter()
            .all(|command| command.officer_id.as_ref() != Some(&plan.recruiter_officer_id))
    );
    let report = finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    assert_eq!(game.officer_recruitments.len(), 1);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| !entry.message.contains("被拒绝"))
    );
    assert!(
        RuleBasedAiProvider
            .decide(AiDecisionRequest::from_state(&game, "liu_bei"))
            .officer_recruitments
            .is_empty()
    );
    game.officer_recruitments[0].progress = 99;
    finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    assert_eq!(
        game.officers["local_candidate"].status,
        OfficerStatus::Active
    );
    assert_eq!(game.officers["local_candidate"].faction_id, "liu_bei");
    assert!(game.officer_recruitments.is_empty());
}

#[test]
fn invalid_ai_recruitment_uses_shared_validation_and_is_reported() {
    let mut game = game();
    let mut provider = MockAiProvider::default();
    provider.scripted.insert("liu_bei".into(), serde_json::json!({
        "commands": [], "diagnostics": [], "officer_recruitments": [{
            "city_id": "xiapi", "recruiter_officer_id": "cao_cao", "target_officer_id": "liu_bei"
        }]
    }).to_string());
    let report = finish_turn_with_ai(&mut game, &provider);
    assert!(game.officer_recruitments.is_empty());
    assert_eq!(game.officers["cao_cao"].faction_id, "cao_cao");
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("AI 登用被拒绝"))
    );
    assert_eq!(game.reports.last(), Some(&report));
}

#[test]
fn rear_governor_can_be_replaced_then_sent_to_the_front() {
    let mut game = game();
    for officer in game
        .officers
        .values_mut()
        .filter(|officer| officer.faction_id == "liu_bei")
    {
        officer.city_id = Some("pingyuan".into());
        officer.stats.leadership = 30;
        officer.stats.politics = 50;
    }
    game.officers.get_mut("guan_yu").unwrap().stats.leadership = 95;
    game.officers.get_mut("jian_yong").unwrap().stats.politics = 90;
    game.cities.get_mut("pingyuan").unwrap().governor_id = Some("guan_yu".into());
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    assert!(
        matches!(&command.kind, CommandKind::AppointGovernor { target_officer_id } if target_officer_id == "jian_yong")
    );
    validate_command_for_state(&game, command).unwrap();
    resolve_command_batch(&mut game, response.commands);
    assert_eq!(
        game.cities["pingyuan"].governor_id.as_deref(),
        Some("jian_yong")
    );
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    assert!(
        matches!(&command.kind, CommandKind::Transfer { target_city_id, .. } if target_city_id == "xiapi")
    );
    assert_eq!(command.officer_id.as_deref(), Some("guan_yu"));
    validate_command_for_state(&game, command).unwrap();
}

#[test]
fn rear_reinforcements_do_not_fuel_an_unbounded_frontline_arms_race() {
    let mut game = game();
    for officer in game
        .officers
        .values_mut()
        .filter(|officer| officer.faction_id == "liu_bei")
    {
        officer.city_id = Some("pingyuan".into());
        officer.equipment = Some(EquipmentKind::FineSword);
    }
    game.cities.get_mut("xiapi").unwrap().troops = TroopPool::new(15_000, 0, 0);
    game.cities.get_mut("xiapi").unwrap().wounded_troops = TroopPool::new(15_000, 0, 0);
    game.cities.get_mut("xuchang").unwrap().troops = TroopPool::new(1_000_000, 0, 0);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    for command in &response.commands {
        if let CommandKind::Transfer { troops, .. } = command.kind {
            assert!(troops.is_empty());
        }
        validate_command_for_state(&game, command).unwrap();
    }
}

#[test]
fn a_faction_with_only_its_ruler_can_recruit_instead_of_running_out_of_actions_forever() {
    let mut game = game();
    game.roads.clear();
    let mut target = game.officers["guan_yu"].clone();
    target.id = "last_candidate".into();
    target.faction_id = WILD_FACTION_ID.into();
    target.status = OfficerStatus::Wild;
    target.city_id = Some("pingyuan".into());
    game.officers
        .retain(|_, officer| officer.faction_id != "liu_bei" || officer.id == "liu_bei");
    game.officers.insert(target.id.clone(), target);
    game.cities.get_mut("xiapi").unwrap().governor_id = Some("liu_bei".into());
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert_eq!(response.officer_recruitments.len(), 1);
    assert_eq!(
        response.officer_recruitments[0].recruiter_officer_id,
        "liu_bei"
    );
    assert!(
        response
            .commands
            .iter()
            .all(|command| command.officer_id.as_deref() != Some("liu_bei"))
    );
    finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    assert_eq!(game.officer_recruitments.len(), 1);
    game.officer_recruitments[0].progress = 99;
    finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    assert_eq!(game.officers["last_candidate"].faction_id, "liu_bei");
    assert_eq!(
        game.officers["last_candidate"].status,
        OfficerStatus::Active
    );
}

#[test]
fn understaffed_factions_can_recruit_when_each_city_has_only_one_officer() {
    let mut game = game();
    let mut target = game.officers["guan_yu"].clone();
    target.id = "recovery_candidate".into();
    target.status = OfficerStatus::Wild;
    target.faction_id = WILD_FACTION_ID.into();
    target.city_id = Some("pingyuan".into());
    game.officers
        .retain(|id, _| ["liu_bei", "jian_yong", "cao_cao"].contains(&id.as_str()));
    game.officers.get_mut("liu_bei").unwrap().city_id = Some("pingyuan".into());
    game.officers.insert(target.id.clone(), target);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    assert_eq!(response.officer_recruitments.len(), 1);
    let plan = &response.officer_recruitments[0];
    assert_eq!(plan.recruiter_officer_id, "liu_bei");
    assert!(
        response
            .commands
            .iter()
            .all(|command| command.officer_id.as_ref() != Some(&plan.recruiter_officer_id))
    );
    let report = finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    assert_eq!(game.officer_recruitments.len(), 1);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| !entry.message.contains("被拒绝"))
    );
}

#[test]
fn ai_restores_a_militarized_city_instead_of_looping_two_month_relief_purchases() {
    let mut game = game();
    game.roads.clear();
    for officer in game.officers.values_mut() {
        officer.stats.charm = 100;
    }
    let city = game.cities.get_mut("xiapi").unwrap();
    city.order = 30;
    city.level = 10;
    city.facilities = vec![
        CityFacility {
            kind: FacilityKind::Barracks,
            level: 5,
        },
        CityFacility {
            kind: FacilityKind::DrillGround,
            level: 5,
        },
    ];
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "xiapi")
        .unwrap();
    assert!(matches!(
        command.kind,
        CommandKind::Develop {
            focus: DevelopmentFocus::Order
        }
    ));
    for _ in 0..12 {
        finish_turn_with_ai(&mut game, &RuleBasedAiProvider);
    }
    assert!(game.cities["xiapi"].order >= 50);
}

#[test]
fn ai_uses_real_command_capacity_when_selecting_an_expedition_commander() {
    let mut game = game();
    for id in ["liu_bei", "zhang_fei", "jian_yong"] {
        game.officers.get_mut(id).unwrap().stats.leadership = 100;
    }
    game.officers.get_mut("guan_yu").unwrap().stats.leadership = 60;
    appoint_official_post(&mut game, "liu_bei", "guan_yu", "da_jiangjun").unwrap();
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "xiapi")
        .unwrap();
    let CommandKind::Expedition { assignments, .. } = &command.kind else {
        panic!("expected an expedition: {command:?}");
    };
    assert_eq!(command.officer_id.as_deref(), Some("guan_yu"));
    assert!(
        assignments
            .iter()
            .map(|assignment| assignment.troops)
            .sum::<u32>()
            > 9_900
    );
    validate_command_for_state(&game, command).unwrap();
}

#[test]
fn two_officer_rear_city_can_release_its_general_after_a_governor_handover() {
    let mut game = game();
    game.officers.remove("zhang_fei");
    for id in ["guan_yu", "jian_yong"] {
        game.officers.get_mut(id).unwrap().city_id = Some("pingyuan".into());
    }
    let general = game.officers.get_mut("guan_yu").unwrap();
    general.stats.leadership = 95;
    general.stats.politics = 40;
    let civilian = game.officers.get_mut("jian_yong").unwrap();
    civilian.stats.leadership = 30;
    civilian.stats.politics = 90;
    game.cities.get_mut("pingyuan").unwrap().governor_id = Some("guan_yu".into());
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    assert!(
        matches!(&command.kind, CommandKind::AppointGovernor { target_officer_id } if target_officer_id == "jian_yong")
    );
    resolve_command_batch(&mut game, response.commands);
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, "liu_bei"));
    let command = response
        .commands
        .iter()
        .find(|command| command.city_id == "pingyuan")
        .unwrap();
    assert!(
        matches!(&command.kind, CommandKind::Transfer { target_city_id, .. } if target_city_id == "xiapi")
    );
    assert_eq!(command.officer_id.as_deref(), Some("guan_yu"));
    validate_command_for_state(&game, command).unwrap();
}
