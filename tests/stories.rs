use shogun::game::*;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::collections::BTreeSet;
use std::path::Path;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

fn catalog_for(path: &Path, story_id: &str) -> SqliteHistoricalCatalog {
    build_history_database(path).unwrap();
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1).connect_with(
            SqliteConnectOptions::new().filename(path).foreign_keys(true)
        ).await.unwrap();
        sqlx::query("UPDATE dynamic_event_templates SET enabled = (id IN (SELECT template_id FROM event_story_chapters WHERE story_id = ?))")
            .bind(story_id).execute(&pool).await.unwrap();
        pool.close().await;
    });
    SqliteHistoricalCatalog::open(path).unwrap()
}

fn prepared(catalog: &SqliteHistoricalCatalog) -> GameState {
    prepared_at(catalog, "ad220")
}

fn prepared_at(catalog: &SqliteHistoricalCatalog, scenario: &str) -> GameState {
    let mut game = catalog.build_game(scenario, "liu_bei").unwrap();
    let player = game.player_faction_id.clone();
    for city in game.cities.values_mut() {
        city.faction_id = if city.id == "pingyuan" {
            player.clone()
        } else {
            "cao_cao".into()
        };
    }
    let city = game.cities.get_mut("pingyuan").unwrap();
    city.gold = 10_000;
    city.food = 10_000;
    city.materials = 10_000;
    city.training = 40;
    city.order = 50;
    city.governor_id = Some("liu_bei".into());
    for template in catalog
        .dynamic_event_templates()
        .unwrap()
        .into_iter()
        .filter(|template| template.enabled)
    {
        if let Some(subject) = template
            .story
            .as_ref()
            .and_then(|s| s.subject_officer_id.as_ref())
        {
            let officer = game
                .officers
                .get_mut(subject)
                .unwrap_or_else(|| panic!("{scenario} has no story subject {subject}"));
            officer.status = OfficerStatus::Active;
            officer.faction_id = player.clone();
            officer.city_id = Some("pingyuan".into());
        }
    }
    game.turn = 6;
    game.month = 6;
    game
}

fn trigger(game: &mut GameState, catalog: &SqliteHistoricalCatalog) {
    let mut report = TurnReport::new(game);
    trigger_dynamic_incidents(game, catalog, &mut report);
}

fn personal_story_opening(
    catalog: &SqliteHistoricalCatalog,
    scenario: &str,
    faction: &str,
) -> GameState {
    let mut game = catalog.build_game(scenario, faction).unwrap();
    for _ in 0..5 {
        resolve_command_batch_with_history(&mut game, Vec::new(), catalog);
    }
    assert_eq!(game.turn, 6);
    game
}

fn roundtrip(game: &GameState) -> GameState {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("story", "剧情分支", game).unwrap();
    let restored = saves.load_slot("story").unwrap();
    assert_eq!(restored, *game);
    restored
}

fn walk(
    game: GameState,
    catalog: &SqliteHistoricalCatalog,
    visited: &mut BTreeSet<(String, String)>,
) {
    let event = game.events.last().unwrap().clone();
    let story = event.story.as_ref().unwrap();
    let EventResolution::PendingDecision { choices, .. } = &event.resolution else {
        panic!("Expected chapter");
    };
    assert!(event.detail.contains("本局虚构"));
    assert!(!event.detail.contains(['{', '}']));
    for choice in choices {
        visited.insert((event.template_id.clone().unwrap(), choice.id.clone()));
        let mut branch = game.clone();
        resolve_event_decision(&mut branch, &event.id, &choice.id).unwrap();
        assert!(!branch
            .events
            .last()
            .unwrap()
            .outcome_text
            .contains(['{', '}']));
        let complete = branch.clone();
        assert!(resolve_event_decision(&mut branch, &event.id, &choice.id).is_err());
        assert_eq!(branch, complete);
        branch = roundtrip(&branch);
        if let Some(link) = story.chapter.next.get(&choice.id) {
            let due = branch.turn + link.delay_turns;
            assert_eq!(
                story_progress(&branch, branch.events.last().unwrap()),
                Some(StoryProgress::Waiting { due_turn: due })
            );
            branch.turn = due - 1;
            let count = branch.events.len();
            trigger(&mut branch, catalog);
            assert_eq!(branch.events.len(), count);
            branch.turn = due;
            trigger(&mut branch, catalog);
            assert_eq!(branch.events.len(), count + 1);
            assert_eq!(
                branch.events.last().unwrap().template_id.as_deref(),
                Some(link.template_id.as_str())
            );
            assert_eq!(
                branch
                    .events
                    .last()
                    .unwrap()
                    .story
                    .as_ref()
                    .unwrap()
                    .previous_event_id
                    .as_deref(),
                Some(event.id.as_str())
            );
            assert_eq!(
                story_progress(&branch, &branch.events[count - 1]),
                Some(StoryProgress::Continued {
                    event_id: branch.events.last().unwrap().id.clone()
                })
            );
            let pending = branch.clone();
            trigger(&mut branch, catalog);
            assert_eq!(branch.events, pending.events);
            walk(roundtrip(&branch), catalog, visited);
        } else {
            assert_eq!(
                story_progress(&branch, branch.events.last().unwrap()),
                Some(StoryProgress::Finished)
            );
            branch.turn += 24;
            let count = branch.events.len();
            trigger(&mut branch, catalog);
            assert_eq!(branch.events.len(), count, "finished story repeated");
        }
    }
}

#[test]
fn all_story_graphs_and_choices_play_once_and_resume() {
    let seed = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let templates = seed.dynamic_event_templates().unwrap();
    validate_story_catalog(&templates).unwrap();
    let roots: Vec<_> = templates
        .iter()
        .filter_map(|t| {
            t.story
                .as_ref()
                .filter(|s| s.chapter == 1)
                .map(|s| s.story_id.clone())
        })
        .collect();
    assert_eq!(roots.len(), 27);
    let temp = tempfile::tempdir().unwrap();
    let mut visited = BTreeSet::new();
    for id in roots {
        let catalog = catalog_for(&temp.path().join(format!("{id}.sqlite")), &id);
        let game = match id.as_str() {
            "shi_xie_ferry_measures" => personal_story_opening(&catalog, "ad180", "shi_xie"),
            "ma_teng_well_agreement" => personal_story_opening(&catalog, "ad180", "ma_teng"),
            "lu_xun_ferry_register" => personal_story_opening(&catalog, "ad220", "sun_quan"),
            "xun_yu_grain_ledger" => personal_story_opening(&catalog, "ad200", "cao_cao"),
            "wuzhang_grain_routes" => catalog.build_game("ad234", "liu_bei").unwrap(),
            "wuzhang_wu_river" => catalog.build_game("ad234", "sun_quan").unwrap(),
            "wuzhang_wei_beiyuan" => catalog.build_game("ad234", "cao_cao").unwrap(),
            "wuzhang_liaodong_crossing" => catalog.build_game("ad234", "liaodong").unwrap(),
            "runan_refuge" => catalog.build_game("ad180", "yellow_turban").unwrap(),
            "jiangxia_wharf" => catalog.build_game("ad208", "liu_bei").unwrap(),
            "yingchuan_recommendations" => catalog.build_game("ad220", "cao_cao").unwrap(),
            "chenliu_muster" => catalog.build_game("ad190", "cao_cao").unwrap(),
            "xiapi_depot" => catalog.build_game("ad200", "liu_bei").unwrap(),
            "wang_ping_pass_rotation" => personal_story_opening(&catalog, "ad234", "liu_bei"),
            "zhu_ju_pay_register" => {
                let mut game = catalog.build_game("ad234", "sun_quan").unwrap();
                for _ in 0..4 {
                    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
                }
                let city = game.cities.get_mut("jianye").unwrap();
                city.gold = 10_000;
                city.food = 10_000;
                city.materials = 10_000;
                resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
                let event = game.events.last().unwrap();
                assert_eq!(event.officer_id.as_deref(), Some("zhu_ju"));
                assert_eq!(event.city_id.as_deref(), Some("jianye"));
                game
            }
            "puyang_xing_lake_fields" => {
                let mut game = catalog.build_game("ad234", "sun_quan").unwrap();
                game.year = 249;
                game.month = 12;
                assert!(!game.officers.contains_key("puyang_xing"));
                for _ in 0..5 {
                    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
                }
                let event = game.events.last().unwrap();
                assert_eq!(event.officer_id.as_deref(), Some("puyang_xing"));
                assert_eq!(event.city_id.as_deref(), Some("kuaiji"));
                game
            }
            "hua_he_archive" => {
                let mut game = catalog.build_game("ad234", "sun_quan").unwrap();
                game.year = 252;
                game.month = 3;
                assert!(!game.officers.contains_key("hua_he"));
                for _ in 0..4 {
                    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
                }
                // The graph test exercises every choice with a funded treasury.
                let city = game.cities.get_mut("jianye").unwrap();
                city.gold = 10_000;
                city.food = 10_000;
                city.materials = 10_000;
                resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
                let event = game.events.last().unwrap();
                assert_eq!(event.officer_id.as_deref(), Some("hua_he"));
                assert_eq!(event.city_id.as_deref(), Some("jianye"));
                game
            }
            _ => {
                let scenario = if matches!(id.as_str(), "guan_yu_discipline" | "cao_cao_granary") {
                    "ad200"
                } else {
                    "ad220"
                };
                let mut game = prepared_at(&catalog, scenario);
                trigger(&mut game, &catalog);
                game
            }
        };
        assert_eq!(
            game.events
                .last()
                .and_then(|event| event.story.as_ref())
                .map(|story| story.chapter.story_id.as_str()),
            Some(id.as_str())
        );
        walk(roundtrip(&game), &catalog, &mut visited);
    }
    assert_eq!(visited.len(), 200);
}

