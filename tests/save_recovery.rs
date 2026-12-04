use shogun::game::*;
use std::fs;

fn game() -> GameState {
    SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap()
}

#[test]
fn a_corrupt_latest_save_recovers_the_previous_snapshot_without_rewriting_either_file() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let first = game();
    saves.save_slot("slot1", "第一月", &first).unwrap();
    let mut second = first.clone();
    second.advance_month();
    saves.save_slot("slot1", "第二月", &second).unwrap();
    let primary = temp.path().join("slots/slot1.json");
    let backup = temp.path().join("slots/slot1.json.bak");
    fs::write(&primary, b"{").unwrap();
    let primary_bytes = fs::read(&primary).unwrap();
    let backup_bytes = fs::read(&backup).unwrap();
    assert_eq!(saves.load_slot("slot1").unwrap(), first);
    assert_eq!(fs::read(primary).unwrap(), primary_bytes);
    assert_eq!(fs::read(backup).unwrap(), backup_bytes);
}

#[test]
fn slot_files_are_discovered_if_the_directory_manifest_is_missing_or_corrupt() {
    for manifest in [None, Some("{broken")] {
        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        let game = game();
        saves.save_slot("slot1", "保存的战役", &game).unwrap();
        let path = temp.path().join("manifest.json");
        match manifest {
            Some(body) => fs::write(&path, body).unwrap(),
            None => fs::remove_file(&path).unwrap(),
        }
        let slots = saves.list_slots().unwrap();
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].display_name, "保存的战役");
        assert_eq!(saves.load_slot("slot1").unwrap(), game);
    }
}

#[test]
fn autosave_can_recover_when_its_primary_is_missing() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let first = game();
    saves.save_autosave(&first).unwrap();
    let mut second = first.clone();
    second.advance_month();
    saves.save_autosave(&second).unwrap();
    fs::remove_file(temp.path().join("autosave/latest.json")).unwrap();
    assert_eq!(saves.autosave_meta().unwrap().unwrap().turn, first.turn);
    assert_eq!(saves.load_autosave().unwrap(), first);
    assert!(saves.list_slots().unwrap().is_empty());
}

#[test]
fn healthy_primary_is_preferred_and_the_previous_snapshot_is_available_explicitly() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let first = game();
    saves.save_slot("slot1", "一月", &first).unwrap();
    let mut next = first.clone();
    next.advance_month();
    saves.save_slot("slot1", "二月", &next).unwrap();
    let loaded = saves.load_slot_with_recovery("slot1").unwrap();
    assert_eq!(loaded.source, SaveSource::Primary);
    assert_eq!(loaded.state, next);
    assert!(loaded.recovery_reason.is_none());
    let backup = saves.load_slot_backup("slot1").unwrap();
    assert_eq!(backup.source, SaveSource::Backup);
    assert_eq!(backup.state, first);
    assert_eq!(backup.meta.display_name, "一月");
    let entries = saves.list_entries().unwrap().entries;
    assert_eq!(entries[0].backup_meta.as_ref().unwrap().turn, first.turn);
    assert_eq!(entries[0].meta.as_ref().unwrap().turn, next.turn);
}

#[test]
fn saving_after_recovery_does_not_replace_the_good_backup_with_damaged_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let first = game();
    saves.save_slot("slot1", "一月", &first).unwrap();
    let mut next = first.clone();
    next.advance_month();
    saves.save_slot("slot1", "二月", &next).unwrap();
    fs::write(temp.path().join("slots/slot1.json"), "broken").unwrap();
    let loaded = saves.load_slot_with_recovery("slot1").unwrap();
    assert_eq!(loaded.source, SaveSource::Backup);
    assert!(loaded.recovery_reason.is_some());
    saves.save_slot("slot1", "恢复后", &loaded.state).unwrap();
    assert_eq!(saves.load_slot_backup("slot1").unwrap().state, first);
    assert_eq!(saves.load_slot("slot1").unwrap(), first);
}

