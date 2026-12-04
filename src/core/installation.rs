use serde::Serialize;

use crate::game::{
    AiDecisionRequest, AiProvider, GameState, GameStatus, HistoricalCatalog, MapBoundaryCatalog,
    RuleBasedAiProvider, SqliteHistoricalCatalog, queue_player_command,
};

use super::i18n::{Translator, UiLanguage, verify_bundled_translations};
use super::{runtime_asset_manifest, runtime_assets_dir};

#[derive(Debug, Serialize)]
pub(super) struct InstallationReport {
    status: &'static str,
    assets_dir: String,
    scenarios_checked: usize,
    selectable_starts_checked: usize,
    languages_checked: usize,
    translation_messages_checked: usize,
    runtime_assets: runtime_asset_manifest::RuntimeAssetReport,
}

/// Verifies the distributable without opening a window or touching user saves,
/// settings, or the user's historical database.
pub(super) fn verify() -> Result<InstallationReport, String> {
    let assets_dir = runtime_assets_dir();
    let runtime_assets = runtime_asset_manifest::verify(&assets_dir)?;
    MapBoundaryCatalog::from_path(assets_dir.join("data/map_boundaries.json"))
        .map_err(|error| format!("Cannot load bundled map boundaries: {error}"))?;

    let translation_messages_checked = verify_bundled_translations()?;
    for language in UiLanguage::available() {
        let translator = Translator::new(*language);
        for key in [
            "main-menu-new-game",
            "guide-title",
            "hud-end-month",
            "command-equipment",
            "guide-equipment",
        ] {
            let text = translator.text(key);
            if text.trim().is_empty() || text == key {
                return Err(format!("Missing bundled translation: {key}"));
            }
        }
    }

    let catalog = SqliteHistoricalCatalog::in_memory_from_seed()
        .map_err(|error| format!("Cannot initialize bundled historical catalog: {error}"))?;
    let scenarios = catalog.scenarios().map_err(|error| error.to_string())?;
    if scenarios.is_empty() {
        return Err("Bundled historical catalog has no scenarios".to_string());
    }
    let mut selectable_starts_checked = 0;
    for scenario in &scenarios {
        let factions = catalog
            .selectable_factions(&scenario.id)
            .map_err(|error| error.to_string())?
            .into_iter()
            .filter(|faction| faction.selectable)
            .collect::<Vec<_>>();
        if factions.is_empty() {
            return Err(format!(
                "Scenario {} has no selectable faction",
                scenario.id
            ));
        }
        for faction in factions {
            let game = catalog
                .build_game(&scenario.id, &faction.id)
                .map_err(|error| format!("Cannot start scenario {}: {error}", scenario.id))?;
            if game.scenario_briefing.background_zh.trim().is_empty() {
                return Err(format!("剧本 {} 缺少中文背景", scenario.id));
            }
            verify_playable_start(game)
                .map_err(|error| format!("{} / {}: {error}", scenario.id, faction.id))?;
            selectable_starts_checked += 1;
        }
    }

    Ok(InstallationReport {
        status: "ok",
        assets_dir: assets_dir.to_string_lossy().into_owned(),
        scenarios_checked: scenarios.len(),
        selectable_starts_checked,
        languages_checked: UiLanguage::available().len(),
        translation_messages_checked,
        runtime_assets,
    })
}

fn verify_playable_start(mut game: GameState) -> Result<(), String> {
    if game.status != GameStatus::Running || !game.faction_alive(&game.player_faction_id) {
        return Err("Starting faction has no running campaign or owned city".into());
    }
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(
        &game,
        &game.player_faction_id,
    ));
    if response.commands.is_empty() {
        return Err("Starting faction has no playable opening order".into());
    }
    for command in response.commands {
        queue_player_command(&mut game, command)
            .map_err(|error| format!("Cannot queue opening order: {error}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_assets_report_the_path_without_starting_an_app() {
        let directory = tempfile::tempdir().unwrap();
        let error = runtime_asset_manifest::verify(directory.path()).unwrap_err();
        assert!(error.contains("icons/banner_logo.png"));
    }

    #[test]
    fn bundled_installation_can_be_checked_without_a_window() {
        let report = verify().unwrap();
        assert_eq!(report.scenarios_checked, 6);
        assert_eq!(report.languages_checked, 1);
        assert!(report.selectable_starts_checked > report.scenarios_checked);
        assert!(report.translation_messages_checked >= 893);
        assert_eq!(report.status, "ok");
    }

    #[test]
    fn installation_audit_rejects_a_start_without_available_officers() {
        let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
        let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
        for officer in game
            .officers
            .values_mut()
            .filter(|officer| officer.faction_id == "liu_bei")
        {
            officer.city_id = None;
        }
        assert!(
            verify_playable_start(game)
                .unwrap_err()
                .contains("no playable opening order")
        );
    }
}
