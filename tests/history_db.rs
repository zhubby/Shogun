use shogun::game::*;
use sqlx::Row;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "catalog chronology audit; writes a generated report under target"]
fn diagnose_catalog_chronology() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut scenarios = Vec::new();
    for scenario in catalog.scenarios().unwrap() {
        let faction = catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .find(|faction| faction.selectable)
            .unwrap();
        let game = catalog.build_game(&scenario.id, &faction.id).unwrap();
        let inconsistent: Vec<_> = game
            .officers
            .values()
            .filter(|officer| {
                officer.profile.as_ref().is_some_and(|profile| {
                    profile.birth_year.is_some_and(|year| year > game.year)
                        || (officer.is_active() && officer.age_at(game.year) < ADULT_AGE)
                        || profile.death_year.is_some_and(|year| year < game.year)
                })
            })
            .collect();
        println!(
            "{}: {} present, {} chronology conflicts",
            scenario.id,
            game.officers.len(),
            inconsistent.len()
        );
        scenarios.push(serde_json::json!({ "scenario": scenario.id, "conflicts": inconsistent }));
    }
    let original_unknown: Vec<String> = runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::raw_sql(include_str!("../migrations/001_initial_history.sql"))
            .execute(&pool)
            .await
            .unwrap();
        let ids = sqlx::query("SELECT id FROM officers WHERE birth_year IS NULL ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.get("id"))
            .collect();
        pool.close().await;
        ids
    });
    std::fs::write(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/catalog-chronology-audit.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "scenarios": scenarios, "original_unknown_births": original_unknown,
            "profiles": catalog.officer_profiles().unwrap(),
        }))
        .unwrap(),
    )
    .unwrap();
}

#[test]
fn every_scenario_has_distinct_chinese_backgrounds_in_new_games() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let scenarios = catalog.scenarios().unwrap();
    assert_eq!(scenarios.len(), 6);
    let mut backgrounds_zh = BTreeSet::new();
    for scenario in scenarios {
        assert!(!scenario.briefing.background_zh.trim().is_empty());
        assert!(backgrounds_zh.insert(scenario.briefing.background_zh.clone()));
        let faction = catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .find(|faction| faction.selectable)
            .unwrap();
        let game = catalog.build_game(&scenario.id, &faction.id).unwrap();
        assert_eq!(game.scenario_briefing, scenario.briefing);
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

#[test]
fn new_campaigns_exclude_past_deaths_and_unborn_officers_and_keep_children_inactive() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in catalog.scenarios().unwrap() {
        let faction = catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .find(|faction| faction.selectable)
            .unwrap();
        let game = catalog.build_game(&scenario.id, &faction.id).unwrap();
        for officer in game.officers.values() {
            let profile = officer.profile.as_ref().unwrap();
            assert!(
                !profile.death_year.is_some_and(|year| year < game.year),
                "{}: {} already died",
                scenario.id,
                officer.id
            );
            assert!(
                !profile.birth_year.is_some_and(|year| year > game.year),
                "{}: {} is unborn",
                scenario.id,
                officer.id
            );
            assert!(
                !officer.is_active() || officer.is_adult_at(game.year),
                "{}: {} is an active child",
                scenario.id,
                officer.id
            );
        }
        for id in ["sima_yan", "sun_liang", "empress_yang_zhi", "xun_guan"] {
            assert!(
                !game.officers.contains_key(id),
                "{} prematurely includes {id}",
                scenario.id
            );
        }
    }
    let later = catalog.build_game("ad220", "cao_cao").unwrap();
    for id in [
        "ctk_5218_5b8f",
        "ctk_5f20_89d2",
        "huangfu_song",
        "ctk_5f20_8861",
    ] {
        assert!(
            !later.officers.contains_key(id),
            "{id} must be absent from 220"
        );
    }
    let mut early = catalog.build_game("ad180", "ma_teng").unwrap();
    assert_eq!(early.officers["ma_dai"].status, OfficerStatus::Minor);
    let command = Command {
        issuer_faction_id: "ma_teng".into(),
        city_id: early.officers["ma_dai"].city_id.clone().unwrap(),
        officer_id: Some("ma_dai".into()),
        kind: CommandKind::Train,
    };
    assert!(queue_player_command(&mut early, command).is_err());
}

#[test]
fn later_generations_arrive_at_their_first_office_with_profiles_family_and_save_support() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad220", "cao_cao").unwrap();
    assert!(!game.officers.contains_key("yang_hu"));
    assert!(!game.officers.contains_key("du_yu"));
    game.year = 255;
    game.month = 11;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    for id in ["yang_hu", "du_yu"] {
        assert!(!game.officers.contains_key(id));
    }
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    for (id, age) in [("yang_hu", 35), ("du_yu", 34)] {
        let officer = &game.officers[id];
        assert_eq!(officer.age_at(game.year), age);
        assert_eq!(officer.status, OfficerStatus::Active);
        assert_eq!(officer.faction_id, "cao_cao");
        assert_eq!(officer.city_id.as_deref(), Some("luoyang"));
        assert!(officer.profile.as_ref().unwrap().biography.chars().count() > 30);
        assert!(officer.age_is_estimated());
    }
    let yang = game.officers["yang_hu"].profile.as_ref().unwrap();
    assert!(
        yang.relationships
            .iter()
            .any(|relationship| relationship.target_id == "yang_huiyu"
                && relationship.kind == OfficerRelationshipKind::Sibling)
    );
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("later", "后期人物", &game).unwrap();
    assert_eq!(saves.load_slot("later").unwrap(), game);
}

#[test]
fn premature_events_wait_for_birth_and_past_deaths_cannot_reenter_a_new_campaign() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    build_history_database(&path).unwrap();
    runtime().block_on(async {
        let pool = open_pool(&path).await;
        sqlx::raw_sql(
            "INSERT INTO officer_life_events
            (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes) VALUES
            ('test_premature', 'yang_hu', 190, 1, 'Appear', 'cao_cao', 'xuchang', 'test'),
            ('test_past_death', 'ctk_5218_5b8f', 220, 2, 'Appear', 'cao_cao', 'xuchang', 'test')",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
    });
    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let mut game = catalog.build_game("ad220", "cao_cao").unwrap();
    assert!(!game.officers.contains_key("yang_hu"));
    assert!(!game.applied_event_ids.contains("test_premature"));
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert!(!game.officers.contains_key("ctk_5218_5b8f"));
    assert!(game.applied_event_ids.contains("test_past_death"));
    assert!(!game.officers.contains_key("yang_hu"));
    game.month = 12;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.year, 221);
    assert_eq!(game.officers["yang_hu"].status, OfficerStatus::Minor);
    assert!(game.applied_event_ids.contains("test_premature"));
}

#[test]
fn late_wei_commanders_follow_their_documented_postings() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let game = catalog.build_game("ad220", "cao_cao").unwrap();
    assert_eq!(
        game.officers["deng_ai"].city_id.as_deref(),
        Some("yingchuan")
    );

    let mut game = catalog.build_game("ad234", "cao_cao").unwrap();
    assert_eq!(
        game.officers["chen_tai"].city_id.as_deref(),
        Some("luoyang")
    );
    let assignments: &[(_, &[_])] = &[
        ((241, 1), &[("deng_ai", "shouchun")]),
        ((242, 1), &[("chen_tai", "jinyang")]),
        ((243, 1), &[("zhong_hui", "luoyang")]),
        ((249, 1), &[("deng_ai", "longxi"), ("chen_tai", "changan")]),
        ((253, 1), &[("ctk_5f20_7279", "hefei")]),
        ((256, 1), &[("chen_tai", "luoyang")]),
        ((263, 5), &[("zhong_hui", "changan"), ("du_yu", "changan")]),
        ((269, 2), &[("yang_hu", "xiangyang")]),
        ((278, 11), &[("du_yu", "xiangyang")]),
    ];
    for &((year, month), postings) in assignments {
        (game.year, game.month) = if month == 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        };
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert_eq!((game.year, game.month), (year, month));
        for &(officer_id, city_id) in postings {
            let officer = &game.officers[officer_id];
            assert_eq!(officer.faction_id, "cao_cao", "{officer_id} in {year}");
            assert_eq!(
                officer.city_id.as_deref(),
                Some(city_id),
                "{officer_id} in {year}"
            );
        }
    }
    let histories = catalog.officer_histories().unwrap();
    for (id, biography_excerpt, source_title) in [
        ("deng_ai", "广开漕渠", "邓艾传"),
        ("zhong_hui", "秘书郎", "钟会传"),
        ("yang_hu", "陆抗", "羊祜传"),
        ("du_yu", "镇西长史", "杜预传"),
        ("ctk_5f20_7279", "乐方", "齐王芳纪裴注引《魏略》"),
        ("chen_tai", "狄道", "陈群传附陈泰事迹"),
    ] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.biography.contains(biography_excerpt), "{id}");
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|entry| entry.title.ends_with(source_title)),
            "{id}"
        );
    }
    let chen_tai = catalog.officer_profile("chen_tai").unwrap().unwrap();
    assert_eq!(chen_tai.birth_year, None);
    assert_eq!(chen_tai.death_year, Some(260));
    assert!(
        chen_tai
            .relationships
            .iter()
            .any(|relationship| relationship.target_id == "chen_qun"
                && relationship.kind == OfficerRelationshipKind::ParentChild)
    );
}

#[test]
fn reviewed_sima_family_and_wei_emperors_enter_in_their_historical_stages() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    let mut game = catalog.build_game("ad234", "cao_cao").unwrap();
    for (id, city) in [("sima_fu", "luoyang"), ("zhang_chunhua", "henei")] {
        assert_eq!(game.officers[id].city_id.as_deref(), Some(city));
    }

    for (id, year, month, status, event_title) in [
        ("sima_shi", 238, 1, OfficerStatus::Active, "景帝纪"),
        ("sima_zhao", 238, 1, OfficerStatus::Active, "文帝纪"),
        ("cao_fang", 239, 1, OfficerStatus::Minor, "齐王芳纪"),
        ("sima_yan", 254, 1, OfficerStatus::Active, "武帝纪"),
        ("cao_mao", 254, 10, OfficerStatus::Minor, "高贵乡公纪"),
        ("cao_huan", 260, 6, OfficerStatus::Minor, "陈留王纪"),
        ("sima_you", 264, 1, OfficerStatus::Minor, "齐献王攸传"),
    ] {
        if (game.year, game.month) != (year, month) {
            assert!(
                !game.officers.contains_key(id),
                "{id} before first appearance"
            );
            (game.year, game.month) = if month == 1 {
                (year - 1, 12)
            } else {
                (year, month - 1)
            };
            resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        }
        let officer = &game.officers[id];
        assert_eq!((game.year, game.month), (year, month));
        assert_eq!(officer.city_id.as_deref(), Some("luoyang"), "{id}");
        assert_eq!(officer.status, status, "{id}");
        let profile = officer.profile.as_ref().unwrap();
        assert!(profile.birth_year_estimated, "{id}");
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|source| source.title.ends_with(event_title)),
            "{id}"
        );
        if id.starts_with("cao_") {
            assert!(profile.tags.iter().any(|tag| tag == "role:emperor"), "{id}");
            assert!(
                queue_player_command(
                    &mut game,
                    Command {
                        issuer_faction_id: "cao_cao".into(),
                        city_id: "luoyang".into(),
                        officer_id: Some(id.into()),
                        kind: CommandKind::Train,
                    }
                )
                .is_err(),
                "{id} is underage"
            );
        }
    }
    assert_eq!(game.officers["cao_fang"].status, OfficerStatus::Active);
    assert_eq!(game.officers["cao_mao"].status, OfficerStatus::Active);
    assert_eq!(game.officers["cao_huan"].status, OfficerStatus::Active);
    assert!(
        game.applied_event_ids
            .contains("chronology_016_death_cao_mao")
    );
}

#[test]
fn late_wu_rulers_and_officials_join_and_move_as_their_service_begins() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad234", "sun_quan").unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, title) in [
        ("sun_liang", "孙亮传"),
        ("sun_xiu", "孙休传"),
        ("sun_hao", "孙皓传"),
        ("zhuge_ke", "诸葛恪传"),
        ("sun_jun", "孙峻传"),
        ("sun_chen", "孙綝传"),
        ("teng_yin", "滕胤传"),
        ("puyang_xing", "濮阳兴传"),
        ("ctk_5f20_5e03", "孙休传与孙皓传"),
    ] {
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|source| source.title.ends_with(title)),
            "{id}"
        );
    }
    assert_eq!(
        game.officers["zhuge_ke"].city_id.as_deref(),
        Some("jiangxia")
    );
    assert!(!game.officers.contains_key("puyang_xing"));
    assert!(!game.officers.contains_key("sun_liang"));
    for id in ["zhuge_ke", "teng_yin"] {
        let appearance = histories[id]
            .events
            .iter()
            .find(|entry| entry.event.kind == LifeEventKind::Appear)
            .unwrap();
        assert_eq!((appearance.event.year, appearance.event.month), (221, 11));
    }
    let stages: &[(_, &[_])] = &[
        ((234, 7), &[("zhuge_ke", "jiangxia")]),
        ((234, 8), &[("zhuge_ke", "danyang")]),
        ((250, 1), &[("puyang_xing", "kuaiji")]),
        (
            (251, 10),
            &[("zhuge_ke", "jiangxia"), ("teng_yin", "jianye")],
        ),
        ((251, 12), &[("zhuge_ke", "jianye")]),
        ((252, 4), &[("sun_liang", "jianye"), ("sun_jun", "jianye")]),
        ((254, 1), &[("ctk_5f20_5e03", "kuaiji")]),
        ((256, 9), &[("sun_chen", "jianye")]),
        (
            (258, 10),
            &[
                ("sun_xiu", "jianye"),
                ("puyang_xing", "jianye"),
                ("ctk_5f20_5e03", "jianye"),
            ],
        ),
        ((264, 7), &[("sun_hao", "jianye")]),
        ((265, 9), &[("sun_hao", "jiangxia")]),
        ((266, 12), &[("sun_hao", "jianye")]),
    ];
    for &((year, month), postings) in stages {
        (game.year, game.month) = if month == 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        };
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert_eq!((game.year, game.month), (year, month));
        for &(id, city) in postings {
            let officer = &game.officers[id];
            assert_eq!(officer.faction_id, "sun_quan", "{id}");
            assert_eq!(officer.city_id.as_deref(), Some(city), "{id} in {year}");
        }
        if (year, month) == (252, 4) {
            assert_eq!(game.officers["sun_liang"].status, OfficerStatus::Minor);
            assert!(
                queue_player_command(
                    &mut game,
                    Command {
                        issuer_faction_id: "sun_quan".into(),
                        city_id: "jianye".into(),
                        officer_id: Some("sun_liang".into()),
                        kind: CommandKind::Train,
                    }
                )
                .is_err()
            );
        }
    }
    for id in ["sun_liang", "sun_xiu", "sun_hao"] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.tags.iter().any(|tag| tag == "role:emperor"), "{id}");
    }
    assert!(game.applied_event_ids.contains("review_058_sun_chen_death"));
    assert!(
        game.applied_event_ids
            .contains("review_059_puyang_xing_death")
    );
}

#[test]
fn undated_officers_keep_the_same_estimated_age_after_later_service_events() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    build_history_database(&path).unwrap();
    runtime().block_on(async {
        let pool = open_pool(&path).await;
        sqlx::query("INSERT INTO officer_life_events
            (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
            VALUES ('test_later_service', 'huangfu_song', 190, 2, 'ServeFaction', 'cao_cao', 'xuchang', 'test')")
            .execute(&pool).await.unwrap();
        pool.close().await;
    });
    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let mut game = catalog.build_game("ad190", "cao_cao").unwrap();
    let birth = game.officers["huangfu_song"].birth_year;
    assert!(game.officers["huangfu_song"].age_is_estimated());
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["huangfu_song"].birth_year, birth);
    assert_eq!(game.officers["huangfu_song"].faction_id, "cao_cao");
    let later = catalog.build_game("ad200", "cao_cao").unwrap();
    assert!(!later.officers.contains_key("huangfu_song"));
}

#[test]
fn estimated_dates_remain_explicit_in_editing_and_serialization() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("bo_cai").unwrap().unwrap();
    assert!(profile.birth_year_estimated);
    let mut update = OfficerProfileUpdate::from_profile(&profile);
    assert!(update.birth_year_estimated);
    let changed = catalog.update_officer_profile("bo_cai", &update).unwrap();
    assert_eq!(changed, profile);
    update.death_year = Some(100);
    assert!(
        catalog
            .update_officer_profile("bo_cai", &update)
            .unwrap_err()
            .to_string()
            .contains("生年不能晚于卒年")
    );
    let json = serde_json::to_value(&profile).unwrap();
    let loaded: OfficerProfile = serde_json::from_value(json).unwrap();
    assert_eq!(loaded, profile);
    for id in ["yang_hu", "du_yu"] {
        assert!(
            catalog
                .officer_profile(id)
                .unwrap()
                .unwrap()
                .birth_year_estimated
        );
    }
    assert!(
        catalog
            .officer_profile("zuo_fen")
            .unwrap()
            .unwrap()
            .birth_year_estimated
    );
    assert_eq!(
        catalog
            .officer_profile("cao_huan")
            .unwrap()
            .unwrap()
            .death_year,
        None
    );
}

#[test]
fn regional_followup_migrates_an_existing_chronology_catalog_without_erasing_edits() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version <= 16)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        assert_eq!(query_count(&pool, "officers").await, 450);
        sqlx::query("UPDATE officers SET notes = '保留用户校订' WHERE id = 'liu_bei'")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;
    });
    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    assert_eq!(catalog.officer_profiles().unwrap().len(), 474);
    assert_eq!(
        catalog.officer_profile("liu_bei").unwrap().unwrap().notes,
        "保留用户校订"
    );
    assert!(catalog.officer_profile("xu_jing").unwrap().is_some());
    for id in ["zhang_xingcai", "bai_lingyun"] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.tags.contains(&"basis:fiction".to_string()));
        assert!(!profile.tags.contains(&"basis:tradition".to_string()));
        assert_eq!(profile.confidence, SourceConfidence::Low);
    }
}

#[test]
fn early_liu_bei_starts_have_a_funded_roster_instead_of_later_shu_generations() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in ["ad190", "ad200"] {
        let game = catalog.build_game(scenario, "liu_bei").unwrap();
        for id in [
            "fei_yi",
            "dong_yun",
            "wang_ping",
            "qiao_zhou",
            "fu_qian",
            "zhuge_shang",
            "guan_tong",
            "guan_yi",
            "meng_huo",
            "zhu_rong",
        ] {
            assert!(
                !game.officers.contains_key(id),
                "{scenario}: premature {id}"
            );
        }
        for city in game.cities_for_faction("liu_bei") {
            let projection = city_monthly_projection(&game, city);
            assert!(
                city.gold + projection.net_gold.min(0) * 3 >= 80,
                "{scenario}/{} cannot fund three quiet months: gold={} delta={} salary={}",
                city.id,
                city.gold,
                projection.net_gold,
                projection.officer_salary
            );
        }
    }
    let early = catalog.build_game("ad200", "liu_bei").unwrap();
    assert!(early.officers["liu_bei"].is_active());
    assert!(early.officers["guan_yu"].is_active());
    assert!(early.officers["zhang_fei"].is_active());
    let later = catalog.build_game("ad220", "liu_bei").unwrap();
    for id in ["zhuge_liang", "fei_yi", "dong_yun", "wang_ping"] {
        assert!(later.officers[id].is_active(), "missing later officer {id}");
    }
    assert!(!later.officers.contains_key("guan_ping"));
    // Unknown documentary dates stay unknown even when entry dates are staged.
    assert_eq!(
        catalog
            .officer_profile("fei_yi")
            .unwrap()
            .unwrap()
            .birth_year,
        None
    );
}

#[test]
fn nanzhong_characters_enter_as_recruitable_talent_once_and_survive_reload() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad220", "liu_bei").unwrap();
    assert!(!game.factions.contains_key(WILD_FACTION_ID));
    assert!(!game.officers.contains_key("meng_huo"));
    let entry = catalog
        .life_events_until(225, 1)
        .unwrap()
        .into_iter()
        .find(|event| event.id == "expansion_003_start_meng_huo")
        .unwrap();
    assert_eq!(entry.year, 225);
    assert_eq!(entry.faction_id.as_deref(), Some(WILD_FACTION_ID));
    assert_eq!(entry.city_id.as_deref(), Some("jiangyang"));
    game.year = 224;
    game.month = 12;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    for id in ["meng_huo", "zhu_rong", "wutugu", "hua_man", "bao_sanniang"] {
        let officer = &game.officers[id];
        assert_eq!(officer.status, OfficerStatus::Wild);
        assert_eq!(officer.faction_id, WILD_FACTION_ID);
        // Normal monthly wandering can move a newly arrived wild officer along a road.
        assert!(
            officer
                .city_id
                .as_ref()
                .is_some_and(|id| game.cities.contains_key(id))
        );
    }
    let count = game.officers.len();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("nanzhong", "南中人才", &game).unwrap();
    let mut loaded = saves.load_slot("nanzhong").unwrap();
    assert_eq!(loaded, game);
    resolve_command_batch_with_history(&mut loaded, Vec::new(), &catalog);
    assert_eq!(loaded.officers.len(), count);
    assert!(
        loaded
            .applied_event_ids
            .contains("expansion_003_start_meng_huo")
    );
}

#[test]
fn story_portrayals_do_not_use_historical_tags_or_unqualified_marriage_claims() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for (id, basis) in [
        ("zhou_cang", "basis:romance"),
        ("guan_suo", "basis:tradition"),
        ("ma_yunlu", "basis:fiction"),
    ] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.tags.iter().any(|tag| tag == basis));
        assert!(!profile.tags.iter().any(|tag| tag == "basis:history"));
    }
    let profile = catalog.officer_profile("ma_yunlu").unwrap().unwrap();
    assert_eq!(profile.confidence, SourceConfidence::Low);
    assert_eq!(profile.name, "马云騄");
    assert_eq!((profile.birth_year, profile.death_year), (None, None));
    assert!(profile.biography.contains("反三国演义"));
    assert!(profile.biography.contains("敦煌公主"));
    assert!(
        profile
            .relationships
            .iter()
            .all(|relationship| relationship.confidence == SourceConfidence::Low)
    );

    for (relative, kind, chapter) in [
        ("ma_teng", OfficerRelationshipKind::ParentChild, "第八回"),
        ("ma_chao", OfficerRelationshipKind::Sibling, "第八回"),
        ("zhao_yun", OfficerRelationshipKind::Spouse, "第十回"),
    ] {
        for (from, to) in [("ma_yunlu", relative), (relative, "ma_yunlu")] {
            assert!(
                catalog.officer_relationships(from).unwrap().iter().any(
                    |relationship| relationship.target_id == to
                        && relationship.kind == kind
                        && relationship.confidence == SourceConfidence::Low
                        && relationship.notes.contains(chapter)
                ),
                "{from} -> {to}"
            );
        }
    }

    let histories = catalog.officer_histories().unwrap();
    let history = &histories["ma_yunlu"];
    assert_eq!(history.sources.len(), 5);
    for (chapter, url) in [
        ("第八回", "https://ubook.reader.qq.com/book-read/784956/9"),
        ("第十回", "https://ubook.reader.qq.com/book-read/784956/11"),
        (
            "第四十六回",
            "https://ubook.reader.qq.com/book-read/784956/47",
        ),
        (
            "第五十八回",
            "https://ubook.reader.qq.com/book-read/784956/59",
        ),
        (
            "第六十回",
            "https://ubook.reader.qq.com/book-read/784956/61",
        ),
    ] {
        assert!(history.sources.iter().any(|source| {
            source.title.ends_with(chapter) && source.url.as_deref() == Some(url)
        }));
    }
    let entry = &history
        .events
        .iter()
        .find(|entry| entry.event.kind == LifeEventKind::Appear)
        .unwrap()
        .event;
    assert_eq!((entry.year, entry.month), (211, 1));
    assert_eq!(entry.city_id.as_deref(), Some("wuwei"));
    assert_eq!(entry.faction_id.as_deref(), Some("ma_teng"));
}

