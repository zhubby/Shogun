use crate::agent::{
    OpenAiResponsesAgentProvider, child_name::AgentChildNameGenerator, default_checkpoint_dir,
};
use crate::ai::{OpenAiApiType, OpenAiConfig};
use crate::game::*;
use std::time::Duration;

use super::i18n::{Translator, args};
use super::map::reset_map_view;
use super::state::{CityPanelTab, CommandAction, CommandCategory, GameUiState, Screen};
use super::transition::TransitionKind;

pub(super) fn start_history_game(ui_state: &mut GameUiState) {
    let t = Translator::new(ui_state.applied_settings.general.ui_language);
    if ui_state.selected_scenario_id.is_empty() {
        ui_state.message = t.text("message-no-history-scenario");
        return;
    }
    ui_state.transition.request(TransitionAction::Start);
}

pub(super) enum TransitionAction {
    Start,
    Load { slot: Option<String>, backup: bool },
    EndMonth,
    ReturnToMenu,
}

impl TransitionAction {
    pub(super) fn kind(&self) -> TransitionKind {
        match self {
            Self::Start => TransitionKind::Campaign,
            Self::Load { .. } => TransitionKind::Save,
            Self::EndMonth => TransitionKind::Month,
            Self::ReturnToMenu => TransitionKind::Menu,
        }
    }
}

type AutosaveResult = Option<Result<(SaveSlotMeta, Option<SaveSlotEntry>), SaveError>>;

pub(super) enum TransitionResult {
    Started(Box<GameState>, AutosaveResult),
    Loaded(Option<String>, Box<Result<LoadedSave, SaveError>>),
    Resolved(Box<GameState>, usize, AutosaveResult),
    MainMenu,
    Failed(String),
}

pub(super) fn transition_job(
    ui_state: &GameUiState,
    action: TransitionAction,
) -> impl FnOnce() -> TransitionResult + Send + 'static {
    let scenario = ui_state.selected_scenario_id.clone();
    let faction = ui_state.selected_faction_id.clone();
    let manager = ui_state.save_manager.clone();
    let autosave = ui_state.applied_settings.gameplay.autosave_enabled;
    let (game, generator) = if matches!(action, TransitionAction::EndMonth) {
        (ui_state.game.clone(), ai_child_name_generator(ui_state))
    } else {
        (None, None)
    };
    move || match action {
        TransitionAction::Start => {
            match SqliteHistoricalCatalog::open_default()
                .and_then(|catalog| catalog.build_game(&scenario, &faction))
            {
                Ok(game) => {
                    let saved = save_after_transition(&manager, &game, autosave);
                    TransitionResult::Started(Box::new(game), saved)
                }
                Err(error) => TransitionResult::Failed(error.to_string()),
            }
        }
        TransitionAction::Load { slot, backup } => {
            let loaded = match (&slot, backup) {
                (Some(slot), true) => manager.load_slot_backup(slot),
                (Some(slot), false) => manager.load_slot_with_recovery(slot),
                (None, true) => manager.load_autosave_backup(),
                (None, false) => manager.load_autosave_with_recovery(),
            };
            TransitionResult::Loaded(slot, Box::new(loaded))
        }
        TransitionAction::EndMonth => {
            let Some(mut game) = game else {
                return TransitionResult::Failed(String::new());
            };
            let provider = RuleBasedAiProvider;
            let report = match generator {
                Some(generator) => finish_turn_with_child_generator(&mut game, &provider, &generator),
                None => finish_turn(&mut game, &provider),
            };
            let saved = save_after_transition(&manager, &game, autosave);
            TransitionResult::Resolved(Box::new(game), report.entries.len(), saved)
        }
        TransitionAction::ReturnToMenu => TransitionResult::MainMenu,
    }
}

