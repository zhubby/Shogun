use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn check_installation(executable: &Path, working_directory: &Path) -> Output {
    let mut child = Command::new(executable)
        .arg("--verify-installation")
        .current_dir(working_directory)
        .env_remove("CARGO_MANIFEST_DIR")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(20) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("installation check did not exit without opening an app");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    child.wait_with_output().unwrap()
}

#[test]
fn portable_installation_uses_its_own_assets_and_embedded_translations() {
    let temporary = tempfile::tempdir().unwrap();
    let package = temporary.path().join("Shogun portable package");
    let unrelated = temporary.path().join("unrelated working directory");
    fs::create_dir_all(&package).unwrap();
    fs::create_dir_all(&unrelated).unwrap();
    let executable = package.join(if cfg!(windows) {
        "shogun.exe"
    } else {
        "shogun"
    });
    fs::copy(env!("CARGO_BIN_EXE_shogun"), &executable).unwrap();
    let result = Command::new(&executable)
        .arg("--stage-runtime-assets")
        .arg(Path::new("assets").canonicalize().unwrap())
        .arg(package.join("assets"))
        .current_dir(&unrelated)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let staged: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(!package.join("assets/portraits/originals").exists());
    assert!(
        !package
            .join("assets/maps/terrain/national-master.png")
            .exists()
    );
    assert!(!package.join("assets/maps/tools").exists());
    let portraits: Vec<_> = fs::read_dir("assets/portraits/officers")
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "png")
        })
        .collect();
    assert_eq!(
        staged["officer_portraits"].as_u64().unwrap(),
        portraits.len() as u64
    );
    for portrait in portraits {
        assert_eq!(
            fs::metadata(
                package
                    .join("assets/portraits/officers")
                    .join(portrait.file_name())
            )
            .unwrap()
            .len(),
            portrait.metadata().unwrap().len()
        );
    }
    assert_eq!(staged["terrain_present"], true);
    assert_eq!(
        fs::metadata(package.join("assets/maps/terrain/national-runtime.png"))
            .unwrap()
            .len(),
        fs::metadata("assets/maps/terrain/national-runtime.png")
            .unwrap()
            .len()
    );

    let result = check_installation(&executable, &unrelated);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["status"], "ok");
    assert_eq!(report["runtime_assets"], staged);
    assert_eq!(report["scenarios_checked"], 6);
    assert_eq!(report["languages_checked"], 1);
    assert!(report["selectable_starts_checked"].as_u64().unwrap() > 5);
    assert!(report["translation_messages_checked"].as_u64().unwrap() >= 893);
    assert_eq!(
        Path::new(report["assets_dir"].as_str().unwrap()),
        package.join("assets").canonicalize().unwrap()
    );

    let font = package.join("assets/fonts/LXGWWenKai-Regular.ttf");
    fs::rename(&font, package.join("assets/fonts/removed-font.ttf")).unwrap();
    let result = check_installation(&executable, &unrelated);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("LXGWWenKai-Regular.ttf"));
}

#[test]
fn asset_staging_refuses_bad_arguments_missing_sources_and_existing_output() {
    let temporary = tempfile::tempdir().unwrap();
    let executable = env!("CARGO_BIN_EXE_shogun");
    for arguments in [
        vec!["--stage-runtime-assets"],
        vec!["--stage-runtime-assets", "missing", "output"],
    ] {
        let result = Command::new(executable)
            .args(arguments)
            .current_dir(temporary.path())
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Asset staging failed"));
        assert!(!temporary.path().join("output").exists());
    }
    let existing = temporary.path().join("existing");
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("keep.txt"), "preserve").unwrap();
    let result = Command::new(executable)
        .arg("--stage-runtime-assets")
        .arg(Path::new("assets").canonicalize().unwrap())
        .arg(&existing)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Cannot create new asset directory"));
    assert_eq!(
        fs::read_to_string(existing.join("keep.txt")).unwrap(),
        "preserve"
    );
    assert_eq!(fs::read_dir(existing).unwrap().count(), 1);
}