#[test]
fn ma_yunlu_novel_review_preserves_custom_catalog_fields_and_sources() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version < 121)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        sqlx::raw_sql(
            "UPDATE officers SET name = '马氏', biography = '自订生平'
             WHERE id = 'ma_yunlu';
             UPDATE officer_external_ids SET notes = '自订书目'
             WHERE officer_id = 'ma_yunlu' AND source = 'service_chronology_116';
             UPDATE officer_relationships SET notes = '自订婚配'
             WHERE source_officer_id = 'ma_yunlu' AND target_officer_id = 'zhao_yun';",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
    });

    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let profile = catalog.officer_profile("ma_yunlu").unwrap().unwrap();
    assert_eq!(profile.name, "马氏");
    assert_eq!(profile.biography, "自订生平");
    assert!(profile.notes.contains("第八回"));
    assert!(profile.relationships.iter().any(|relationship| {
        relationship.target_id == "zhao_yun" && relationship.notes == "自订婚配"
    }));
    assert!(
        catalog.officer_histories().unwrap()["ma_yunlu"]
            .sources
            .iter()
            .any(|source| source.notes == "自订书目")
    );
}

#[test]
fn bao_sanniang_profile_cites_the_ming_print_and_its_illustrations() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("bao_sanniang").unwrap().unwrap();
    assert!(profile.biography.contains("双刀"));
    assert!(profile.biography.contains("鲍凯"));
    assert!(profile.notes.contains("1979 年"));
    assert!(profile.tags.iter().any(|tag| tag == "basis:tradition"));
    assert_eq!((profile.birth_year, profile.death_year), (None, None));
    assert!(profile.native_place.is_none());

    let histories = catalog.officer_histories().unwrap();
    let history = &histories["bao_sanniang"];
    assert_eq!(history.sources.len(), 3);
    for title in ["影印本版权页", "鲍三娘出庄比武", "鲍三娘与关索成婚"] {
        assert!(history.sources.iter().any(|source| {
            source.title.ends_with(title)
                && source
                    .url
                    .as_deref()
                    .is_some_and(|url| url.starts_with("https://"))
        }));
    }
    for (from, to) in [("bao_sanniang", "guan_suo"), ("guan_suo", "bao_sanniang")] {
        assert!(
            catalog
                .officer_relationships(from)
                .unwrap()
                .iter()
                .any(|relationship| relationship.target_id == to
                    && relationship.kind == OfficerRelationshipKind::Spouse
                    && relationship.confidence == SourceConfidence::Low
                    && relationship.notes.contains("前集"))
        );
    }
}

#[test]
fn roster_migration_preserves_edits_and_does_not_rewrite_an_existing_campaign() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version <= 17)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        sqlx::query("UPDATE officers SET politics = 93 WHERE id = 'fei_yi'")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;
    });
    let catalog = SqliteHistoricalCatalog::open(&path).unwrap();
    let original = catalog.build_game("ad200", "liu_bei").unwrap();
    assert!(original.officers["fei_yi"].is_active());
    let saves = SaveManager::new(temp.path().join("saves"));
    saves.save_slot("legacy", "旧班底", &original).unwrap();
    drop(catalog);
    let updated = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    assert_eq!(
        updated
            .officer_profile("fei_yi")
            .unwrap()
            .unwrap()
            .stats
            .politics,
        93
    );
    assert!(
        !updated
            .build_game("ad200", "liu_bei")
            .unwrap()
            .officers
            .contains_key("fei_yi")
    );
    assert_eq!(saves.load_slot("legacy").unwrap(), original);
}

#[test]
fn scenario_titles_match_the_opening_period() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let scenarios = catalog.scenarios().unwrap();
    let coalition = scenarios
        .iter()
        .find(|scenario| scenario.id == "ad190")
        .unwrap();
    assert_eq!(coalition.full_name(), "初平元年 群雄讨董");
    let three_kingdoms = scenarios
        .iter()
        .find(|scenario| scenario.id == "ad220")
        .unwrap();
    assert_eq!(three_kingdoms.full_name(), "延康元年 三分争衡");
    let game = catalog.build_game("ad220", "cao_cao").unwrap();
    assert_eq!(game.scenario_title(), "三分争衡");
}

#[test]
fn all_facility_kinds_have_valid_specs() {
    assert!(ALL_FACILITY_KINDS.contains(&FacilityKind::Medical));
    for kind in ALL_FACILITY_KINDS {
        let cost = facility_upgrade_cost(kind, 1);
        assert!(cost.gold > 0);
        assert!(cost.food >= 0);
        assert!(cost.materials > 0);
        let facility = CityFacility { kind, level: 1 };
        let json = serde_json::to_string(&facility).unwrap();
        let loaded: CityFacility = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded, facility);
    }
}

async fn open_pool(path: &Path) -> sqlx::SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(false)
        .foreign_keys(true);
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap()
}

async fn query_count(pool: &sqlx::SqlitePool, table: &str) -> i64 {
    let sql = format!("SELECT count(*) AS count FROM {table}");
    query_count_sql(pool, &sql).await
}

async fn query_count_sql(pool: &sqlx::SqlitePool, sql: &str) -> i64 {
    sqlx::query(sql).fetch_one(pool).await.unwrap().get("count")
}

async fn applied_sqlx_migration_versions(pool: &sqlx::SqlitePool) -> Vec<i64> {
    sqlx::query("SELECT version FROM _sqlx_migrations ORDER BY version")
        .fetch_all(pool)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get("version"))
        .collect()
}

#[test]
fn history_database_builds_with_integrity_counts_and_indexes() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    build_history_database(&path).unwrap();

    runtime().block_on(async {
        let pool = open_pool(&path).await;
        assert_eq!(
            applied_sqlx_migration_versions(&pool).await,
            [
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
                24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44,
                45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
                65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84,
                85, 86, 87, 88, 89, 90, 92, 93, 94, 96, 97, 98, 99, 100, 102, 103, 104, 107, 108,
                109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125
            ]
        );

        let fk_rows = sqlx::query("PRAGMA foreign_key_check")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert!(fk_rows.is_empty());

        let city_count = query_count(&pool, "cities").await;
        let officer_count = query_count(&pool, "officers").await;
        assert!((60..=90).contains(&city_count));
        assert_eq!(officer_count, 474);
        let unreviewed: Vec<String> = sqlx::query_scalar(
            "SELECT officer.id FROM officers officer
             WHERE NOT EXISTS (
                 SELECT 1 FROM officer_external_ids source
                 WHERE source.officer_id = officer.id
                   AND source.source GLOB 'service_chronology_[0-9][0-9][0-9]'
             )
             ORDER BY officer.id",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        assert!(unreviewed.is_empty(), "Missing reviews: {unreviewed:?}");
        assert_eq!(
            query_count_sql(&pool, "SELECT count(*) AS count FROM officers WHERE gender = 'Male'")
                .await,
            401
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count FROM officers WHERE gender = 'Female'",
            )
            .await,
            73
        );
        assert_eq!(query_count(&pool, "scenarios").await, 6);
        assert_eq!(
            query_count_sql(&pool, "SELECT count(DISTINCT scenario_id) AS count FROM scenario_officer_postings").await,
            6
        );
        assert!(query_count(&pool, "officer_life_events").await >= officer_count);
        assert_eq!(query_count(&pool, "dynamic_event_templates").await, 120);
        assert_eq!(query_count(&pool, "dynamic_event_choices").await, 304);
        assert_eq!(query_count(&pool, "dynamic_event_choice_items").await, 30);
        assert_eq!(query_count(&pool, "event_stories").await, 27);
        assert_eq!(query_count(&pool, "event_story_chapters").await, 74);
        assert_eq!(query_count(&pool, "event_story_links").await, 54);
        assert_eq!(query_count(&pool, "event_choice_equipment").await, 29);
        assert_eq!(query_count(&pool, "scenario_story_openings").await, 9);
        assert_eq!(query_count(&pool, "technologies").await, 28);
        assert_eq!(query_count(&pool, "technology_prerequisites").await, 34);
        assert_eq!(query_count(&pool, "technology_effects").await, 56);
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM technologies t
                 WHERE NOT EXISTS (
                     SELECT 1
                     FROM technology_effects e
                     WHERE e.technology_id = t.id
                 )",
            )
            .await,
            0
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM technologies
                 WHERE branch NOT IN ('Military', 'Domestic')",
            )
            .await,
            0
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM dynamic_event_templates
                 WHERE polarity = 'Positive'",
            )
            .await,
            98
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM dynamic_event_templates
                 WHERE polarity = 'Negative'",
            )
            .await,
            22
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM dynamic_event_templates t
                 WHERE t.enabled = 1
                   AND NOT EXISTS (
                       SELECT 1
                       FROM dynamic_event_choices c
                       WHERE c.template_id = t.id
                         AND c.is_default = 1
                   )",
            )
            .await,
            0
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM dynamic_event_templates t
                 WHERE t.enabled = 1
                   AND (
                       SELECT count(*)
                       FROM dynamic_event_choices c
                       WHERE c.template_id = t.id
                   ) < 2",
            )
            .await,
            0
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM dynamic_event_templates t
                 WHERE t.enabled = 1
                   AND NOT EXISTS (
                       SELECT 1
                       FROM dynamic_event_choice_effects e
                       WHERE e.template_id = t.id
                   )",
            )
            .await,
            0
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officers
                 WHERE id = 'zhao_yun_early'
                    OR id LIKE 'supplemental_%'
                    OR name = '名不详'
                    OR notes LIKE '%低置信度补充人物%'",
            )
            .await,
            0
        );
        assert_eq!(
            sqlx::query("SELECT count(*) AS count FROM officers WHERE gender NOT IN ('Male', 'Female')")
                .fetch_one(&pool)
                .await
                .unwrap()
                .get::<i64, _>("count"),
            0
        );
        assert_eq!(
            sqlx::query(
                "SELECT count(*) AS count FROM officer_external_ids WHERE source = 'characters_of_the_three_kingdoms'",
            )
            .fetch_one(&pool)
            .await
            .unwrap()
            .get::<i64, _>("count"),
            81
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officer_tags
                 WHERE tag_id = 'batch:expansion_003'",
            )
            .await,
            263
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officers o
                 JOIN officer_tags t ON t.officer_id = o.id
                 WHERE t.tag_id = 'batch:expansion_003'
                   AND biography LIKE '%收录用于扩充三国时期群雄、宗族与幕府网络%'",
            )
            .await,
            0
        );
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officers
                 WHERE id = 'liu_bian'
                   AND biography LIKE '%弘农王%'",
            )
            .await,
            1
        );
        let zhang_daoling = sqlx::query(
            "SELECT name, biography
             FROM officers
             WHERE id = 'ctk_5f20_9053_9675'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(zhang_daoling.get::<String, _>("name"), "张道陵");
        assert!(zhang_daoling
            .get::<String, _>("biography")
            .contains("张陵后世称张道陵"));
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officers o
                 JOIN officer_tags t ON t.officer_id = o.id
                 WHERE t.tag_id = 'batch:expansion_003'
                   AND NOT EXISTS (
                       SELECT 1
                       FROM officer_external_ids e
                       WHERE e.officer_id = o.id
                   )",
            )
            .await,
            0
        );
        let officer_columns: BTreeSet<String> = sqlx::query("PRAGMA table_info(officers)")
            .fetch_all(&pool)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.get("name"))
            .collect();
        assert!(!officer_columns.contains("tags"));
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officer_tags
                 WHERE tag_id = 'female'
                    OR tag_id LIKE 'faction:%'
                    OR tag_id IN ('蜀', '魏', '东吴', '西晋')",
            )
            .await,
            0
        );
        assert!(query_count(&pool, "officer_tag_definitions").await >= 30);
        assert_eq!(query_count(&pool, "officer_tag_aliases").await, 55);
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officer_relationships r
                 WHERE r.relationship_kind IN ('ParentChild', 'Spouse', 'Sibling', 'SwornSibling', 'Enemy')
                   AND NOT EXISTS (
                       SELECT 1
                       FROM officer_relationships rev
                       WHERE rev.source_officer_id = r.target_officer_id
                         AND rev.target_officer_id = r.source_officer_id
                         AND rev.relationship_kind = r.relationship_kind
                   )",
            )
            .await,
            0
        );
        assert!(query_count(&pool, "officer_relationships").await >= 300);
        assert!(
            query_count_sql(
                &pool,
                "SELECT count(*) AS count
                 FROM officer_relationships
                 WHERE relationship_kind = 'Spouse'",
            )
            .await
                >= 100
        );
        assert!(
            sqlx::query("SELECT count(*) AS count FROM officer_life_events WHERE loyalty IS NOT NULL")
                .fetch_one(&pool)
                .await
                .unwrap()
                .get::<i64, _>("count")
                > 0
        );

        let indexes: BTreeSet<String> = sqlx::query("SELECT name FROM sqlite_master WHERE type = 'index'")
            .fetch_all(&pool)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.get("name"))
            .collect();
        for index in [
            "idx_roads_from",
            "idx_roads_to",
            "idx_scenario_city_states_scenario",
            "idx_scenario_city_states_faction",
            "idx_scenario_faction_states_scenario",
            "idx_officer_life_events_date",
            "idx_officer_life_events_officer",
            "idx_officers_name",
            "idx_officer_relationships_target",
            "idx_officer_relationships_kind",
            "idx_officer_external_ids_source",
            "idx_officer_tags_tag",
            "idx_officer_tags_officer",
            "idx_officer_tag_definitions_category",
            "idx_cities_province",
            "idx_dynamic_event_templates_enabled",
            "idx_dynamic_event_conditions_template",
            "idx_dynamic_event_weight_modifiers_template",
            "idx_dynamic_event_choices_template",
            "idx_dynamic_event_choice_requirements_choice",
            "idx_dynamic_event_choice_effects_choice",
            "idx_technologies_branch",
            "idx_technologies_ai_priority",
            "idx_technology_prerequisites_technology",
            "idx_technology_prerequisites_prerequisite",
            "idx_technology_effects_technology",
        ] {
            assert!(indexes.contains(index), "missing index {index}");
        }
        pool.close().await;
    });
}

#[test]
fn open_or_create_creates_database_and_runs_initial_migration() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("nested").join("database.sqlite");

    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();

    assert!(path.exists());
    assert_eq!(catalog.scenarios().unwrap().len(), 6);
    runtime().block_on(async {
        let pool = open_pool(&path).await;
        assert_eq!(
            applied_sqlx_migration_versions(&pool).await,
            [
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
                24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44,
                45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65,
                66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86,
                87, 88, 89, 90, 92, 93, 94, 96, 97, 98, 99, 100, 102, 103, 104, 107, 108, 109, 110,
                111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125
            ]
        );
        pool.close().await;
    });
}

#[test]
fn jiangxia_facilities_apply_to_new_campaigns_and_preserve_local_budget_edits() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version < 119)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        sqlx::query(
            "UPDATE scenario_city_states SET commerce = 270
             WHERE scenario_id = 'ad208' AND city_id = 'jiangxia'",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
    });

    let previous = SqliteHistoricalCatalog::open(&path).unwrap();
    let campaign = previous.build_game("ad208", "liu_bei").unwrap();
    let other_scenario = previous.build_game("ad200", "liu_bei").unwrap();
    assert!(campaign.cities["jiangxia"].has_facility(FacilityKind::Barracks));
    let saves = SaveManager::new(temp.path().join("saves"));
    saves.save_slot("jiangxia", "江夏开局", &campaign).unwrap();
    drop(previous);

    let updated = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let opening = updated.build_game("ad208", "liu_bei").unwrap();
    let city = &opening.cities["jiangxia"];
    assert_eq!(city.gold, 2400);
    assert_eq!(city.commerce, 270);
    assert_eq!(
        city.facilities
            .iter()
            .map(|facility| (facility.kind, facility.level))
            .collect::<Vec<_>>(),
        [
            (FacilityKind::Farmland, 2),
            (FacilityKind::Market, 4),
            (FacilityKind::TradeDepot, 4),
            (FacilityKind::Administration, 2)
        ]
    );
    let rival_opening = updated.build_game("ad208", "sun_quan").unwrap();
    assert_eq!(rival_opening.cities["jiangxia"], *city);
    assert!(
        updated.build_game("ad200", "liu_bei").unwrap().cities == other_scenario.cities,
        "the Jiangxia opening migration should not change other scenarios' cities"
    );
    assert_eq!(saves.load_slot("jiangxia").unwrap(), campaign);
}

#[test]
fn technology_catalog_loads_seed_tree_effects_and_ai_priority() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let technologies = catalog.technology_catalog().unwrap();

    assert_eq!(technologies.len(), 28);
    assert_eq!(
        technologies
            .specs_for_branch(TechnologyBranch::Military)
            .count(),
        14
    );
    assert_eq!(
        technologies
            .specs_for_branch(TechnologyBranch::Domestic)
            .count(),
        14
    );
    assert_eq!(
        technologies
            .first_id_for_branch(TechnologyBranch::Military)
            .map(String::as_str),
        Some("militia_drill")
    );
    assert_eq!(
        technologies
            .ai_research_specs()
            .next()
            .map(|spec| spec.id.as_str()),
        Some("household_registers")
    );

    let iron_weapons = technologies.spec("iron_weapons").unwrap();
    assert_eq!(iron_weapons.name, "铁制兵器");
    assert_eq!(
        iron_weapons.prerequisites,
        vec!["arsenal_logistics".to_string()]
    );
    assert!(iron_weapons.effects.iter().any(|effect| {
        effect.kind == TechnologyEffectKind::AttackPercent && effect.amount == 4
    }));

    let game = catalog.build_game("ad200", "liu_bei").unwrap();
    assert_eq!(game.technology_catalog.len(), 28);
}

#[test]
fn dynamic_event_catalog_loads_seed_templates() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let templates = catalog.dynamic_event_templates().unwrap();

    assert_eq!(templates.len(), 120);
    assert!(templates.iter().any(|template| {
        template.id == "famine"
            && template.kind == GameEventKind::Famine
            && template.conditions.iter().any(|condition| {
                condition.kind == DynamicEventConditionKind::CityFoodBelowPopulationThreshold
            })
    }));
    assert!(templates.iter().any(|template| {
        template.id == "border_dispute"
            && template.kind == GameEventKind::Diplomacy
            && template.target_scope == DynamicEventTargetScope::BorderCity
    }));
    for template in templates {
        assert!(template.enabled);
        assert!(template.choices.len() >= 2, "{}", template.id);
        assert_eq!(
            template
                .choices
                .iter()
                .filter(|choice| choice.is_default)
                .count(),
            1,
            "{}",
            template.id
        );
        assert!(
            template
                .choices
                .iter()
                .any(|choice| !choice.effects.dynamic.is_empty()),
            "{}",
            template.id
        );
    }
}

#[test]
fn village_books_migration_preserves_existing_rewards_and_validates_new_equipment_ids() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("before_village_books.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1).connect_with(
            SqliteConnectOptions::new().filename(&path).create_if_missing(true).foreign_keys(true)
        ).await.unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(migrator.iter().filter(|m| m.version <= 22).cloned().collect());
        migrator.run(&pool).await.unwrap();
        sqlx::raw_sql("UPDATE event_choice_equipment SET count = 2 WHERE template_id = 'settlement_charter';
            UPDATE officers SET notes = '保留人物校订' WHERE id = 'liu_bei';
            UPDATE dynamic_event_choices SET outcome_text = '保留旧故事后续' WHERE template_id = 'settlement_charter' AND choice_id = 'ledger';")
            .execute(&pool).await.unwrap();
        pool.close().await;
    });
    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let templates = catalog.dynamic_event_templates().unwrap();
    for (id, equipment) in [
        ("village_books_fields", EquipmentKind::FarmingManual),
        ("village_books_gates", EquipmentKind::DefensePlans),
    ] {
        let choice = templates
            .iter()
            .find(|template| template.id == id)
            .unwrap()
            .choices
            .iter()
            .find(|choice| choice.id == "copy")
            .unwrap();
        assert_eq!(choice.effects.city_equipment.get(&equipment), Some(&1));
    }
    let old = templates
        .iter()
        .find(|template| template.id == "settlement_charter")
        .unwrap()
        .choices
        .iter()
        .find(|choice| choice.id == "ledger")
        .unwrap();
    assert_eq!(
        old.effects
            .city_equipment
            .get(&EquipmentKind::AdministrativeLedger),
        Some(&2)
    );
    assert_eq!(old.outcome_text, "保留旧故事后续");
    runtime().block_on(async {
        let pool = open_pool(&path).await;
        assert_eq!(query_count(&pool, "event_choice_equipment").await, 29);
        let notes: String = sqlx::query_scalar("SELECT notes FROM officers WHERE id = 'liu_bei'").fetch_one(&pool).await.unwrap();
        assert_eq!(notes, "保留人物校订");
        assert!(sqlx::query("INSERT INTO event_choice_equipment VALUES ('village_books_fields', 'finish', 'unknown-gear', 1)").execute(&pool).await.is_err());
        assert!(sqlx::query("INSERT INTO event_choice_equipment VALUES ('village_books_fields', 'finish', 'farming-manual', 10)").execute(&pool).await.is_err());
        assert!(sqlx::query("INSERT INTO event_choice_equipment VALUES ('village_books_fields', 'missing-choice', 'farming-manual', 1)").execute(&pool).await.is_err());
        assert!(sqlx::query("PRAGMA foreign_key_check").fetch_all(&pool).await.unwrap().is_empty());
        pool.close().await;
    });
    drop(catalog);
    assert_eq!(
        SqliteHistoricalCatalog::open_or_create(&path)
            .unwrap()
            .dynamic_event_templates()
            .unwrap(),
        templates
    );
}

#[test]
fn supply_event_migration_preserves_existing_profile_and_unrelated_story_edits() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1).connect_with(
            SqliteConnectOptions::new().filename(&path).create_if_missing(true).foreign_keys(true)
        ).await.unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(migrator.iter().filter(|m| m.version <= 18).cloned().collect());
        migrator.run(&pool).await.unwrap();
        sqlx::query("UPDATE officers SET notes = '保留人物校订' WHERE id = 'liu_bei'").execute(&pool).await.unwrap();
        sqlx::query("UPDATE dynamic_event_templates SET detail = '保留地方剧情校订' WHERE id = 'spring_fair'").execute(&pool).await.unwrap();
        pool.close().await;
    });
    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    assert_eq!(
        catalog.officer_profile("liu_bei").unwrap().unwrap().notes,
        "保留人物校订"
    );
    let templates = catalog.dynamic_event_templates().unwrap();
    assert_eq!(
        templates
            .iter()
            .find(|t| t.id == "spring_fair")
            .unwrap()
            .detail,
        "保留地方剧情校订"
    );
    let famine = templates.iter().find(|t| t.id == "famine").unwrap();
    let choice = famine
        .choices
        .iter()
        .find(|c| c.id == "reserve_grain")
        .unwrap();
    assert_eq!(
        choice.requirements.city_items.get(&ItemKind::GrainVoucher),
        Some(&1)
    );
    assert_eq!(
        choice.effects.city_items.get(&ItemKind::GrainVoucher),
        Some(&-1)
    );
    drop(catalog);
    runtime().block_on(async {
        let pool = open_pool(&path).await;
        assert!(
            sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&pool)
                .await
                .unwrap()
                .is_empty()
        );
        pool.close().await;
    });
}