pub(super) fn apply_transition(ui_state: &mut GameUiState, result: Result<TransitionResult, String>) {
    let t = Translator::new(ui_state.applied_settings.general.ui_language);
    match result {
        Ok(TransitionResult::Started(game, saved)) => {
            enter_game(ui_state, *game, t.text("message-new-game-started"));
            ui_state.briefing_open = true;
            apply_autosave(ui_state, &t, saved);
        }
        Ok(TransitionResult::Loaded(slot, result)) => {
            if let (Some(slot), Ok(loaded)) = (slot, result.as_ref()) {
                ui_state.save_slot_id = slot;
                ui_state.save_display_name = loaded.meta.display_name.clone();
            }
            enter_loaded_save(ui_state, *result, &t);
        }
        Ok(TransitionResult::Resolved(game, count, saved)) => {
            apply_finished_turn(ui_state, *game, count, &t);
            apply_autosave(ui_state, &t, saved);
        }
        Ok(TransitionResult::MainMenu) => {
            close_in_game_panels(ui_state);
            ui_state.screen = Screen::MainMenu;
        }
        Ok(TransitionResult::Failed(error)) if error.is_empty() => {
            ui_state.message = t.text("message-game-not-started");
        }
        Ok(TransitionResult::Failed(error)) | Err(error) => {
            ui_state.message = t.text_args("transition-failed", &args([("error", error)]));
        }
    }
}

pub(super) fn enter_game(ui_state: &mut GameUiState, game: GameState, message: String) {
    ui_state.selected_city_id = first_player_city(&game);
    ui_state.selected_officers.clear();
    ui_state.selected_transfer_target = None;
    ui_state.transfer_resources = ResourceBundle::default();
    ui_state.transfer_officer_ids.clear();
    ui_state.selected_expedition_target = None;
    ui_state.selected_resupply_target = None;
    ui_state.resupply_context = None;
    ui_state.resupply_food = 0;
    ui_state.selected_sortie_target = None;
    ui_state.sortie_kind = TroopKind::Infantry;
    ui_state.sortie_amount = 3000;
    ui_state.expedition_deputy_one = None;
    ui_state.expedition_deputy_two = None;
    ui_state.selected_diplomacy_target = None;
    ui_state.selected_diplomacy_source_city = None;
    ui_state.selected_diplomacy_receive_city = None;
    ui_state.diplomacy_offer = ResourceBundle::default();
    ui_state.diplomacy_request = ResourceBundle::default();
    ui_state.selected_city_tab = CityPanelTab::Overview;
    ui_state.selected_command_category = CommandCategory::Domestic;
    ui_state.selected_command_action = CommandAction::Develop;
    ui_state.city_drawer_open = false;
    ui_state.city_list_open = false;
    ui_state.city_list_options = Default::default();
    ui_state.rear_development_draft = None;
    ui_state.reinforcement_view = None;
    ui_state.pending_orders_open = false;
    ui_state.diplomacy_open = false;
    ui_state.technology_open = false;
    ui_state.events_open = false;
    ui_state.event_journal = Default::default();
    ui_state.end_month_confirm_open = false;
    ui_state.return_main_menu_confirm_open = false;
    ui_state.selected_event_id = None;
    ui_state.officer_detail_id = None;
    ui_state.event_message.clear();
    ui_state.reports_open = true;
    ui_state.report_archive = None;
    ui_state.close_turn_summary();
    ui_state.campaign_result_open = game.status != GameStatus::Running;
    ui_state.briefing_open = false;
    ui_state.save_panel_open = false;
    ui_state.main_menu_new_game_open = false;
    ui_state.main_menu_load_game_open = false;
    reset_map_view(ui_state);
    ui_state.game = Some(game);
    ui_state.screen = Screen::InGame;
    ui_state.message = message;
}

pub(super) fn request_end_month(ui_state: &mut GameUiState) {
    if ui_state.blocks_end_month() {
        return;
    }
    if ui_state.game.as_ref().is_some_and(|game| {
        game.status == GameStatus::Running && due_player_event_decisions(game).next().is_some()
    }) {
        ui_state.end_month_confirm_open = true;
        return;
    }
    finish_current_turn(ui_state);
}

pub(super) fn confirm_end_month(ui_state: &mut GameUiState) {
    if std::mem::take(&mut ui_state.end_month_confirm_open) && !ui_state.blocks_end_month() {
        finish_current_turn(ui_state);
    }
}

fn finish_current_turn(ui_state: &mut GameUiState) {
    let t = Translator::new(ui_state.applied_settings.general.ui_language);
    let Some(game) = &ui_state.game else {
        ui_state.message = t.text("message-game-not-started");
        return;
    };
    if game.status != GameStatus::Running {
        return;
    }
    ui_state.transition.request(TransitionAction::EndMonth);
}