#[test]
fn xiapi_opening_provides_defense_plans_or_building_materials() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let opening = catalog.build_game("ad200", "liu_bei").unwrap();
    let city_id = "xiapi";
    let initial = &opening.cities[city_id];
    let event = &opening.events[0];
    assert_eq!(event.template_id.as_deref(), Some("xiapi_depot"));
    assert_eq!(event.city_id.as_deref(), Some(city_id));
    assert_eq!(event.officer_id.as_deref(), Some("mi_zhu"));
    assert_eq!(opening.officers["mi_zhu"].city_id.as_deref(), Some(city_id));
    assert!(event.detail.contains("建安元年"));
    assert!(event.detail.contains("卷三十八"));
    for (scenario, faction) in [("ad190", "liu_bei"), ("ad200", "cao_cao")] {
        assert!(
            catalog
                .build_game(scenario, faction)
                .unwrap()
                .events
                .iter()
                .all(|event| event.template_id.as_deref() != Some("xiapi_depot"))
        );
    }

    let order = |officer_id: &str, kind| Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: city_id.into(),
        officer_id: Some(officer_id.into()),
        kind,
    };
    let advance = |game: &mut GameState| {
        finish_turn_with_ai_with_history(game, &RuleBasedAiProvider, &catalog);
    };
    let chapter = |game: &GameState, id: &str| {
        game.events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(id))
            .map(|event| (event.id.clone(), event.turn))
    };

    let mut defense = opening.clone();
    resolve_event_decision(&mut defense, &event.id, "bar_the_gate").unwrap();
    assert_eq!(defense.cities[city_id].materials, initial.materials - 160);
    assert_eq!(defense.cities[city_id].defense, initial.defense + 14);
    assert!(defense.pending_commands.is_empty());
    let mut defense = roundtrip(&defense);
    advance(&mut defense);
    let (id, turn) = chapter(&defense, "xiapi_depot_gate").unwrap();
    assert_eq!(turn, event.turn + 1);
    assert!(chapter(&defense, "xiapi_depot_wheels").is_none());
    let gold = defense.cities[city_id].gold;
    let equipment = EquipmentKind::DefensePlans;
    resolve_event_decision(&mut defense, &id, "draw_plans").unwrap();
    assert_eq!(defense.cities[city_id].gold, gold - 160);
    assert_eq!(defense.equipment_count(city_id, equipment), 1);
    let governor = defense.cities[city_id].governor_id.clone().unwrap();
    queue_player_command(
        &mut defense,
        order(
            &governor,
            CommandKind::Outfit {
                equipment,
                action: EquipmentAction::Equip,
            },
        ),
    )
    .unwrap();
    advance(&mut defense);
    assert_eq!(defense.equipment_count(city_id, equipment), 0);
    assert_eq!(defense.officers[&governor].equipment, Some(equipment));

    let mut market = opening.clone();
    resolve_event_decision(&mut market, &event.id, "repair_carts").unwrap();
    assert_eq!(market.cities[city_id].materials, initial.materials - 100);
    assert_eq!(market.cities[city_id].commerce, initial.commerce + 10);
    advance(&mut market);
    assert!(chapter(&market, "xiapi_depot_wheels").is_none());
    let mut market = roundtrip(&market);
    advance(&mut market);
    let (id, turn) = chapter(&market, "xiapi_depot_wheels").unwrap();
    assert_eq!(turn, event.turn + 2);
    assert!(chapter(&market, "xiapi_depot_gate").is_none());
    let gold = market.cities[city_id].gold;
    let item = ItemKind::ToolCrate;
    resolve_event_decision(&mut market, &id, "pack_tools").unwrap();
    assert_eq!(market.cities[city_id].gold, gold - 80);
    assert_eq!(market.item_count(city_id, item), 1);
    let mut idle = market.clone();
    queue_player_command(
        &mut market,
        order(
            "mi_zhu",
            CommandKind::Provision {
                item,
                action: ItemAction::Use,
            },
        ),
    )
    .unwrap();
    advance(&mut market);
    advance(&mut idle);
    assert_eq!(market.item_count(city_id, item), 0);
    assert_eq!(
        market.cities[city_id].materials,
        idle.cities[city_id].materials + 240
    );
}

#[test]
fn chenliu_opening_turns_muster_choices_into_a_banner_or_reserve_grain() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let opening = catalog.build_game("ad190", "cao_cao").unwrap();
    let city_id = "chenliu";
    let officer_id = "bao_xin";
    let initial = &opening.cities[city_id];
    let event = &opening.events[0];
    assert_eq!(event.template_id.as_deref(), Some("chenliu_muster"));
    assert_eq!(event.city_id.as_deref(), Some(city_id));
    assert_eq!(event.officer_id.as_deref(), Some(officer_id));
    assert_eq!(
        opening.officers[officer_id].city_id.as_deref(),
        Some(city_id)
    );
    assert!(event.detail.contains("鲍信"));
    assert!(event.detail.contains("卷十二"));
    for (scenario, faction) in [("ad190", "yuan_shao"), ("ad200", "cao_cao")] {
        let other = catalog.build_game(scenario, faction).unwrap();
        assert!(
            other
                .events
                .iter()
                .all(|event| event.template_id.as_deref() != Some("chenliu_muster"))
        );
    }

    let order = |kind| Command {
        issuer_faction_id: "cao_cao".into(),
        city_id: city_id.into(),
        officer_id: Some(officer_id.into()),
        kind,
    };
    let advance = |game: &mut GameState| {
        finish_turn_with_ai_with_history(game, &RuleBasedAiProvider, &catalog);
    };

    let mut drill = opening.clone();
    resolve_event_decision(&mut drill, &event.id, "drill").unwrap();
    assert_eq!(drill.cities[city_id].food, initial.food - 240);
    assert_eq!(drill.cities[city_id].training, initial.training + 7);
    let mut drill = roundtrip(&drill);
    advance(&mut drill);
    let chapter = drill
        .events
        .iter()
        .find(|event| event.template_id.as_deref() == Some("chenliu_muster_banner"))
        .unwrap();
    assert_eq!(chapter.turn, event.turn + 1);
    let chapter_id = chapter.id.clone();
    let gold = drill.cities[city_id].gold;
    let equipment = EquipmentKind::CommandBanner;
    resolve_event_decision(&mut drill, &chapter_id, "banner").unwrap();
    assert_eq!(drill.cities[city_id].gold, gold - 160);
    assert_eq!(drill.equipment_count(city_id, equipment), 1);
    let mut idle = drill.clone();
    queue_player_command(
        &mut drill,
        order(CommandKind::Outfit {
            equipment,
            action: EquipmentAction::Equip,
        }),
    )
    .unwrap();
    advance(&mut drill);
    advance(&mut idle);
    assert_eq!(drill.equipment_count(city_id, equipment), 0);
    assert_eq!(drill.officers[officer_id].equipment, Some(equipment));
    assert_eq!(
        command_capacity_for_officer(&drill.officers[officer_id])
            - command_capacity_for_officer(&idle.officers[officer_id]),
        600
    );

    let mut market = opening.clone();
    resolve_event_decision(&mut market, &event.id, "measure").unwrap();
    assert_eq!(market.cities[city_id].gold, initial.gold - 100);
    assert_eq!(market.cities[city_id].commerce, initial.commerce + 8);
    advance(&mut market);
    assert!(
        market
            .events
            .iter()
            .all(|event| event.template_id.as_deref() != Some("chenliu_muster_grain"))
    );
    let mut market = roundtrip(&market);
    advance(&mut market);
    let chapter = market
        .events
        .iter()
        .find(|event| event.template_id.as_deref() == Some("chenliu_muster_grain"))
        .unwrap();
    assert_eq!(chapter.turn, event.turn + 2);
    let chapter_id = chapter.id.clone();
    let gold = market.cities[city_id].gold;
    let item = ItemKind::GrainVoucher;
    resolve_event_decision(&mut market, &chapter_id, "voucher").unwrap();
    assert_eq!(market.cities[city_id].gold, gold - 180);
    assert_eq!(market.item_count(city_id, item), 1);
    let mut idle = market.clone();
    queue_player_command(
        &mut market,
        order(CommandKind::Provision {
            item,
            action: ItemAction::Use,
        }),
    )
    .unwrap();
    advance(&mut market);
    advance(&mut idle);
    assert_eq!(market.item_count(city_id, item), 0);
    assert_eq!(market.cities[city_id].food, idle.cities[city_id].food + 800);
}

#[test]
fn yingchuan_opening_delivers_equippable_jade_or_relief_supplies() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let opening = catalog.build_game("ad220", "cao_cao").unwrap();
    let city_id = "yingchuan";
    let officer_id = "chen_qun";
    let event = &opening.events[0];
    let initial = &opening.cities[city_id];
    assert_eq!(
        event.template_id.as_deref(),
        Some("yingchuan_recommendations")
    );
    assert_eq!(event.city_id.as_deref(), Some(city_id));
    assert_eq!(event.officer_id.as_deref(), Some(officer_id));
    assert!(event.detail.contains("陈群"));
    assert!(event.detail.contains("九品官人法"));
    assert_eq!(
        opening.officers[officer_id].city_id.as_deref(),
        Some(city_id)
    );

    let mut filed = opening.clone();
    resolve_event_decision(&mut filed, &event.id, "file").unwrap();
    assert_eq!(&filed.cities[city_id], initial);
    assert_eq!(
        story_progress(&filed, &filed.events[0]),
        Some(StoryProgress::Finished)
    );

    let order = |kind| Command {
        issuer_faction_id: "cao_cao".into(),
        city_id: city_id.into(),
        officer_id: Some(officer_id.into()),
        kind,
    };

    let mut investigation = opening.clone();
    resolve_event_decision(&mut investigation, &event.id, "investigate").unwrap();
    assert_eq!(investigation.cities[city_id].gold, initial.gold - 90);
    assert_eq!(investigation.cities[city_id].order, initial.order + 4);
    let mut investigation = roundtrip(&investigation);
    finish_turn_with_ai_with_history(&mut investigation, &RuleBasedAiProvider, &catalog);
    let review = investigation.events.last().unwrap();
    assert_eq!(
        review.template_id.as_deref(),
        Some("yingchuan_recommendations_review")
    );
    assert_eq!(review.turn, event.turn + 1);
    let review_id = review.id.clone();
    let gold = investigation.cities[city_id].gold;
    resolve_event_decision(&mut investigation, &review_id, "jade").unwrap();
    assert_eq!(investigation.cities[city_id].gold, gold - 130);
    assert_eq!(
        investigation.equipment_count(city_id, EquipmentKind::EnvoyJade),
        1
    );
    queue_player_command(
        &mut investigation,
        order(CommandKind::Outfit {
            equipment: EquipmentKind::EnvoyJade,
            action: EquipmentAction::Equip,
        }),
    )
    .unwrap();
    finish_turn_with_ai_with_history(&mut investigation, &RuleBasedAiProvider, &catalog);
    assert_eq!(
        investigation.equipment_count(city_id, EquipmentKind::EnvoyJade),
        0
    );
    assert_eq!(
        investigation.officers[officer_id].equipment,
        Some(EquipmentKind::EnvoyJade)
    );

    let mut lodging = opening.clone();
    resolve_event_decision(&mut lodging, &event.id, "open_lodging").unwrap();
    assert_eq!(lodging.cities[city_id].food, initial.food - 240);
    assert_eq!(lodging.cities[city_id].commerce, initial.commerce + 6);
    finish_turn_with_ai_with_history(&mut lodging, &RuleBasedAiProvider, &catalog);
    assert!(lodging.events.iter().all(|event| {
        event.template_id.as_deref() != Some("yingchuan_recommendations_lodging")
    }));
    finish_turn_with_ai_with_history(&mut lodging, &RuleBasedAiProvider, &catalog);
    let reserve = lodging.events.last().unwrap();
    assert_eq!(
        reserve.template_id.as_deref(),
        Some("yingchuan_recommendations_lodging")
    );
    assert_eq!(reserve.turn, event.turn + 2);
    let reserve_id = reserve.id.clone();
    let gold = lodging.cities[city_id].gold;
    resolve_event_decision(&mut lodging, &reserve_id, "store").unwrap();
    assert_eq!(lodging.cities[city_id].gold, gold - 85);
    assert_eq!(lodging.item_count(city_id, ItemKind::ReliefSupplies), 1);
    let mut idle = lodging.clone();
    queue_player_command(
        &mut lodging,
        order(CommandKind::Provision {
            item: ItemKind::ReliefSupplies,
            action: ItemAction::Use,
        }),
    )
    .unwrap();
    finish_turn_with_ai_with_history(&mut lodging, &RuleBasedAiProvider, &catalog);
    finish_turn_with_ai_with_history(&mut idle, &RuleBasedAiProvider, &catalog);
    assert_eq!(lodging.item_count(city_id, ItemKind::ReliefSupplies), 0);
    assert!(lodging.cities[city_id].order > idle.cities[city_id].order);
}