#[test]
fn incompatible_primary_is_preserved_and_never_silently_rolled_back_or_overwritten() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let game = game();
    saves.save_slot("slot1", "原档", &game).unwrap();
    saves.save_slot("slot1", "后档", &game).unwrap();
    let primary = temp.path().join("slots/slot1.json");
    let backup = temp.path().join("slots/slot1.json.bak");
    let backup_bytes = fs::read(&backup).unwrap();
    for version in [SAVE_VERSION - 1, SAVE_VERSION + 1] {
        let before = serde_json::json!({"version": version, "state": {}}).to_string();
        fs::write(&primary, &before).unwrap();
        for result in [
            saves.load_slot_with_recovery("slot1").unwrap_err(),
            saves.save_slot("slot1", "当前战局", &game).unwrap_err(),
        ] {
            assert!(matches!(
                result,
                SaveError::Version { expected: SAVE_VERSION, found } if found == version
            ));
        }
        assert_eq!(fs::read_to_string(&primary).unwrap(), before);
        assert_eq!(fs::read(&backup).unwrap(), backup_bytes);
        assert_eq!(saves.load_slot_backup("slot1").unwrap().state, game);
        let entries = saves.list_entries().unwrap().entries;
        assert!(entries[0].meta.is_none());
        assert!(
            entries[0]
                .primary_issue
                .as_ref()
                .unwrap()
                .contains("存档版本不符")
        );
    }
}

#[test]
fn old_autosaves_and_backups_are_rejected_before_reading_their_metadata() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let game = game();
    saves.save_slot("slot1", "手动存档", &game).unwrap();
    saves.save_autosave(&game).unwrap();
    assert_eq!(saves.load_autosave().unwrap(), game);
    let old = serde_json::json!({"version": SAVE_VERSION - 1, "state": {}}).to_string();
    let primary = temp.path().join("autosave/latest.json");
    let auto_backup = temp.path().join("autosave/latest.json.bak");
    let manual_backup = temp.path().join("slots/slot1.json.bak");
    for file in [&primary, &auto_backup, &manual_backup] {
        fs::write(file, &old).unwrap();
    }
    for error in [
        saves.load_autosave().unwrap_err(),
        saves.autosave_meta().unwrap_err(),
        saves.save_autosave(&game).unwrap_err(),
        saves.load_autosave_backup().unwrap_err(),
        saves.load_slot_backup("slot1").unwrap_err(),
    ] {
        assert!(matches!(
            error,
            SaveError::Version { expected: SAVE_VERSION, found } if found == SAVE_VERSION - 1
        ));
    }
    fs::remove_file(&primary).unwrap();
    fs::remove_file(temp.path().join("slots/slot1.json")).unwrap();
    for entry in [
        saves.autosave_entry().unwrap().unwrap(),
        saves.list_entries().unwrap().entries.remove(0),
    ] {
        assert!(entry.meta.is_none());
        assert!(entry.backup_meta.is_none());
        assert!(entry.primary_issue.unwrap().contains("存档版本不符"));
    }
    for error in [
        saves.load_autosave().unwrap_err(),
        saves.load_slot("slot1").unwrap_err(),
    ] {
        assert!(matches!(
            error,
            SaveError::RecoveryUnavailable { backup, .. } if backup.contains("存档版本不符")
        ));
    }
    for file in [&auto_backup, &manual_backup] {
        assert_eq!(fs::read_to_string(file).unwrap(), old);
    }
}

#[test]
fn current_saves_require_their_campaign_fields() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("slot1", "当前战局", &game()).unwrap();
    let primary = temp.path().join("slots/slot1.json");
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&primary).unwrap()).unwrap();
    for (object, field) in [
        ("/state", "scenario_briefing"),
        ("/state", "city_items"),
        ("/state", "officer_tag_definitions"),
        ("/state", "army_movements"),
        ("/state", "technologies"),
        ("/state", "pending_diplomacy"),
        ("/state", "events"),
        ("/state", "officer_recruitments"),
        ("/state/officers/liu_bei", "birth_year"),
        ("/state/officers/liu_bei", "study_bonus"),
        ("/state/officers/liu_bei/profile", "birth_year_estimated"),
    ] {
        let mut incomplete = saved.clone();
        assert!(
            incomplete
                .pointer_mut(object)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(field)
                .is_some()
        );
        fs::write(&primary, serde_json::to_vec(&incomplete).unwrap()).unwrap();
        let error = saves.load_slot("slot1").unwrap_err();
        assert!(
            matches!(
                error,
                SaveError::RecoveryUnavailable { primary, .. } if primary.contains("存档内容不完整")
            ),
            "a save missing {object}/{field} must fail"
        );
    }
}