#[test]
fn local_supply_stories_snapshot_the_actual_governor_or_use_a_clerk_fallback() {
    let temp = tempfile::tempdir().unwrap();
    for template_id in ["supply_cooperative", "veteran_school"] {
        let path = temp.path().join(format!("{template_id}.sqlite"));
        build_history_database(&path).unwrap();
        runtime().block_on(async {
            let pool = open_pool(&path).await;
            sqlx::query("UPDATE dynamic_event_templates SET enabled = (id = ?1)")
                .bind(template_id)
                .execute(&pool)
                .await
                .unwrap();
            pool.close().await;
        });
        let catalog = SqliteHistoricalCatalog::open(&path).unwrap();
        for has_governor in [true, false] {
            let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
            game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
            let city = game.cities.get_mut("pingyuan").unwrap();
            city.commerce = 180;
            city.governor_id = has_governor.then(|| "liu_bei".into());
            let mut report = TurnReport::new(&game);
            trigger_dynamic_incidents(&mut game, &catalog, &mut report);
            let event = game
                .events
                .iter()
                .find(|e| e.template_id.as_deref() == Some(template_id))
                .unwrap();
            assert!(!event.detail.contains('{'));
            assert_eq!(
                event.officer_id.as_deref(),
                has_governor.then_some("liu_bei")
            );
            assert!(event.detail.contains(if has_governor {
                "太守刘备"
            } else {
                "本城吏员"
            }));
            assert!(event.detail.contains("本局地方见闻"));
            let old_detail = event.detail.clone();
            if has_governor {
                // Generated UI fixtures live outside player data. They deliberately
                // isolate one incident; they are not normal-campaign evidence.
                if template_id == "supply_cooperative" {
                    game.cities.get_mut("pingyuan").unwrap().gold = 150;
                    queue_player_command(
                        &mut game,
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
                } else {
                    game.city_items
                        .entry("pingyuan".into())
                        .or_default()
                        .insert(ItemKind::SilkGift, 1);
                }
                SaveManager::new(
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("target/event-supplies-qa-generated")
                        .join(format!("v{SAVE_VERSION}")),
                )
                .save_slot(
                    &format!("qa_{template_id}"),
                    &format!(
                        "界面验证 {}",
                        if template_id == "supply_cooperative" {
                            "商队合筹"
                        } else {
                            "老兵传习"
                        }
                    ),
                    &game,
                )
                .unwrap();
            }
            game.officers.get_mut("liu_bei").unwrap().name = "姓名已变".into();
            assert_eq!(game.events.last().unwrap().detail, old_detail);
        }
    }
}

#[test]
fn read_only_legacy_catalog_omits_outcomes_without_migrating_or_rewriting_data() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("legacy.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version <= 19)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        pool.close().await;
    });
    let before = std::fs::read(&path).unwrap();
    let catalog = SqliteHistoricalCatalog::open(&path).unwrap();
    let templates = catalog.dynamic_event_templates().unwrap();
    assert_eq!(templates.len(), 44);
    assert!(
        templates
            .iter()
            .flat_map(|template| &template.choices)
            .all(|choice| choice.outcome_text.is_empty())
    );
    drop(catalog);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    assert_eq!(catalog.dynamic_event_templates().unwrap().len(), 120);
}

#[test]
fn local_story_outcomes_snapshot_names_and_new_stories_have_safe_defaults() {
    let temp = tempfile::tempdir().unwrap();
    for template_id in ["winter_clothing", "public_accounts"] {
        let path = temp.path().join(format!("{template_id}.sqlite"));
        build_history_database(&path).unwrap();
        runtime().block_on(async {
            let pool = open_pool(&path).await;
            sqlx::query("UPDATE dynamic_event_templates SET enabled = (id = ?1)")
                .bind(template_id)
                .execute(&pool)
                .await
                .unwrap();
            pool.close().await;
        });
        let catalog = SqliteHistoricalCatalog::open(&path).unwrap();
        for has_governor in [true, false] {
            let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
            game.month = 11;
            game.turn = 11;
            game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
            let city = game.cities.get_mut("pingyuan").unwrap();
            city.governor_id = has_governor.then(|| "liu_bei".into());
            city.gold = 500;
            city.commerce = 180;
            city.order = 60;
            city.training = 60;
            for item in [ItemKind::SilkGift, ItemKind::ReliefSupplies] {
                game.city_items
                    .entry("pingyuan".into())
                    .or_default()
                    .insert(item, 1);
            }
            if template_id == "winter_clothing" {
                let mut autumn = game.clone();
                autumn.month = 10;
                autumn.turn = 10;
                let mut report = TurnReport::new(&autumn);
                trigger_dynamic_incidents(&mut autumn, &catalog, &mut report);
                assert!(autumn.events.is_empty());
            }
            let mut report = TurnReport::new(&game);
            trigger_dynamic_incidents(&mut game, &catalog, &mut report);
            let event = game.events.last().unwrap();
            assert_eq!(event.template_id.as_deref(), Some(template_id));
            assert!(event.detail.contains("本局虚构地方见闻"));
            assert_eq!(
                event.officer_id.as_deref(),
                has_governor.then_some("liu_bei")
            );
            let EventResolution::PendingDecision {
                choices,
                default_choice_id,
                ..
            } = &event.resolution
            else {
                panic!("Expected decision")
            };
            assert_eq!(choices.len(), 3);
            for choice in choices {
                assert!(!choice.outcome_text.contains('{'));
                assert!(choice.outcome_text.contains("平原"));
                if has_governor {
                    assert!(choice.outcome_text.contains("太守刘备"));
                } else {
                    assert!(choice.outcome_text.contains("本城吏员"));
                }
                if &choice.id == default_choice_id {
                    assert_eq!(choice.requirements, EventChoiceRequirements::default());
                    assert!(choice.effects.city_items.is_empty());
                    assert!(choice.effects.dynamic.iter().all(|effect| !matches!(
                        effect.kind,
                        DynamicEventEffectKind::CityGold
                            | DynamicEventEffectKind::CityFood
                            | DynamicEventEffectKind::CityMaterials
                    ) || effect.amount >= 0));
                }
            }
            let id = event.id.clone();
            let choice_id = if template_id == "winter_clothing" {
                "cloth"
            } else {
                "audit"
            };
            let expected_outcome = choices
                .iter()
                .find(|choice| choice.id == choice_id)
                .unwrap()
                .outcome_text
                .clone();
            if has_governor {
                SaveManager::new(
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("target/event-journal-qa-generated")
                        .join(format!("v{SAVE_VERSION}")),
                )
                .save_slot(
                    &format!("qa_{template_id}"),
                    &format!(
                        "剧情验证 · {}",
                        if template_id == "winter_clothing" {
                            "军属缝衣"
                        } else {
                            "府前核账"
                        }
                    ),
                    &game,
                )
                .unwrap();
                game.officers.get_mut("liu_bei").unwrap().name = "姓名已改".into();
            }
            resolve_event_decision(&mut game, &id, choice_id).unwrap();
            assert_eq!(game.events.last().unwrap().outcome_text, expected_outcome);
            assert!(
                !game
                    .events
                    .last()
                    .unwrap()
                    .outcome_text
                    .contains("姓名已改")
            );
        }
    }
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let templates = catalog.dynamic_event_templates().unwrap();
    assert_eq!(
        templates
            .iter()
            .flat_map(|template| &template.choices)
            .filter(|choice| !choice.outcome_text.is_empty())
            .count(),
        304
    );
}

#[test]
fn historical_road_network_matches_map_revisions() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let game = catalog.build_game("ad200", "liu_bei").unwrap();

    assert!(game.cities["pingyuan"].position.x > game.cities["shangdang"].position.x);
    assert!(game.are_adjacent("shangdang", "jinyang"));
    assert!(game.are_adjacent("pingyuan", "shangdang"));
    assert!(game.are_adjacent("pingyuan", "ye"));
    assert!(!game.are_adjacent("pingyuan", "ganling"));
    assert!(!game.are_adjacent("zhongshan", "ganling"));
    assert!(game.are_adjacent("zhongshan", "ye"));
    assert!(game.are_adjacent("yingchuan", "luoyang"));
    assert!(game.are_adjacent("yuzhang", "danyang"));
    assert!(!game.are_adjacent("yuzhang", "jianye"));
    assert!(game.are_adjacent("lingling", "cangwu"));
    assert!(game.are_adjacent("guiyang", "cangwu"));
    assert!(game.are_adjacent("yuzhang", "changsha"));
}

#[test]
fn all_local_choices_have_distinct_outcomes_with_supported_placeholders() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let templates = catalog.dynamic_event_templates().unwrap();
    let mut count = 0;
    for template in templates {
        let mut outcomes = BTreeSet::new();
        for choice in template.choices {
            assert!(
                !choice.outcome_text.trim().is_empty(),
                "{}:{}",
                template.id,
                choice.id
            );
            let plain = [
                "{city}",
                "{faction}",
                "{related_faction}",
                "{governor}",
                "{officer}",
            ]
            .into_iter()
            .fold(choice.outcome_text.clone(), |text, token| {
                text.replace(token, "")
            });
            assert!(
                !plain.contains(['{', '}', '\u{fffd}']),
                "{}:{}",
                template.id,
                choice.id
            );
            assert!(
                outcomes.insert(choice.outcome_text),
                "{} has repeated branch feedback",
                template.id
            );
            count += 1;
        }
    }
    assert_eq!(count, 304);
}

#[test]
fn narrative_migration_preserves_rules_edits_and_saved_pending_choices() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("stories.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1).connect_with(
            SqliteConnectOptions::new().filename(&path).create_if_missing(true).foreign_keys(true)
        ).await.unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(migrator.iter().filter(|m| m.version <= 20).cloned().collect());
        migrator.run(&pool).await.unwrap();
        sqlx::raw_sql("UPDATE officers SET notes = '保留人物校订' WHERE id = 'liu_bei';
            UPDATE dynamic_event_templates SET enabled = (id = 'horse_traders');
            UPDATE dynamic_event_templates SET detail = '保留商队剧情校订' WHERE id = 'horse_traders';
            UPDATE dynamic_event_choices SET description = '保留自订招募说明' WHERE template_id = 'horse_traders' AND choice_id = 'buy';
            UPDATE dynamic_event_choices SET outcome_text = '保留自订赈济后续' WHERE template_id = 'famine' AND choice_id = 'relief';")
            .execute(&pool).await.unwrap();
        pool.close().await;
    });
    let original_catalog = SqliteHistoricalCatalog::open(&path).unwrap();
    let original_templates = original_catalog.dynamic_event_templates().unwrap();
    let mut game = original_catalog.build_game("ad200", "liu_bei").unwrap();
    game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
    game.cities.get_mut("pingyuan").unwrap().commerce = 200;
    let mut report = TurnReport::new(&game);
    trigger_dynamic_incidents(&mut game, &original_catalog, &mut report);
    assert_eq!(game.events.last().unwrap().title, "马贩入市");
    assert!(matches!(
        game.events.last().unwrap().resolution,
        EventResolution::PendingDecision { .. }
    ));
    let saves = SaveManager::new(temp.path().join("saves"));
    saves.save_slot("legacy", "旧待决策剧情", &game).unwrap();
    drop(original_catalog);

    let updated = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let templates = updated.dynamic_event_templates().unwrap();
    let normalize = |mut templates: Vec<DynamicEventTemplate>| {
        templates.retain(|template| template.story.is_none());
        for template in &mut templates {
            template.title.clear();
            template.summary.clear();
            template.detail.clear();
            for choice in &mut template.choices {
                choice.label.clear();
                choice.description.clear();
                choice.outcome_text.clear();
            }
        }
        templates
    };
    assert_eq!(normalize(original_templates), normalize(templates.clone()));
    assert_eq!(
        updated.officer_profile("liu_bei").unwrap().unwrap().notes,
        "保留人物校订"
    );
    let horse = templates.iter().find(|t| t.id == "horse_traders").unwrap();
    assert_eq!(horse.detail, "保留商队剧情校订");
    assert_eq!(horse.title, "军需商队");
    let buy = horse.choices.iter().find(|c| c.id == "buy").unwrap();
    assert_eq!(buy.label, "购置军马");
    assert_eq!(buy.description, "保留自订招募说明");
    assert!(buy.outcome_text.is_empty());
    let famine = templates.iter().find(|t| t.id == "famine").unwrap();
    assert_eq!(
        famine
            .choices
            .iter()
            .find(|c| c.id == "relief")
            .unwrap()
            .outcome_text,
        "保留自订赈济后续"
    );
    assert!(
        !horse
            .choices
            .iter()
            .find(|c| c.id == "tax")
            .unwrap()
            .outcome_text
            .is_empty()
    );
    let mut restored = saves.load_slot("legacy").unwrap();
    assert_eq!(restored, game);
    let event_id = restored.events.last().unwrap().id.clone();
    resolve_event_decision(&mut restored, &event_id, "buy").unwrap();
    assert!(restored.events.last().unwrap().outcome_text.is_empty());
    assert_eq!(saves.load_slot("legacy").unwrap(), game);
    runtime().block_on(async {
        let pool = open_pool(&path).await;
        assert!(
            sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&pool)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            applied_sqlx_migration_versions(&pool).await.last(),
            Some(&125)
        );
        pool.close().await;
    });
}

#[test]
fn revised_incident_outcomes_render_snapshot_names_and_survive_resolution_and_reload() {
    let temp = tempfile::tempdir().unwrap();
    for template_id in ["horse_traders", "tax_register", "craft_festival"] {
        let path = temp.path().join(format!("{template_id}.sqlite"));
        build_history_database(&path).unwrap();
        runtime().block_on(async {
            let pool = open_pool(&path).await;
            sqlx::query("UPDATE dynamic_event_templates SET enabled = (id = ?1)")
                .bind(template_id)
                .execute(&pool)
                .await
                .unwrap();
            pool.close().await;
        });
        let catalog = SqliteHistoricalCatalog::open(&path).unwrap();
        for has_governor in [true, false] {
            let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
            game.cities.get_mut("xiapi").unwrap().faction_id = "cao_cao".into();
            let city = game.cities.get_mut("pingyuan").unwrap();
            city.commerce = 200;
            city.order = 75;
            city.gold = 500;
            city.governor_id = has_governor.then(|| "liu_bei".into());
            let mut report = TurnReport::new(&game);
            trigger_dynamic_incidents(&mut game, &catalog, &mut report);
            let event = game.events.last().unwrap();
            assert_eq!(event.template_id.as_deref(), Some(template_id));
            let EventResolution::PendingDecision {
                choices,
                default_choice_id,
                deadline_turn,
            } = &event.resolution
            else {
                panic!("expected incident");
            };
            let id = event.id.clone();
            let default_choice_id = default_choice_id.clone();
            let deadline_turn = *deadline_turn;
            for choice in choices {
                assert!(choice.outcome_text.contains("平原"));
                assert!(!choice.outcome_text.contains(['{', '}']));
                let mut branch = game.clone();
                branch.officers.get_mut("liu_bei").unwrap().name = "改名后".into();
                resolve_event_decision(&mut branch, &id, &choice.id).unwrap();
                assert_eq!(
                    branch.events.last().unwrap().outcome_text,
                    choice.outcome_text
                );
                let saves = SaveManager::new(temp.path().join("saves"));
                saves.save_slot("branch", "选择后续", &branch).unwrap();
                assert_eq!(saves.load_slot("branch").unwrap(), branch);
            }
            if template_id == "craft_festival" {
                let prize = choices.iter().find(|c| c.id == "prize").unwrap();
                assert!(prize.outcome_text.contains(if has_governor {
                    "太守刘备"
                } else {
                    "本城吏员"
                }));
            }
            let default_outcome = choices
                .iter()
                .find(|c| c.id == default_choice_id)
                .unwrap()
                .outcome_text
                .clone();
            game.turn = deadline_turn;
            expire_due_event_decisions(&mut game);
            assert_eq!(game.events.last().unwrap().outcome_text, default_outcome);
            assert!(matches!(
                game.events.last().unwrap().resolution,
                EventResolution::Expired { .. }
            ));
        }
    }
}

#[test]
fn officer_profiles_include_gender_biography_sources_and_relationships() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    let liu_bei = catalog.officer_profile("liu_bei").unwrap().unwrap();
    assert_eq!(liu_bei.gender, OfficerGender::Male);
    assert!(liu_bei.biography.contains("刘备"));
    assert!(liu_bei.relationships.iter().any(|relationship| {
        relationship.kind == OfficerRelationshipKind::SwornSibling
            && relationship.target_id == "guan_yu"
    }));
    assert!(liu_bei.relationships.iter().any(|relationship| {
        relationship.kind == OfficerRelationshipKind::Spouse && relationship.target_id == "lady_gan"
    }));

    let lady_gan = catalog.officer_profile("lady_gan").unwrap().unwrap();
    assert_eq!(lady_gan.gender, OfficerGender::Female);
    assert!(lady_gan.biography.contains("刘禅生母"));
}

#[test]
fn officer_profiles_bulk_load_tags_and_relationships() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    let profiles = catalog.officer_profiles().unwrap();
    let liu_bei = profiles
        .iter()
        .find(|profile| profile.id == "liu_bei")
        .unwrap();

    assert!(liu_bei.tags.iter().any(|tag| tag == "role:ruler"));
    assert!(liu_bei.relationships.iter().any(|relationship| {
        relationship.kind == OfficerRelationshipKind::SwornSibling
            && relationship.target_id == "guan_yu"
    }));
}

#[test]
fn update_officer_profile_persists_basic_fields() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("liu_bei").unwrap().unwrap();
    let mut update = OfficerProfileUpdate::from_profile(&profile);
    update.name = "刘玄德".to_string();
    update.courtesy_name = Some("玄德公".to_string());
    update.native_place = None;
    update.birth_year = Some(160);
    update.death_year = None;
    update.gender = OfficerGender::Male;
    update.stats = OfficerStats {
        leadership: 88,
        strength: 77,
        intelligence: 81,
        politics: 83,
        charm: 99,
    };
    update.tags = vec![
        "role:ruler".to_string(),
        "source:manual_curated".to_string(),
    ];
    update.confidence = SourceConfidence::Medium;
    update.biography = "编辑后的刘备生平摘要".to_string();
    update.notes = "编辑测试备注".to_string();

    let saved = catalog.update_officer_profile("liu_bei", &update).unwrap();
    let loaded = catalog.officer_profile("liu_bei").unwrap().unwrap();

    assert_eq!(saved, loaded);
    assert_eq!(loaded.name, "刘玄德");
    assert_eq!(loaded.courtesy_name.as_deref(), Some("玄德公"));
    assert_eq!(loaded.native_place, None);
    assert_eq!(loaded.birth_year, Some(160));
    assert_eq!(loaded.death_year, None);
    assert_eq!(loaded.stats.leadership, 88);
    assert_eq!(loaded.tags, ["role:ruler", "source:manual_curated"]);
    assert_eq!(loaded.confidence, SourceConfidence::Medium);
    assert_eq!(loaded.biography, "编辑后的刘备生平摘要");
    assert_eq!(loaded.notes, "编辑测试备注");
}

#[test]
fn update_officer_profile_rejects_invalid_values() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("liu_bei").unwrap().unwrap();

    let mut blank_name = OfficerProfileUpdate::from_profile(&profile);
    blank_name.name = "   ".to_string();
    assert!(
        catalog
            .update_officer_profile("liu_bei", &blank_name)
            .is_err()
    );

    let mut zero_stat = OfficerProfileUpdate::from_profile(&profile);
    zero_stat.stats.leadership = 0;
    assert!(
        catalog
            .update_officer_profile("liu_bei", &zero_stat)
            .is_err()
    );

    let mut unknown_tag = OfficerProfileUpdate::from_profile(&profile);
    unknown_tag.tags = vec!["not_a_real_tag".to_string()];
    let error = catalog
        .update_officer_profile("liu_bei", &unknown_tag)
        .unwrap_err()
        .to_string();
    assert!(error.contains("未知武将标签"));
}

#[test]
fn update_officer_profile_keeps_ids_relationships_sources_and_events() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    build_history_database(&path).unwrap();

    let before = runtime().block_on(async {
        let pool = open_pool(&path).await;
        let counts = (
            query_count(&pool, "officer_external_ids").await,
            query_count(&pool, "officer_relationships").await,
            query_count(&pool, "officer_life_events").await,
        );
        pool.close().await;
        counts
    });

    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let profile = catalog.officer_profile("liu_bei").unwrap().unwrap();
    let mut update = OfficerProfileUpdate::from_profile(&profile);
    update.name = "刘备编辑".to_string();
    catalog.update_officer_profile("liu_bei", &update).unwrap();
    drop(catalog);

    runtime().block_on(async {
        let pool = open_pool(&path).await;
        let after = (
            query_count(&pool, "officer_external_ids").await,
            query_count(&pool, "officer_relationships").await,
            query_count(&pool, "officer_life_events").await,
        );
        assert_eq!(after, before);
        assert!(
            sqlx::query("UPDATE officers SET gender = 'Unknown' WHERE id = 'liu_bei'")
                .execute(&pool)
                .await
                .is_err()
        );
        assert_eq!(
            sqlx::query("SELECT id FROM officers WHERE name = '刘备编辑'")
                .fetch_one(&pool)
                .await
                .unwrap()
                .get::<String, _>("id"),
            "liu_bei"
        );
        pool.close().await;
    });
}