#[test]
fn jiangxia_opening_turns_the_wharf_decision_into_governor_income_or_grain() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let opening = catalog.build_game("ad208", "liu_bei").unwrap();
    let event = &opening.events[0];
    assert_eq!(event.template_id.as_deref(), Some("jiangxia_wharf"));
    assert_eq!(event.officer_id.as_deref(), Some("zhuge_liang"));
    assert_eq!(event.city_id.as_deref(), Some("jiangxia"));
    assert!(catalog
        .build_game("ad208", "sun_quan")
        .unwrap()
        .events
        .iter()
        .all(|event| event.template_id.as_deref() != Some("jiangxia_wharf")));

    let initial = &opening.cities["jiangxia"];
    let mut held = opening.clone();
    resolve_event_decision(&mut held, &event.id, "hold").unwrap();
    assert_eq!(&held.cities["jiangxia"], initial);
    assert_eq!(
        story_progress(&held, &held.events[0]),
        Some(StoryProgress::Finished)
    );

    let mut sold = roundtrip(&opening);
    resolve_event_decision(&mut sold, &event.id, "sell").unwrap();
    assert_eq!(sold.cities["jiangxia"].gold, initial.gold + 240);
    assert_eq!(sold.cities["jiangxia"].food, initial.food - 600);
    let mut sold = roundtrip(&sold);
    finish_turn_with_ai_with_history(&mut sold, &RuleBasedAiProvider, &catalog);
    assert_eq!(sold.turn, 2);
    let accounts = sold.events.last().unwrap();
    assert_eq!(
        accounts.template_id.as_deref(),
        Some("jiangxia_wharf_accounts")
    );
    let accounts_id = accounts.id.clone();
    let gold = sold.cities["jiangxia"].gold;
    resolve_event_decision(&mut sold, &accounts_id, "ledger").unwrap();
    assert_eq!(sold.cities["jiangxia"].gold, gold - 110);
    assert_eq!(
        sold.equipment_count("jiangxia", EquipmentKind::AdministrativeLedger),
        1
    );

    let order = |officer: &str, kind| Command {
        issuer_faction_id: "liu_bei".into(),
        city_id: "jiangxia".into(),
        officer_id: Some(officer.into()),
        kind,
    };
    queue_player_command(
        &mut sold,
        order(
            "liu_bei",
            CommandKind::AppointGovernor {
                target_officer_id: "zhuge_liang".into(),
            },
        ),
    )
    .unwrap();
    finish_turn_with_ai_with_history(&mut sold, &RuleBasedAiProvider, &catalog);
    assert_eq!(
        sold.cities["jiangxia"].governor_id.as_deref(),
        Some("zhuge_liang")
    );
    let base_income = city_combined_effects(&sold, "jiangxia").gold_income;
    queue_player_command(
        &mut sold,
        order(
            "zhuge_liang",
            CommandKind::Outfit {
                equipment: EquipmentKind::AdministrativeLedger,
                action: EquipmentAction::Equip,
            },
        ),
    )
    .unwrap();
    finish_turn_with_ai_with_history(&mut sold, &RuleBasedAiProvider, &catalog);
    assert_eq!(
        sold.equipment_count("jiangxia", EquipmentKind::AdministrativeLedger),
        0
    );
    assert_eq!(
        city_combined_effects(&sold, "jiangxia").gold_income,
        base_income + 16
    );

    let mut repaired = opening.clone();
    resolve_event_decision(&mut repaired, &event.id, "repair").unwrap();
    assert_eq!(repaired.cities["jiangxia"].food, initial.food);
    assert_eq!(
        repaired.cities["jiangxia"].materials,
        initial.materials - 160
    );
    assert_eq!(repaired.cities["jiangxia"].defense, initial.defense + 8);
    finish_turn_with_ai_with_history(&mut repaired, &RuleBasedAiProvider, &catalog);
    assert!(repaired
        .events
        .iter()
        .all(|event| event.template_id.as_deref() != Some("jiangxia_wharf_reserve")));
    finish_turn_with_ai_with_history(&mut repaired, &RuleBasedAiProvider, &catalog);
    assert_eq!(repaired.turn, 3);
    let reserve = repaired.events.last().unwrap();
    assert_eq!(
        reserve.template_id.as_deref(),
        Some("jiangxia_wharf_reserve")
    );
    let reserve_id = reserve.id.clone();
    let materials = repaired.cities["jiangxia"].materials;
    resolve_event_decision(&mut repaired, &reserve_id, "voucher").unwrap();
    assert_eq!(repaired.cities["jiangxia"].materials, materials - 240);
    assert_eq!(repaired.item_count("jiangxia", ItemKind::GrainVoucher), 1);
    let mut idle = repaired.clone();
    queue_player_command(
        &mut repaired,
        order(
            "zhuge_liang",
            CommandKind::Provision {
                item: ItemKind::GrainVoucher,
                action: ItemAction::Use,
            },
        ),
    )
    .unwrap();
    finish_turn_with_ai_with_history(&mut repaired, &RuleBasedAiProvider, &catalog);
    finish_turn_with_ai_with_history(&mut idle, &RuleBasedAiProvider, &catalog);
    assert_eq!(repaired.item_count("jiangxia", ItemKind::GrainVoucher), 0);
    assert_eq!(
        repaired.cities["jiangxia"].food,
        idle.cities["jiangxia"].food + 800
    );
}

#[test]
fn runan_opening_applies_the_selected_policy_and_delivers_supplies_on_schedule() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let opening = catalog.build_game("ad180", "yellow_turban").unwrap();
    let event = &opening.events[0];
    assert_eq!(event.template_id.as_deref(), Some("runan_refuge"));
    assert_eq!(event.officer_id.as_deref(), Some("bo_cai"));
    assert_eq!(event.city_id.as_deref(), Some("runan"));
    let court = catalog.build_game("ad180", "han_court").unwrap();
    assert!(court.events.iter().all(|event| event.story.is_none()));
    let initial_city = &opening.cities["runan"];

    for (choice, delay, next, reward_choice, item) in [
        (
            "settle",
            1,
            "runan_refuge_register",
            "reserve",
            ItemKind::ReliefSupplies,
        ),
        (
            "repair",
            2,
            "runan_gate_watch",
            "manual",
            ItemKind::DrillManual,
        ),
    ] {
        let mut game = opening.clone();
        resolve_event_decision(&mut game, &event.id, choice).unwrap();
        let city = &game.cities["runan"];
        if choice == "settle" {
            assert_eq!(city.food, initial_city.food - 180);
            assert_eq!(city.population, initial_city.population + 240);
            assert_eq!(city.order, initial_city.order + 4);
        } else {
            assert_eq!(city.materials, initial_city.materials - 120);
            assert_eq!(city.defense, initial_city.defense + 8);
            assert_eq!(city.training, initial_city.training + 3);
        }

        game = roundtrip(&game);
        for _ in 1..delay {
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
            assert!(game
                .events
                .iter()
                .all(|event| event.template_id.as_deref() != Some(next)));
        }
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        let followup = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(next))
            .unwrap()
            .id
            .clone();
        let before = game.item_count("runan", item);
        resolve_event_decision(&mut game, &followup, reward_choice).unwrap();
        assert_eq!(game.item_count("runan", item), before + 1);
    }
}