fn apply_finished_turn(ui_state: &mut GameUiState, game: GameState, count: usize, t: &Translator) {
    ui_state.message = t.text_args(
        "message-turn-finished",
        &args([("count", count.to_string())]),
    );
    ui_state.campaign_result_open = game.status != GameStatus::Running;
    ui_state.turn_summary_report_index = if ui_state.campaign_result_open {
        None
    } else {
        game.reports.len().checked_sub(1)
    };
    ui_state.turn_summary_open = ui_state.turn_summary_report_index.is_some();
    if ui_state.turn_summary_open {
        ui_state.turn_summary_city_alerts = game
            .cities
            .values()
            .filter(|city| city.faction_id == game.player_faction_id)
            .filter_map(|city| {
                let summary = city_management_summary(&game, &city.id).ok()?;
                (!summary.alerts.is_empty()).then(|| (city.id.clone(), summary))
            })
            .collect();
    }
    ui_state.selected_city_id = player_city_after_turn(&game, ui_state.selected_city_id.as_deref());
    ui_state.city_drawer_open = false;
    ui_state.game = Some(game);
}

pub(super) fn clear_pending_commands(ui_state: &mut GameUiState) {
    let t = Translator::new(ui_state.applied_settings.general.ui_language);
    let Some(game) = &mut ui_state.game else {
        ui_state.message = t.text("message-game-not-started");
        return;
    };
    if game.status != GameStatus::Running {
        return;
    }
    clear_player_commands(game);
    ui_state.message = t.text("message-pending-commands-cleared");
}

pub(super) fn withdraw_pending_command(ui_state: &mut GameUiState, city_id: &str, t: &Translator) {
    let Some(game) = &mut ui_state.game else {
        ui_state.message = t.text("message-game-not-started");
        return;
    };
    ui_state.message = if withdraw_player_command(game, city_id).is_some() {
        let name = game.cities.get(city_id).map_or(city_id, |city| &city.name);
        t.text_args(
            "message-command-withdrawn",
            &args([("city", name.to_string())]),
        )
    } else {
        t.text("message-command-no-pending")
    };
}

pub(super) fn request_return_main_menu(ui_state: &mut GameUiState) {
    if ui_state.screen == Screen::InGame {
        ui_state.return_main_menu_confirm_open = true;
    }
}

pub(super) fn confirm_return_main_menu(ui_state: &mut GameUiState) {
    ui_state.transition.request(TransitionAction::ReturnToMenu);
}

pub(super) fn open_city(ui_state: &mut GameUiState, city_id: CityId) {
    ui_state.selected_city_id = Some(city_id);
    ui_state.city_drawer_open = true;
}

fn close_in_game_panels(ui_state: &mut GameUiState) {
    ui_state.shortcut_capture_action = None;
    ui_state.city_drawer_open = false;
    ui_state.city_list_open = false;
    ui_state.rear_development_draft = None;
    ui_state.reinforcement_view = None;
    ui_state.pending_orders_open = false;
    ui_state.diplomacy_open = false;
    ui_state.officer_browser_open = false;
    ui_state.officer_detail_id = None;
    ui_state.retainers_open = false;
    ui_state.shrine_open = false;
    ui_state.technology_open = false;
    ui_state.events_open = false;
    ui_state.end_month_confirm_open = false;
    ui_state.return_main_menu_confirm_open = false;
    ui_state.close_turn_summary();
    ui_state.campaign_result_open = false;
    ui_state.briefing_open = false;
    ui_state.save_panel_open = false;
    ui_state.report_archive = None;
}

pub(super) fn finish_turn(game: &mut GameState, provider: &RuleBasedAiProvider) -> TurnReport {
    if let Ok(catalog) = SqliteHistoricalCatalog::open_default() {
        return finish_turn_with_ai_with_history(game, provider, &catalog);
    }
    finish_turn_with_ai(game, provider)
}