#[test]
fn biography_review_covers_the_roster_and_preserves_local_edits_and_saves() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("biographies.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version <= 23)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        sqlx::query(
            "UPDATE officers SET biography = '玩家自订传记', birth_year = 162
             WHERE id = 'liu_bei'",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
    });

    let previous = SqliteHistoricalCatalog::open(&path).unwrap();
    let game = previous.build_game("ad200", "liu_bei").unwrap();
    drop(previous);
    let saves = SaveManager::new(temp.path().join("saves"));
    saves.save_slot("legacy", "旧资料战役", &game).unwrap();

    let updated = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let profiles = updated.officer_profiles().unwrap();
    assert_eq!(profiles.len(), 474);
    assert!(
        profiles
            .iter()
            .all(|profile| !profile.biography.trim().is_empty())
    );
    let liu = updated.officer_profile("liu_bei").unwrap().unwrap();
    assert_eq!(liu.biography, "玩家自订传记");
    assert_eq!(liu.birth_year, Some(162));
    assert!(!liu.birth_year_estimated);
    assert!(liu.notes.contains("三国志"));

    let zhang = updated.officer_profile("ctk_5f20_8861").unwrap().unwrap();
    assert_eq!((zhang.birth_year, zhang.death_year), (None, None));
    assert!(zhang.courtesy_name.is_none() && zhang.native_place.is_none());
    assert!(zhang.biography.contains("张鲁的父亲"));
    assert!(zhang.relationships.iter().any(|relation| {
        relation.target_id == "zhang_lu" && relation.kind == OfficerRelationshipKind::ParentChild
    }));
    assert!(zhang.relationships.iter().all(|relation| {
        relation.target_id != "ctk_5f20_536b"
            || relation.kind != OfficerRelationshipKind::ParentChild
    }));
    let fan = updated.officer_profile("lady_fan").unwrap().unwrap();
    assert!(fan.relationships.iter().all(|relation| {
        relation.target_id != "zhao_fan" || relation.kind != OfficerRelationshipKind::Spouse
    }));
    let dong = updated.officer_profile("dong_bai").unwrap().unwrap();
    assert!(dong.biography.contains("董卓之孙女"));
    assert!(dong.relationships.iter().all(|relation| {
        relation.target_id != "dong_zhuo" || relation.kind != OfficerRelationshipKind::ParentChild
    }));
    assert_eq!(saves.load_slot("legacy").unwrap(), game);
    drop(updated);

    runtime().block_on(async {
        let pool = open_pool(&path).await;
        assert_eq!(
            query_count_sql(
                &pool,
                "SELECT COUNT(DISTINCT officer_id) AS count FROM officer_external_ids
                 WHERE external_id <> ''
                   AND (source = 'biography_review_024'
                        OR (officer_id = 'ma_yunlu' AND source = 'service_chronology_121')
                        OR (officer_id = 'bao_sanniang' AND source = 'service_chronology_122'))",
            )
            .await,
            450,
        );
        assert!(
            sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&pool)
                .await
                .unwrap()
                .is_empty()
        );
        pool.close().await;
    });
}

#[test]
fn historical_relationships_include_curated_family_and_enemy_links() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    for (source, target, kind) in [
        ("sun_jian", "sun_ce", OfficerRelationshipKind::ParentChild),
        ("sun_jian", "sun_quan", OfficerRelationshipKind::ParentChild),
        ("cao_cao", "cao_pi", OfficerRelationshipKind::ParentChild),
        ("cao_pi", "cao_rui", OfficerRelationshipKind::ParentChild),
        ("sun_quan", "sun_deng", OfficerRelationshipKind::ParentChild),
        ("sun_he", "sun_hao", OfficerRelationshipKind::ParentChild),
        (
            "liu_bei",
            "liu_feng",
            OfficerRelationshipKind::AdoptiveParentChild,
        ),
        ("guan_yu", "guan_xing", OfficerRelationshipKind::ParentChild),
        ("guan_xing", "guan_yu", OfficerRelationshipKind::ParentChild),
        ("zhuge_liang", "zhuge_jin", OfficerRelationshipKind::Sibling),
        (
            "zhuge_zhan",
            "zhuge_shang",
            OfficerRelationshipKind::ParentChild,
        ),
        ("sima_yi", "sima_shi", OfficerRelationshipKind::ParentChild),
        ("sima_shi", "sima_yi", OfficerRelationshipKind::ParentChild),
        (
            "sima_zhao",
            "sima_yan",
            OfficerRelationshipKind::ParentChild,
        ),
        (
            "yuan_shao",
            "yuan_tan",
            OfficerRelationshipKind::ParentChild,
        ),
        ("ma_teng", "ma_chao", OfficerRelationshipKind::ParentChild),
        ("cao_ren", "cao_tai", OfficerRelationshipKind::ParentChild),
        ("lu_bu", "lu_lingqi", OfficerRelationshipKind::ParentChild),
        (
            "liu_zhang",
            "ctk_5218_7109",
            OfficerRelationshipKind::ParentChild,
        ),
        (
            "shi_xie",
            "shi_hui_jiaozhou",
            OfficerRelationshipKind::ParentChild,
        ),
        ("liu_bei", "lady_gan", OfficerRelationshipKind::Spouse),
        ("liu_bei", "lady_mi", OfficerRelationshipKind::Spouse),
        ("liu_bei", "lady_sun", OfficerRelationshipKind::Spouse),
        ("cao_cao", "lu_bu", OfficerRelationshipKind::Enemy),
        ("guan_yu", "lu_meng", OfficerRelationshipKind::Enemy),
        ("zhuge_liang", "sima_yi", OfficerRelationshipKind::Enemy),
    ] {
        let relationships = catalog.officer_relationships(source).unwrap();
        assert!(
            relationships
                .iter()
                .any(|relationship| relationship.target_id == target && relationship.kind == kind),
            "missing {source} -> {target} {kind:?}"
        );
    }
}

#[test]
fn database_path_helpers_are_testable_without_user_data_dir() {
    let temp = tempfile::tempdir().unwrap();

    assert_eq!(
        SqliteHistoricalCatalog::database_path_in(temp.path()),
        temp.path().join("database.sqlite")
    );
    assert_eq!(
        SqliteHistoricalCatalog::fallback_data_dir(),
        PathBuf::from(".shogun_data")
    );
    assert_eq!(
        SqliteHistoricalCatalog::database_path_in(SqliteHistoricalCatalog::fallback_data_dir()),
        PathBuf::from(".shogun_data").join("database.sqlite")
    );
}

#[test]
fn fixed_scenarios_build_with_valid_selectable_factions_and_governors() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let scenarios = catalog.scenarios().unwrap();
    let scenario_ids: Vec<_> = scenarios
        .iter()
        .map(|scenario| scenario.id.as_str())
        .collect();
    assert_eq!(
        scenario_ids,
        ["ad180", "ad190", "ad200", "ad208", "ad220", "ad234"]
    );
    let taipingdao = scenarios
        .iter()
        .find(|scenario| scenario.id == "ad180")
        .unwrap();
    assert_eq!(taipingdao.era_name, "光和三年");
    assert_eq!(taipingdao.name, "太平道将兴");
    assert_eq!(taipingdao.full_name(), "光和三年 太平道将兴");

    for scenario in scenarios {
        let factions = catalog.selectable_factions(&scenario.id).unwrap();
        let selectable: Vec<_> = factions
            .iter()
            .filter(|faction| faction.selectable)
            .collect();
        assert!(
            !selectable.is_empty(),
            "{} should have selectable factions",
            scenario.id
        );

        for faction in selectable {
            let game = catalog.build_game(&scenario.id, &faction.id).unwrap();
            assert_eq!(game.cities.len(), 70);
            assert!(
                game.faction_alive(&faction.id),
                "{} selectable faction {} has no city",
                scenario.id,
                faction.id
            );
            assert!(
                game.cities
                    .values()
                    .all(|city| game.factions.contains_key(&city.faction_id))
            );
            assert!(
                game.officers
                    .values()
                    .all(|officer| officer.profile.is_some())
            );
            assert!(
                game.officers
                    .values()
                    .all(|officer| officer.birth_year != 0)
            );

            for city in game.cities.values() {
                assert!((1..=CITY_MAX_LEVEL).contains(&city.level));
                assert!(city.materials >= 0);
                assert!(city.facilities.len() <= city.facility_slots());
                for facility in &city.facilities {
                    assert!((1..=FACILITY_MAX_LEVEL).contains(&facility.level));
                    assert!(facility.level <= city.level);
                }
                if let Some(governor_id) = &city.governor_id {
                    let governor = game.officers.get(governor_id).unwrap();
                    assert!(governor.is_active());
                    assert_eq!(governor.faction_id, city.faction_id);
                    assert_eq!(governor.city_id.as_deref(), Some(city.id.as_str()));
                }
            }

            for road in &game.roads {
                let distance = game.road_distance_li(&road.from, &road.to).unwrap();
                let months = game.travel_months_between(&road.from, &road.to).unwrap();
                assert!(distance > 0);
                assert!((1..=MAX_TRAVEL_MONTHS).contains(&months));
            }
        }
    }
}

#[test]
fn xun_yu_joins_cao_cao_in_191_and_opens_later_scenarios_in_xuchang() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("xun_yu").unwrap().unwrap();
    assert!(profile.biography.contains("留守鄄城"));
    assert!(profile.biography.contains("在官渡因缺粮"));
    assert!(profile.notes.contains("死因诸源叙述不同"));

    let mut early = catalog.build_game("ad190", "cao_cao").unwrap();
    assert!(!early.officers.contains_key("xun_yu"));
    assert_ne!(
        early.cities["xuchang"].governor_id.as_deref(),
        Some("xun_yu")
    );
    for _ in 0..12 {
        resolve_command_batch_with_history(&mut early, Vec::new(), &catalog);
    }
    assert_eq!((early.year, early.month), (191, 1));
    let xun_yu = &early.officers["xun_yu"];
    assert!(xun_yu.is_active());
    assert_eq!(xun_yu.faction_id, "cao_cao");
    assert_eq!(xun_yu.city_id.as_deref(), Some("puyang"));

    early.year = 196;
    early.month = 8;
    resolve_command_batch_with_history(&mut early, Vec::new(), &catalog);
    assert_eq!((early.year, early.month), (196, 9));
    assert_eq!(early.officers["xun_yu"].city_id.as_deref(), Some("xuchang"));

    for scenario in ["ad200", "ad208"] {
        let game = catalog.build_game(scenario, "cao_cao").unwrap();
        assert_eq!(game.officers["xun_yu"].city_id.as_deref(), Some("xuchang"));
        assert_eq!(
            game.cities["xuchang"].governor_id.as_deref(),
            Some("xun_yu")
        );
    }
    let later = catalog.build_game("ad220", "cao_cao").unwrap();
    assert_ne!(
        later.cities["xuchang"].governor_id.as_deref(),
        Some("xun_yu")
    );
    assert!(!later.officers.contains_key("xun_yu"));
}

#[test]
fn zhu_zhi_governs_wu_after_sun_ce_takes_jiangdong() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("zhu_zhi").unwrap().unwrap();
    assert!(profile.biography.contains("由拳击败许贡"));
    assert!(profile.notes.contains("未载赴九真"));

    for scenario in ["ad200", "ad208", "ad220"] {
        let game = catalog.build_game(scenario, "sun_quan").unwrap();
        let zhu_zhi = &game.officers["zhu_zhi"];
        assert!(zhu_zhi.is_active());
        assert_eq!(zhu_zhi.city_id.as_deref(), Some("wu"));
        assert_eq!(game.cities["wu"].governor_id.as_deref(), Some("zhu_zhi"));
    }
    let later = catalog.build_game("ad234", "sun_quan").unwrap();
    assert!(!later.officers.contains_key("zhu_zhi"));
}

#[test]
fn reviewed_yuan_officers_and_han_fu_have_sourced_service_dates() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, date) in [
        ("han_fu", (191, 12)),
        ("yuan_yi", (193, 12)),
        ("yuan_wei_han", (190, 3)),
        ("yuan_tan", (205, 1)),
    ] {
        assert!(
            histories[id].events.iter().any(|entry| {
                entry.event.kind == LifeEventKind::Die
                    && (entry.event.year, entry.event.month) == date
            }),
            "{id}: {date:?}"
        );
    }
    let guandu = catalog.build_game("ad200", "yuan_shao").unwrap();
    assert_eq!(
        guandu.officers["yuan_tan"].city_id.as_deref(),
        Some("linzi")
    );
    assert!(!guandu.officers.contains_key("han_fu"));
    assert!(!guandu.officers.contains_key("yuan_yi"));
    assert!(!guandu.officers.contains_key("yuan_wei_han"));
}

#[test]
fn cao_advisers_join_in_stages_and_open_in_the_reviewed_cities() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let reviewed = [
        ("cheng_yu", 192, 5, "靳允"),
        ("man_chong", 192, 5, "合肥新城"),
        ("guo_jia", 196, 10, "戏志才"),
        ("dong_zhao", 196, 9, "移驾许县"),
        ("zhong_yao", 196, 10, "送马二千余匹"),
        ("xun_you", 197, 1, "荀彧的族侄"),
        ("chen_qun", 199, 1, "司空西曹掾属"),
        ("jia_xu", 199, 11, "劝张绣率部归曹"),
        ("liu_ye", 200, 1, "大鸿胪"),
        ("sima_yi", 208, 6, "再辟他为文学掾"),
    ];
    let events = catalog.life_events_until(220, 1).unwrap();
    let early = catalog.build_game("ad190", "cao_cao").unwrap();
    for (id, year, month, detail) in reviewed {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.biography.contains(detail), "{id}");
        let joining = events
            .iter()
            .filter(|event| {
                event.officer_id == id && event.faction_id.as_deref() == Some("cao_cao")
            })
            .collect::<Vec<_>>();
        assert_eq!(joining.len(), 1, "{id}");
        assert_eq!((joining[0].year, joining[0].month), (year, month), "{id}");
        assert!(
            early
                .officers
                .get(id)
                .is_none_or(|officer| officer.faction_id != "cao_cao"),
            "{id}"
        );
    }
    assert_eq!(early.officers["jia_xu"].faction_id, "dong_zhuo");
    assert_eq!(
        early.officers["jia_xu"].city_id.as_deref(),
        Some("hongnong")
    );
    assert!(early.officers.contains_key("xun_you"));
    assert!(early.officers.contains_key("zhong_yao"));

    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    for (id, city) in [
        ("cheng_yu", "puyang"),
        ("man_chong", "runan"),
        ("guo_jia", "yingchuan"),
        ("dong_zhao", "jiyin"),
        ("zhong_yao", "changan"),
        ("xun_you", "yingchuan"),
        ("chen_qun", "yingchuan"),
        ("jia_xu", "luoyang"),
        ("liu_ye", "chen"),
    ] {
        let officer = &guandu.officers[id];
        assert!(officer.is_active(), "{id}");
        assert_eq!(officer.faction_id, "cao_cao", "{id}");
        assert_eq!(officer.city_id.as_deref(), Some(city), "{id}");
    }
    assert!(!guandu.officers.contains_key("sima_yi"));

    let mut chibi = catalog.build_game("ad208", "cao_cao").unwrap();
    assert!(!chibi.officers.contains_key("guo_jia"));
    assert_eq!(
        chibi.officers["zhong_yao"].city_id.as_deref(),
        Some("changan")
    );
    for month in 1..6 {
        assert_eq!((chibi.year, chibi.month), (208, month));
        assert!(!chibi.officers.contains_key("sima_yi"));
        resolve_command_batch_with_history(&mut chibi, Vec::new(), &catalog);
    }
    assert_eq!((chibi.year, chibi.month), (208, 6));
    let si = &chibi.officers["sima_yi"];
    assert!(si.is_active());
    assert_eq!(si.faction_id, "cao_cao");
    assert_eq!(si.city_id.as_deref(), Some("ye"));
    assert!(chibi.applied_event_ids.contains("start_sima_yi"));
    let late = catalog.build_game("ad220", "cao_cao").unwrap();
    assert_eq!(late.officers["sima_yi"].city_id.as_deref(), Some("luoyang"));
}

#[test]
fn adviser_review_preserves_personal_catalog_edits_on_upgrade() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("catalog.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version <= 28)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        sqlx::raw_sql(
            "UPDATE officers SET biography = '玩家自订荀攸传记' WHERE id = 'xun_you';
             UPDATE officer_life_events SET event_year = 198, notes = '玩家自订荀攸登场'
              WHERE id = 'start_xun_you';",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
    });

    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let xun_you = catalog.officer_profile("xun_you").unwrap().unwrap();
    assert_eq!(xun_you.biography, "玩家自订荀攸传记");
    let events = catalog.life_events_until(200, 1).unwrap();
    let personal_event = events
        .iter()
        .find(|event| event.id == "start_xun_you")
        .unwrap();
    assert_eq!(personal_event.year, 198);
    assert_eq!(personal_event.notes, "玩家自订荀攸登场");
    assert!(
        !events
            .iter()
            .any(|event| event.id == "review_029_xun_you_han")
    );
    drop(catalog);

    runtime().block_on(async {
        let pool = open_pool(&path).await;
        let sources: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM officer_external_ids
             WHERE source = 'service_chronology_029' AND source_url IS NOT NULL",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(sources, 10);
        assert!(
            sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&pool)
                .await
                .unwrap()
                .is_empty()
        );
        pool.close().await;
    });
}

#[test]
fn jiangdong_officers_join_in_stages_and_lu_meng_can_take_orders() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let reviewed = [
        ("zhou_yu", 198, "居巢长"),
        ("lu_su", 200, "陆口"),
        ("lu_xun", 203, "海昌屯田都尉"),
        ("lu_meng", 198, "邓当"),
        ("zhang_zhao", 195, "扶孙权"),
        ("zhang_hong", 195, "使赴许"),
        ("gan_ning", 208, "攻黄祖"),
        ("taishi_ci", 196, "治海昏"),
        ("zhuge_jin", 200, "弘咨"),
        ("gu_yong", 200, "会稽"),
    ];
    let events = catalog.life_events_until(220, 1).unwrap();
    let early = catalog.build_game("ad190", "cao_cao").unwrap();
    for (id, year, detail) in reviewed {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.biography.contains(detail), "{id}");
        let first = events
            .iter()
            .find(|event| event.officer_id == id && event.kind != LifeEventKind::Die)
            .unwrap();
        assert_eq!((first.year, first.month), (year, 1), "{id}");
        assert_eq!(first.faction_id.as_deref(), Some("sun_quan"), "{id}");
        assert!(!early.officers.contains_key(id), "{id}");
    }
    let zhang_hong = catalog.officer_profile("zhang_hong").unwrap().unwrap();
    assert!(zhang_hong.notes.contains("卷五十三"));

    let mut guandu = catalog.build_game("ad200", "sun_quan").unwrap();
    for (id, city) in [
        ("lu_meng", "danyang"),
        ("taishi_ci", "yuzhang"),
        ("gu_yong", "kuaiji"),
        ("lu_su", "wu"),
    ] {
        assert!(guandu.officers[id].is_active(), "{id}");
        assert_eq!(guandu.officers[id].city_id.as_deref(), Some(city), "{id}");
    }
    assert!(!guandu.officers.contains_key("gan_ning"));
    assert!(!guandu.officers.contains_key("lu_xun"));
    queue_player_command(
        &mut guandu,
        Command {
            issuer_faction_id: "sun_quan".into(),
            city_id: "danyang".into(),
            officer_id: Some("lu_meng".into()),
            kind: CommandKind::Train,
        },
    )
    .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("wu", "丹杨军令", &guandu).unwrap();
    assert_eq!(saves.load_slot("wu").unwrap(), guandu);

    guandu.year = 202;
    guandu.month = 12;
    resolve_command_batch_with_history(&mut guandu, Vec::new(), &catalog);
    assert!(guandu.officers["lu_xun"].is_active());
    assert_eq!((guandu.year, guandu.month), (203, 1));

    let chibi = catalog.build_game("ad208", "sun_quan").unwrap();
    assert!(chibi.officers["lu_meng"].is_active());
    assert!(chibi.officers["gan_ning"].is_active());
    assert!(!chibi.officers.contains_key("taishi_ci"));

    let late = catalog.build_game("ad220", "sun_quan").unwrap();
    assert!(!late.officers.contains_key("lu_meng"));
    assert!(
        late.applied_event_ids
            .contains("chronology_016_death_lu_meng")
    );
}

#[test]
fn liu_bei_officers_have_corrected_campaign_affiliations_and_service_dates() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for (id, milestone) in [
        ("zhao_yun", "在邺与刘备重逢"),
        ("zhuge_liang", "徐庶向刘备推荐"),
        ("pang_tong", "袭取涪城的中策"),
        ("fa_zheng", "军议校尉"),
        ("ma_chao", "协助钟繇讨郭援"),
        ("huang_zhong", "共守长沙攸县"),
        ("wei_yan", "阳溪击破费瑶"),
        ("huang_quan", "善待留蜀家属"),
        ("li_yan", "成都令"),
        ("mi_fang", "随贺齐袭蕲春"),
        ("guan_yu", "儿子关平"),
        ("guan_ping", "被擒地点为章乡"),
    ] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.biography.contains(milestone), "{id}");
    }

    let mut coalition = catalog.build_game("ad190", "gongsun_zan").unwrap();
    assert!(!coalition.officers.contains_key("zhao_yun"));
    for _ in 0..12 {
        resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    }
    assert_eq!((coalition.year, coalition.month), (191, 1));
    assert_eq!(coalition.officers["zhao_yun"].faction_id, "gongsun_zan");
    assert_eq!(
        coalition.officers["zhao_yun"].city_id.as_deref(),
        Some("youbeiping")
    );

    let guandu = catalog.build_game("ad200", "liu_bei").unwrap();
    assert_eq!(guandu.officers["zhao_yun"].faction_id, "liu_bei");
    assert_eq!(guandu.officers["fa_zheng"].faction_id, "liu_zhang");
    assert_eq!(guandu.officers["huang_zhong"].faction_id, "liu_biao");

    let chibi = catalog.build_game("ad208", "liu_bei").unwrap();
    assert_eq!(
        chibi.officers["zhuge_liang"].city_id.as_deref(),
        Some("jiangxia")
    );
    assert_eq!(chibi.officers["ma_chao"].faction_id, "ma_teng");
    assert_eq!(chibi.officers["ma_chao"].city_id.as_deref(), Some("wuwei"));
    assert_eq!(chibi.officers["huang_quan"].faction_id, "liu_zhang");
    assert!(!chibi.officers.contains_key("pang_tong"));
    assert!(!chibi.officers.contains_key("li_yan"));

    let mut advance = catalog.build_game("ad208", "liu_bei").unwrap();
    advance.year = 210;
    advance.month = 12;
    resolve_command_batch_with_history(&mut advance, Vec::new(), &catalog);
    assert_eq!((advance.year, advance.month), (211, 1));
    for id in ["pang_tong", "fa_zheng", "wei_yan"] {
        assert_eq!(advance.officers[id].faction_id, "liu_bei", "{id}");
    }
    assert_eq!(advance.officers["li_yan"].faction_id, "liu_zhang");

    let late = catalog.build_game("ad220", "liu_bei").unwrap();
    assert_eq!(late.officers["huang_zhong"].faction_id, "liu_bei");
    assert_eq!(
        late.officers["huang_zhong"].city_id.as_deref(),
        Some("zitong")
    );
    for id in ["guan_yu", "guan_ping"] {
        assert!(!late.officers.contains_key(id), "{id}");
    }
    assert_eq!(late.officers["mi_fang"].faction_id, "sun_quan");
    assert_eq!(
        late.officers["mi_fang"].city_id.as_deref(),
        Some("jiangling")
    );
    for id in ["ma_chao", "huang_quan", "li_yan"] {
        assert_eq!(late.officers[id].faction_id, "liu_bei", "{id}");
    }
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("late", "荆州易手后", &late).unwrap();
    assert_eq!(saves.load_slot("late").unwrap(), late);
}