#[test]
fn wang_ping_story_follows_the_shu_opening_and_delivers_usable_rewards() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut seed = catalog.build_game("ad234", "liu_bei").unwrap();
    assert_eq!(
        seed.events[0].template_id.as_deref(),
        Some("wuzhang_grain_routes")
    );
    let story_id = "wang_ping_pass_rotation";
    let opening = (0..48)
        .find_map(|_| {
            if let Some(event) = seed
                .events
                .iter()
                .find(|event| event.template_id.as_deref() == Some(story_id))
            {
                return Some(event.clone());
            }
            let pending: Vec<_> = seed
                .events
                .iter()
                .filter_map(|event| {
                    if let EventResolution::PendingDecision {
                        default_choice_id, ..
                    } = &event.resolution
                    {
                        return Some((event.id.clone(), default_choice_id.clone()));
                    }
                    None
                })
                .collect();
            for (id, choice) in pending {
                resolve_event_decision(&mut seed, &id, &choice).unwrap();
            }
            resolve_command_batch_with_history(&mut seed, Vec::new(), &catalog);
            None
        })
        .expect("王平的个人剧情应在正常战役中出现");
    assert!(seed.turn >= 6);
    assert_eq!(opening.officer_id.as_deref(), Some("wang_ping"));
    assert_eq!(opening.city_id.as_deref(), Some("hanzhong"));

    for (branch, followup, delay, reward, kind) in [
        (
            "muster",
            "wang_ping_watch_muster",
            1,
            "banner",
            CommandKind::Outfit {
                equipment: EquipmentKind::CommandBanner,
                action: EquipmentAction::Equip,
            },
        ),
        (
            "works",
            "wang_ping_pass_works",
            2,
            "tools",
            CommandKind::Provision {
                item: ItemKind::ToolCrate,
                action: ItemAction::Use,
            },
        ),
    ] {
        let mut game = seed.clone();
        resolve_event_decision(&mut game, &opening.id, branch).unwrap();
        game = roundtrip(&game);
        assert_eq!(
            story_progress(
                &game,
                game.events
                    .iter()
                    .find(|event| event.id == opening.id)
                    .unwrap()
            ),
            Some(StoryProgress::Waiting {
                due_turn: game.turn + delay
            })
        );
        for _ in 0..delay {
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        }
        let chapter = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(followup))
            .unwrap()
            .id
            .clone();
        resolve_event_decision(&mut game, &chapter, reward).unwrap();
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "liu_bei".into(),
                city_id: "hanzhong".into(),
                officer_id: Some("wang_ping".into()),
                kind,
            },
        )
        .unwrap();
        let commands = game.pending_commands.clone();
        resolve_command_batch_with_history(&mut game, commands, &catalog);
        if branch == "muster" {
            assert_eq!(
                game.officers["wang_ping"].equipment,
                Some(EquipmentKind::CommandBanner)
            );
        } else {
            assert_eq!(game.item_count("hanzhong", ItemKind::ToolCrate), 0);
        }
    }
}

#[test]
fn wuzhang_liaodong_opening_improves_xiangping_and_delivers_usable_rewards() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let seed = catalog.build_game("ad234", "liaodong").unwrap();
    let city_id = "xiangping";
    let opening = &seed.events[0];
    assert_eq!(
        opening.template_id.as_deref(),
        Some("wuzhang_liaodong_crossing")
    );
    assert_eq!(opening.city_id.as_deref(), Some(city_id));
    assert_eq!(opening.officer_id.as_deref(), Some("gongsun_yuan"));
    assert_eq!(
        seed.cities[city_id].governor_id.as_deref(),
        Some("gongsun_yuan")
    );

    for (branch, followup, reward, delay) in [
        ("market", "wuzhang_liaodong_market_books", "ledger", 1),
        ("gate", "wuzhang_liaodong_gate_inspection", "tools", 2),
    ] {
        let mut game = roundtrip(&seed);
        let before = game.cities[city_id].clone();
        resolve_event_decision(&mut game, &opening.id, branch).unwrap();
        let city = &game.cities[city_id];
        if branch == "market" {
            assert_eq!(city.gold, before.gold - 100);
            assert_eq!(city.commerce, before.commerce + 12);
        } else {
            assert_eq!(city.materials, before.materials - 140);
            assert_eq!(city.defense, before.defense + 10);
        }

        game = roundtrip(&game);
        for elapsed in 1..=delay {
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
            assert_eq!(
                game.events
                    .iter()
                    .any(|event| event.template_id.as_deref() == Some(followup)),
                elapsed == delay
            );
        }
        let chapter = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(followup))
            .unwrap();
        assert_eq!(chapter.city_id.as_deref(), Some(city_id));
        let chapter_id = chapter.id.clone();
        let before = game.cities[city_id].clone();
        resolve_event_decision(&mut game, &chapter_id, reward).unwrap();

        let kind = if branch == "market" {
            assert_eq!(game.cities[city_id].materials, before.materials - 90);
            assert_eq!(
                game.equipment_count(city_id, EquipmentKind::AdministrativeLedger),
                1
            );
            CommandKind::Outfit {
                equipment: EquipmentKind::AdministrativeLedger,
                action: EquipmentAction::Equip,
            }
        } else {
            assert_eq!(game.cities[city_id].gold, before.gold - 75);
            assert_eq!(game.item_count(city_id, ItemKind::ToolCrate), 1);
            CommandKind::Provision {
                item: ItemKind::ToolCrate,
                action: ItemAction::Use,
            }
        };
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "liaodong".into(),
                city_id: city_id.into(),
                officer_id: Some("gongsun_yuan".into()),
                kind,
            },
        )
        .unwrap();
        game = roundtrip(&game);
        let commands = game.pending_commands.clone();
        resolve_command_batch_with_history(&mut game, commands, &catalog);
        if branch == "market" {
            assert_eq!(
                game.officers["gongsun_yuan"].equipment,
                Some(EquipmentKind::AdministrativeLedger)
            );
        } else {
            assert_eq!(game.item_count(city_id, ItemKind::ToolCrate), 0);
        }
        assert_eq!(
            story_progress(
                &game,
                game.events
                    .iter()
                    .find(|event| event.id == chapter_id)
                    .unwrap()
            ),
            Some(StoryProgress::Finished)
        );
    }

    let mut unattended = seed;
    for _ in 0..4 {
        resolve_command_batch_with_history(&mut unattended, Vec::new(), &catalog);
    }
    assert!(
        matches!(&unattended.events[0].resolution, EventResolution::Expired { choice_id, .. } if choice_id == "survey")
    );
    for (scenario, faction) in [
        ("ad220", "liaodong"),
        ("ad234", "cao_cao"),
        ("ad234", "liu_bei"),
        ("ad234", "sun_quan"),
    ] {
        let game = catalog.build_game(scenario, faction).unwrap();
        assert!(game
            .events
            .iter()
            .all(|event| event.template_id.as_deref() != Some("wuzhang_liaodong_crossing")));
    }
}

#[test]
fn wuzhang_opening_grain_choices_supply_the_campaign_after_real_months() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let seed = catalog.build_game("ad234", "liu_bei").unwrap();
    let opening = seed.events.first().unwrap();
    assert_eq!(seed.turn, 1);
    assert_eq!(opening.city_id.as_deref(), Some("hanzhong"));
    assert_eq!(opening.template_id.as_deref(), Some("wuzhang_grain_routes"));
    let opening_id = opening.id.clone();
    for (scenario, faction) in [
        ("ad220", "liu_bei"),
        ("ad234", "cao_cao"),
        ("ad234", "sun_quan"),
        ("ad234", "liaodong"),
    ] {
        let mut game = catalog.build_game(scenario, faction).unwrap();
        assert!(game
            .events
            .iter()
            .all(|event| event.template_id.as_deref() != Some("wuzhang_grain_routes")));
        game.turn = 6;
        trigger(&mut game, &catalog);
        assert!(game
            .events
            .iter()
            .all(|event| event.template_id.as_deref() != Some("wuzhang_grain_routes")));
    }

    for (branch, followup, delay) in [
        ("carts", "wuzhang_cart_test", 1),
        ("seed", "wuzhang_field_register", 2),
    ] {
        let mut game = roundtrip(&seed);
        let before = game.cities["hanzhong"].clone();
        resolve_event_decision(&mut game, &opening_id, branch).unwrap();
        let city = &game.cities["hanzhong"];
        if branch == "carts" {
            assert_eq!(city.materials, before.materials - 180);
            assert_eq!(city.training, before.training + 5);
        } else {
            assert_eq!(city.food, before.food - 200);
            assert_eq!(city.agriculture, before.agriculture + 8);
        }
        game = roundtrip(&game);
        assert_eq!(
            story_progress(&game, &game.events[0]),
            Some(StoryProgress::Waiting {
                due_turn: 1 + delay
            })
        );
        for elapsed in 1..=delay {
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
            assert_eq!(
                game.events
                    .iter()
                    .any(|event| event.template_id.as_deref() == Some(followup)),
                elapsed == delay
            );
        }
        let chapter_id = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(followup))
            .unwrap()
            .id
            .clone();
        let order = if branch == "carts" {
            resolve_event_decision(&mut game, &chapter_id, "voucher").unwrap();
            assert_eq!(game.item_count("hanzhong", ItemKind::GrainVoucher), 1);
            CommandKind::Provision {
                item: ItemKind::GrainVoucher,
                action: ItemAction::Use,
            }
        } else {
            resolve_event_decision(&mut game, &chapter_id, "manual").unwrap();
            assert_eq!(
                game.equipment_count("hanzhong", EquipmentKind::FarmingManual),
                1
            );
            CommandKind::Outfit {
                equipment: EquipmentKind::FarmingManual,
                action: EquipmentAction::Equip,
            }
        };
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "liu_bei".into(),
                city_id: "hanzhong".into(),
                officer_id: Some("wang_ping".into()),
                kind: order,
            },
        )
        .unwrap();
        let commands = game.pending_commands.clone();
        resolve_command_batch_with_history(&mut game, commands, &catalog);
        if branch == "carts" {
            assert_eq!(game.item_count("hanzhong", ItemKind::GrainVoucher), 0);
        } else {
            assert_eq!(
                game.officers["wang_ping"].equipment,
                Some(EquipmentKind::FarmingManual)
            );
        }
    }

    let mut unattended = seed;
    for _ in 0..4 {
        resolve_command_batch_with_history(&mut unattended, Vec::new(), &catalog);
    }
    assert!(
        matches!(&unattended.events[0].resolution, EventResolution::Expired { choice_id, .. } if choice_id == "recount")
    );
    assert_eq!(
        story_progress(&unattended, &unattended.events[0]),
        Some(StoryProgress::Finished)
    );
}