#[test]
fn default_save_directory_is_specific_to_the_current_format() {
    assert_eq!(
        SaveManager::default_dir().file_name().unwrap().to_str(),
        Some(format!("saves-v{SAVE_VERSION}").as_str())
    );
}

#[test]
fn failed_backup_write_leaves_the_primary_intact_and_cleans_the_staged_file() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let mut game = game();
    saves.save_slot("slot1", "原档", &game).unwrap();
    let primary = temp.path().join("slots/slot1.json");
    let before = fs::read(&primary).unwrap();
    fs::create_dir(temp.path().join("slots/slot1.json.bak")).unwrap();
    game.advance_month();
    assert!(saves.save_slot("slot1", "新档", &game).is_err());
    assert_eq!(fs::read(primary).unwrap(), before);
    assert!(
        !fs::read_dir(temp.path().join("slots"))
            .unwrap()
            .any(|file| file
                .unwrap()
                .path()
                .extension()
                .is_some_and(|ext| ext == "tmp"))
    );
}

#[test]
fn an_index_write_failure_is_reported_as_a_warning_after_the_snapshot_commits() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    fs::create_dir(temp.path().join("manifest.json")).unwrap();
    let game = game();
    let saved = saves
        .save_slot_with_report("slot1", "已落盘", &game)
        .unwrap();
    assert!(saved.directory_warning.is_some());
    assert_eq!(saves.load_slot("slot1").unwrap(), game);
    let entries = saves.list_entries().unwrap();
    assert_eq!(entries.entries.len(), 1);
    assert!(!entries.warnings.is_empty());
}

#[cfg(windows)]
#[test]
fn a_locked_primary_never_gets_truncated_when_atomic_replacement_fails() {
    use std::os::windows::fs::OpenOptionsExt;
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let mut game = game();
    saves.save_slot("slot1", "原档", &game).unwrap();
    let primary = temp.path().join("slots/slot1.json");
    let before = fs::read(&primary).unwrap();
    // Share reads, but deny replacement while this handle is held.
    let handle = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&primary)
        .unwrap();
    game.advance_month();
    assert!(saves.save_slot("slot1", "新档", &game).is_err());
    assert_eq!(fs::read(&primary).unwrap(), before);
    assert_eq!(
        saves.load_slot_backup("slot1").unwrap().state.turn,
        game.turn - 1
    );
    drop(handle);
    saves.save_slot("slot1", "重试", &game).unwrap();
    assert_eq!(saves.load_slot("slot1").unwrap(), game);
}

#[test]
fn invalid_non_finite_state_cannot_overwrite_a_good_save() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let mut game = game();
    saves.save_slot("slot1", "原档", &game).unwrap();
    let path = temp.path().join("slots/slot1.json");
    let before = fs::read(&path).unwrap();
    game.cities.get_mut("pingyuan").unwrap().position.x = f32::NAN;
    assert!(saves.save_slot("slot1", "坏状态", &game).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn unparseable_files_stay_visible_even_without_a_manifest_or_valid_backup() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    fs::create_dir(temp.path().join("slots")).unwrap();
    let primary = temp.path().join("slots/damaged.json");
    fs::write(&primary, "truncated").unwrap();
    fs::write(temp.path().join("slots/.save-leftover.tmp"), "ignore").unwrap();
    let directory = saves.list_entries().unwrap();
    assert_eq!(directory.entries.len(), 1);
    assert_eq!(directory.entries[0].slot_id, "damaged");
    assert!(directory.entries[0].meta.is_none());
    assert!(directory.entries[0].primary_issue.is_some());
    assert!(saves.load_slot("damaged").is_err());
    assert_eq!(fs::read_to_string(primary).unwrap(), "truncated");
}

