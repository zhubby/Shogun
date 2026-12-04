use std::process::Command;

fn builder() -> Command {
    Command::new(env!("CARGO_BIN_EXE_build_history_db"))
}

#[test]
fn database_builder_requires_a_destination_and_has_a_read_only_help_path() {
    let result = builder().output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("explicit output path"));
    let help = builder().arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(
        String::from_utf8_lossy(&help.stdout)
            .contains("migrates its runtime database automatically")
    );
}

#[test]
fn database_builder_preserves_existing_files_unless_explicitly_forced() {
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("edited history.sqlite");
    std::fs::write(&path, b"existing user edits").unwrap();
    let result = builder().arg(&path).output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("already exists"));
    assert_eq!(std::fs::read(&path).unwrap(), b"existing user edits");
    let forced = builder().arg("--force").arg(&path).output().unwrap();
    assert!(
        forced.status.success(),
        "{}",
        String::from_utf8_lossy(&forced.stderr)
    );
    assert!(
        std::fs::read(&path)
            .unwrap()
            .starts_with(b"SQLite format 3\0")
    );
    let catalog = shogun::game::SqliteHistoricalCatalog::open(&path).unwrap();
    assert_eq!(
        shogun::game::HistoricalCatalog::scenarios(&catalog)
            .unwrap()
            .len(),
        6
    );
}

#[test]
fn database_builder_creates_fresh_explicit_destinations_and_rejects_extra_arguments() {
    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("new history.sqlite");
    let result = builder().arg(&path).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let before = std::fs::read(&path).unwrap();
    let result = builder()
        .current_dir(temporary.path())
        .arg(&path)
        .arg("extra.sqlite")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(std::fs::read(path).unwrap(), before);
    assert!(!temporary.path().join("extra.sqlite").exists());
}