#[test]
fn wuzhang_wu_opening_delivers_equipment_or_tools_at_jiangxia() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let seed = catalog.build_game("ad234", "sun_quan").unwrap();
    let opening = seed.events.first().unwrap();
    assert_eq!(opening.template_id.as_deref(), Some("wuzhang_wu_river"));
    assert_eq!(opening.city_id.as_deref(), Some("jiangxia"));
    let opening_id = opening.id.clone();
    for (branch, followup, delay) in [
        ("fleet", "wuzhang_wu_fleet", 1),
        ("wharf", "wuzhang_wu_wharf", 2),
    ] {
        let mut game = roundtrip(&seed);
        let before = game.cities["jiangxia"].clone();
        resolve_event_decision(&mut game, &opening_id, branch).unwrap();
        let city = &game.cities["jiangxia"];
        if branch == "fleet" {
            assert_eq!(city.gold, before.gold - 150);
            assert_eq!(city.training, before.training + 6);
        } else {
            assert_eq!(city.materials, before.materials - 160);
            assert_eq!(city.defense, before.defense + 8);
        }
        game = roundtrip(&game);
        for elapsed in 1..=delay {
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
            assert_eq!(
                game.events
                    .iter()
                    .any(|event| event.template_id.as_deref() == Some(followup)),
                elapsed == delay
            );
        }
        let chapter = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(followup))
            .unwrap()
            .id
            .clone();
        let order = if branch == "fleet" {
            resolve_event_decision(&mut game, &chapter, "copy").unwrap();
            assert_eq!(
                game.equipment_count("jiangxia", EquipmentKind::StrategyNotes),
                1
            );
            CommandKind::Outfit {
                equipment: EquipmentKind::StrategyNotes,
                action: EquipmentAction::Equip,
            }
        } else {
            resolve_event_decision(&mut game, &chapter, "tools").unwrap();
            assert_eq!(game.item_count("jiangxia", ItemKind::ToolCrate), 1);
            CommandKind::Provision {
                item: ItemKind::ToolCrate,
                action: ItemAction::Use,
            }
        };
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "sun_quan".into(),
                city_id: "jiangxia".into(),
                officer_id: Some("zhuge_jin".into()),
                kind: order,
            },
        )
        .unwrap();
        let commands = game.pending_commands.clone();
        resolve_command_batch_with_history(&mut game, commands, &catalog);
        if branch == "fleet" {
            assert_eq!(
                game.officers["zhuge_jin"].equipment,
                Some(EquipmentKind::StrategyNotes)
            );
        } else {
            assert_eq!(game.item_count("jiangxia", ItemKind::ToolCrate), 0);
        }
    }
    let mut other_opening = catalog.build_game("ad220", "sun_quan").unwrap();
    for _ in 0..9 {
        resolve_command_batch_with_history(&mut other_opening, Vec::new(), &catalog);
    }
    assert!(other_opening
        .events
        .iter()
        .all(|event| event.template_id.as_deref() != Some("wuzhang_wu_river")));
}

#[test]
fn wuzhang_wei_opening_prepares_tianshui_and_awards_usable_supplies() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let seed = catalog.build_game("ad234", "cao_cao").unwrap();
    let city_id = "tianshui";
    let governor_id = "guo_huai";
    let story_id = "wuzhang_wei_beiyuan";
    let opening = seed.events.first().unwrap();
    assert_eq!(seed.turn, 1);
    assert_eq!(opening.template_id.as_deref(), Some(story_id));
    assert_eq!(opening.city_id.as_deref(), Some(city_id));
    assert_eq!(opening.officer_id.as_deref(), Some(governor_id));
    assert_eq!(
        seed.cities[city_id].governor_id.as_deref(),
        Some(governor_id)
    );
    assert!(seed.officers[governor_id].is_active());
    assert_eq!(seed.officers[governor_id].city_id.as_deref(), Some(city_id));

    for (branch, followup, delay) in [
        ("grain", "wuzhang_wei_grain_roll", 1),
        ("stockade", "wuzhang_wei_stockade_inspection", 2),
    ] {
        let mut game = roundtrip(&seed);
        let before = game.cities[city_id].clone();
        resolve_event_decision(&mut game, &opening.id, branch).unwrap();
        let city = &game.cities[city_id];
        if branch == "grain" {
            assert_eq!(city.food, before.food - 180);
            assert_eq!(city.training, before.training + 6);
        } else {
            assert_eq!(city.materials, before.materials - 180);
            assert_eq!(city.defense, before.defense + 8);
        }
        game = roundtrip(&game);
        assert_eq!(
            story_progress(&game, &game.events[0]),
            Some(StoryProgress::Waiting {
                due_turn: 1 + delay
            })
        );
        for elapsed in 1..=delay {
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
            assert_eq!(
                game.events
                    .iter()
                    .any(|event| event.template_id.as_deref() == Some(followup)),
                elapsed == delay
            );
        }
        let chapter = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(followup))
            .unwrap();
        assert_eq!(chapter.city_id.as_deref(), Some(city_id));
        let chapter_id = chapter.id.clone();
        let gold = game.cities[city_id].gold;
        let order = if branch == "grain" {
            resolve_event_decision(&mut game, &chapter_id, "manual").unwrap();
            assert_eq!(game.item_count(city_id, ItemKind::DrillManual), 1);
            assert_eq!(game.cities[city_id].gold, gold - 90);
            CommandKind::Provision {
                item: ItemKind::DrillManual,
                action: ItemAction::Use,
            }
        } else {
            resolve_event_decision(&mut game, &chapter_id, "plans").unwrap();
            assert_eq!(
                game.equipment_count(city_id, EquipmentKind::DefensePlans),
                1
            );
            assert_eq!(game.cities[city_id].gold, gold - 110);
            CommandKind::Outfit {
                equipment: EquipmentKind::DefensePlans,
                action: EquipmentAction::Equip,
            }
        };
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "cao_cao".into(),
                city_id: city_id.into(),
                officer_id: Some(governor_id.into()),
                kind: order,
            },
        )
        .unwrap();
        game = roundtrip(&game);
        let commands = game.pending_commands.clone();
        resolve_command_batch_with_history(&mut game, commands, &catalog);
        if branch == "grain" {
            assert_eq!(game.item_count(city_id, ItemKind::DrillManual), 0);
        } else {
            assert_eq!(
                game.equipment_count(city_id, EquipmentKind::DefensePlans),
                0
            );
            assert_eq!(
                game.officers[governor_id].equipment,
                Some(EquipmentKind::DefensePlans)
            );
        }
    }

    let mut unattended = seed;
    for _ in 0..4 {
        resolve_command_batch_with_history(&mut unattended, Vec::new(), &catalog);
    }
    assert!(
        matches!(&unattended.events[0].resolution, EventResolution::Expired { choice_id, .. } if choice_id == "survey")
    );
    assert_eq!(
        story_progress(&unattended, &unattended.events[0]),
        Some(StoryProgress::Finished)
    );

    for (scenario, faction) in [
        ("ad220", "cao_cao"),
        ("ad234", "liu_bei"),
        ("ad234", "sun_quan"),
        ("ad234", "liaodong"),
    ] {
        let mut game = catalog.build_game(scenario, faction).unwrap();
        for _ in 0..6 {
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        }
        assert!(
            game.events.iter().all(|event| event
                .story
                .as_ref()
                .is_none_or(|story| story.chapter.story_id != story_id)),
            "{scenario}/{faction}"
        );
    }
}

#[test]
fn regional_stories_deliver_supplies_and_equipment_in_their_starting_cities() {
    for (faction, city, root, routes) in [
        (
            "shi_xie",
            "jiaozhi",
            "shi_xie_ferry_measures",
            [
                (
                    "measure",
                    "shi_xie_market_ledger",
                    "ledger",
                    140,
                    Some(EquipmentKind::AdministrativeLedger),
                ),
                (
                    "relief",
                    "shi_xie_relief_list",
                    "kit",
                    110,
                    Some(EquipmentKind::HealerKit),
                ),
            ],
        ),
        (
            "ma_teng",
            "wuwei",
            "ma_teng_well_agreement",
            [
                ("schedule", "ma_teng_well_repairs", "tools", 65, None),
                (
                    "market",
                    "ma_teng_market_flag",
                    "banner",
                    145,
                    Some(EquipmentKind::CommandBanner),
                ),
            ],
        ),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let catalog = catalog_for(&temp.path().join("regional.sqlite"), root);
        let opening = personal_story_opening(&catalog, "ad180", faction);
        let event = opening.events.last().unwrap();
        assert_eq!(event.template_id.as_deref(), Some(root));
        assert_eq!(event.officer_id.as_deref(), Some(faction));
        assert_eq!(event.city_id.as_deref(), Some(city));
        for (branch, chapter, reward, price, equipment) in routes {
            let mut game = opening.clone();
            resolve_event_decision(&mut game, &event.id, branch).unwrap();
            game = roundtrip(&game);
            let link = &event.story.as_ref().unwrap().chapter.next[branch];
            for _ in 0..link.delay_turns {
                resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
            }
            let followup = game.events.last().unwrap().clone();
            assert_eq!(followup.template_id.as_deref(), Some(chapter));
            assert_eq!(followup.city_id.as_deref(), Some(city));
            assert_eq!(followup.officer_id.as_deref(), Some(faction));
            let before = game.cities[city].gold;
            let officer_equipment = game.officers[faction].equipment;
            let tool_count = game.item_count(city, ItemKind::ToolCrate);
            let equipment_count = equipment.map(|kind| game.equipment_count(city, kind));

            resolve_event_decision(&mut game, &followup.id, reward).unwrap();

            assert_eq!(game.cities[city].gold, before - price);
            assert_eq!(game.officers[faction].equipment, officer_equipment);
            if let Some(kind) = equipment {
                assert_eq!(
                    game.equipment_count(city, kind),
                    equipment_count.unwrap() + 1
                );
            } else {
                assert_eq!(game.item_count(city, ItemKind::ToolCrate), tool_count + 1);
            }
            assert_eq!(
                story_progress(&game, game.events.last().unwrap()),
                Some(StoryProgress::Finished)
            );
            let completed = roundtrip(&game);
            assert!(resolve_event_decision(&mut game, &followup.id, reward).is_err());
            assert_eq!(game, completed);
        }
    }
}