#[test]
fn huang_zhongs_service_follows_the_campaigns_control_of_changsha() {
    const EVENT_ID: &str = "start_huang_zhong";
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad208", "liu_bei").unwrap();
    game.year = 209;
    game.month = 1;
    game.cities.get_mut("changsha").unwrap().faction_id = "sun_quan".into();
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["huang_zhong"].faction_id, "liu_biao");
    assert!(!game.applied_event_ids.contains(EVENT_ID));

    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("changsha", "长沙归附前", &game).unwrap();
    let mut game = saves.load_slot("changsha").unwrap();
    assert!(!game.applied_event_ids.contains(EVENT_ID));

    let mut previously_recruited = game.clone();
    let officer = previously_recruited
        .officers
        .get_mut("huang_zhong")
        .unwrap();
    officer.faction_id = "liu_bei".into();
    officer.city_id = Some("jiangxia".into());
    previously_recruited
        .cities
        .get_mut("changsha")
        .unwrap()
        .faction_id = "liu_bei".into();
    resolve_command_batch_with_history(&mut previously_recruited, Vec::new(), &catalog);
    assert_eq!(
        previously_recruited.officers["huang_zhong"]
            .city_id
            .as_deref(),
        Some("jiangxia")
    );

    game.cities.get_mut("changsha").unwrap().faction_id = "liu_bei".into();
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    let officer = &game.officers["huang_zhong"];
    assert_eq!(officer.faction_id, "liu_bei");
    assert_eq!(officer.city_id.as_deref(), Some("changsha"));
    assert!(game.applied_event_ids.contains(EVENT_ID));
    let recruitment_count = |game: &GameState| {
        game.events
            .iter()
            .filter(|event| {
                event.officer_id.as_deref() == Some("huang_zhong") && event.summary.contains("归附")
            })
            .count()
    };
    assert_eq!(recruitment_count(&game), 1);
    assert!(
        game.events
            .iter()
            .any(|event| event.summary.contains("黄忠 归附") && event.detail.contains("209年3月"))
    );
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(recruitment_count(&game), 1);
}

#[test]
fn officer_histories_include_ordered_entries_and_their_catalog_names_and_sources() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    assert_eq!(histories.len(), catalog.officer_profiles().unwrap().len());

    let zhang_he = &histories["zhang_he"];
    let entries: Vec<_> = zhang_he
        .events
        .iter()
        .map(|entry| {
            (
                entry.event.year,
                entry.event.month,
                &entry.event.kind,
                entry.faction_name.as_deref(),
                entry.city_name.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        entries,
        [
            (191, 7, &LifeEventKind::Appear, Some("袁绍军"), Some("河间")),
            (
                200,
                10,
                &LifeEventKind::ServeFaction,
                Some("曹操军"),
                Some("许昌")
            ),
            (231, 12, &LifeEventKind::Die, None, None),
        ]
    );
    assert!(zhang_he.sources.iter().any(|source| {
        source.title.contains("卷十七")
            && source
                .url
                .as_deref()
                .is_some_and(|url| url.ends_with("017.htm"))
            && source.notes.contains("武帝纪")
    }));
    assert!(
        histories
            .values()
            .any(|history| { history.events.is_empty() && !history.sources.is_empty() })
    );
    assert!(!histories.contains_key("generated_officer_not_in_history"));
}

#[test]
fn hebei_officers_change_affiliation_during_and_after_guandu() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for (id, milestone) in [
        ("zhang_he", "主张救乌巢"),
        ("gao_lan", "曹洪留守"),
        ("xu_you", "王芬"),
        ("xin_pi", "议郎"),
        ("xin_ping", "支持长子袁谭"),
        ("ju_shou", "蒋奇"),
        ("tian_feng", "持久周旋"),
        ("shen_pei", "拒绝归降"),
        ("guo_tu", "南皮"),
        ("gao_gan", "壶口关"),
        ("yan_liang", "刘延"),
        ("wen_chou", "延津"),
        ("chunyu_qiong", "西园"),
        ("han_meng", "韩荀"),
    ] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.biography.contains(milestone), "{id}");
    }
    let xin_ping = catalog.officer_profile("xin_ping").unwrap().unwrap();
    let rulers: Vec<_> = xin_ping
        .relationships
        .iter()
        .filter(|relation| relation.kind == OfficerRelationshipKind::RulerSubject)
        .map(|relation| relation.target_id.as_str())
        .collect();
    assert_eq!(rulers, ["yuan_shao"]);

    let coalition = catalog.build_game("ad190", "yuan_shao").unwrap();
    for id in [
        "ju_shou",
        "tian_feng",
        "shen_pei",
        "zhang_he",
        "xin_ping",
        "xin_pi",
    ] {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }
    let mut guandu = catalog.build_game("ad200", "yuan_shao").unwrap();
    for id in ["zhang_he", "gao_lan", "xu_you", "xin_pi", "xin_ping"] {
        assert!(guandu.officers[id].is_active(), "{id}");
        assert_eq!(guandu.officers[id].faction_id, "yuan_shao", "{id}");
    }
    assert_eq!(
        guandu.officers["zhang_he"].city_id.as_deref(),
        Some("hejian")
    );
    assert_eq!(guandu.cities["ye"].governor_id.as_deref(), Some("ju_shou"));

    for month in 1..10 {
        assert_eq!((guandu.year, guandu.month), (200, month));
        assert_eq!(guandu.officers["zhang_he"].faction_id, "yuan_shao");
        resolve_command_batch_with_history(&mut guandu, Vec::new(), &catalog);
    }
    assert_eq!((guandu.year, guandu.month), (200, 10));
    for id in ["zhang_he", "gao_lan", "xu_you"] {
        assert_eq!(guandu.officers[id].faction_id, "cao_cao", "{id}");
        assert_eq!(
            guandu.officers[id].city_id.as_deref(),
            Some("xuchang"),
            "{id}"
        );
    }
    assert_eq!(guandu.officers["xin_pi"].faction_id, "yuan_shao");
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("guandu", "官渡转仕", &guandu).unwrap();
    let mut loaded = saves.load_slot("guandu").unwrap();
    loaded.year = 203;
    loaded.month = 8;
    resolve_command_batch_with_history(&mut loaded, Vec::new(), &catalog);
    assert_eq!(loaded.officers["xin_pi"].faction_id, "cao_cao");
    assert_eq!(loaded.officers["xin_ping"].faction_id, "yuan_shao");

    let late = catalog.build_game("ad220", "cao_cao").unwrap();
    assert!(late.officers["gao_lan"].is_active());
    assert!(
        late.officers["gao_lan"]
            .profile
            .as_ref()
            .unwrap()
            .death_year
            .is_none()
    );
}

#[test]
fn western_officers_have_reviewed_sources_and_consistent_scenario_assignments() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profiles = catalog.officer_profiles().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, detail, source_detail) in [
        ("ma_teng", "接领部曲", "建安十三年入朝"),
        ("han_sui", "首级被送", "七十余岁"),
        ("ma_dai", "追斩魏延", "入蜀阶段"),
        ("zhao_ang", "凉州从事", "祁山事迹"),
        ("wang_yi", "祁山", "早期居地"),
        ("li_jue", "牛辅麾下", "段煨等讨斩"),
        ("guo_si", "扣住公卿", "五习"),
        ("fan_chou", "陈仓", "会商经过"),
        ("niu_fu", "屯陕县", "弘农代表陕县"),
        ("hua_xiong", "孙坚所部", "未指明斩杀者"),
        ("hu_zhen", "率部归降李傕", "降李傕见"),
        ("li_ru", "郎中令", "何皇后条"),
        ("ctk_5f20_6d4e", "镇东将军", "初平三年九月"),
        ("ctk_5f20_7ee3", "率部归曹", "十一月归曹"),
        ("pang_de", "南安狟道", "本传题作庞悳"),
    ] {
        let profile = profiles.iter().find(|profile| profile.id == id).unwrap();
        assert!(profile.biography.contains(detail), "{id}");
        assert!(
            histories[id].sources.iter().any(|source| {
                source.notes.contains(source_detail)
                    && source
                        .url
                        .as_deref()
                        .is_some_and(|url| url.starts_with("https://"))
            }),
            "{id}"
        );
    }
    for id in ["ma_dai", "li_ru"] {
        assert!(
            profiles
                .iter()
                .find(|profile| profile.id == id)
                .unwrap()
                .death_year
                .is_none()
        );
        assert!(
            histories[id]
                .events
                .iter()
                .all(|entry| entry.event.kind != LifeEventKind::Die)
        );
    }

    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    for (id, city) in [
        ("niu_fu", "hongnong"),
        ("li_jue", "hongnong"),
        ("guo_si", "hongnong"),
        ("ctk_5f20_6d4e", "hongnong"),
        ("ctk_5f20_7ee3", "hongnong"),
        ("hua_xiong", "luoyang"),
        ("hu_zhen", "luoyang"),
    ] {
        assert_eq!(coalition.officers[id].faction_id, "dong_zhuo", "{id}");
        assert_eq!(
            coalition.officers[id].city_id.as_deref(),
            Some(city),
            "{id}"
        );
    }
    assert!(!coalition.officers.contains_key("pang_de"));
    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    assert_eq!(guandu.officers["ctk_5f20_7ee3"].faction_id, "cao_cao");
    assert!(guandu.officers["ctk_5f20_7ee3"].is_active());
    for id in [
        "niu_fu",
        "hua_xiong",
        "li_jue",
        "guo_si",
        "fan_chou",
        "ctk_5f20_6d4e",
    ] {
        assert!(!guandu.officers.contains_key(id), "{id}");
    }
    let three_kingdoms = catalog.build_game("ad220", "liu_bei").unwrap();
    assert_eq!(three_kingdoms.officers["ma_dai"].faction_id, "liu_bei");
    assert_eq!(
        three_kingdoms.officers["ma_dai"].city_id.as_deref(),
        Some("chengdu")
    );
    assert!(!three_kingdoms.officers.contains_key("pang_de"));
}

#[test]
fn pang_de_can_take_a_city_order_and_follows_his_catalog_service_events() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad208", "ma_teng").unwrap();
    let pang = &game.officers["pang_de"];
    assert_eq!(pang.faction_id, "ma_teng");
    assert_eq!(pang.city_id.as_deref(), Some("longxi"));
    assert!(pang.is_active());
    assert!(pang.profile.as_ref().unwrap().birth_year.is_none());
    queue_player_command(
        &mut game,
        Command {
            issuer_faction_id: "ma_teng".into(),
            city_id: "longxi".into(),
            officer_id: Some("pang_de".into()),
            kind: CommandKind::Train,
        },
    )
    .unwrap();

    game.year = 214;
    game.month = 5;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert!(
        game.applied_event_ids
            .contains("review_033_pang_de_hanzhong")
    );
    assert_eq!(
        game.officers["pang_de"].city_id.as_deref(),
        Some("hanzhong")
    );
    game.year = 215;
    game.month = 10;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert!(game.applied_event_ids.contains("review_033_pang_de_cao"));
    assert_eq!(game.officers["pang_de"].faction_id, "cao_cao");
    assert!(game.officers["pang_de"].is_active());
}

#[test]
fn hanzhong_is_playable_as_an_independent_faction_after_zhang_lu_takes_control() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let coalition = catalog.build_game("ad190", "liu_zhang").unwrap();
    assert_eq!(coalition.cities["hanzhong"].faction_id, "liu_zhang");
    assert_eq!(
        coalition.officers["ctk_5218_7109"].city_id.as_deref(),
        Some("chengdu")
    );
    assert!(!coalition.officers.contains_key("zhang_lu"));
    for scenario in ["ad200", "ad208"] {
        let mut game = catalog.build_game(scenario, "zhang_lu").unwrap();
        let hanzhong = &game.cities["hanzhong"];
        assert_eq!(hanzhong.faction_id, "zhang_lu");
        assert_eq!(hanzhong.governor_id.as_deref(), Some("zhang_lu"));
        let opening_training = hanzhong.training;
        assert_eq!(game.cities_for_faction("zhang_lu").len(), 1);
        assert_eq!(game.cities["chengdu"].faction_id, "liu_zhang");
        for id in ["zhang_lu", "ctk_5f20_536b", "yan_pu", "yang_song"] {
            assert_eq!(game.officers[id].faction_id, "zhang_lu", "{id}");
            assert_eq!(
                game.officers[id].city_id.as_deref(),
                Some("hanzhong"),
                "{id}"
            );
            assert!(game.officers[id].is_active(), "{id}");
        }
        queue_player_command(
            &mut game,
            Command {
                issuer_faction_id: "zhang_lu".into(),
                city_id: "hanzhong".into(),
                officer_id: Some("yan_pu".into()),
                kind: CommandKind::Train,
            },
        )
        .unwrap();
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert!(game.cities["hanzhong"].training > opening_training);
        assert_eq!(game.month, 2);
    }
    let later = catalog.build_game("ad220", "liu_bei").unwrap();
    assert_eq!(later.cities["hanzhong"].faction_id, "liu_bei");
    assert_eq!(later.officers["yan_pu"].faction_id, "cao_cao");
}

#[test]
fn jingzhou_officers_change_service_only_after_the_208_opening() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let guandu = catalog.build_game("ad200", "liu_biao").unwrap();
    assert_eq!(
        guandu.cities["jiangxia"].governor_id.as_deref(),
        Some("huang_zu")
    );
    assert_eq!(guandu.officers["meng_da"].faction_id, "liu_zhang");
    let mut game = catalog.build_game("ad208", "cao_cao").unwrap();
    assert_eq!(game.officers["wen_pin"].city_id.as_deref(), Some("nanyang"));
    for month in 1..=8 {
        assert_eq!(game.month, month);
        for id in ["liu_cong", "ctk_5218_7426", "wen_pin", "kuai_yue"] {
            assert_eq!(game.officers[id].faction_id, "liu_biao", "{id}");
        }
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    }
    assert_eq!(game.month, 9);
    for id in ["liu_cong", "wen_pin", "kuai_yue"] {
        assert_eq!(game.officers[id].faction_id, "cao_cao", "{id}");
    }
    assert_eq!(game.officers["liu_cong"].city_id.as_deref(), Some("linzi"));
    assert_eq!(game.officers["ctk_5218_7426"].faction_id, "liu_bei");
    assert_eq!(
        game.officers["ctk_5218_7426"].city_id.as_deref(),
        Some("jiangxia")
    );
}

#[test]
fn liaodong_has_its_own_city_and_the_reviewed_ruler_in_each_start() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    assert!(catalog.build_game("ad180", "liaodong").is_err());
    for (scenario, ruler) in [
        ("ad190", "gongsun_du"),
        ("ad200", "gongsun_du"),
        ("ad208", "gongsun_kang"),
        ("ad220", "gongsun_gong"),
    ] {
        let game = catalog.build_game(scenario, "liaodong").unwrap();
        assert_eq!(game.factions["liaodong"].ruler_id, ruler);
        assert_eq!(game.cities["xiangping"].governor_id.as_deref(), Some(ruler));
        assert_eq!(game.cities_for_faction("liaodong").len(), 1);
        for id in [ruler, "liu_yi_liaodong", "yang_yi_liaodong"] {
            let officer = &game.officers[id];
            assert_eq!(officer.city_id.as_deref(), Some("xiangping"), "{scenario}");
            assert_eq!(officer.faction_id, "liaodong", "{scenario}");
            assert!(officer.is_active(), "{scenario}");
        }
        assert!(!game.officers.contains_key("gongsun_yuan"), "{scenario}");
    }

    let mut late = catalog.build_game("ad220", "liaodong").unwrap();
    assert!(!late.officers.contains_key("gongsun_kang"));
    late.year = 227;
    late.month = 12;
    resolve_command_batch_with_history(&mut late, Vec::new(), &catalog);
    assert_eq!(late.officers["gongsun_yuan"].faction_id, "liaodong");
    assert!(late.officers["gongsun_yuan"].is_active());
}

#[test]
fn youzhou_starts_and_service_events_distinguish_liu_yu_and_gongsun_zan() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut coalition = catalog.build_game("ad190", "gongsun_zan").unwrap();
    assert_eq!(coalition.cities["ji"].faction_id, "han_court");
    assert_eq!(
        coalition.cities["ji"].governor_id.as_deref(),
        Some("ctk_5218_865e")
    );
    assert_eq!(
        coalition.officers["gongsun_zan"].city_id.as_deref(),
        Some("youbeiping")
    );
    assert!(coalition.officers["guan_jing"].is_active());
    for id in ["gongsun_gong", "tian_yu", "qian_zhao"] {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }
    coalition.month = 12;
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    assert_eq!(coalition.officers["tian_yu"].faction_id, "liu_bei");
    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    assert!(!guandu.officers.contains_key("yan_gang"));
    assert!(!guandu.officers.contains_key("guan_jing"));
    assert_eq!(guandu.officers["tian_yu"].faction_id, WILD_FACTION_ID);
    assert_eq!(guandu.officers["qian_zhao"].faction_id, "yuan_shao");
    let late = catalog.build_game("ad220", "cao_cao").unwrap();
    for id in ["tian_yu", "qian_zhao"] {
        assert_eq!(late.officers[id].faction_id, "cao_cao");
    }
}

#[test]
fn wuzhang_opens_with_late_rulers_and_deployments() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let game = catalog.build_game("ad234", "liu_bei").unwrap();
    assert_eq!((game.year, game.month), (234, 1));
    assert_eq!(game.scenario_name, "五丈原前夜");
    for (id, title, ruler, capital) in [
        ("cao_cao", "曹魏", "cao_rui", "luoyang"),
        ("liu_bei", "蜀汉", "liu_shan", "chengdu"),
        ("sun_quan", "孙吴", "sun_quan", "jianye"),
        ("liaodong", "辽东公孙氏", "gongsun_yuan", "xiangping"),
    ] {
        assert_eq!(game.factions[id].name, title);
        assert_eq!(game.factions[id].ruler_id, ruler);
        assert_eq!(game.cities[capital].governor_id.as_deref(), Some(ruler));
        assert!(game.officers[ruler].is_active());
    }
    for (officer, city) in [
        ("zhuge_liang", "hanzhong"),
        ("jiang_wei", "hanzhong"),
        ("sima_yi", "changan"),
        ("man_chong", "hefei"),
        ("lu_xun", "jiangling"),
    ] {
        assert_eq!(
            game.officers[officer].city_id.as_deref(),
            Some(city),
            "{officer}"
        );
        assert!(game.officers[officer].is_active());
    }
    for id in ["cao_cao", "liu_bei", "lu_kang", "wen_yang"] {
        assert!(!game.officers.contains_key(id), "{id}");
    }
    assert_eq!(game.cities["hefei"].faction_id, "cao_cao");
    assert!(
        game.relation("liu_bei", "sun_quan")
            .unwrap()
            .truce_until_turn
            .is_some()
    );
    let early = catalog.build_game("ad220", "cao_cao").unwrap();
    assert_eq!(early.factions["cao_cao"].name, "曹操军");
    assert_eq!(early.officers["cao_rui"].status, OfficerStatus::Minor);
    assert_eq!(early.officers["jiang_wei"].faction_id, "cao_cao");
    assert_eq!(early.officers["liao_hua"].faction_id, "sun_quan");
}

#[test]
fn wu_commanders_join_in_stages_and_open_in_their_reviewed_postings() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let guandu = catalog.build_game("ad200", "sun_quan").unwrap();
    for id in ["han_dang", "ling_cao", "xu_sheng", "zhu_ran"] {
        assert!(guandu.officers[id].is_active(), "{id}");
        assert_eq!(guandu.officers[id].faction_id, "sun_quan");
    }
    for id in ["ling_tong", "quan_cong"] {
        assert!(!guandu.officers.contains_key(id), "{id}");
    }
    let chibi = catalog.build_game("ad208", "sun_quan").unwrap();
    assert!(!chibi.officers.contains_key("ling_cao"));
    assert!(chibi.officers["ling_tong"].is_active());
    assert_eq!(
        chibi.officers["ling_tong"].city_id.as_deref(),
        Some("danyang")
    );
    assert_eq!(
        chibi.officers["xu_sheng"].city_id.as_deref(),
        Some("yuzhang")
    );
    assert_eq!(chibi.officers["jiang_qin"].faction_id, "sun_quan");

    let wuzhang = catalog.build_game("ad234", "sun_quan").unwrap();
    for id in ["han_dang", "he_qi", "xu_sheng", "jiang_qin"] {
        assert!(!wuzhang.officers.contains_key(id), "{id}");
    }
    assert_eq!(
        wuzhang.officers["zhu_ran"].city_id.as_deref(),
        Some("jiangling")
    );
    assert_eq!(
        wuzhang.officers["pan_zhang"].city_id.as_deref(),
        Some("jiangxia")
    );
    assert_eq!(
        wuzhang.cities["jiangxia"].governor_id.as_deref(),
        Some("zhuge_jin")
    );

    let histories = catalog.officer_histories().unwrap();
    for (id, detail) in [
        ("han_dang", "昭武将军"),
        ("jiang_qin", "徐盛担心"),
        ("huang_gai", "长沙益阳"),
    ] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(profile.biography.contains(detail), "{id}");
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|source| source.url.is_some()),
            "{id}"
        );
    }
}

#[test]
fn wei_commanders_join_in_stages_and_guo_huai_defends_tianshui() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, volume) in [
        ("guo_huai", "026.htm"),
        ("hao_zhao", "003.htm"),
        ("cao_zhen", "009.htm"),
        ("cao_xiu", "009.htm"),
        ("cao_hong", "009.htm"),
        ("cao_ren", "009.htm"),
        ("xu_huang", "017.htm"),
        ("zhang_liao", "017.htm"),
        ("yu_jin", "017.htm"),
        ("zang_ba", "018.htm"),
        ("sun_li", "024.htm"),
        ("wang_shuang", "035.htm"),
        ("ctk_5f20_65e2", "015.htm"),
    ] {
        assert!(
            histories[id].sources.iter().any(|source| source
                .url
                .as_deref()
                .is_some_and(|url| url.ends_with(volume))),
            "{id} should cite {volume}"
        );
    }

    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    for id in ["guo_huai", "hao_zhao", "cao_zhen", "sun_li", "wang_shuang"] {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }
    for id in ["zhang_liao", "xu_huang", "yu_jin", "zang_ba"] {
        assert!(
            coalition
                .officers
                .get(id)
                .is_none_or(|officer| officer.faction_id != "cao_cao"),
            "{id} entered Cao's service too early"
        );
    }
    for (id, year, month) in [("xu_huang", 196, 10), ("zhang_liao", 198, 12)] {
        assert!(
            histories[id].events.iter().any(|entry| {
                let event = &entry.event;
                (event.year, event.month) == (year, month)
                    && event.kind == LifeEventKind::ServeFaction
                    && event.faction_id.as_deref() == Some("cao_cao")
            }),
            "{id} should join Cao's service in {year}"
        );
    }
    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    for id in ["zhang_liao", "xu_huang", "yu_jin", "zang_ba"] {
        assert!(guandu.officers[id].is_active(), "{id}");
        assert_eq!(guandu.officers[id].faction_id, "cao_cao", "{id}");
    }
    assert_eq!(
        guandu.officers["zang_ba"].city_id.as_deref(),
        Some("langya")
    );

    let mut aftermath = catalog.build_game("ad220", "cao_cao").unwrap();
    assert!(!aftermath.officers.contains_key("yu_jin"));
    aftermath.year = 221;
    aftermath.month = 6;
    resolve_command_batch_with_history(&mut aftermath, Vec::new(), &catalog);
    assert!(!aftermath.officers.contains_key("yu_jin"));
    resolve_command_batch_with_history(&mut aftermath, Vec::new(), &catalog);
    assert_eq!((aftermath.year, aftermath.month), (221, 8));
    assert!(aftermath.officers["yu_jin"].is_active());
    assert_eq!(aftermath.officers["yu_jin"].faction_id, "cao_cao");

    let wuzhang = catalog.build_game("ad234", "cao_cao").unwrap();
    assert_eq!(
        wuzhang.cities["tianshui"].governor_id.as_deref(),
        Some("guo_huai")
    );
    assert_eq!(
        wuzhang.officers["guo_huai"].city_id.as_deref(),
        Some("tianshui")
    );
    for id in ["hao_zhao", "cao_zhen", "cao_xiu", "wang_shuang"] {
        assert!(!wuzhang.officers.contains_key(id), "{id}");
    }
}