fn finish_turn_with_child_generator(
    game: &mut GameState,
    provider: &RuleBasedAiProvider,
    generator: &dyn OfficerGenerationProvider,
) -> TurnReport {
    if let Ok(catalog) = SqliteHistoricalCatalog::open_default() {
        return finish_turn_with_ai_with_history_and_generation(
            game, provider, &catalog, generator,
        );
    }
    finish_turn_with_ai_with_generation(game, provider, generator)
}

fn ai_child_name_generator(
    ui_state: &GameUiState,
) -> Option<AgentChildNameGenerator<OpenAiResponsesAgentProvider>> {
    let settings = &ui_state.applied_settings.ai.reasoning;
    if settings.api_type != OpenAiApiType::Responses
        || settings.token.trim().is_empty()
        || settings.model_name.trim().is_empty()
    {
        return None;
    }
    let config = OpenAiConfig::new(settings.token.clone())
        .with_api_type(settings.api_type)
        .with_api_url(settings.api_url.clone())
        .with_timeout(Duration::from_secs(5));
    let provider = OpenAiResponsesAgentProvider::new(config).ok()?;
    let checkpoint_dir = default_checkpoint_dir(ui_state.save_manager.base_dir());
    Some(
        AgentChildNameGenerator::new(
            provider,
            settings.model_name.clone(),
            Duration::from_secs(5),
        )
        .with_checkpoint_dir(checkpoint_dir),
    )
}

pub(super) fn refresh_saves(ui_state: &mut GameUiState) {
    ui_state.save_directory_warnings.clear();
    match ui_state.save_manager.autosave_entry() {
        Ok(entry) => ui_state.autosave_entry = entry,
        Err(error) => ui_state.save_directory_warnings.push(error.to_string()),
    }
    match ui_state.save_manager.list_entries() {
        Ok(directory) => {
            ui_state.save_slots = directory.entries;
            ui_state.save_directory_warnings.extend(directory.warnings);
        }
        Err(error) => ui_state.save_directory_warnings.push(error.to_string()),
    }
}

pub(super) fn load_manual_save(
    ui_state: &mut GameUiState,
    slot_id: &str,
    backup: bool,
    _t: &Translator,
) {
    ui_state.transition.request(TransitionAction::Load {
        slot: Some(slot_id.to_string()),
        backup,
    });
}

pub(super) fn load_automatic_save(ui_state: &mut GameUiState, backup: bool, _t: &Translator) {
    ui_state.transition.request(TransitionAction::Load { slot: None, backup });
}

fn enter_loaded_save(
    ui_state: &mut GameUiState,
    result: Result<LoadedSave, SaveError>,
    t: &Translator,
) {
    match result {
        Ok(loaded) => {
            let message = if loaded.source == SaveSource::Backup {
                let mut message = t.text_args(
                    "message-save-backup-loaded",
                    &args([
                        ("name", loaded.meta.display_name),
                        ("year", loaded.meta.year.to_string()),
                        ("month", loaded.meta.month.to_string()),
                        ("turn", loaded.meta.turn.to_string()),
                    ]),
                );
                if let Some(reason) = loaded.recovery_reason {
                    message.push('\n');
                    message.push_str(&reason);
                }
                message
            } else {
                t.text_args(
                    "message-save-loaded",
                    &args([("name", loaded.meta.display_name)]),
                )
            };
            enter_game(ui_state, loaded.state, message);
        }
        Err(error) => {
            ui_state.message = t.text_args(
                "message-save-load-failed",
                &args([("error", error.to_string())]),
            )
        }
    }
}

fn save_after_transition(manager: &SaveManager, game: &GameState, enabled: bool) -> AutosaveResult {
    enabled.then(|| {
        manager
            .save_autosave(game)
            .map(|meta| (meta, manager.autosave_entry().ok().flatten()))
    })
}

fn apply_autosave(ui_state: &mut GameUiState, t: &Translator, saved: AutosaveResult) {
    let Some(saved) = saved else {
        return;
    };
    match saved {
        Ok((meta, entry)) => {
            ui_state.autosave_entry = entry;
            append_message(
                &mut ui_state.message,
                t.text_args(
                    "message-autosave-saved",
                    &args([
                        ("year", meta.year.to_string()),
                        ("month", meta.month.to_string()),
                        ("turn", meta.turn.to_string()),
                    ]),
                ),
            );
        }
        Err(error) => append_message(
            &mut ui_state.message,
            t.text_args(
                "message-autosave-failed",
                &args([("error", error.to_string())]),
            ),
        ),
    }
}