#[test]
fn deleting_a_slot_removes_its_backup_and_cannot_resurrect_it_from_a_stale_index() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let game = game();
    for _ in 0..2 {
        saves.save_slot("slot1", "待删档", &game).unwrap();
    }
    let stale_manifest = fs::read(temp.path().join("manifest.json")).unwrap();
    saves.save_slot("slot2", "保留档", &game).unwrap();
    saves.delete_slot("slot1").unwrap();
    assert!(!temp.path().join("slots/slot1.json.bak").exists());
    fs::write(temp.path().join("manifest.json"), stale_manifest).unwrap();
    let slots = saves.list_slots().unwrap();
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].slot_id, "slot2");
    assert!(saves.load_slot("slot1").is_err());
    assert_eq!(saves.load_slot("slot2").unwrap(), game);
}

#[test]
fn metadata_must_match_the_file_slot_and_the_saved_campaign() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let game = game();
    saves.save_slot("slot1", "源档", &game).unwrap();
    let primary = temp.path().join("slots/slot1.json");
    fs::copy(&primary, temp.path().join("slots/wrong_slot.json")).unwrap();
    assert!(saves.load_slot("wrong_slot").is_err());
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&primary).unwrap()).unwrap();
    json["meta"]["turn"] = serde_json::json!(99);
    fs::write(primary, serde_json::to_vec(&json).unwrap()).unwrap();
    assert!(saves.load_slot("slot1").is_err());
    for invalid in ["../outside", "nested/path", "", "slot.json", "..\\outside"] {
        assert!(saves.load_slot(invalid).is_err());
        assert!(saves.delete_slot(invalid).is_err());
        assert!(saves.save_slot(invalid, "非法", &game).is_err());
    }
}

#[test]
fn deleting_autosave_removes_both_generations_and_keeps_manual_slots() {
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let game = game();
    for _ in 0..2 {
        saves.save_autosave(&game).unwrap();
    }
    saves.save_slot("slot1", "手动", &game).unwrap();
    saves.delete_autosave().unwrap();
    assert!(saves.autosave_entry().unwrap().is_none());
    assert!(saves.load_autosave().is_err());
    assert_eq!(saves.load_slot("slot1").unwrap(), game);
}

#[test]
fn generate_isolated_recovery_ui_cases_without_touching_player_saves() {
    // These artificial cases verify UI error/recovery flow, not campaign balance.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/save-recovery-qa-generated")
        .join(format!("v{SAVE_VERSION}"));
    let saves = SaveManager::new(&root);
    let first = game();
    let mut next = first.clone();
    next.advance_month();
    for (id, name) in [
        ("qa_recovery", "存档恢复验证"),
        ("qa_incompatible", "版本保留验证"),
    ] {
        saves.delete_slot(id).unwrap();
        saves.save_slot(id, name, &first).unwrap();
        saves.save_slot(id, name, &next).unwrap();
    }
    fs::write(root.join("slots/qa_recovery.json"), "{").unwrap();
    let incompatible = root.join("slots/qa_incompatible.json");
    let mut json: serde_json::Value =
        serde_json::from_slice(&fs::read(&incompatible).unwrap()).unwrap();
    json["version"] = serde_json::json!(SAVE_VERSION + 1);
    fs::write(incompatible, serde_json::to_vec_pretty(&json).unwrap()).unwrap();
    saves.delete_slot("qa_damaged").unwrap();
    fs::write(root.join("slots/qa_damaged.json"), "truncated").unwrap();
    assert_eq!(
        saves.load_slot_with_recovery("qa_recovery").unwrap().source,
        SaveSource::Backup
    );
    assert!(saves.load_slot("qa_incompatible").is_err());
    assert!(saves.load_slot("qa_damaged").is_err());
}