#[test]
fn xiahou_and_cao_relatives_appear_by_service_stage() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let early = catalog.build_game("ad180", "han_court").unwrap();
    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    for id in ["xiahou_dun", "xiahou_yuan", "cao_chun"] {
        assert!(!early.officers.contains_key(id), "{id}");
        assert!(coalition.officers[id].is_active(), "{id}");
        assert_eq!(coalition.officers[id].faction_id, "cao_cao", "{id}");
    }
    let aftermath = catalog.build_game("ad220", "cao_cao").unwrap();
    assert_eq!(
        aftermath.officers["xiahou_shang"].city_id.as_deref(),
        Some("nanyang")
    );
    for id in [
        "xiahou_yuan",
        "cao_chun",
        "cao_tai",
        "cao_zhao",
        "xiahou_ba",
    ] {
        assert!(!aftermath.officers.contains_key(id), "{id}");
    }

    let mut wuzhang = catalog.build_game("ad234", "cao_cao").unwrap();
    assert_eq!(
        wuzhang.officers["xiahou_ba"].city_id.as_deref(),
        Some("longxi")
    );
    assert_eq!(
        wuzhang.officers["cao_tai"].city_id.as_deref(),
        Some("shouchun")
    );
    for id in ["xiahou_wei", "xiahou_hui_male", "xiahou_he"] {
        assert!(!wuzhang.officers.contains_key(id), "{id}");
    }
    wuzhang.year = 248;
    wuzhang.month = 12;
    resolve_command_batch_with_history(&mut wuzhang, Vec::new(), &catalog);
    assert_eq!((wuzhang.year, wuzhang.month), (249, 1));
    assert_eq!(wuzhang.officers["xiahou_ba"].faction_id, "liu_bei");
    assert_eq!(
        wuzhang.officers["xiahou_ba"].city_id.as_deref(),
        Some("chengdu")
    );
}

#[test]
fn wei_retainers_join_after_their_early_service_and_niu_jin_moves_west() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    for (id, city) in [
        ("dian_wei", "chenliu"),
        ("xu_chu", "qiao"),
        ("li_tong", "runan"),
    ] {
        let officer = &coalition.officers[id];
        assert_eq!(officer.status, OfficerStatus::Wild, "{id}");
        assert_eq!(officer.city_id.as_deref(), Some(city), "{id}");
    }
    assert!(coalition.officers["yue_jin"].is_active());
    assert!(!coalition.officers.contains_key("li_dian"));

    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    for id in ["xu_chu", "li_dian", "li_tong"] {
        assert_eq!(guandu.officers[id].faction_id, "cao_cao", "{id}");
    }
    assert!(!guandu.officers.contains_key("dian_wei"));
    assert!(!guandu.officers.contains_key("niu_jin"));

    let aftermath = catalog.build_game("ad220", "cao_cao").unwrap();
    assert_eq!(
        aftermath.officers["niu_jin"].city_id.as_deref(),
        Some("xiangyang")
    );
    assert!(!aftermath.officers.contains_key("li_dian"));
    assert!(!aftermath.officers.contains_key("li_tong"));
    let wuzhang = catalog.build_game("ad234", "cao_cao").unwrap();
    assert_eq!(
        wuzhang.officers["niu_jin"].city_id.as_deref(),
        Some("changan")
    );

    let li_dian = catalog.officer_profile("li_dian").unwrap().unwrap();
    assert_eq!(li_dian.death_year, Some(216));
    assert!(li_dian.death_year_estimated);
    let histories = catalog.officer_histories().unwrap();
    assert!(
        histories["niu_jin"]
            .sources
            .iter()
            .any(|source| source.title.contains("曹仁传"))
    );
    assert!(
        histories["niu_jin"]
            .sources
            .iter()
            .any(|source| source.title.contains("宣帝纪"))
    );
}

#[test]
fn shu_officers_enter_service_and_change_allegiance_in_stages() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let coalition = catalog.build_game("ad190", "liu_bei").unwrap();
    assert!(!coalition.officers.contains_key("chen_dao"));
    let guandu = catalog.build_game("ad200", "liu_bei").unwrap();
    assert!(guandu.officers["chen_dao"].is_active());
    assert_eq!(guandu.officers["xiang_lang"].faction_id, "liu_biao");

    let mut red_cliffs = catalog.build_game("ad208", "liu_bei").unwrap();
    red_cliffs.month = 6;
    resolve_command_batch_with_history(&mut red_cliffs, Vec::new(), &catalog);
    assert_eq!(red_cliffs.officers["xiang_lang"].faction_id, "liu_biao");
    resolve_command_batch_with_history(&mut red_cliffs, Vec::new(), &catalog);
    assert_eq!((red_cliffs.year, red_cliffs.month), (208, 8));
    assert_eq!(red_cliffs.officers["xiang_lang"].faction_id, "liu_bei");
    assert_eq!(
        red_cliffs.officers["xiang_lang"].city_id.as_deref(),
        Some("jiangxia")
    );

    let mut aftermath = catalog.build_game("ad220", "liu_bei").unwrap();
    for officer in ["wang_ping", "liu_feng"] {
        assert_eq!(
            aftermath.officers[officer].city_id.as_deref(),
            Some("hanzhong")
        );
    }
    assert!(!aftermath.officers.contains_key("wu_ban"));
    aftermath.year = 221;
    aftermath.month = 6;
    resolve_command_batch_with_history(&mut aftermath, Vec::new(), &catalog);
    assert_eq!(
        aftermath.officers["wu_ban"].city_id.as_deref(),
        Some("yongan")
    );
    assert!(aftermath.officers["xiang_chong"].is_active());

    let mut transition = catalog.build_game("ad220", "cao_cao").unwrap();
    // Replay Wang Ping's two dated records on a map where both factions hold the intended cities.
    transition.officers.remove("wang_ping");
    for id in ["expansion_003_start_wang_ping", "review_045_wang_ping_shu"] {
        transition.applied_event_ids.remove(id);
    }
    transition.year = 215;
    transition.month = 8;
    resolve_command_batch_with_history(&mut transition, Vec::new(), &catalog);
    assert_eq!(transition.officers["wang_ping"].faction_id, "cao_cao");
    assert_eq!(
        transition.officers["wang_ping"].city_id.as_deref(),
        Some("luoyang")
    );
    let birth_year = transition.officers["wang_ping"].birth_year;
    transition.year = 219;
    transition.month = 5;
    resolve_command_batch_with_history(&mut transition, Vec::new(), &catalog);
    assert_eq!(transition.officers["wang_ping"].faction_id, "liu_bei");
    assert_eq!(
        transition.officers["wang_ping"].city_id.as_deref(),
        Some("hanzhong")
    );
    assert_eq!(transition.officers["wang_ping"].birth_year, birth_year);

    let ma_su = catalog.officer_profile("ma_su").unwrap().unwrap();
    assert_eq!(ma_su.birth_year, Some(190));
    assert!(ma_su.birth_year_estimated);
    let histories = catalog.officer_histories().unwrap();
    assert!(
        histories["wu_ban"]
            .sources
            .iter()
            .any(|source| source.title.contains("杨戏传"))
    );
}

#[test]
fn shu_frontier_officers_can_serve_in_their_reviewed_deployments() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let aftermath = catalog.build_game("ad220", "liu_bei").unwrap();
    for (officer, city) in [
        ("ctk_5f20_7ffc", "zitong"),
        ("ctk_5f20_5db7", "jiangzhou"),
        ("li_hui_shu", "zitong"),
    ] {
        assert_eq!(aftermath.officers[officer].city_id.as_deref(), Some(city));
        assert_eq!(aftermath.officers[officer].faction_id, "liu_bei");
        assert!(aftermath.officers[officer].is_active());
    }

    let mut wuzhang = catalog.build_game("ad234", "liu_bei").unwrap();
    assert!(!wuzhang.officers.contains_key("li_hui_shu"));
    for (officer, city) in [
        ("ctk_5f20_5db7", "jiangyang"),
        ("ma_zhong_shu", "jiangyang"),
        ("lu_kai_shu", "jiangyang"),
        ("huo_yi", "hanzhong"),
        ("chen_shi_shu", "hanzhong"),
    ] {
        assert_eq!(wuzhang.officers[officer].city_id.as_deref(), Some(city));
        validate_command_for_state(
            &wuzhang,
            &Command {
                issuer_faction_id: "liu_bei".into(),
                city_id: city.into(),
                officer_id: Some(officer.into()),
                kind: CommandKind::Develop {
                    focus: DevelopmentFocus::Commerce,
                },
            },
        )
        .unwrap();
    }
    wuzhang.month = 7;
    resolve_command_batch_with_history(&mut wuzhang, Vec::new(), &catalog);
    assert_ne!(
        wuzhang.officers["wu_yi"].city_id.as_deref(),
        Some("hanzhong")
    );
    resolve_command_batch_with_history(&mut wuzhang, Vec::new(), &catalog);
    assert_eq!((wuzhang.year, wuzhang.month), (234, 9));
    assert_eq!(
        wuzhang.officers["wu_yi"].city_id.as_deref(),
        Some("hanzhong")
    );
}

#[test]
fn huang_quan_changes_service_and_li_yan_leaves_after_dismissal() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad220", "liu_bei").unwrap();
    assert_eq!(game.officers["huang_quan"].faction_id, "liu_bei");
    for (year, month, officer, faction, city) in [
        (222, 7, "huang_quan", "cao_cao", "luoyang"),
        (223, 3, "li_yan", "liu_bei", "yongan"),
        (226, 2, "li_yan", "liu_bei", "jiangzhou"),
    ] {
        game.year = year;
        game.month = month;
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert_eq!(game.officers[officer].faction_id, faction);
        assert_eq!(game.officers[officer].city_id.as_deref(), Some(city));
    }
    game.year = 231;
    game.month = 7;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["li_yan"].status, OfficerStatus::Unavailable);

    let later = catalog.build_game("ad234", "liu_bei").unwrap();
    assert!(!later.officers.contains_key("li_yan"));
    assert_eq!(later.officers["huang_quan"].faction_id, "cao_cao");
    let huang_chong = catalog.officer_profile("huang_chong_shu").unwrap().unwrap();
    assert!(huang_chong.relationships.iter().any(|relationship| {
        relationship.target_id == "huang_quan"
            && relationship.kind == OfficerRelationshipKind::ParentChild
    }));
}

#[test]
fn wu_scholars_and_officials_follow_their_reviewed_postings() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad220", "sun_quan").unwrap();
    assert_eq!(
        game.officers["xue_zong"].city_id.as_deref(),
        Some("jiaozhi")
    );
    let histories = catalog.officer_histories().unwrap();
    for (id, title) in [
        ("gu_tan", "顾谭传"),
        ("gu_cheng", "顾承传、顾谭传"),
        ("ctk_5f20_6e29_32", "张温传"),
        ("lu_kai", "陆凯传"),
        ("wei_yao", "韦曜传"),
        ("hua_he", "华核传"),
        ("xue_zong", "薛综传"),
        ("xue_ying", "薛综传附薛莹事迹"),
    ] {
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|source| source.title.ends_with(title)),
            "{id}"
        );
    }
    let stages: &[(_, &[_])] = &[
        ((222, 1), &[("lu_kai", "kuaiji")]),
        (
            (223, 1),
            &[("gu_tan", "jiangxia"), ("ctk_5f20_6e29_32", "jiangxia")],
        ),
        ((224, 8), &[("ctk_5f20_6e29_32", "yuzhang")]),
        ((232, 7), &[("xue_zong", "jianye"), ("gu_cheng", "jianye")]),
        ((234, 8), &[("gu_cheng", "wu")]),
        ((242, 7), &[("lu_kai", "nanhai"), ("wei_yao", "jianye")]),
        ((244, 4), &[("gu_tan", "jianye")]),
        ((252, 4), &[("hua_he", "jianye"), ("xue_ying", "jianye")]),
        ((266, 8), &[("lu_kai", "jiangxia")]),
        ((271, 10), &[("xue_ying", "jiangxia")]),
        ((280, 5), &[("xue_ying", "jianye")]),
    ];
    for &((year, month), postings) in stages {
        (game.year, game.month) = if month == 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        };
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert_eq!((game.year, game.month), (year, month));
        for &(id, city) in postings {
            let officer = &game.officers[id];
            assert_eq!(officer.faction_id, "sun_quan", "{id}");
            assert_eq!(officer.city_id.as_deref(), Some(city), "{id} in {year}");
        }
    }
    for id in ["gu_tan", "gu_cheng", "ctk_5f20_6e29_32"] {
        assert_eq!(game.officers[id].status, OfficerStatus::Unavailable, "{id}");
    }
    assert!(!game.applied_event_ids.contains("review_063_xue_ying_jin"));

    let profile = catalog.officer_profile("xue_ying").unwrap().unwrap();
    assert!(
        profile
            .relationships
            .iter()
            .any(|relationship| relationship.target_id == "xue_zong"
                && relationship.kind == OfficerRelationshipKind::ParentChild)
    );
}

#[test]
fn wu_two_palaces_and_late_consorts_follow_the_reviewed_timeline() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad220", "sun_quan").unwrap();
    assert_eq!(
        game.officers["bu_lianshi"].city_id.as_deref(),
        Some("jianye")
    );
    for id in [
        "zhu_ju",
        "sun_luyu",
        "empress_zhu_sunxiu",
        "empress_teng_sunhao",
    ] {
        assert!(!game.officers.contains_key(id), "{id}");
    }
    let histories = catalog.officer_histories().unwrap();
    for id in [
        "sun_he",
        "sun_ba",
        "zhu_ju",
        "ctk_5f20_4f11",
        "bu_lianshi",
        "sun_luban",
        "sun_luyu",
        "empress_zhu_sunxiu",
        "empress_teng_sunhao",
        "empress_he_sunhao",
        "lady_zhang_sunhe",
    ] {
        assert!(!histories[id].sources.is_empty(), "{id}");
    }
    let stages: &[(_, &[_])] = &[
        ((222, 1), &[("zhu_ju", "jiangxia")]),
        (
            (229, 9),
            &[
                ("zhu_ju", "jianye"),
                ("sun_luyu", "jianye"),
                ("sun_luban", "jianye"),
            ],
        ),
        ((241, 6), &[("ctk_5f20_4f11", "jianye")]),
        ((242, 1), &[("sun_he", "jianye")]),
        ((242, 8), &[("sun_ba", "jianye")]),
        ((250, 12), &[("empress_zhu_sunxiu", "jianye")]),
        (
            (252, 1),
            &[
                ("sun_he", "changsha"),
                ("empress_he_sunhao", "changsha"),
                ("lady_zhang_sunhe", "changsha"),
            ],
        ),
        ((254, 1), &[("empress_zhu_sunxiu", "kuaiji")]),
        (
            (258, 10),
            &[("empress_zhu_sunxiu", "jianye"), ("sun_luban", "yuzhang")],
        ),
        ((259, 1), &[("empress_teng_sunhao", "wu")]),
        (
            (264, 10),
            &[
                ("empress_he_sunhao", "jianye"),
                ("empress_teng_sunhao", "jianye"),
            ],
        ),
        ((280, 5), &[("empress_teng_sunhao", "jianye")]),
    ];
    for &((year, month), postings) in stages {
        (game.year, game.month) = if month == 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        };
        resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
        assert_eq!((game.year, game.month), (year, month));
        for &(id, city) in postings {
            let officer = &game.officers[id];
            assert_eq!(officer.faction_id, "sun_quan", "{id}");
            assert_eq!(officer.city_id.as_deref(), Some(city), "{id} in {year}");
        }
        if (year, month) == (242, 1) {
            assert!(!game.officers.contains_key("sun_ba"));
        }
        if (year, month) == (250, 12) {
            assert_eq!(game.officers["sun_he"].status, OfficerStatus::Unavailable);
            assert_eq!(game.officers["zhu_ju"].status, OfficerStatus::Unavailable);
        }
    }
    assert!(!game.applied_event_ids.contains("review_066_teng_luoyang"));
    for (id, relative) in [
        ("sun_luyu", "sun_quan"),
        ("empress_zhu_sunxiu", "sun_luyu"),
        ("empress_he_sunhao", "sun_hao"),
        ("lady_zhang_sunhe", "ctk_5f20_627f_32"),
    ] {
        let profile = catalog.officer_profile(id).unwrap().unwrap();
        assert!(
            profile
                .relationships
                .iter()
                .any(|relationship| relationship.target_id == relative
                    && relationship.kind == OfficerRelationshipKind::ParentChild),
            "{id} and {relative}"
        );
    }
}

#[test]
fn appointments_after_shu_defeat_wait_for_the_last_shu_city_to_fall() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad234", "cao_cao").unwrap();
    game.year = 263;
    game.month = 12;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    let officers = [
        "luo_xian",
        "huo_yi",
        "xi_zheng",
        "ctk_5f20_7ecd",
        "dong_jue",
        "qiao_zhou",
    ];
    for id in officers {
        assert_eq!(game.officers[id].faction_id, "liu_bei", "{id}");
    }
    game.year = 266;
    game.month = 12;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    for id in officers {
        assert_eq!(game.officers[id].faction_id, "liu_bei", "{id}");
    }

    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("running", "蜀汉尚存", &game).unwrap();
    game = saves.load_slot("running").unwrap();
    for city in game
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "liu_bei")
    {
        city.faction_id = "cao_cao".into();
        city.governor_id = None;
    }
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.status, GameStatus::Running);
    for id in officers {
        assert_eq!(game.officers[id].faction_id, "cao_cao", "{id}");
    }
    assert_eq!(game.officers["luo_xian"].city_id.as_deref(), Some("yongan"));
    assert_eq!(
        game.officers["huo_yi"].city_id.as_deref(),
        Some("jiangyang")
    );
}

#[test]
fn teng_queen_moves_to_luoyang_after_wu_loses_its_last_city() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad234", "cao_cao").unwrap();
    game.year = 264;
    game.month = 9;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    game.year = 280;
    game.month = 4;
    let officer_id = "empress_teng_sunhao";
    let event_id = "review_066_teng_luoyang";
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers[officer_id].faction_id, "sun_quan");
    assert!(!game.applied_event_ids.contains(event_id));

    for city in game
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "sun_quan")
    {
        city.faction_id = "cao_cao".into();
        city.governor_id = None;
    }
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    let officer = &game.officers[officer_id];
    assert_eq!(officer.faction_id, "cao_cao");
    assert_eq!(officer.city_id.as_deref(), Some("luoyang"));
    assert!(game.applied_event_ids.contains(event_id));
}

#[test]
fn shu_court_rosters_track_early_service_and_the_return_from_wu() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let coalition = catalog.build_game("ad190", "liu_bei").unwrap();
    assert!(!coalition.officers.contains_key("sun_qian"));
    assert_eq!(coalition.officers["xu_jing"].faction_id, "dong_zhuo");
    let chibi = catalog.build_game("ad208", "liu_bei").unwrap();
    assert_eq!(chibi.officers["huo_jun"].faction_id, "liu_biao");
    assert_eq!(chibi.officers["ctk_5f20_88d4"].faction_id, "liu_zhang");

    let mut game = catalog.build_game("ad220", "liu_bei").unwrap();
    assert!(!game.officers.contains_key("huo_jun"));
    assert_eq!(
        game.officers["ctk_5f20_88d4"].city_id.as_deref(),
        Some("jiangzhou")
    );
    game.year = 221;
    game.month = 6;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(
        game.officers["ctk_5f20_88d4"].status,
        OfficerStatus::Unavailable
    );
    game.year = 223;
    game.month = 12;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert!(game.officers["ctk_5f20_88d4"].is_active());
    assert_eq!(
        game.officers["ctk_5f20_88d4"].city_id.as_deref(),
        Some("chengdu")
    );

    let later = catalog.build_game("ad234", "liu_bei").unwrap();
    assert!(later.officers["dong_jue"].is_active());
    assert_eq!(
        later.officers["dong_jue"].city_id.as_deref(),
        Some("chengdu")
    );
}

#[test]
fn opening_postings_are_used_for_new_games_only() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("database.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version <= 26)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        pool.close().await;
    });

    let before = SqliteHistoricalCatalog::open(&path).unwrap();
    let original = before.build_game("ad200", "cao_cao").unwrap();
    assert_eq!(
        original.officers["xiahou_yuan"].city_id.as_deref(),
        Some("xuchang")
    );
    let saves = SaveManager::new(temp.path().join("saves"));
    saves
        .save_slot("deployment", "开局驻地", &original)
        .unwrap();
    drop(before);

    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let current = catalog.build_game("ad200", "cao_cao").unwrap();
    assert_eq!(
        current.officers["xiahou_yuan"].city_id.as_deref(),
        Some("chenliu")
    );
    assert_eq!(
        current.officers["cao_cao"].city_id.as_deref(),
        Some("xuchang")
    );
    assert_eq!(
        current.cities["xuchang"].governor_id.as_deref(),
        Some("xun_yu")
    );
    assert_eq!(
        current.officers["xun_yu"].city_id.as_deref(),
        Some("xuchang")
    );
    let mut expected_cities = original.cities.clone();
    let hanzhong = expected_cities.get_mut("hanzhong").unwrap();
    hanzhong.faction_id = "zhang_lu".into();
    hanzhong.governor_id = Some("zhang_lu".into());
    expected_cities.get_mut("jiangxia").unwrap().governor_id = Some("huang_zu".into());
    expected_cities.get_mut("wu").unwrap().governor_id = Some("zhu_zhi".into());
    let xiangping = expected_cities.get_mut("xiangping").unwrap();
    xiangping.faction_id = "liaodong".into();
    xiangping.governor_id = Some("gongsun_du".into());
    expected_cities.get_mut("xiapi").unwrap().gold = 920;
    for (id, city) in expected_cities {
        assert_eq!(current.cities[&id], city, "{id}");
    }
    assert_eq!(current.cities.len(), original.cities.len());
    assert!(current.applied_event_ids.contains("start_xiahou_yuan"));
    assert!(original.applied_event_ids.contains("start_xiahou_yuan"));
    assert_eq!(saves.load_slot("deployment").unwrap(), original);

    let late = catalog.build_game("ad220", "sun_quan").unwrap();
    assert_eq!(late.officers["lu_xun"].city_id.as_deref(), Some("jianye"));
    assert_eq!(
        late.officers["zhuge_jin"].city_id.as_deref(),
        Some("jiangling")
    );
}