fn append_message(message: &mut String, addition: String) {
    if addition.is_empty() {
        return;
    }
    if !message.is_empty() {
        message.push('\n');
    }
    message.push_str(&addition);
}

pub(super) fn first_player_city(game: &GameState) -> Option<CityId> {
    if let Some(ruler_city_id) = game
        .factions
        .get(&game.player_faction_id)
        .and_then(|faction| game.officers.get(&faction.ruler_id))
        .filter(|officer| officer.is_active() && officer.faction_id == game.player_faction_id)
        .and_then(|officer| officer.city_id.as_ref())
        .filter(|city_id| {
            game.cities
                .get(*city_id)
                .is_some_and(|city| city.faction_id == game.player_faction_id)
        })
    {
        return Some(ruler_city_id.clone());
    }
    let city_with_officer = game.cities.values().find(|city| {
        city.faction_id == game.player_faction_id
            && game.officers.values().any(|officer| {
                officer.is_active()
                    && officer.faction_id == game.player_faction_id
                    && officer.city_id.as_deref() == Some(city.id.as_str())
            })
    });
    if let Some(city) = city_with_officer {
        return Some(city.id.clone());
    }
    game.cities
        .values()
        .find(|city| city.faction_id == game.player_faction_id)
        .map(|city| city.id.clone())
}