#[test]
fn regional_stories_can_open_during_normal_campaigns_with_all_events_enabled() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for (faction, story_id) in [
        ("shi_xie", "shi_xie_ferry_measures"),
        ("ma_teng", "ma_teng_well_agreement"),
    ] {
        let mut game = catalog.build_game("ad180", faction).unwrap();
        if faction == "ma_teng" {
            queue_player_diplomacy(
                &mut game,
                DiplomacyOrder {
                    issuer_faction_id: faction.into(),
                    target_faction_id: "dong_zhuo".into(),
                    kind: DiplomacyActionKind::RequestPeace,
                    source_city_id: "wuwei".into(),
                    receive_city_id: "wuwei".into(),
                    offer: ResourceBundle::default(),
                    request: ResourceBundle::default(),
                    submitted_turn: 1,
                },
            )
            .unwrap();
        }
        let mut opening_turn = None;
        for _ in 0..60 {
            if game.status != GameStatus::Running {
                break;
            }
            let request = AiDecisionRequest::from_state(&game, faction);
            for command in RuleBasedAiProvider.decide(request).commands {
                if matches!(
                    command.kind,
                    CommandKind::Transfer { .. } | CommandKind::Expedition { .. }
                ) {
                    let mut officers = BTreeSet::new();
                    command.collect_officer_ids(&mut officers);
                    if officers.contains(faction) {
                        continue;
                    }
                }
                let _ = queue_player_command(&mut game, command);
            }
            let report =
                finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            if let Some(event) = game
                .events
                .iter()
                .find(|event| event.template_id.as_deref() == Some(story_id))
            {
                let message = format!("《{}》{}", event.title, event.summary);
                assert!(report.entries.iter().any(|entry| entry.message == message));
                opening_turn = Some(event.turn);
                break;
            }
        }
        assert!(
            opening_turn.is_some(),
            "{story_id}: {:?} after turn {}",
            game.status,
            game.turn
        );
        println!("{story_id} opened on turn {}", opening_turn.unwrap());
    }
}

#[test]
fn lu_xun_ferry_routes_reach_the_finale_during_a_normal_sun_quan_campaign() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut ongoing = catalog.build_game("ad220", "sun_quan").unwrap();
    let opening = (0..24)
        .find_map(|_| {
            let report =
                finish_turn_with_ai_with_history(&mut ongoing, &RuleBasedAiProvider, &catalog);
            let event = ongoing
                .events
                .iter()
                .find(|event| event.template_id.as_deref() == Some("lu_xun_ferry_register"))?;
            assert!(report
                .entries
                .iter()
                .any(|entry| entry.message == "《渡簿验符》建业渡口的船簿与仓簿对不上"));
            Some(event.clone())
        })
        .expect("the normal Sun Quan campaign should reach Lu Xun's story");
    assert_eq!(opening.officer_id.as_deref(), Some("lu_xun"));
    assert_eq!(opening.city_id.as_deref(), Some("jianye"));
    assert!(opening.detail.contains("陆逊"));
    println!("Lu Xun's story opened on turn {}", opening.turn);

    for (route, turns, chapter_id, reward) in [
        ("cargo", 1, "lu_xun_ferry_cargo", "advance"),
        ("watch", 2, "lu_xun_ferry_watch", "handbook"),
    ] {
        let mut game = ongoing.clone();
        let before = game.cities["jianye"].clone();
        resolve_event_decision(&mut game, &opening.id, route).unwrap();
        let city = &game.cities["jianye"];
        if route == "cargo" {
            assert_eq!(city.food, before.food - 100);
            assert_eq!(city.commerce, before.commerce + 3);
        } else {
            assert_eq!(city.materials, before.materials - 65);
            assert_eq!(city.defense, before.defense + 4);
        }
        game = roundtrip(&game);
        for elapsed in 1..=turns {
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            assert_eq!(
                game.events
                    .iter()
                    .any(|event| event.template_id.as_deref() == Some(chapter_id)),
                elapsed == turns
            );
        }
        let chapter = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(chapter_id))
            .unwrap()
            .clone();
        assert_eq!(chapter.turn, opening.turn + turns);
        assert_eq!(chapter.city_id, opening.city_id);
        assert_eq!(chapter.officer_id, opening.officer_id);

        let is_cargo = route == "cargo";
        let officer_equipment = game.officers["lu_xun"].equipment;
        let before = game.cities["jianye"].clone();
        let vouchers = game.item_count("jianye", ItemKind::GrainVoucher);
        let notes = game.equipment_count("jianye", EquipmentKind::StrategyNotes);
        let mut full_store = game.clone();
        if is_cargo {
            full_store
                .city_items
                .entry("jianye".into())
                .or_default()
                .insert(ItemKind::GrainVoucher, 9);
        } else {
            full_store
                .city_equipment
                .entry("jianye".into())
                .or_default()
                .insert(EquipmentKind::StrategyNotes, 9);
        }
        let before_refusal = full_store.clone();
        assert!(resolve_event_decision(&mut full_store, &chapter.id, reward).is_err());
        assert_eq!(full_store, before_refusal);
        resolve_event_decision(&mut game, &chapter.id, reward).unwrap();
        if is_cargo {
            assert_eq!(game.cities["jianye"].food, before.food - 260);
            assert_eq!(
                game.item_count("jianye", ItemKind::GrainVoucher),
                vouchers + 1
            );
        } else {
            assert_eq!(game.cities["jianye"].materials, before.materials - 150);
            assert_eq!(
                game.equipment_count("jianye", EquipmentKind::StrategyNotes),
                notes + 1
            );
            assert_eq!(game.officers["lu_xun"].equipment, officer_equipment);
        }
        game = roundtrip(&game);
        finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        let finale = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some("lu_xun_ferry_public"))
            .unwrap()
            .clone();
        assert_eq!(finale.turn, chapter.turn + 1);
        assert_eq!(
            story_progress(
                &game,
                game.events
                    .iter()
                    .find(|event| event.id == chapter.id)
                    .unwrap()
            ),
            Some(StoryProgress::Continued {
                event_id: finale.id.clone()
            })
        );
        resolve_event_decision(&mut game, &finale.id, "archive").unwrap();
        let game = roundtrip(&game);
        let finale = game
            .events
            .iter()
            .find(|event| event.id == finale.id)
            .unwrap();
        assert_eq!(story_progress(&game, finale), Some(StoryProgress::Finished));
        assert_eq!(
            game.item_count("jianye", ItemKind::GrainVoucher),
            vouchers + u32::from(is_cargo)
        );
        assert_eq!(
            game.equipment_count("jianye", EquipmentKind::StrategyNotes),
            notes + u32::from(!is_cargo)
        );
    }
}

#[test]
fn xun_yu_grain_ledger_branches_deliver_rewards_during_a_normal_cao_cao_campaign() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut opening_state = catalog.build_game("ad200", "cao_cao").unwrap();
    queue_player_diplomacy(
        &mut opening_state,
        DiplomacyOrder {
            issuer_faction_id: "cao_cao".into(),
            target_faction_id: "liu_biao".into(),
            kind: DiplomacyActionKind::RequestPeace,
            source_city_id: "xuchang".into(),
            receive_city_id: "xuchang".into(),
            offer: ResourceBundle::default(),
            request: ResourceBundle::default(),
            submitted_turn: 1,
        },
    )
    .unwrap();
    let opening = (0..24)
        .find_map(|elapsed| {
            let report = finish_turn_with_ai_with_history(
                &mut opening_state,
                &RuleBasedAiProvider,
                &catalog,
            );
            if elapsed == 0 {
                assert!(opening_state
                    .relation("cao_cao", "liu_biao")
                    .is_some_and(|relation| relation.has_active_truce(opening_state.turn)));
            }
            let event = opening_state
                .events
                .iter()
                .find(|event| event.template_id.as_deref() == Some("xun_yu_grain_ledger"))?;
            let message = format!("《{}》{}", event.title, event.summary);
            assert!(report.entries.iter().any(|entry| entry.message == message));
            Some(event.clone())
        })
        .unwrap_or_else(|| {
            let posting = opening_state
                .officers
                .get("xun_yu")
                .map(|officer| (&officer.status, &officer.city_id));
            panic!(
                "荀彧见闻至第 {} 回合未触发，许昌归属 {}，荀彧状态与驻地 {:?}",
                opening_state.turn, opening_state.cities["xuchang"].faction_id, posting
            );
        });
    assert_eq!(opening.officer_id.as_deref(), Some("xun_yu"));
    assert_eq!(opening.city_id.as_deref(), Some("xuchang"));
    assert!(opening.detail.contains("荀彧"));
    println!("《一廪两簿》于第 {} 回合在许昌触发", opening.turn);

    for (route, delay, chapter_id, reward_id) in [
        ("seed", 1, "xun_yu_seed_accounts", "archive"),
        ("relief", 2, "xun_yu_relief_register", "medicine"),
    ] {
        let mut game = opening_state.clone();
        let grain_before = game.cities["xuchang"].food;
        resolve_event_decision(&mut game, &opening.id, route).unwrap();
        let spent_grain = if route == "seed" { 100 } else { 130 };
        assert_eq!(game.cities["xuchang"].food, grain_before - spent_grain);
        game = roundtrip(&game);
        let resolved_opening = game
            .events
            .iter()
            .find(|event| event.id == opening.id)
            .unwrap();
        assert_eq!(
            story_progress(&game, resolved_opening),
            Some(StoryProgress::Waiting {
                due_turn: opening.turn + delay,
            }),
        );

        for elapsed in 1..=delay {
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            assert_eq!(
                game.events
                    .iter()
                    .any(|event| event.template_id.as_deref() == Some(chapter_id)),
                elapsed == delay,
            );
        }
        let chapter = game
            .events
            .iter()
            .find(|event| event.template_id.as_deref() == Some(chapter_id))
            .unwrap()
            .clone();
        assert_eq!(chapter.turn, opening.turn + delay);
        assert_eq!(chapter.city_id, opening.city_id);
        assert_eq!(chapter.officer_id, opening.officer_id);
        assert_eq!(
            chapter.story.as_ref().unwrap().previous_event_id.as_deref(),
            Some(opening.id.as_str()),
        );

        let manuals = game.equipment_count("xuchang", EquipmentKind::FarmingManual);
        let medicine = game.item_count("xuchang", ItemKind::Medicine);
        let equipment = game.officers["xun_yu"].equipment;
        let treasury = game.cities["xuchang"].gold;
        let materials = game.cities["xuchang"].materials;
        resolve_event_decision(&mut game, &chapter.id, reward_id).unwrap();
        assert_eq!(
            game.cities["xuchang"].gold,
            treasury - 100 * i32::from(route == "relief")
        );
        assert_eq!(
            game.cities["xuchang"].materials,
            materials - 90 * i32::from(route == "seed")
        );
        assert!(resolve_event_decision(&mut game, &chapter.id, reward_id).is_err());
        let game = roundtrip(&game);
        let finished = game
            .events
            .iter()
            .find(|event| event.id == chapter.id)
            .unwrap();
        assert_eq!(
            story_progress(&game, finished),
            Some(StoryProgress::Finished)
        );
        assert_eq!(
            game.equipment_count("xuchang", EquipmentKind::FarmingManual),
            manuals + u32::from(route == "seed"),
        );
        assert_eq!(
            game.item_count("xuchang", ItemKind::Medicine),
            medicine + u32::from(route == "relief"),
        );
        assert_eq!(game.officers["xun_yu"].equipment, equipment);
    }
}