#[test]
fn taipingdao_scenario_builds_yellow_turban_roster() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let factions = catalog.selectable_factions("ad180").unwrap();
    let selectable_ids = factions
        .iter()
        .filter(|faction| faction.selectable)
        .map(|faction| faction.id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        selectable_ids,
        BTreeSet::from([
            "dong_zhuo",
            "gongsun_zan",
            "han_court",
            "liu_biao",
            "liu_yan",
            "ma_teng",
            "shi_xie",
            "sun_quan",
            "tao_qian",
            "yellow_turban",
        ])
    );

    let game = catalog.build_game("ad180", "yellow_turban").unwrap();
    assert_eq!(game.scenario_era_name, "光和三年");
    assert_eq!(game.scenario_name, "太平道将兴");
    assert_eq!(game.scenario_full_name(), "光和三年 太平道将兴");
    assert_eq!(game.year, 180);
    assert_eq!(game.factions["yellow_turban"].ruler_id, "ctk_5f20_89d2");
    assert_eq!(game.factions["han_court"].ruler_id, "ctk_5218_5b8f");
    assert_eq!(game.factions["sun_quan"].ruler_id, "sun_jian");
    assert_eq!(game.factions["liu_yan"].ruler_id, "ctk_5218_7109");
    assert_eq!(game.cities["ganling"].faction_id, "yellow_turban");
    assert_eq!(game.cities["zhongshan"].faction_id, "yellow_turban");
    assert_eq!(game.cities["runan"].faction_id, "yellow_turban");
    assert_eq!(game.cities["anding"].faction_id, "dong_zhuo");
    assert_eq!(game.cities["wuwei"].faction_id, "ma_teng");
    assert_eq!(game.cities["youbeiping"].faction_id, "gongsun_zan");
    assert_eq!(game.cities["xiapi"].faction_id, "tao_qian");
    assert_eq!(game.cities["xiangyang"].faction_id, "liu_biao");
    assert_eq!(game.cities["chengdu"].faction_id, "liu_yan");
    assert_eq!(game.cities["wu"].faction_id, "sun_quan");
    assert_eq!(game.cities["jiaozhi"].faction_id, "shi_xie");

    let yellow_roster = game
        .officers
        .values()
        .filter(|officer| officer.faction_id == "yellow_turban" && officer.is_active())
        .map(|officer| officer.id.as_str())
        .collect::<BTreeSet<_>>();
    assert!(yellow_roster.len() >= 10);
    for officer_id in [
        "ctk_5f20_89d2",
        "ctk_5f20_5b9d",
        "ctk_5f20_6881",
        "ctk_5f20_71d5",
        "bo_cai",
        "ma_yuanyi",
        "bu_ji",
        "peng_tuo",
        "guan_hai",
        "zhang_mancheng",
        "zhao_hong_yellow",
        "han_zhong_yellow",
        "sun_xia_yellow",
        "huang_shao",
        "he_man",
        "pei_yuanshao",
    ] {
        assert!(yellow_roster.contains(officer_id), "missing {officer_id}");
        let officer = &game.officers[officer_id];
        assert!(officer.profile.is_some());
        assert!(officer.birth_year != 0);
        assert!(matches!(
            officer.city_id.as_deref(),
            Some("ganling" | "zhongshan" | "runan")
        ));
    }

    let events = catalog.life_events_until(180, 1).unwrap();
    for officer_id in [
        "bo_cai",
        "ma_yuanyi",
        "bu_ji",
        "peng_tuo",
        "guan_hai",
        "zhang_mancheng",
        "zhao_hong_yellow",
        "han_zhong_yellow",
        "sun_xia_yellow",
        "huang_shao",
        "he_man",
        "pei_yuanshao",
    ] {
        let profile = catalog.officer_profile(officer_id).unwrap().unwrap();
        assert!(profile.birth_year.is_some());
        assert!(
            events.iter().any(|event| event.officer_id == officer_id
                && event.faction_id.as_deref() == Some("yellow_turban")
                && event.city_id.is_some()),
            "missing 180 life event for {officer_id}"
        );
    }
}

#[test]
fn taipingdao_scenario_includes_late_han_court_figures() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let game = catalog.build_game("ad180", "han_court").unwrap();

    let han_court_roster_count = game
        .officers
        .values()
        .filter(|officer| officer.faction_id == "han_court" && officer.is_active())
        .count();
    assert!(han_court_roster_count >= 20);

    for officer_id in [
        "ctk_5f20_8ba9",
        "zhao_zhong_eunuch",
        "duan_gui_eunuch",
        "cao_jie_eunuch",
        "lv_qiang_eunuch",
        "he_jin",
        "huangfu_song",
        "zhu_jun",
        "lu_zhi",
        "yuan_wei_han",
        "yang_ci_han",
        "yang_biao_han",
        "qiao_xuan_han",
        "fu_xie_han",
        "zhang_jun_han",
        "lady_wang_lingdi",
    ] {
        let officer = game.officers.get(officer_id).unwrap();
        assert!(officer.is_active(), "{officer_id} should be active");
        assert_eq!(officer.faction_id, "han_court");
        let expected_city = match officer_id {
            "huangfu_song" | "fu_xie_han" => "changan",
            "lu_zhi" => "zhuo",
            "yang_ci_han" | "yang_biao_han" => "hongnong",
            "qiao_xuan_han" => "chenliu",
            _ => "luoyang",
        };
        assert_eq!(officer.city_id.as_deref(), Some(expected_city));
        assert!(officer.profile.is_some());
        assert!(officer.birth_year != 0);
    }
}

#[test]
fn han_court_zhang_jun_has_one_profile_and_april_184_death_record() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("zhang_jun_han").unwrap().unwrap();
    assert!(catalog.officer_profile("ctk_5f20_94a7").unwrap().is_none());
    assert_eq!(profile.native_place.as_deref(), Some("中山"));
    assert!(profile.birth_year_estimated);
    assert_eq!(profile.death_year, Some(184));
    assert!(!profile.death_year_estimated);
    assert!(profile.biography.contains("张钧再次上书"));
    assert!(profile.relationships.iter().any(|relation| {
        relation.target_id == "ctk_5218_5b8f"
            && relation.kind == OfficerRelationshipKind::RulerSubject
    }));

    let histories = catalog.officer_histories().unwrap();
    let history = &histories["zhang_jun_han"];
    assert_eq!(history.events.len(), 2);
    let posting = &history.events[0].event;
    assert_eq!((posting.year, posting.month), (180, 1));
    assert_eq!(posting.kind, LifeEventKind::ServeFaction);
    assert_eq!(posting.city_id.as_deref(), Some("luoyang"));
    let death = &history.events[1].event;
    assert_eq!((death.year, death.month), (184, 4));
    assert_eq!(death.kind, LifeEventKind::Die);
    assert!(
        history
            .sources
            .iter()
            .any(|source| source.title.contains("宦者列传"))
    );
    assert!(
        history
            .sources
            .iter()
            .any(|source| source.title.contains("孝灵帝纪"))
    );

    let later = catalog.build_game("ad190", "cao_cao").unwrap();
    assert!(!later.officers.contains_key("zhang_jun_han"));
    assert!(!later.officers.contains_key("ctk_5f20_94a7"));
}

#[test]
fn merging_zhang_jun_preserves_catalog_edits_and_reassigns_custom_events() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("catalog.sqlite");
    runtime().block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = std::borrow::Cow::Owned(
            migrator
                .iter()
                .filter(|migration| migration.version <= 68)
                .cloned()
                .collect(),
        );
        migrator.run(&pool).await.unwrap();
        sqlx::raw_sql(
            "UPDATE officers SET notes = '玩家自订注记', politics = 82 WHERE id = 'zhang_jun_han';
             UPDATE officers SET biography = '玩家补订生平', intelligence = 64, politics = 90
              WHERE id = 'ctk_5f20_94a7';
             INSERT INTO officer_life_events
              (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
             VALUES ('player_zhang_jun_posting', 'ctk_5f20_94a7', 181, 3, 'MoveToCity', 'han_court', 'changan', '玩家自订履历');",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
    });

    let catalog = SqliteHistoricalCatalog::open_or_create(&path).unwrap();
    let profile = catalog.officer_profile("zhang_jun_han").unwrap().unwrap();
    assert_eq!(profile.biography, "玩家补订生平");
    assert_eq!(profile.notes, "玩家自订注记");
    assert_eq!(profile.stats.intelligence, 64);
    assert_eq!(profile.stats.politics, 82);
    assert!(catalog.officer_profile("ctk_5f20_94a7").unwrap().is_none());
    let events = catalog.life_events_until(184, 4).unwrap();
    let custom = events
        .iter()
        .find(|event| event.id == "player_zhang_jun_posting")
        .unwrap();
    assert_eq!(custom.officer_id, "zhang_jun_han");
    assert_eq!(custom.city_id.as_deref(), Some("changan"));
    assert_eq!(custom.notes, "玩家自订履历");
}

#[test]
fn han_xian_di_profile_includes_imperial_family_relationships() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profile = catalog.officer_profile("han_xian_di").unwrap().unwrap();

    for (target_id, kind) in [
        ("ctk_5218_5b8f", OfficerRelationshipKind::ParentChild),
        ("lady_wang_lingdi", OfficerRelationshipKind::ParentChild),
        ("liu_bian", OfficerRelationshipKind::Sibling),
        ("empress_fu_shou", OfficerRelationshipKind::Spouse),
        ("empress_cao_jie", OfficerRelationshipKind::Spouse),
    ] {
        assert!(
            profile.relationships.iter().any(
                |relationship| relationship.target_id == target_id && relationship.kind == kind
            ),
            "missing han_xian_di -> {target_id} {kind:?}"
        );
    }
}

#[test]
fn taipingdao_scenario_gives_regional_factions_playable_rosters() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let game = catalog.build_game("ad180", "yellow_turban").unwrap();

    let mut active_roster_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for officer in game.officers.values().filter(|officer| officer.is_active()) {
        *active_roster_counts
            .entry(officer.faction_id.as_str())
            .or_default() += 1;
    }

    for faction_id in [
        "dong_zhuo",
        "sun_quan",
        "gongsun_zan",
        "tao_qian",
        "liu_biao",
        "ma_teng",
        "liu_yan",
        "shi_xie",
    ] {
        let count = active_roster_counts
            .get(faction_id)
            .copied()
            .unwrap_or_default();
        assert!(
            count >= 5,
            "{faction_id} should have at least 5 officers, got {count}"
        );
    }

    for (officer_id, faction_id, city_id) in [
        ("li_jue", "dong_zhuo", "anding"),
        ("xu_rong", "dong_zhuo", "tianshui"),
        ("zhu_zhi", "sun_quan", "jianye"),
        ("jiang_qin", "sun_quan", "lujiang"),
        ("yan_gang", "gongsun_zan", "youbeiping"),
        ("gongsun_du", "gongsun_zan", "xiangping"),
        ("chen_deng", "tao_qian", "pengcheng"),
        ("mi_zhu", "tao_qian", "guangling"),
        ("wen_pin", "liu_biao", "nanyang"),
        ("zhao_fan", "liu_biao", "changsha"),
        ("han_sui", "ma_teng", "jiuquan"),
        ("zhao_ang", "ma_teng", "dunhuang"),
        ("liu_zhang", "liu_yan", "zitong"),
        ("yan_yan", "liu_yan", "jiangzhou"),
        ("shi_yi_jiaozhou", "shi_xie", "nanhai"),
        ("shi_wu_jiaozhou", "shi_xie", "yulin"),
    ] {
        let officer = game.officers.get(officer_id).unwrap();
        if officer_id == "mi_zhu" {
            assert_eq!(officer.status, OfficerStatus::Minor);
        } else {
            assert!(officer.is_active(), "{officer_id} should be active");
        }
        assert_eq!(officer.faction_id, faction_id);
        assert_eq!(officer.city_id.as_deref(), Some(city_id));
        assert!(officer.profile.is_some());
        assert!(officer.birth_year != 0);
    }

    for (city_id, governor_id) in [
        ("tianshui", "li_ru"),
        ("xiangping", "gongsun_du"),
        ("pengcheng", "chen_deng"),
        ("nanyang", "wen_pin"),
        ("dunhuang", "zhao_ang"),
        ("zitong", "liu_zhang"),
        ("jianye", "zhu_zhi"),
        ("nanhai", "shi_yi_jiaozhou"),
    ] {
        let city = game.cities.get(city_id).unwrap();
        assert_eq!(city.governor_id.as_deref(), Some(governor_id));
    }
}

#[test]
fn life_events_apply_appearances_deaths_and_do_not_repeat() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    let mut appear_game = catalog.build_game("ad208", "liu_bei").unwrap();
    assert!(!appear_game.officers.contains_key("jiang_wei"));
    appear_game.year = 219;
    appear_game.month = 12;

    resolve_command_batch_with_history(&mut appear_game, Vec::new(), &catalog);

    let jiang_wei = appear_game.officers.get("jiang_wei").unwrap();
    assert_eq!(jiang_wei.status, OfficerStatus::Active);
    assert_eq!(jiang_wei.faction_id, "cao_cao");
    assert!(jiang_wei.city_id.is_some());
    assert!(appear_game.applied_event_ids.contains("start_jiang_wei"));
    appear_game.year = 228;
    appear_game.month = 1;
    resolve_command_batch_with_history(&mut appear_game, Vec::new(), &catalog);
    assert_eq!(appear_game.officers["jiang_wei"].faction_id, "liu_bei");
    assert!(
        appear_game
            .applied_event_ids
            .contains("review_036_jiang_wei_shu")
    );

    let mut death_game = catalog.build_game("ad200", "sun_quan").unwrap();
    assert!(death_game.officers["sun_ce"].is_active());
    death_game.year = 200;
    death_game.month = 11;

    let first_report = resolve_command_batch_with_history(&mut death_game, Vec::new(), &catalog);

    assert!(death_game.applied_event_ids.contains("death_sun_ce"));
    assert_eq!(death_game.officers["sun_ce"].status, OfficerStatus::Active);
    assert!(
        first_report
            .entries
            .iter()
            .any(|entry| entry.message.contains("历史卒年已记录为资料"))
    );

    let applied_count = death_game.applied_event_ids.len();
    death_game.year = 200;
    death_game.month = 11;
    let second_report = resolve_command_batch_with_history(&mut death_game, Vec::new(), &catalog);

    assert_eq!(death_game.applied_event_ids.len(), applied_count);
    assert!(
        !second_report
            .entries
            .iter()
            .any(|entry| entry.message.contains("孙策"))
    );
}

#[test]
fn a_later_appearance_preserves_an_officer_and_his_orders() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad180", "liu_yan").unwrap();
    let officer_id = "zhang_ren";
    let event_id = "start_zhang_ren";
    assert_eq!(game.officers[officer_id].status, OfficerStatus::Minor);
    game.year = 182;
    game.month = 12;

    let mut coming_of_age = game.clone();
    resolve_command_batch_with_history(&mut coming_of_age, Vec::new(), &catalog);
    assert!(coming_of_age.officers[officer_id].is_active());
    assert_eq!(coming_of_age.officers[officer_id].faction_id, "liu_yan");
    assert_eq!(
        coming_of_age.officers[officer_id].city_id.as_deref(),
        Some("hanzhong")
    );
    assert!(coming_of_age.applied_event_ids.contains(event_id));

    // Use an adult Zhang Ren for both cases where the player has already assigned him a duty.
    let officer = game.officers.get_mut(officer_id).unwrap();
    officer.birth_year = 164;
    officer.status = OfficerStatus::Active;
    game.cities.get_mut("hanzhong").unwrap().governor_id = Some(officer_id.into());

    let mut stationary = game.clone();
    resolve_command_batch_with_history(&mut stationary, Vec::new(), &catalog);
    assert_eq!(stationary.officers[officer_id].faction_id, "liu_yan");
    assert_eq!(
        stationary.officers[officer_id].city_id.as_deref(),
        Some("hanzhong")
    );
    assert_eq!(
        stationary.cities["hanzhong"].governor_id.as_deref(),
        Some(officer_id)
    );
    assert!(stationary.applied_event_ids.contains(event_id));

    let command = Command {
        issuer_faction_id: "liu_yan".into(),
        city_id: "hanzhong".into(),
        officer_id: Some(officer_id.into()),
        kind: CommandKind::Transfer {
            target_city_id: "zitong".into(),
            troops: TroopPool::default(),
            officer_ids: Vec::new(),
            resources: ResourceBundle::default(),
            stock: StockCargo::default(),
        },
    };
    queue_player_command(&mut game, command.clone()).unwrap();
    resolve_command_batch_with_history(&mut game, vec![command], &catalog);

    assert_eq!((game.year, game.month), (183, 1));
    assert_eq!(game.officers[officer_id].faction_id, "liu_yan");
    assert_eq!(game.officers[officer_id].city_id, None);
    assert!(game.army_movements.iter().any(|movement| {
        movement.kind == ArmyMovementKind::Transfer
            && movement.commander_id == officer_id
            && movement.target_city_id == "zitong"
    }));
    assert!(game.applied_event_ids.contains(event_id));
}

#[test]
fn historical_postings_respect_current_allegiance_and_destination_control() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut seed = catalog.build_game("ad180", "han_court").unwrap();
    let officer_id = "huangfu_song";
    let event_id = "review_070_huangfu_song_yingchuan";
    seed.year = 184;
    seed.month = 2;
    seed.officers.get_mut(officer_id).unwrap().loyalty = 97;
    seed.cities.get_mut("changan").unwrap().governor_id = Some(officer_id.into());

    let mut historical = seed.clone();
    resolve_command_batch_with_history(&mut historical, Vec::new(), &catalog);
    assert_eq!(
        historical.officers[officer_id].city_id.as_deref(),
        Some("yingchuan")
    );
    assert_eq!(historical.officers[officer_id].loyalty, 97);
    assert_eq!(historical.cities["changan"].governor_id, None);
    assert!(
        historical
            .events
            .iter()
            .any(|event| event.kind == GameEventKind::HistoricalLife
                && event.officer_id.as_deref() == Some(officer_id)
                && event.city_id.as_deref() == Some("yingchuan"))
    );

    let mut occupied = seed.clone();
    occupied.cities.get_mut("yingchuan").unwrap().faction_id = "yellow_turban".into();
    resolve_command_batch_with_history(&mut occupied, Vec::new(), &catalog);
    assert_eq!(
        occupied.officers[officer_id].city_id.as_deref(),
        Some("changan")
    );
    assert_eq!(
        occupied.cities["changan"].governor_id.as_deref(),
        Some(officer_id)
    );
    assert!(occupied.applied_event_ids.contains(event_id));
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("diverged", "颍川易主", &occupied).unwrap();
    occupied = saves.load_slot("diverged").unwrap();
    occupied.cities.get_mut("yingchuan").unwrap().faction_id = "han_court".into();
    resolve_command_batch_with_history(&mut occupied, Vec::new(), &catalog);
    assert_eq!(
        occupied.officers[officer_id].city_id.as_deref(),
        Some("changan")
    );

    let mut enlisted = seed;
    let yellow_turban_city = enlisted
        .cities
        .values()
        .find(|city| city.faction_id == "yellow_turban")
        .unwrap()
        .id
        .clone();
    let officer = enlisted.officers.get_mut(officer_id).unwrap();
    officer.faction_id = "yellow_turban".into();
    officer.city_id = Some(yellow_turban_city.clone());
    enlisted.cities.get_mut("changan").unwrap().governor_id = None;
    resolve_command_batch_with_history(&mut enlisted, Vec::new(), &catalog);
    assert_eq!(enlisted.officers[officer_id].faction_id, "yellow_turban");
    assert_eq!(
        enlisted.officers[officer_id].city_id.as_deref(),
        Some(yellow_turban_city.as_str())
    );
    assert!(enlisted.applied_event_ids.contains(event_id));
}

#[test]
fn historical_posting_preserves_a_player_transfer_already_in_progress() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad180", "han_court").unwrap();
    game.year = 184;
    game.month = 2;
    let command = Command {
        issuer_faction_id: "han_court".into(),
        city_id: "changan".into(),
        officer_id: Some("huangfu_song".into()),
        kind: CommandKind::Transfer {
            target_city_id: "luoyang".into(),
            troops: TroopPool::default(),
            officer_ids: Vec::new(),
            resources: ResourceBundle::default(),
            stock: StockCargo::default(),
        },
    };
    queue_player_command(&mut game, command.clone()).unwrap();
    resolve_command_batch_with_history(&mut game, vec![command], &catalog);
    assert_eq!((game.year, game.month), (184, 3));
    assert_eq!(game.officers["huangfu_song"].city_id, None);
    assert!(
        game.army_movements
            .iter()
            .any(|movement| movement.kind == ArmyMovementKind::Transfer
                && movement.commander_id == "huangfu_song"
                && movement.target_city_id == "luoyang")
    );
    assert!(
        game.applied_event_ids
            .contains("review_070_huangfu_song_yingchuan")
    );
}

#[test]
fn reviewed_han_ministers_have_sources_and_service_stages() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, source) in [
        ("yang_ci_han", "杨震传附杨赐"),
        ("yang_biao_han", "杨震传附杨彪"),
        ("lu_zhi", "卢植传"),
        ("huangfu_song", "皇甫嵩传"),
    ] {
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|entry| entry.title.ends_with(source)),
            "{id}"
        );
    }
    let yang_ci = histories["yang_ci_han"]
        .events
        .iter()
        .find(|entry| entry.event.kind == LifeEventKind::Die)
        .unwrap();
    assert_eq!((yang_ci.event.year, yang_ci.event.month), (185, 10));
    let mut game = catalog.build_game("ad190", "yuan_shao").unwrap();
    game.year = 191;
    game.month = 8;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["lu_zhi"].faction_id, "yuan_shao");
    assert_eq!(game.officers["lu_zhi"].city_id.as_deref(), Some("ye"));
}

#[test]
fn reviewed_late_han_literati_have_sources_and_distinct_service_stages() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, source) in [
        ("cai_yong", "蔡邕传"),
        ("cai_yan", "董祀妻蔡琰传"),
        ("wang_can", "王粲传及卫觊传"),
        ("mi_heng", "祢衡传"),
    ] {
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|entry| entry.title.ends_with(source)),
            "{id}"
        );
    }
    let early = catalog.build_game("ad180", "han_court").unwrap();
    assert_eq!(early.officers["cai_yong"].status, OfficerStatus::Wild);
    assert_eq!(early.officers["cai_yong"].city_id.as_deref(), Some("wu"));
    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    assert!(!guandu.officers.contains_key("cai_yan"));
    assert!(!guandu.officers.contains_key("mi_heng"));
    assert_eq!(
        guandu.officers["wang_can"].city_id.as_deref(),
        Some("xiangyang")
    );

    let mut coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    assert_eq!(
        coalition.officers["cai_yong"].city_id.as_deref(),
        Some("luoyang")
    );
    coalition.month = 2;
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    assert_eq!(
        coalition.officers["cai_yong"].city_id.as_deref(),
        Some("changan")
    );

    coalition.year = 195;
    coalition.month = 11;
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    assert_eq!(
        coalition.officers["cai_yan"].status,
        OfficerStatus::Unavailable
    );
    coalition.year = 207;
    coalition.month = 11;
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    assert_eq!(coalition.officers["cai_yan"].status, OfficerStatus::Wild);
    assert!(
        coalition
            .applied_event_ids
            .contains("review_072_cai_yan_return")
    );

    let mut red_cliffs = catalog.build_game("ad208", "cao_cao").unwrap();
    red_cliffs.month = 8;
    resolve_command_batch_with_history(&mut red_cliffs, Vec::new(), &catalog);
    assert_eq!(red_cliffs.officers["wang_can"].faction_id, "liu_biao");
    for city in red_cliffs
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "liu_biao")
    {
        city.faction_id = "cao_cao".into();
    }
    resolve_command_batch_with_history(&mut red_cliffs, Vec::new(), &catalog);
    assert_eq!(
        red_cliffs.officers["wang_can"].city_id.as_deref(),
        Some("xuchang")
    );
    assert_eq!(red_cliffs.officers["wang_can"].faction_id, "cao_cao");
}