fn player_city_after_turn(game: &GameState, selected_city_id: Option<&str>) -> Option<CityId> {
    selected_city_id
        .and_then(|id| game.cities.get(id))
        .filter(|city| city.faction_id == game.player_faction_id)
        .map(|city| city.id.clone())
        .or_else(|| first_player_city(game))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> GameState {
        SqliteHistoricalCatalog::in_memory_from_seed()
            .unwrap()
            .build_game("ad200", "cao_cao")
            .unwrap()
    }

    #[test]
    fn end_month_prompts_only_when_a_player_decision_will_expire() {
        let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
        let campaign = catalog.build_game("ad220", "cao_cao").unwrap();
        let event_id = campaign.events[0].id.clone();
        let EventResolution::PendingDecision { deadline_turn, .. } = campaign.events[0].resolution
        else {
            panic!("expected a pending opening decision");
        };

        let mut ui_state = GameUiState::default();
        ui_state.applied_settings.gameplay.autosave_enabled = false;
        enter_game(&mut ui_state, campaign, String::new());
        request_end_month(&mut ui_state);
        assert_eq!(ui_state.game.as_ref().unwrap().turn, 1);
        assert!(ui_state.transition.is_active());
        request_end_month(&mut ui_state);
        finish_pending(&mut ui_state);
        assert!(!ui_state.end_month_confirm_open);
        assert_eq!(ui_state.game.as_ref().unwrap().turn, 2);
        ui_state.close_turn_summary();
        request_end_month(&mut ui_state);
        finish_pending(&mut ui_state);
        assert!(!ui_state.end_month_confirm_open);
        let before = ui_state.game.clone().unwrap();
        assert_eq!(before.turn, deadline_turn);
        ui_state.close_turn_summary();

        request_end_month(&mut ui_state);
        request_end_month(&mut ui_state);
        assert!(ui_state.end_month_confirm_open);
        assert_eq!(ui_state.game.as_ref(), Some(&before));
        assert!(super::super::shortcuts::close_top_panel(&mut ui_state));
        assert!(!ui_state.end_month_confirm_open);
        assert_eq!(ui_state.game.as_ref(), Some(&before));

        request_end_month(&mut ui_state);
        confirm_end_month(&mut ui_state);
        confirm_end_month(&mut ui_state);
        finish_pending(&mut ui_state);
        let game = ui_state.game.as_ref().unwrap();
        assert!(!ui_state.end_month_confirm_open);
        assert!(ui_state.turn_summary_open);
        assert_eq!(game.turn, deadline_turn + 1);
        let event = game
            .events
            .iter()
            .find(|event| event.id == event_id)
            .unwrap();
        assert!(matches!(
            &event.resolution,
            EventResolution::Expired { choice_id, turn, .. }
                if choice_id == "file" && *turn == deadline_turn
        ));
    }

    #[test]
    fn month_summary_collects_only_current_player_city_alerts() {
        let mut campaign = game();
        for id in ["xuchang", "xiapi"] {
            let city = campaign.cities.get_mut(id).unwrap();
            city.order = 5;
            city.facilities.clear();
        }
        let mut ui_state = GameUiState::default();
        ui_state.applied_settings.gameplay.autosave_enabled = false;
        enter_game(&mut ui_state, campaign, String::new());

        finish_current_turn(&mut ui_state);
        finish_pending(&mut ui_state);

        let game = ui_state.game.as_ref().unwrap();
        assert!(ui_state.turn_summary_open);
        assert_eq!(ui_state.turn_summary_report_index, Some(0));
        assert!(
            ui_state
                .turn_summary_city_alerts
                .iter()
                .any(|(id, summary)| {
                    id == "xuchang" && summary.alerts.contains(&CityManagementAlert::LowOrder)
                })
        );
        for (id, summary) in &ui_state.turn_summary_city_alerts {
            assert_eq!(game.cities[id].faction_id, game.player_faction_id);
            assert_eq!(city_management_summary(game, id).as_ref(), Ok(summary));
        }
        ui_state.close_turn_summary();
        assert!(ui_state.turn_summary_city_alerts.is_empty());
    }

    #[test]
    fn finished_campaign_opens_result_instead_of_month_summary_and_reopens_after_load() {
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        for victory in [true, false] {
            let mut campaign = game();
            let owner = if victory { "cao_cao" } else { "liu_bei" };
            for city in campaign.cities.values_mut() {
                city.faction_id = owner.to_string();
            }

            let saves = tempfile::tempdir().unwrap();
            let mut ui_state = GameUiState {
                save_manager: SaveManager::new(saves.path()),
                ..GameUiState::default()
            };
            ui_state.applied_settings.gameplay.autosave_enabled = true;
            enter_game(&mut ui_state, campaign, String::new());
            assert!(!ui_state.campaign_result_open);

            finish_current_turn(&mut ui_state);
            finish_pending(&mut ui_state);
            assert!(ui_state.campaign_result_open);
            assert!(!ui_state.turn_summary_open);
            assert_eq!(ui_state.turn_summary_report_index, None);
            let terminal = ui_state.game.clone().unwrap();
            if victory {
                assert!(matches!(terminal.status, GameStatus::Victory { .. }));
            } else {
                assert!(matches!(terminal.status, GameStatus::Defeat { .. }));
            }
            assert_eq!(terminal.reports.len(), 1);

            ui_state.campaign_result_open = false;
            assert!(ui_state.blocks_event_popup());
            finish_current_turn(&mut ui_state);
            assert_eq!(ui_state.game.as_ref(), Some(&terminal));
            request_return_main_menu(&mut ui_state);
            assert!(ui_state.return_main_menu_confirm_open);
            confirm_return_main_menu(&mut ui_state);
            finish_pending(&mut ui_state);
            assert_eq!(ui_state.screen, Screen::MainMenu);
            assert!(!ui_state.campaign_result_open);

            load_automatic_save(&mut ui_state, false, &t);
            finish_pending(&mut ui_state);
            assert!(ui_state.campaign_result_open);
            assert!(!ui_state.turn_summary_open);
            assert_eq!(ui_state.game.as_ref(), Some(&terminal));

            ui_state
                .save_manager
                .save_slot("ending", "战役终局", &terminal)
                .unwrap();
            load_manual_save(&mut ui_state, "ending", false, &t);
            finish_pending(&mut ui_state);
            assert!(ui_state.campaign_result_open);
            assert_eq!(ui_state.game.as_ref(), Some(&terminal));

            enter_game(&mut ui_state, game(), String::new());
            assert!(!ui_state.campaign_result_open);
        }
    }

    #[test]
    fn new_game_selects_the_rulers_city_instead_of_an_empty_city() {
        let game = game();
        assert_eq!(first_player_city(&game), Some("xuchang".to_string()));
    }

    #[test]
    fn month_end_keeps_owned_selection_and_replaces_captured_or_missing_cities() {
        let mut game = game();
        assert_eq!(
            player_city_after_turn(&game, Some("changan")),
            Some("changan".to_string())
        );
        game.cities.get_mut("changan").unwrap().faction_id = "liu_bei".to_string();
        assert_eq!(
            player_city_after_turn(&game, Some("changan")),
            Some("xuchang".to_string())
        );
        assert_eq!(
            player_city_after_turn(&game, Some("missing")),
            Some("xuchang".to_string())
        );
        assert_eq!(
            player_city_after_turn(&game, None),
            Some("xuchang".to_string())
        );
    }

    #[test]
    fn absent_ruler_falls_back_to_an_owned_city_with_officers() {
        let mut game = game();
        game.officers.get_mut("cao_cao").unwrap().city_id = None;
        let city_id = first_player_city(&game).unwrap();
        assert!(game.officers.values().any(|officer| officer.is_active()
            && officer.faction_id == game.player_faction_id
            && officer.city_id.as_deref() == Some(city_id.as_str())));
        for officer in game.officers.values_mut() {
            if officer.faction_id == game.player_faction_id {
                officer.city_id = None;
            }
        }
        assert!(first_player_city(&game).is_some());
        for city in game.cities.values_mut() {
            city.faction_id = "liu_bei".to_string();
        }
        assert_eq!(first_player_city(&game), None);
    }

    #[test]
    fn failed_manual_and_auto_loads_preserve_current_campaign_and_files() {
        let temp = tempfile::tempdir().unwrap();
        let mut ui_state = GameUiState {
            save_manager: SaveManager::new(temp.path()),
            game: Some(game()),
            screen: Screen::InGame,
            ..GameUiState::default()
        };
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        std::fs::create_dir(temp.path().join("slots")).unwrap();
        std::fs::create_dir(temp.path().join("autosave")).unwrap();
        let primary = temp.path().join("slots/damaged.json");
        let autosave = temp.path().join("autosave/latest.json");
        std::fs::write(&primary, "damaged").unwrap();
        std::fs::write(&autosave, "damaged-auto").unwrap();
        let before = ui_state.game.clone();
        load_manual_save(&mut ui_state, "damaged", false, &t);
        finish_pending(&mut ui_state);
        assert_eq!(ui_state.game, before);
        assert_eq!(ui_state.save_slot_id, "slot1");
        assert!(ui_state.message.contains("已保留"));
        load_automatic_save(&mut ui_state, false, &t);
        finish_pending(&mut ui_state);
        assert_eq!(ui_state.game, before);
        assert_eq!(ui_state.screen, Screen::InGame);
        assert_eq!(std::fs::read_to_string(primary).unwrap(), "damaged");
        assert_eq!(std::fs::read_to_string(autosave).unwrap(), "damaged-auto");
    }

    #[test]
    fn recovered_campaign_reports_its_actual_date_and_keeps_the_loaded_slot_selected() {
        let temp = tempfile::tempdir().unwrap();
        let mut ui_state = GameUiState {
            save_manager: SaveManager::new(temp.path()),
            ..GameUiState::default()
        };
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        let original = game();
        ui_state
            .save_manager
            .save_slot("custom_campaign", "恢复战役", &original)
            .unwrap();
        let mut next = original.clone();
        next.advance_month();
        ui_state
            .save_manager
            .save_slot("custom_campaign", "恢复战役", &next)
            .unwrap();
        std::fs::write(temp.path().join("slots/custom_campaign.json"), "broken").unwrap();
        load_manual_save(&mut ui_state, "custom_campaign", false, &t);
        finish_pending(&mut ui_state);
        assert_eq!(ui_state.game, Some(original));
        assert_eq!(ui_state.save_slot_id, "custom_campaign");
        assert_eq!(ui_state.save_display_name, "恢复战役");
        assert!(ui_state.message.contains("上一份备份"));
        assert!(ui_state.message.contains("200年1月"));
        assert_eq!(ui_state.screen, Screen::InGame);
    }
}
#[cfg(test)]
fn finish_pending(ui_state: &mut GameUiState) {
    if let Some(action) = ui_state.transition.take_request() {
        let result = transition_job(ui_state, action)();
        apply_transition(ui_state, Ok(result));
    }
}