#[test]
fn village_books_branches_deliver_usable_equipment_once_after_real_months() {
    for (branch, equipment, price) in [
        ("fields", EquipmentKind::FarmingManual, 260),
        ("gates", EquipmentKind::DefensePlans, 240),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let catalog = catalog_for(&temp.path().join("village.sqlite"), "village_books");
        let mut game = prepared(&catalog);
        let officer = game.officers.get_mut("liu_bei").unwrap();
        officer.city_id = Some("pingyuan".into());
        officer.equipment = None;
        officer.office_id = None;
        trigger(&mut game, &catalog);
        let opening = game.events.last().unwrap().clone();
        assert!(opening.detail.contains("许禾"));
        assert!(opening.detail.contains("郑伯"));
        resolve_event_decision(&mut game, &opening.id, branch).unwrap();
        let opening_turn = game.turn;
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert_eq!(
            game.events
                .iter()
                .filter(|event| event.story.is_some())
                .count(),
            1
        );
        game = roundtrip(&game);
        let report = resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert_eq!(game.turn, opening_turn + 2);
        let chapter = game
            .events
            .iter()
            .rev()
            .find(|event| event.story.is_some())
            .unwrap()
            .clone();
        assert_eq!(
            chapter.template_id.as_deref(),
            Some(format!("village_books_{branch}").as_str())
        );
        let message = format!("《{}》{}", chapter.title, chapter.summary);
        assert!(report.entries.iter().any(|entry| entry.message == message));
        for blocked_by in ["gold", "materials", "capacity"] {
            let mut blocked = game.clone();
            match blocked_by {
                "gold" => blocked.cities.get_mut("pingyuan").unwrap().gold = price - 1,
                "materials" => blocked.cities.get_mut("pingyuan").unwrap().materials = 19,
                _ => {
                    blocked
                        .city_equipment
                        .entry("pingyuan".into())
                        .or_default()
                        .insert(equipment, 9);
                }
            }
            let before = blocked.clone();
            assert!(
                resolve_event_decision(&mut blocked, &chapter.id, "copy").is_err(),
                "{blocked_by}"
            );
            assert_eq!(blocked, before);
        }
        let before = game.cities["pingyuan"].clone();
        resolve_event_decision(&mut game, &chapter.id, "copy").unwrap();
        assert_eq!(game.cities["pingyuan"].gold, before.gold - price);
        assert_eq!(game.cities["pingyuan"].materials, before.materials - 20);
        assert_eq!(game.equipment_count("pingyuan", equipment), 1);
        assert_eq!(game.officers["liu_bei"].equipment, None);
        let rewarded = game.clone();
        assert!(resolve_event_decision(&mut game, &chapter.id, "copy").is_err());
        assert_eq!(game, rewarded);
        game = roundtrip(&game);
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "liu_bei".into(),
                city_id: "pingyuan".into(),
                officer_id: Some("liu_bei".into()),
                kind: CommandKind::Outfit {
                    equipment,
                    action: EquipmentAction::Equip,
                },
            },
        )
        .unwrap();
        let commands = game.pending_commands.clone();
        resolve_command_batch_with_history(&mut game, commands, &catalog);
        assert_eq!(game.equipment_count("pingyuan", equipment), 0);
        assert_eq!(game.officers["liu_bei"].equipment, Some(equipment));
        let final_chapter = game
            .events
            .iter()
            .rev()
            .find(|event| event.story.is_some())
            .unwrap()
            .clone();
        assert_eq!(
            final_chapter.template_id.as_deref(),
            Some("village_books_archive")
        );
        resolve_event_decision(&mut game, &final_chapter.id, "file").unwrap();
        assert_eq!(
            story_progress(
                &game,
                game.events
                    .iter()
                    .find(|event| event.id == final_chapter.id)
                    .unwrap()
            ),
            Some(StoryProgress::Finished)
        );
        assert_eq!(roundtrip(&game), game);
    }
}

#[test]
#[ignore = "generates a separate village books save under target for native UI verification"]
fn generate_village_books_gui_fixture() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = catalog_for(&temp.path().join("village.sqlite"), "village_books");
    let mut game = prepared(&catalog);
    let officer = game.officers.get_mut("liu_bei").unwrap();
    officer.city_id = Some("pingyuan".into());
    officer.equipment = None;
    officer.office_id = None;
    trigger(&mut game, &catalog);
    assert_eq!(
        game.events.last().unwrap().template_id.as_deref(),
        Some("village_books_offer")
    );
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/village-books-qa-generated")
        .join(format!("v{SAVE_VERSION}"));
    SaveManager::new(directory)
        .save_slot("qa_village_books", "乡里两册验收专用", &game)
        .unwrap();
}

#[test]
fn personal_stories_require_a_present_adult_friendly_subject_and_snapshot_names() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = catalog_for(&temp.path().join("personal.sqlite"), "liu_bei_counsel");
    let game = prepared(&catalog);
    for mode in 0..4 {
        let mut invalid = game.clone();
        let officer = invalid.officers.get_mut("liu_bei").unwrap();
        match mode {
            0 => officer.city_id = None,
            1 => officer.status = OfficerStatus::Dead,
            2 => officer.faction_id = "cao_cao".into(),
            _ => officer.birth_year = invalid.year - 10,
        }
        trigger(&mut invalid, &catalog);
        assert!(invalid.events.is_empty(), "mode {mode}");
    }
    let mut game = game;
    trigger(&mut game, &catalog);
    let event = game.events.last().unwrap().clone();
    assert_eq!(event.officer_id.as_deref(), Some("liu_bei"));
    assert!(event.detail.contains("刘备"));
    game.officers.get_mut("liu_bei").unwrap().name = "改名后".into();
    resolve_event_decision(&mut game, &event.id, "hear").unwrap();
    assert!(game.events.last().unwrap().outcome_text.contains("刘备"));
    assert!(!game.events.last().unwrap().outcome_text.contains("改名后"));
}

#[test]
fn lost_cities_and_departed_subjects_interrupt_stories_without_rewards_or_restarts() {
    let temp = tempfile::tempdir().unwrap();
    for (story, choice) in [("settlement", "fields"), ("liu_bei_counsel", "jade")] {
        let catalog = catalog_for(&temp.path().join(format!("{story}.sqlite")), story);
        for mode in 0..2 {
            let mut game = prepared(&catalog);
            trigger(&mut game, &catalog);
            let id = game.events.last().unwrap().id.clone();
            if story == "settlement" {
                resolve_event_decision(&mut game, &id, choice).unwrap();
            }
            if mode == 0 {
                game.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".into();
            } else if story == "liu_bei_counsel" {
                game.officers.get_mut("liu_bei").unwrap().city_id = None;
            } else {
                continue;
            }
            let before = game.cities["pingyuan"].clone();
            assert!(validate_event_decision(&game, &id, choice).is_err());
            trigger(&mut game, &catalog);
            assert!(matches!(
                story_progress(&game, game.events.last().unwrap()),
                Some(StoryProgress::Interrupted { .. })
            ));
            assert_eq!(game.cities["pingyuan"], before);
            assert_eq!(event_activity_turn(game.events.last().unwrap()), game.turn);
            assert!(game.city_equipment.is_empty());
            game.cities.get_mut("pingyuan").unwrap().faction_id = "liu_bei".into();
            game.officers.get_mut("liu_bei").unwrap().city_id = Some("pingyuan".into());
            game.turn += 24;
            trigger(&mut game, &catalog);
            assert_eq!(game.events.len(), 1);
            roundtrip(&game);
        }
    }
}

#[test]
fn story_defaults_finish_without_money_and_later_chapters_never_start_alone() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = catalog_for(&temp.path().join("defaults.sqlite"), "veteran_legacy");
    let mut game = prepared(&catalog);
    game.turn = 5;
    trigger(&mut game, &catalog);
    assert!(game.events.is_empty());
    game.turn = 6;
    game.cities.get_mut("pingyuan").unwrap().gold = 0;
    trigger(&mut game, &catalog);
    let id = game.events.last().unwrap().id.clone();
    let before = game.clone();
    assert!(resolve_event_decision(&mut game, &id, "record").is_err());
    assert_eq!(game, before);
    game.turn += 2;
    expire_due_event_decisions(&mut game);
    assert!(matches!(
        game.events.last().unwrap().resolution,
        EventResolution::Expired { .. }
    ));
    assert_eq!(
        story_progress(&game, game.events.last().unwrap()),
        Some(StoryProgress::Finished)
    );
    game.turn += 20;
    trigger(&mut game, &catalog);
    assert_eq!(game.events.len(), 1);
}

#[test]
fn graph_validation_rejects_cross_story_jumps_loops_missing_nodes_and_unreachable_chapters() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let templates = catalog.dynamic_event_templates().unwrap();
    for target in ["settlement_arrivals", "famine", "missing", "caravan_market"] {
        let mut invalid = templates.clone();
        invalid
            .iter_mut()
            .find(|t| t.id == "settlement_arrivals")
            .unwrap()
            .story
            .as_mut()
            .unwrap()
            .next
            .get_mut("fields")
            .unwrap()
            .template_id = target.into();
        assert!(validate_story_catalog(&invalid).is_err(), "{target}");
    }
    let mut invalid = templates.clone();
    invalid
        .iter_mut()
        .find(|t| t.id == "settlement_arrivals")
        .unwrap()
        .story
        .as_mut()
        .unwrap()
        .next
        .remove("fields");
    assert!(validate_story_catalog(&invalid).is_err());
}

#[test]
fn events_without_a_story_or_equipment_rewards_survive_saves() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = catalog_for(&temp.path().join("catalog.sqlite"), "liu_bei_counsel");
    let mut game = prepared(&catalog);
    trigger(&mut game, &catalog);
    game.events[0].story = None;
    if let EventResolution::PendingDecision { choices, .. } = &mut game.events[0].resolution {
        for choice in choices {
            choice.effects.city_equipment.clear();
        }
    }
    let saves = SaveManager::new(temp.path().join("saves"));
    saves.save_slot("journal", "事件记录", &game).unwrap();
    assert_eq!(saves.load_slot("journal").unwrap(), game);
}