#[test]
fn reviewed_yellow_turban_leaders_leave_only_when_their_history_applies() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, month) in [
        ("ctk_5f20_89d2", 10),
        ("ctk_5f20_5b9d", 11),
        ("ctk_5f20_6881", 10),
        ("ma_yuanyi", 2),
        ("zhang_mancheng", 6),
        ("zhao_hong_yellow", 8),
        ("han_zhong_yellow", 10),
        ("sun_xia_yellow", 11),
    ] {
        assert!(
            histories[id].events.iter().any(|entry| {
                entry.event.kind == LifeEventKind::Die
                    && (entry.event.year, entry.event.month) == (184, month)
            }),
            "{id}"
        );
    }

    let mut game = catalog.build_game("ad180", "han_court").unwrap();
    game.year = 184;
    game.month = 7;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    for id in ["bo_cai", "peng_tuo", "bu_ji"] {
        assert!(game.officers[id].is_active(), "{id}");
        assert!(
            !game
                .applied_event_ids
                .contains(&format!("chronology_016_death_{id}"))
        );
    }

    for city in game
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "yellow_turban")
    {
        city.faction_id = "han_court".into();
        city.governor_id = None;
    }
    let recruited = game.officers.get_mut("bo_cai").unwrap();
    recruited.faction_id = "han_court".into();
    recruited.city_id = Some("runan".into());
    game.cities.get_mut("runan").unwrap().governor_id = Some("bo_cai".into());
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert!(game.officers["bo_cai"].is_active());
    assert_eq!(game.cities["runan"].governor_id.as_deref(), Some("bo_cai"));
    assert_eq!(game.officers["peng_tuo"].status, OfficerStatus::Unavailable);
    assert_eq!(game.officers["bu_ji"].status, OfficerStatus::Unavailable);
    for id in ["bo_cai", "peng_tuo", "bu_ji"] {
        assert!(
            game.applied_event_ids
                .contains(&format!("chronology_016_death_{id}"))
        );
    }
}

#[test]
fn zhang_yan_starts_independent_of_the_yellow_turbans_and_later_joins_cao_cao() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let id = "ctk_5f20_71d5";
    let early = catalog.build_game("ad190", "cao_cao").unwrap();
    assert_eq!(early.officers[id].faction_id, "wild");
    assert_eq!(early.officers[id].city_id.as_deref(), Some("zhongshan"));

    let late = catalog.build_game("ad208", "cao_cao").unwrap();
    assert!(late.officers[id].is_active());
    assert_eq!(late.officers[id].faction_id, "cao_cao");
    assert_eq!(late.officers[id].city_id.as_deref(), Some("ye"));
}

#[test]
fn jingzhou_yizhou_and_jiaozhou_officers_start_at_reviewed_postings() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    let zhang_jin = &coalition.officers["ctk_5f20_6d25"];
    assert_eq!(zhang_jin.status, OfficerStatus::Wild);
    assert_eq!(zhang_jin.city_id.as_deref(), Some("luoyang"));
    assert!(!coalition.officers.contains_key("lady_fan"));

    let red_cliffs = catalog.build_game("ad208", "liu_biao").unwrap();
    for (id, faction, city) in [
        ("ctk_5f20_5141", "liu_biao", "xiangyang"),
        ("lady_fan", "liu_biao", "guiyang"),
        ("ctk_5f20_8083", "liu_zhang", "zitong"),
        ("ctk_5f20_6d25", "wild", "jiaozhi"),
    ] {
        let officer = &red_cliffs.officers[id];
        assert_eq!(officer.faction_id, faction, "{id}");
        assert_eq!(officer.city_id.as_deref(), Some(city), "{id}");
    }

    let three_kingdoms = catalog.build_game("ad220", "sun_quan").unwrap();
    let shi_hui = &three_kingdoms.officers["shi_hui_jiaozhou"];
    assert_eq!(shi_hui.faction_id, "sun_quan");
    assert_eq!(shi_hui.city_id.as_deref(), Some("jiaozhi"));
    let wuzhang = catalog.build_game("ad234", "sun_quan").unwrap();
    assert!(!wuzhang.officers.contains_key("shi_hui_jiaozhou"));
}

#[test]
fn wei_ministers_follow_distinct_service_dates_and_postings() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    assert_eq!(coalition.officers["hua_xin"].status, OfficerStatus::Wild);
    assert_eq!(
        coalition.officers["hua_xin"].city_id.as_deref(),
        Some("luoyang")
    );
    assert_eq!(coalition.officers["wang_lang"].faction_id, "tao_qian");
    for id in ["sima_lang", "jia_kui", "jiang_ji"] {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }

    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    assert_eq!(
        guandu.officers["hua_xin"].city_id.as_deref(),
        Some("yuzhang")
    );
    assert_eq!(
        guandu.officers["wang_lang"].city_id.as_deref(),
        Some("kuaiji")
    );

    let red_cliffs = catalog.build_game("ad208", "cao_cao").unwrap();
    for (id, city) in [
        ("hua_xin", "xuchang"),
        ("wang_lang", "xuchang"),
        ("jia_kui", "xuchang"),
        ("sima_lang", "chenliu"),
        ("jiang_ji", "chen"),
    ] {
        assert_eq!(red_cliffs.officers[id].faction_id, "cao_cao", "{id}");
        assert_eq!(
            red_cliffs.officers[id].city_id.as_deref(),
            Some(city),
            "{id}"
        );
    }
}

#[test]
fn reviewed_palace_eunuchs_have_documented_departure_dates() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, date, source) in [
        ("cao_jie_eunuch", (181, 12), "曹节传"),
        ("ctk_5f20_8ba9", (189, 8), "张让传"),
        ("zhao_zhong_eunuch", (189, 8), "张让传附赵忠"),
        ("duan_gui_eunuch", (189, 8), "侯览传附段珪"),
        ("lv_qiang_eunuch", (184, 12), "吕强传"),
    ] {
        let history = &histories[id];
        assert!(
            history
                .sources
                .iter()
                .any(|entry| entry.title.ends_with(source)),
            "{id}"
        );
        assert!(
            history.events.iter().any(|entry| {
                entry.event.kind == LifeEventKind::Die
                    && (entry.event.year, entry.event.month) == date
            }),
            "{id}"
        );
    }
}

#[test]
fn reviewed_dong_zhuo_officers_follow_the_fall_of_changan() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, month, kind) in [
        ("xu_rong", 6, LifeEventKind::Die),
        ("dong_min", 4, LifeEventKind::Die),
        ("li_su", 5, LifeEventKind::Die),
        ("dong_bai", 4, LifeEventKind::BecomeUnavailable),
    ] {
        assert!(
            histories[id].events.iter().any(|entry| {
                (entry.event.year, entry.event.month) == (192, month) && entry.event.kind == kind
            }),
            "{id}"
        );
    }
    let xu_rong = catalog.officer_profile("xu_rong").unwrap().unwrap();
    let li_su = catalog.officer_profile("li_su").unwrap().unwrap();
    assert_eq!(xu_rong.native_place.as_deref(), Some("玄菟郡"));
    assert_eq!(li_su.native_place.as_deref(), Some("五原郡"));

    let mut coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    assert_eq!(coalition.officers["dong_bai"].status, OfficerStatus::Minor);
    coalition.year = 192;
    coalition.month = 3;
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    assert_eq!(
        coalition.officers["dong_bai"].status,
        OfficerStatus::Unavailable
    );
    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    for id in ["xu_rong", "dong_min", "li_su", "dong_bai"] {
        assert!(!guandu.officers.contains_key(id), "{id}");
    }
}

#[test]
fn youzhou_rebellion_figures_enter_during_their_lifetimes() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad180", "han_court").unwrap();
    let ids = ["ctk_5f20_7eaf", "ctk_5f20_4e3e"];
    game.year = 187;
    game.month = 4;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    for id in ids {
        assert!(!game.officers.contains_key(id), "{id}");
    }
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    for id in ids {
        assert_eq!(game.officers[id].status, OfficerStatus::Wild, "{id}");
    }
    game.year = 189;
    game.month = 2;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers[ids[1]].status, OfficerStatus::Unavailable);
    assert!(
        game.applied_event_ids
            .contains("chronology_016_death_ctk_5f20_7eaf")
    );
    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    for id in ids {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }
    let histories = catalog.officer_histories().unwrap();
    for id in ids {
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|source| source.title.ends_with("孝灵帝纪")),
            "{id}"
        );
    }
}

#[test]
fn reviewed_late_han_court_records_follow_their_sources() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, date, kind, source) in [
        ("ctk_5218_9676", (185, 10), LifeEventKind::Die, "刘陶传"),
        (
            "ctk_5218_5ba0",
            (169, 11),
            LifeEventKind::BecomeUnavailable,
            "刘宠传",
        ),
        (
            "ctk_5f20_6e29_31",
            (191, 10),
            LifeEventKind::Die,
            "董卓传附张温",
        ),
        ("he_jin", (189, 8), LifeEventKind::Die, "何进传"),
        ("he_miao", (189, 8), LifeEventKind::Die, "何进传附何苗"),
        ("jian_shuo", (189, 4), LifeEventKind::Die, "何进传附蹇硕"),
    ] {
        let history = &histories[id];
        assert!(
            history
                .sources
                .iter()
                .any(|entry| entry.title.ends_with(source)),
            "{id}"
        );
        assert!(
            history.events.iter().any(|entry| {
                entry.event.kind == kind && (entry.event.year, entry.event.month) == date
            }),
            "{id}"
        );
    }

    let mut game = catalog.build_game("ad180", "han_court").unwrap();
    assert!(!game.officers.contains_key("ctk_5218_5ba0"));
    assert!(!game.officers.contains_key("ctk_5218_9676"));
    game.year = 182;
    game.month = 12;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(
        game.officers["ctk_5218_9676"].city_id.as_deref(),
        Some("luoyang")
    );
    game.year = 185;
    game.month = 7;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(
        game.officers["ctk_5f20_6e29_31"].city_id.as_deref(),
        Some("changan")
    );
    game.year = 186;
    game.month = 11;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(
        game.officers["ctk_5f20_6e29_31"].city_id.as_deref(),
        Some("luoyang")
    );

    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    for id in ["ctk_5218_9676", "he_jin", "he_miao", "jian_shuo"] {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }
}

#[test]
fn reviewed_han_scholars_follow_their_documented_service_and_deaths() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, title) in [
        ("kong_rong", "孔融传"),
        ("xu_zijiang", "许劭传"),
        ("ctk_5f20_4fed", "张俭传"),
    ] {
        assert!(
            histories[id]
                .sources
                .iter()
                .any(|source| source.title.ends_with(title)),
            "missing biography source for {id}"
        );
    }

    let mut early = catalog.build_game("ad180", "yellow_turban").unwrap();
    let xu_shao = &early.officers["xu_zijiang"];
    assert_eq!(xu_shao.name, "许劭");
    assert_eq!(xu_shao.status, OfficerStatus::Wild);
    assert_eq!(xu_shao.city_id.as_deref(), Some("runan"));
    assert!(!early.officers.contains_key("ctk_5f20_4fed"));
    early.year = 184;
    early.month = 2;
    resolve_command_batch_with_history(&mut early, Vec::new(), &catalog);
    assert_eq!(early.officers["ctk_5f20_4fed"].status, OfficerStatus::Wild);
    assert!(early.applied_event_ids.contains("ctk_start_ctk_5f20_4fed"));
    assert!(histories["ctk_5f20_4fed"].events.iter().any(|entry| {
        entry.event.kind == LifeEventKind::Appear
            && (entry.event.year, entry.event.month) == (184, 3)
            && entry.event.city_id.as_deref() == Some("shanyang")
    }));

    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    assert!(!guandu.officers.contains_key("xu_zijiang"));
    assert!(!guandu.officers.contains_key("ctk_5f20_4fed"));
    assert_eq!(guandu.officers["kong_rong"].faction_id, "cao_cao");
    assert_eq!(
        guandu.officers["kong_rong"].city_id.as_deref(),
        Some("xuchang")
    );
    assert_ne!(
        guandu.cities["beihai"].governor_id.as_deref(),
        Some("kong_rong")
    );

    let mut red_cliffs = catalog.build_game("ad208", "cao_cao").unwrap();
    red_cliffs.month = 7;
    assert!(!red_cliffs.applied_event_ids.contains("death_kong_rong"));
    resolve_command_batch_with_history(&mut red_cliffs, Vec::new(), &catalog);
    assert_eq!(red_cliffs.month, 8);
    assert_eq!(
        red_cliffs.officers["kong_rong"].status,
        OfficerStatus::Active
    );
    assert!(red_cliffs.applied_event_ids.contains("death_kong_rong"));
}

#[test]
fn reviewed_rulers_have_sourced_departures_and_playable_openings() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for (id, date, source) in [
        ("cao_cao", (220, 1), "武帝纪"),
        ("cao_pi", (226, 5), "文帝纪"),
        ("liu_bei", (223, 4), "先主传"),
        ("sun_jian", (191, 12), "孙坚传"),
        ("sun_ce", (200, 12), "孙策传"),
        ("sun_quan", (252, 4), "吴主传"),
        ("yuan_shao", (202, 5), "袁绍传"),
        ("yuan_shu", (199, 6), "袁术传"),
        ("tao_qian", (194, 12), "陶谦传"),
        ("ctk_5218_5b8f", (189, 4), "孝灵帝纪"),
        ("han_xian_di", (234, 3), "孝献帝纪"),
        ("dong_zhuo", (192, 4), "董卓传"),
        ("lu_bu", (199, 1), "吕布传"),
        ("shi_xie", (226, 12), "士燮传"),
    ] {
        let history = &histories[id];
        assert!(
            history
                .sources
                .iter()
                .any(|entry| entry.title.ends_with(source)),
            "{id}: {source}"
        );
        assert!(
            history.events.iter().any(|entry| {
                entry.event.kind == LifeEventKind::Die
                    && (entry.event.year, entry.event.month) == date
            }),
            "{id}: {date:?}"
        );
    }

    for (scenario, faction, ruler) in [
        ("ad180", "han_court", "ctk_5218_5b8f"),
        ("ad180", "dong_zhuo", "dong_zhuo"),
        ("ad180", "shi_xie", "shi_xie"),
        ("ad190", "yuan_shao", "yuan_shao"),
        ("ad190", "yuan_shu", "yuan_shu"),
        ("ad200", "sun_quan", "sun_ce"),
        ("ad208", "liu_bei", "liu_bei"),
        ("ad220", "cao_cao", "cao_pi"),
        ("ad234", "sun_quan", "sun_quan"),
    ] {
        let game = catalog.build_game(scenario, faction).unwrap();
        assert_eq!(game.factions[faction].ruler_id, ruler);
        let officer = &game.officers[ruler];
        assert!(officer.is_active(), "{scenario}/{ruler}");
        assert_eq!(officer.faction_id, faction);
        assert_eq!(
            game.cities[officer.city_id.as_deref().unwrap()].faction_id,
            faction
        );
    }

    let mut early = catalog.build_game("ad180", "han_court").unwrap();
    assert_eq!(
        early.officers["ctk_5218_5b8f"].city_id.as_deref(),
        Some("luoyang")
    );
    assert!(!early.officers.contains_key("han_xian_di"));
    early.month = 12;
    resolve_command_batch_with_history(&mut early, Vec::new(), &catalog);
    assert_eq!(early.officers["han_xian_di"].status, OfficerStatus::Minor);
    assert_eq!(
        early.officers["han_xian_di"].city_id.as_deref(),
        Some("luoyang")
    );

    let mut game = catalog.build_game("ad190", "cao_cao").unwrap();
    game.year = 193;
    game.month = 12;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["sun_ce"].faction_id, "yuan_shu");
    game.month = 12;
    let mut no_sun_territory = game.clone();
    resolve_command_batch_with_history(&mut no_sun_territory, Vec::new(), &catalog);
    assert_eq!(
        no_sun_territory.officers["sun_ce"].status,
        OfficerStatus::Wild
    );
    game.cities.get_mut("jianye").unwrap().faction_id = "sun_quan".into();
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["sun_ce"].faction_id, "sun_quan");
    assert_eq!(game.officers["sun_ce"].city_id.as_deref(), Some("jianye"));
}

#[test]
fn historical_deployments_fall_within_documented_lifetimes() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let profiles = catalog.officer_profiles().unwrap();
    let histories = catalog.officer_histories().unwrap();
    for profile in profiles {
        let Some(history) = histories.get(&profile.id) else {
            continue;
        };
        for entry in &history.events {
            let event = &entry.event;
            if !matches!(
                event.kind,
                LifeEventKind::Appear | LifeEventKind::ServeFaction | LifeEventKind::MoveToCity
            ) {
                continue;
            }
            assert!(
                profile.birth_year.is_none_or(|year| year <= event.year)
                    && profile.death_year.is_none_or(|year| event.year <= year),
                "{}: {} {}",
                profile.name,
                event.id,
                event.year
            );
        }
    }
}

#[test]
fn shu_household_members_enter_and_transfer_in_playable_campaigns() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let guandu = catalog.build_game("ad200", "liu_bei").unwrap();
    for id in ["lady_gan", "lady_mi"] {
        assert_eq!(guandu.officers[id].faction_id, "liu_bei");
        assert_eq!(guandu.officers[id].city_id.as_deref(), Some("xiapi"));
    }
    let mut game = catalog.build_game("ad208", "liu_bei").unwrap();
    assert!(!game.officers.contains_key("lady_sun"));
    assert_eq!(game.officers["empress_mu"].faction_id, "liu_zhang");

    game.year = 209;
    game.month = 11;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["lady_sun"].faction_id, "liu_bei");
    game.year = 211;
    game.month = 11;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["lady_sun"].faction_id, "sun_quan");

    game.year = 214;
    game.month = 11;
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert!(!game.applied_event_ids.contains("review_080_mu_liu_bei"));
    for city in game
        .cities
        .values_mut()
        .filter(|city| city.faction_id == "liu_zhang")
    {
        city.faction_id = "liu_bei".into();
        city.governor_id = None;
    }
    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);
    assert_eq!(game.officers["empress_mu"].faction_id, "liu_bei");
    assert_eq!(
        game.officers["empress_mu"].city_id.as_deref(),
        Some("chengdu")
    );
    assert!(game.applied_event_ids.contains("review_080_mu_liu_bei"));
}

#[test]
fn cao_and_jin_family_members_follow_their_revised_entry_dates() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    assert!(coalition.officers.contains_key("cao_ang"));
    for id in [
        "cao_chong",
        "cao_zhi",
        "sima_wang",
        "sima_zhou",
        "wang_su",
        "xin_xianying",
        "xun_song",
    ] {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }
    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    assert!(!guandu.officers.contains_key("cao_ang"));
    assert_eq!(guandu.officers["cao_chong"].status, OfficerStatus::Minor);
    assert!(!guandu.officers.contains_key("cao_zhi"));
    let red_cliffs = catalog.build_game("ad208", "cao_cao").unwrap();
    assert_eq!(red_cliffs.officers["cao_zhi"].status, OfficerStatus::Minor);
    assert_eq!(
        red_cliffs.officers["cao_zhi"].city_id.as_deref(),
        Some("ye")
    );
    let mut later = catalog.build_game("ad234", "cao_cao").unwrap();
    assert!(later.officers["wang_su"].is_active());
    assert!(later.officers["xin_xianying"].is_active());
    assert!(!later.officers.contains_key("sima_zhou"));
    assert!(!later.officers.contains_key("sima_wang"));
    later.year = 244;
    later.month = 12;
    resolve_command_batch_with_history(&mut later, Vec::new(), &catalog);
    assert!(later.officers["sima_zhou"].is_active());
    later.year = 251;
    later.month = 4;
    resolve_command_batch_with_history(&mut later, Vec::new(), &catalog);
    assert!(later.officers["sima_wang"].is_active());
}

#[test]
fn han_imperial_household_follows_the_two_capital_moves() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let early = catalog.build_game("ad180", "han_court").unwrap();
    assert!(!early.officers.contains_key("empress_song_ling"));
    assert_eq!(
        early.officers["empress_he"].city_id.as_deref(),
        Some("luoyang")
    );
    assert_eq!(early.officers["liu_bian"].status, OfficerStatus::Minor);
    let mut coalition = catalog.build_game("ad190", "cao_cao").unwrap();
    for id in [
        "empress_he",
        "liu_bian",
        "lady_tang_hongnong",
        "empress_fu_shou",
    ] {
        assert!(!coalition.officers.contains_key(id), "{id}");
    }
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    assert_eq!(
        coalition.officers["lady_tang_hongnong"].status,
        OfficerStatus::Wild
    );
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    assert_eq!(
        coalition.officers["empress_fu_shou"].city_id.as_deref(),
        Some("changan")
    );
    coalition.year = 196;
    coalition.month = 8;
    resolve_command_batch_with_history(&mut coalition, Vec::new(), &catalog);
    for id in ["empress_fu_shou", "consort_dong_han"] {
        assert_eq!(coalition.officers[id].city_id.as_deref(), Some("xuchang"));
        assert_eq!(coalition.officers[id].faction_id, "cao_cao");
    }
    let guandu = catalog.build_game("ad200", "cao_cao").unwrap();
    assert!(!guandu.officers.contains_key("consort_dong_han"));
    assert_eq!(
        guandu.officers["empress_fu_shou"].city_id.as_deref(),
        Some("xuchang")
    );
}

#[test]
fn life_events_with_loyalty_apply_initial_loyalty() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    let mut game = catalog.build_game("ad208", "liu_bei").unwrap();
    assert!(!game.officers.contains_key("ctk_5f20_6e29_32"));
    game.year = 222;
    game.month = 12;

    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);

    let officer = game.officers.get("ctk_5f20_6e29_32").unwrap();
    assert_eq!(officer.name, "张温");
    assert_eq!(officer.loyalty, 76);
    assert_eq!(officer.status, OfficerStatus::Active);
    assert_eq!(officer.faction_id, "sun_quan");
}

#[test]
fn life_event_officer_becomes_wild_when_target_faction_has_no_city() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    let mut game = catalog.build_game("ad208", "cao_cao").unwrap();
    for city in game.cities.values_mut() {
        if city.faction_id == "liu_bei" {
            city.faction_id = "cao_cao".to_string();
        }
    }
    game.year = 228;
    game.month = 1;

    resolve_command_batch_with_history(&mut game, Vec::new(), &catalog);

    let jiang_wei = game.officers.get("jiang_wei").unwrap();
    assert_eq!(jiang_wei.status, OfficerStatus::Wild);
    assert_eq!(jiang_wei.faction_id, WILD_FACTION_ID);
    assert!(jiang_wei.city_id.is_some());
}

#[test]
fn starting_scenario_keeps_cutoff_wild_life_event_officers() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();

    let game = catalog.build_game("ad208", "liu_bei").unwrap();

    assert!(
        game.officers
            .values()
            .any(|officer| officer.status == OfficerStatus::Wild
                && officer.faction_id == WILD_FACTION_ID
                && officer.city_id.is_some())
    );
}