#[test]
fn story_equipment_rewards_respect_shared_budget_pending_returns_capacity_and_sieges() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = catalog_for(&temp.path().join("rewards.sqlite"), "liu_bei_counsel");
    let mut game = prepared(&catalog);
    trigger(&mut game, &catalog);
    let id = game.events.last().unwrap().id.clone();
    for mode in 0..6 {
        let mut blocked = game.clone();
        let mut equipment_count = 9;
        if mode == 0 {
            blocked.cities.get_mut("pingyuan").unwrap().gold = 160;
            queue_player_command(
                &mut blocked,
                Command {
                    issuer_faction_id: "liu_bei".into(),
                    city_id: "pingyuan".into(),
                    officer_id: Some("liu_bei".into()),
                    kind: CommandKind::Develop {
                        focus: DevelopmentFocus::Commerce,
                    },
                },
            )
            .unwrap();
            equipment_count = 0;
        } else if mode == 5 {
            equipment_count = 0;
            blocked.army_movements.push(ArmyMovement {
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
                siege_started_turn: Some(blocked.turn),
                training: 50,
                distance_li: 100,
                departure_turn: blocked.turn,
                arrival_turn: blocked.turn,
            });
        } else if mode == 2 || mode == 3 || mode == 4 {
            equipment_count = 8;
            if mode == 3 || mode == 4 {
                blocked.officers.get_mut("liu_bei").unwrap().equipment =
                    Some(EquipmentKind::EnvoyJade);
            }
            if mode == 4 {
                blocked
                    .city_equipment
                    .entry("pingyuan".into())
                    .or_default()
                    .insert(EquipmentKind::FineSword, 1);
            }
            queue_player_command(
                &mut blocked,
                Command {
                    issuer_faction_id: "liu_bei".into(),
                    city_id: "pingyuan".into(),
                    officer_id: Some("liu_bei".into()),
                    kind: CommandKind::Outfit {
                        equipment: if mode == 4 {
                            EquipmentKind::FineSword
                        } else {
                            EquipmentKind::EnvoyJade
                        },
                        action: if mode == 2 {
                            EquipmentAction::Purchase
                        } else if mode == 3 {
                            EquipmentAction::Unequip
                        } else {
                            EquipmentAction::Equip
                        },
                    },
                },
            )
            .unwrap();
        }
        blocked
            .city_equipment
            .entry("pingyuan".into())
            .or_default()
            .insert(EquipmentKind::EnvoyJade, equipment_count);
        let before = blocked.clone();
        assert!(
            validate_event_decision(&blocked, &id, "jade").is_err(),
            "mode {mode}"
        );
        assert!(
            resolve_event_decision(&mut blocked, &id, "jade").is_err(),
            "mode {mode}"
        );
        assert_eq!(blocked, before);
    }
    let before = game.cities["pingyuan"].gold;
    resolve_event_decision(&mut game, &id, "jade").unwrap();
    assert_eq!(game.cities["pingyuan"].gold, before - 160);
    assert_eq!(
        game.equipment_count("pingyuan", EquipmentKind::EnvoyJade),
        1
    );
    assert_eq!(game.officers["liu_bei"].equipment, None);
    queue_player_command(
        &mut game,
        Command {
            issuer_faction_id: "liu_bei".into(),
            city_id: "pingyuan".into(),
            officer_id: Some("liu_bei".into()),
            kind: CommandKind::Outfit {
                equipment: EquipmentKind::EnvoyJade,
                action: EquipmentAction::Equip,
            },
        },
    )
    .unwrap();
    game = roundtrip(&game);
    let commands = std::mem::take(&mut game.pending_commands);
    resolve_command_batch(&mut game, commands);
    assert_eq!(
        game.officers["liu_bei"].equipment,
        Some(EquipmentKind::EnvoyJade)
    );
    assert_eq!(
        game.equipment_count("pingyuan", EquipmentKind::EnvoyJade),
        0
    );
}

#[test]
fn actual_months_resume_due_chapters_before_ordinary_cooldown_and_endings_freeze() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = catalog_for(&temp.path().join("months.sqlite"), "settlement");
    let mut game = prepared(&catalog);
    trigger(&mut game, &catalog);
    let id = game.events.last().unwrap().id.clone();
    resolve_event_decision(&mut game, &id, "fields").unwrap();
    game = roundtrip(&game);
    finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
    assert_eq!(game.turn, 7);
    assert_eq!(game.events.iter().filter(|e| e.story.is_some()).count(), 1);
    finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
    assert_eq!(game.turn, 8);
    assert_eq!(
        game.events.last().unwrap().template_id.as_deref(),
        Some("settlement_fields")
    );
    let before = game.clone();
    game.status = GameStatus::Victory {
        reason: "测试终局".into(),
    };
    let final_game = game.clone();
    trigger(&mut game, &catalog);
    assert_eq!(game, final_game);
    assert!(resolve_event_decision(&mut game, &before.events.last().unwrap().id, "canal").is_err());
}

#[test]
fn pending_decisions_delay_followups_and_missing_followups_interrupt_clearly() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("delay.sqlite");
    let catalog = catalog_for(&path, "settlement");
    let mut game = prepared(&catalog);
    trigger(&mut game, &catalog);
    let id = game.events.last().unwrap().id.clone();
    resolve_event_decision(&mut game, &id, "fields").unwrap();
    let blocker = record_game_event_with_metadata(
        &mut game,
        GameEventDraft {
            kind: GameEventKind::Opportunity,
            severity: GameEventSeverity::Info,
            scope: GameEventScope::Player,
            title: "其他待决策".into(),
            summary: "其他待决策".into(),
            detail: "等待".into(),
            city_id: Some("pingyuan".into()),
            faction_id: Some("liu_bei".into()),
            officer_id: None,
            resolution: EventResolution::PendingDecision {
                deadline_turn: 10,
                default_choice_id: "wait".into(),
                choices: vec![EventChoice {
                    id: "wait".into(),
                    label: "结束".into(),
                    description: "无代价".into(),
                    outcome_text: String::new(),
                    requirements: Default::default(),
                    effects: Default::default(),
                }],
            },
        },
        Some("blocker".into()),
        None,
    );
    game.turn = 9;
    trigger(&mut game, &catalog);
    assert_eq!(game.events.len(), 2);
    resolve_event_decision(&mut game, &blocker, "wait").unwrap();
    let mut missing = game.clone();
    trigger(&mut game, &catalog);
    assert_eq!(
        game.events.last().unwrap().template_id.as_deref(),
        Some("settlement_fields")
    );
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(SqliteConnectOptions::new().filename(&path))
            .await
            .unwrap();
        sqlx::query(
            "UPDATE dynamic_event_templates SET enabled = 0 WHERE id = 'settlement_fields'",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
    });
    trigger(&mut missing, &catalog);
    assert_eq!(missing.events.len(), 2);
    assert!(matches!(
        story_progress(&missing, &missing.events[0]),
        Some(StoryProgress::Interrupted { .. })
    ));
    assert!(missing.events[0]
        .story
        .as_ref()
        .unwrap()
        .interruption
        .as_ref()
        .unwrap()
        .contains("缺少可用"));
    assert!(missing.events[0].popup_pending);
    assert_eq!(popup_event_id(&missing), Some(id.as_str()));
    roundtrip(&missing);
}

#[test]
fn migration_keeps_legacy_story_text_profiles_and_saved_campaigns_untouched() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("legacy.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1).connect_with(
            SqliteConnectOptions::new().filename(&path).create_if_missing(true).foreign_keys(true)
        ).await.unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(migrator.iter().filter(|m| m.version <= 21).cloned().collect());
        migrator.run(&pool).await.unwrap();
        sqlx::raw_sql("UPDATE officers SET notes = '保留人物资料' WHERE id = 'liu_bei'; UPDATE dynamic_event_templates SET detail = '保留旧剧情' WHERE id = 'refugees'; UPDATE dynamic_event_choices SET outcome_text = '保留旧选择后续' WHERE template_id = 'refugees' AND choice_id = 'settle';")
            .execute(&pool).await.unwrap();
        pool.close().await;
    });
    let before_bytes = std::fs::read(&path).unwrap();
    let legacy = SqliteHistoricalCatalog::open(&path).unwrap();
    let templates = legacy.dynamic_event_templates().unwrap();
    assert_eq!(templates.len(), 46);
    assert!(templates.iter().all(|template| template.story.is_none()));
    let custom_notes = legacy.officer_profile("liu_bei").unwrap().unwrap().notes;
    let state = legacy.build_game("ad200", "liu_bei").unwrap();
    drop(legacy);
    assert_eq!(std::fs::read(&path).unwrap(), before_bytes);
    let saves = SaveManager::new(temp.path().join("saves"));
    saves.save_slot("legacy", "旧战役", &state).unwrap();
    let updated = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    assert_eq!(
        updated.officer_profile("liu_bei").unwrap().unwrap().notes,
        custom_notes
    );
    assert_eq!(
        updated
            .dynamic_event_templates()
            .unwrap()
            .into_iter()
            .filter(|template| template.story.is_none())
            .collect::<Vec<_>>(),
        templates
    );
    assert_eq!(saves.load_slot("legacy").unwrap(), state);
}

#[test]
#[ignore = "generates isolated story saves under target for native UI inspection"]
fn generate_story_gui_fixtures() {
    let temp = tempfile::tempdir().unwrap();
    let catalog = catalog_for(&temp.path().join("gui.sqlite"), "settlement");
    let mut game = prepared(&catalog);
    trigger(&mut game, &catalog);
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/stories-qa-generated")
        .join(format!("v{SAVE_VERSION}"));
    let saves = SaveManager::new(directory);
    saves
        .save_slot("qa_story_opening", "剧情验证·新户开篇", &game)
        .unwrap();
    let id = game.events.last().unwrap().id.clone();
    resolve_event_decision(&mut game, &id, "fields").unwrap();
    saves
        .save_slot("qa_story_waiting", "剧情验证·等候续篇", &game)
        .unwrap();
    game.turn += 2;
    game.month += 2;
    trigger(&mut game, &catalog);
    let id = game.events.last().unwrap().id.clone();
    resolve_event_decision(&mut game, &id, "canal").unwrap();
    game.turn += 2;
    game.month += 2;
    trigger(&mut game, &catalog);
    saves
        .save_slot("qa_story_final", "剧情验证·新户立约", &game)
        .unwrap();
}
