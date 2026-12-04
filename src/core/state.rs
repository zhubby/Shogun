use crate::game::*;
use bevy::prelude::Resource;
use bevy_egui::egui;
use std::collections::{BTreeMap, BTreeSet};

use super::asset_path;
use super::i18n::{Translator, args};
use super::map::MapBoundaryViewCache;
use super::officer_history::OfficerHistoryCache;
use super::portraits::OfficerPortraitStore;
use super::settings::{GameSettings, GameSettingsStore, LoadedGameSettings};
use super::shortcuts::ShortcutAction;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SettingsTab {
    Display,
    Audio,
    Gameplay,
    Shortcuts,
    Ai,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum CityListFilter {
    #[default]
    Owned,
    Unordered,
    Frontline,
    Attention,
    NoLocalOfficers,
    All,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum CityListSort {
    #[default]
    Attention,
    Name,
    GoldBalance,
    FoodBalance,
    IdleOfficers,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct CityListOptions {
    pub(super) query: String,
    pub(super) filter: CityListFilter,
    pub(super) sort: CityListSort,
}

pub(super) struct ReinforcementView {
    pub(super) target_id: CityId,
    pub(super) desired_garrison: Option<u32>,
    pub(super) options: Vec<CityReinforcementOption>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum EventJournalFilter {
    #[default]
    Recent,
    Pending,
    Unread,
    All,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum EventJournalScope {
    #[default]
    All,
    Player,
    World,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct EventJournalOptions {
    pub(super) query: String,
    pub(super) filter: EventJournalFilter,
    pub(super) scope: EventJournalScope,
    pub(super) page: usize,
}

#[derive(Default)]
pub(super) struct ReportArchive {
    pub(super) query: String,
    pub(super) warnings_only: bool,
    pub(super) matching_months: Option<Vec<usize>>,
    pub(super) month_number: usize,
}

#[derive(Resource)]
pub(super) struct GameUiState {
    pub(super) history_scenarios: Vec<HistoricalScenario>,
    pub(super) selected_scenario_id: ScenarioId,
    pub(super) history_factions: Vec<Faction>,
    pub(super) screen: Screen,
    pub(super) transition: super::transition::InterfaceTransition,
    pub(super) selected_command_category: CommandCategory,
    pub(super) selected_command_action: CommandAction,
    pub(super) map_zoom: f32,
    pub(super) map_pan: egui::Vec2,
    pub(super) map_boundaries_enabled: bool,
    pub(super) map_boundaries: Option<MapBoundaryCatalog>,
    pub(super) map_boundary_view_cache: MapBoundaryViewCache,
    pub(super) map_terrain_texture: Option<egui::TextureId>,
    pub(super) map_city_texture: Option<egui::TextureId>,
    pub(super) city_drawer_open: bool,
    pub(super) city_list_open: bool,
    pub(super) pending_orders_open: bool,
    pub(super) city_list_options: CityListOptions,
    pub(super) rear_development_draft: Option<Vec<(Command, bool)>>,
    pub(super) reinforcement_view: Option<ReinforcementView>,
    pub(super) faction_overview_open: bool,
    pub(super) diplomacy_open: bool,
    pub(super) faction_overview_sort: FactionOverviewSort,
    pub(super) selected_faction_overview_id: Option<FactionId>,
    pub(super) faction_detail_id: Option<FactionId>,
    pub(super) officer_browser_open: bool,
    pub(super) officer_browser_selected_id: Option<OfficerId>,
    pub(super) officer_browser_filters: OfficerBrowserFilters,
    pub(super) officer_detail_id: Option<OfficerId>,
    pub(super) officer_history: OfficerHistoryCache,
    pub(super) retainers_open: bool,
    pub(super) retainer_selected_id: Option<OfficerId>,
    pub(super) shrine_open: bool,
    pub(super) shrine_tab: ShrineTab,
    pub(super) shrine_marriage_first: Option<OfficerId>,
    pub(super) shrine_marriage_second: Option<OfficerId>,
    pub(super) shrine_pending_divorce: Option<(OfficerId, OfficerId)>,
    pub(super) shrine_abdication_successor: Option<OfficerId>,
    pub(super) shrine_abdication_confirm: bool,
    pub(super) technology_open: bool,
    pub(super) events_open: bool,
    pub(super) event_journal: EventJournalOptions,
    pub(super) selected_event_id: Option<String>,
    pub(super) event_message: String,
    pub(super) selected_technology_branch: TechnologyBranch,
    pub(super) selected_technology_id: TechnologyId,
    pub(super) retainer_filters: OfficerBrowserFilters,
    pub(super) reports_open: bool,
    pub(super) report_archive: Option<ReportArchive>,
    pub(super) turn_summary_open: bool,
    pub(super) campaign_result_open: bool,
    pub(super) briefing_open: bool,
    pub(super) turn_summary_report_index: Option<usize>,
    pub(super) turn_summary_city_alerts: Vec<(CityId, CityManagementSummary)>,
    pub(super) save_panel_open: bool,
    pub(super) end_month_confirm_open: bool,
    pub(super) return_main_menu_confirm_open: bool,
    pub(super) main_menu_new_game_open: bool,
    pub(super) main_menu_load_game_open: bool,
    pub(super) main_menu_bgm_enabled: bool,
    pub(super) settings_open: bool,
    pub(super) settings_tab: SettingsTab,
    pub(super) shortcut_capture_action: Option<ShortcutAction>,
    pub(super) audio_output_devices: Vec<String>,
    pub(super) audio_output_devices_refresh_attempted: bool,
    pub(super) audio_output_devices_error: Option<String>,
    pub(super) officer_settings_open: bool,
    pub(super) officer_settings_game: Option<GameState>,
    pub(super) officer_settings_filters: OfficerBrowserFilters,
    pub(super) officer_settings_editable: bool,
    pub(super) officer_settings_selected_id: Option<OfficerId>,
    pub(super) officer_edit_open: bool,
    pub(super) officer_edit_draft: Option<OfficerEditDraft>,
    pub(super) officer_edit_error: Option<String>,
    pub(super) officer_portraits: OfficerPortraitStore,
    pub(super) game: Option<GameState>,
    pub(super) selected_faction_id: FactionId,
    pub(super) selected_city_id: Option<CityId>,
    pub(super) selected_city_tab: CityPanelTab,
    pub(super) selected_officers: BTreeMap<CityId, OfficerId>,
    pub(super) selected_focus: DevelopmentFocus,
    pub(super) selected_study_focus: StudyFocus,
    pub(super) selected_item: ItemKind,
    pub(super) selected_item_action: ItemAction,
    pub(super) grain_sale_lots: u8,
    pub(super) selected_equipment: EquipmentKind,
    pub(super) selected_equipment_action: EquipmentAction,
    pub(super) selected_recall_commander: Option<OfficerId>,
    pub(super) selected_resupply_target: Option<OfficerId>,
    pub(super) resupply_context: Option<ResupplyDraftContext>,
    pub(super) resupply_food: u32,
    pub(super) selected_sortie_target: Option<OfficerId>,
    pub(super) sortie_kind: TroopKind,
    pub(super) sortie_amount: u32,
    pub(super) selected_facility_kind: FacilityKind,
    pub(super) selected_recruit_kind: TroopKind,
    pub(super) recruit_amount: u32,
    pub(super) transfer_troops: TroopPool,
    pub(super) transfer_resources: ResourceBundle,
    pub(super) transfer_stock: StockCargo,
    pub(super) transfer_officer_ids: BTreeSet<OfficerId>,
    pub(super) expedition_main_kind: TroopKind,
    pub(super) expedition_deputy_one_kind: TroopKind,
    pub(super) expedition_deputy_two_kind: TroopKind,
    pub(super) expedition_main_troops: u32,
    pub(super) expedition_deputy_one_troops: u32,
    pub(super) expedition_deputy_two_troops: u32,
    pub(super) expedition_food_supply: u32,
    pub(super) expedition_deputy_one: Option<OfficerId>,
    pub(super) expedition_deputy_two: Option<OfficerId>,
    pub(super) selected_recruitment_target: Option<OfficerId>,
    pub(super) selected_transfer_target: Option<CityId>,
    pub(super) selected_expedition_target: Option<CityId>,
    pub(super) selected_diplomacy_target: Option<FactionId>,
    pub(super) selected_diplomacy_action: DiplomacyActionKind,
    pub(super) selected_diplomacy_source_city: Option<CityId>,
    pub(super) selected_diplomacy_receive_city: Option<CityId>,
    pub(super) diplomacy_offer: ResourceBundle,
    pub(super) diplomacy_request: ResourceBundle,
    pub(super) save_manager: SaveManager,
    pub(super) autosave_entry: Option<SaveSlotEntry>,
    pub(super) save_slots: Vec<SaveSlotEntry>,
    pub(super) save_directory_warnings: Vec<String>,
    pub(super) save_slot_id: String,
    pub(super) save_display_name: String,
    pub(super) settings_store: GameSettingsStore,
    pub(super) applied_settings: GameSettings,
    pub(super) pending_settings: GameSettings,
    pub(super) message: String,
    pub(super) egui_font_configured: bool,
    pub(super) banner_logo: Option<MenuBannerLogo>,
    pub(super) banner_logo_error: Option<String>,
    pub(super) main_menu_illustrations: Vec<Option<MenuIllustration>>,
    pub(super) main_menu_backdrop: Option<MenuIllustration>,
    pub(super) main_menu_illustration_errors: Vec<Option<String>>,
    pub(super) main_menu_hovered_illustration_index: Option<usize>,
    pub(super) main_menu_cloud_pattern: Option<MenuCloudPattern>,
    pub(super) main_menu_cloud_pattern_error: Option<String>,
}

pub(super) struct MenuBannerLogo {
    pub(super) texture: egui::TextureHandle,
    pub(super) crop_size: egui::Vec2,
}

pub(super) struct MenuIllustration {
    pub(super) texture_id: egui::TextureId,
    pub(super) crop_uv: egui::Rect,
    pub(super) crop_size: egui::Vec2,
}

pub(super) struct MenuCloudPattern {
    pub(super) texture_id: egui::TextureId,
    pub(super) size: egui::Vec2,
}

impl GameUiState {
    pub(super) fn city_list_planning_open(&self) -> bool {
        self.rear_development_draft.is_some() || self.reinforcement_view.is_some()
    }

    pub(super) fn blocks_end_month(&self) -> bool {
        self.transition.is_active()
            || self.briefing_open
            || self.turn_summary_open
            || self.pending_orders_open
            || self.city_list_planning_open()
            || self.report_archive.is_some()
            || self.return_main_menu_confirm_open
            || self.end_month_confirm_open
    }

    pub(super) fn close_turn_summary(&mut self) {
        self.turn_summary_open = false;
        self.turn_summary_report_index = None;
        self.turn_summary_city_alerts.clear();
    }

    pub(super) fn blocks_event_popup(&self) -> bool {
        self.turn_summary_open
            || self.report_archive.is_some()
            || self.campaign_result_open
            || self
                .game
                .as_ref()
                .is_some_and(|game| game.status != GameStatus::Running)
            || self.briefing_open
            || self.events_open
            || self.city_list_open
            || self.pending_orders_open
            || self.city_drawer_open
            || self.save_panel_open
            || self.diplomacy_open
            || self.faction_overview_open
            || self.faction_detail_id.is_some()
            || self.officer_browser_open
            || self.officer_detail_id.is_some()
            || self.officer_edit_open
            || self.retainers_open
            || self.shrine_open
            || self.technology_open
            || self.settings_open
            || self.end_month_confirm_open
            || self.return_main_menu_confirm_open
    }

    pub(super) fn new(
        settings_store: GameSettingsStore,
        loaded_settings: LoadedGameSettings,
    ) -> Self {
        let history_menu = load_history_menu(None);
        let selected_faction_id = history_menu
            .factions
            .iter()
            .find(|faction| faction.selectable)
            .map(|faction| faction.id.clone())
            .unwrap_or_default();
        let save_manager = SaveManager::with_default_dir();
        let mut save_directory_warnings = Vec::new();
        let autosave_entry = match save_manager.autosave_entry() {
            Ok(entry) => entry,
            Err(error) => {
                save_directory_warnings.push(error.to_string());
                None
            }
        };
        let save_slots = match save_manager.list_entries() {
            Ok(directory) => {
                save_directory_warnings.extend(directory.warnings);
                directory.entries
            }
            Err(error) => {
                save_directory_warnings.push(error.to_string());
                Vec::new()
            }
        };
        let translator = Translator::new(loaded_settings.settings.general.ui_language);
        let (map_boundaries, map_boundary_message) = load_map_boundary_catalog(&translator);
        let settings_message = loaded_settings
            .message
            .as_ref()
            .map(|message| message.localized(&translator));
        let history_message = history_menu
            .message
            .as_ref()
            .map(|message| message.localized(&translator));
        let mut message =
            combined_menu_message(settings_message.as_deref(), history_message.as_deref());
        if let Some(boundary_message) = &map_boundary_message {
            if !message.is_empty() {
                message.push('\n');
            }
            message.push_str(boundary_message);
        }
        Self {
            history_scenarios: history_menu.scenarios,
            selected_scenario_id: history_menu.selected_scenario_id,
            history_factions: history_menu.factions,
            screen: Screen::MainMenu,
            transition: Default::default(),
            selected_command_category: CommandCategory::Domestic,
            selected_command_action: CommandAction::Develop,
            map_zoom: 1.0,
            map_pan: egui::Vec2::ZERO,
            map_boundaries_enabled: true,
            map_boundaries,
            map_boundary_view_cache: MapBoundaryViewCache::default(),
            map_terrain_texture: None,
            map_city_texture: None,
            city_drawer_open: false,
            city_list_open: false,
            pending_orders_open: false,
            city_list_options: CityListOptions::default(),
            rear_development_draft: None,
            reinforcement_view: None,
            faction_overview_open: false,
            diplomacy_open: false,
            faction_overview_sort: FactionOverviewSort::default(),
            selected_faction_overview_id: None,
            faction_detail_id: None,
            officer_browser_open: false,
            officer_browser_selected_id: None,
            officer_browser_filters: OfficerBrowserFilters::default(),
            officer_detail_id: None,
            officer_history: OfficerHistoryCache::default(),
            retainers_open: false,
            retainer_selected_id: None,
            shrine_open: false,
            shrine_tab: ShrineTab::Kinship,
            shrine_marriage_first: None,
            shrine_marriage_second: None,
            shrine_pending_divorce: None,
            shrine_abdication_successor: None,
            shrine_abdication_confirm: false,
            technology_open: false,
            events_open: false,
            event_journal: EventJournalOptions::default(),
            selected_event_id: None,
            event_message: String::new(),
            selected_technology_branch: TechnologyBranch::Military,
            selected_technology_id: String::new(),
            retainer_filters: OfficerBrowserFilters::default(),
            reports_open: true,
            report_archive: None,
            turn_summary_open: false,
            campaign_result_open: false,
            briefing_open: false,
            turn_summary_report_index: None,
            turn_summary_city_alerts: Vec::new(),
            save_panel_open: false,
            end_month_confirm_open: false,
            return_main_menu_confirm_open: false,
            main_menu_new_game_open: false,
            main_menu_load_game_open: false,
            main_menu_bgm_enabled: true,
            settings_open: false,
            settings_tab: SettingsTab::Display,
            shortcut_capture_action: None,
            audio_output_devices: Vec::new(),
            audio_output_devices_refresh_attempted: false,
            audio_output_devices_error: None,
            officer_settings_open: false,
            officer_settings_game: None,
            officer_settings_filters: OfficerBrowserFilters::default(),
            officer_settings_editable: false,
            officer_settings_selected_id: None,
            officer_edit_open: false,
            officer_edit_draft: None,
            officer_edit_error: None,
            officer_portraits: OfficerPortraitStore::default(),
            game: None,
            selected_faction_id,
            selected_city_id: None,
            selected_city_tab: CityPanelTab::Overview,
            selected_officers: BTreeMap::new(),
            selected_focus: DevelopmentFocus::Agriculture,
            selected_study_focus: StudyFocus::Politics,
            selected_item: ItemKind::Medicine,
            selected_item_action: ItemAction::Purchase,
            grain_sale_lots: 1,
            selected_equipment: EquipmentKind::CommandBanner,
            selected_equipment_action: EquipmentAction::Purchase,
            selected_recall_commander: None,
            selected_resupply_target: None,
            resupply_context: None,
            resupply_food: 0,
            selected_sortie_target: None,
            sortie_kind: TroopKind::Infantry,
            sortie_amount: 3000,
            selected_facility_kind: FacilityKind::Farmland,
            selected_recruit_kind: TroopKind::Infantry,
            recruit_amount: 800,
            transfer_troops: TroopPool::from_total(500),
            transfer_resources: ResourceBundle::default(),
            transfer_stock: StockCargo::default(),
            transfer_officer_ids: BTreeSet::new(),
            expedition_main_kind: TroopKind::Infantry,
            expedition_deputy_one_kind: TroopKind::Archers,
            expedition_deputy_two_kind: TroopKind::Cavalry,
            expedition_main_troops: 1200,
            expedition_deputy_one_troops: 0,
            expedition_deputy_two_troops: 0,
            expedition_food_supply: 0,
            expedition_deputy_one: None,
            expedition_deputy_two: None,
            selected_recruitment_target: None,
            selected_transfer_target: None,
            selected_expedition_target: None,
            selected_diplomacy_target: None,
            selected_diplomacy_action: DiplomacyActionKind::ImproveRelations,
            selected_diplomacy_source_city: None,
            selected_diplomacy_receive_city: None,
            diplomacy_offer: ResourceBundle::default(),
            diplomacy_request: ResourceBundle::default(),
            save_manager,
            autosave_entry,
            save_slots,
            save_directory_warnings,
            save_slot_id: "slot1".to_string(),
            save_display_name: translator.text("save-default-name"),
            settings_store,
            applied_settings: loaded_settings.settings.clone(),
            pending_settings: loaded_settings.settings,
            message,
            egui_font_configured: false,
            banner_logo: None,
            banner_logo_error: None,
            main_menu_illustrations: Vec::new(),
            main_menu_backdrop: None,
            main_menu_illustration_errors: Vec::new(),
            main_menu_hovered_illustration_index: None,
            main_menu_cloud_pattern: None,
            main_menu_cloud_pattern_error: None,
        }
    }
}

impl Default for GameUiState {
    fn default() -> Self {
        let settings_store = GameSettingsStore::with_default_path();
        let loaded_settings = settings_store.load();
        Self::new(settings_store, loaded_settings)
    }
}

pub(super) fn combined_menu_message(
    settings_message: Option<&str>,
    history_message: Option<&str>,
) -> String {
    match (
        settings_message.filter(|message| !message.is_empty()),
        history_message.filter(|message| !message.is_empty()),
    ) {
        (Some(settings), Some(history)) => format!("{settings}\n{history}"),
        (Some(settings), None) => settings.to_string(),
        (None, Some(history)) => history.to_string(),
        (None, None) => String::new(),
    }
}

pub(super) fn load_map_boundary_catalog(
    t: &Translator,
) -> (Option<MapBoundaryCatalog>, Option<String>) {
    match MapBoundaryCatalog::from_path(asset_path("data/map_boundaries.json")) {
        Ok(catalog) => (Some(catalog), None),
        Err(error) => (
            None,
            Some(t.text_args(
                "message-map-boundary-unavailable",
                &super::i18n::args([("error", error.to_string())]),
            )),
        ),
    }
}

pub(super) struct HistoryMenuState {
    scenarios: Vec<HistoricalScenario>,
    selected_scenario_id: ScenarioId,
    factions: Vec<Faction>,
    message: Option<HistoryMenuLoadMessage>,
}

pub(super) enum HistoryMenuLoadMessage {
    CatalogUnavailable { error: String },
}

impl HistoryMenuLoadMessage {
    fn localized(&self, t: &Translator) -> String {
        match self {
            Self::CatalogUnavailable { error } => t.text_args(
                "message-history-catalog-unavailable",
                &args([("error", error.clone())]),
            ),
        }
    }
}

#[cfg(test)]
fn menu_catalog() -> Result<SqliteHistoricalCatalog, HistoryDbError> {
    SqliteHistoricalCatalog::in_memory_from_seed()
}

#[cfg(not(test))]
fn menu_catalog() -> Result<SqliteHistoricalCatalog, HistoryDbError> {
    SqliteHistoricalCatalog::open_default()
}

pub(super) fn load_history_menu(preferred_scenario_id: Option<&str>) -> HistoryMenuState {
    match menu_catalog().and_then(|catalog| {
        let scenarios = catalog.scenarios()?;
        let selected_scenario_id = preferred_scenario_id
            .filter(|id| scenarios.iter().any(|scenario| scenario.id == *id))
            .map(str::to_string)
            .or_else(|| scenarios.first().map(|scenario| scenario.id.clone()))
            .unwrap_or_default();
        let factions = if selected_scenario_id.is_empty() {
            Vec::new()
        } else {
            catalog.selectable_factions(&selected_scenario_id)?
        };
        Ok(HistoryMenuState {
            scenarios,
            selected_scenario_id,
            factions,
            message: None,
        })
    }) {
        Ok(menu) => menu,
        Err(error) => HistoryMenuState {
            scenarios: Vec::new(),
            selected_scenario_id: String::new(),
            factions: Vec::new(),
            message: Some(HistoryMenuLoadMessage::CatalogUnavailable {
                error: error.to_string(),
            }),
        },
    }
}

pub(super) fn refresh_history_menu(ui_state: &mut GameUiState) {
    let menu = load_history_menu(Some(&ui_state.selected_scenario_id));
    ui_state.history_scenarios = menu.scenarios;
    ui_state.selected_scenario_id = menu.selected_scenario_id;
    ui_state.history_factions = menu.factions;
    if let Some(message) = menu.message {
        let t = Translator::new(ui_state.applied_settings.general.ui_language);
        ui_state.message = message.localized(&t);
    }
    ensure_selected_faction(ui_state);
}

pub(super) fn refresh_history_factions(ui_state: &mut GameUiState) {
    match menu_catalog()
        .and_then(|catalog| catalog.selectable_factions(&ui_state.selected_scenario_id))
    {
        Ok(factions) => {
            ui_state.history_factions = factions;
            ensure_selected_faction(ui_state);
        }
        Err(error) => {
            ui_state.history_factions.clear();
            let t = Translator::new(ui_state.applied_settings.general.ui_language);
            ui_state.message = t.text_args(
                "message-history-factions-load-failed",
                &args([("error", error.to_string())]),
            );
        }
    }
}

pub(super) fn ensure_selected_faction(ui_state: &mut GameUiState) {
    let current_valid = ui_state
        .history_factions
        .iter()
        .any(|faction| faction.selectable && faction.id == ui_state.selected_faction_id);
    if !current_valid {
        if let Some(faction) = ui_state
            .history_factions
            .iter()
            .find(|faction| faction.selectable)
        {
            ui_state.selected_faction_id = faction.id.clone();
        } else {
            ui_state.selected_faction_id.clear();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Screen {
    MainMenu,
    InGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CommandCategory {
    Domestic,
    Military,
    Diplomacy,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum CityPanelTab {
    #[default]
    Overview,
    Domestic,
    Military,
    Diplomacy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FactionOverviewSort {
    pub(super) column: FactionOverviewSortColumn,
    pub(super) descending: bool,
}

impl FactionOverviewSort {
    pub(super) fn activate(&mut self, column: FactionOverviewSortColumn) {
        if self.column == column {
            self.descending = !self.descending;
        } else {
            self.column = column;
            self.descending = column.default_descending();
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum FactionOverviewSortColumn {
    Faction,
    #[default]
    Cities,
    Officers,
    Gold,
    Food,
    Materials,
    Troops,
    Population,
    Wounded,
}

impl FactionOverviewSortColumn {
    pub(super) const fn default_descending(self) -> bool {
        !matches!(self, Self::Faction)
    }
}

impl Default for FactionOverviewSort {
    fn default() -> Self {
        let column = FactionOverviewSortColumn::Cities;
        Self {
            column,
            descending: column.default_descending(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CommandAction {
    Develop,
    UpgradeCityCore,
    BuildFacility,
    DemolishFacility,
    Recruit,
    RecruitOfficer,
    Train,
    SellGrain,
    Study,
    Items,
    Equipment,
    AppointGovernor,
    Transfer,
    Expedition,
    RecallExpedition,
    Sortie,
    ResupplyExpedition,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum OfficerGenderFilter {
    #[default]
    All,
    Male,
    Female,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum OfficerStatusFilter {
    #[default]
    All,
    Active,
    Minor,
    Wild,
    Unavailable,
    Dead,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ShrineTab {
    #[default]
    Kinship,
    Marriage,
    ChildrenHeir,
    Abdication,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct OfficerBrowserFilters {
    pub(super) search: String,
    pub(super) gender: OfficerGenderFilter,
    pub(super) faction_id: Option<FactionId>,
    pub(super) status: OfficerStatusFilter,
    pub(super) city_id: Option<CityId>,
    pub(super) tag_ids: BTreeSet<OfficerTagId>,
}

impl OfficerBrowserFilters {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ResupplyDraftContext {
    pub(super) city_id: CityId,
    pub(super) turn: u32,
    pub(super) food_before: u32,
    pub(super) monthly_food: u32,
    pub(super) available_food: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OfficerEditDraft {
    pub(super) id: OfficerId,
    pub(super) name: String,
    pub(super) courtesy_name: String,
    pub(super) native_place: String,
    pub(super) birth_year: String,
    pub(super) death_year: String,
    pub(super) birth_year_estimated: bool,
    pub(super) death_year_estimated: bool,
    pub(super) gender: OfficerGender,
    pub(super) leadership: u8,
    pub(super) strength: u8,
    pub(super) intelligence: u8,
    pub(super) politics: u8,
    pub(super) charm: u8,
    pub(super) tag_ids: BTreeSet<OfficerTagId>,
    pub(super) confidence: SourceConfidence,
    pub(super) biography: String,
    pub(super) notes: String,
}

impl OfficerEditDraft {
    pub(super) fn from_profile(profile: &OfficerProfile) -> Self {
        Self {
            id: profile.id.clone(),
            name: profile.name.clone(),
            courtesy_name: profile.courtesy_name.clone().unwrap_or_default(),
            native_place: profile.native_place.clone().unwrap_or_default(),
            birth_year: profile
                .birth_year
                .map(|year| year.to_string())
                .unwrap_or_default(),
            death_year: profile
                .death_year
                .map(|year| year.to_string())
                .unwrap_or_default(),
            gender: profile.gender.clone(),
            birth_year_estimated: profile.birth_year_estimated,
            death_year_estimated: profile.death_year_estimated,
            leadership: profile.stats.leadership,
            strength: profile.stats.strength,
            intelligence: profile.stats.intelligence,
            politics: profile.stats.politics,
            charm: profile.stats.charm,
            tag_ids: profile.tags.iter().cloned().collect(),
            confidence: profile.confidence.clone(),
            biography: profile.biography.clone(),
            notes: profile.notes.clone(),
        }
    }

    pub(super) fn from_officer(officer: &Officer) -> Self {
        if let Some(profile) = officer.profile.as_ref() {
            Self::from_profile(profile)
        } else {
            Self {
                id: officer.id.clone(),
                name: officer.name.clone(),
                courtesy_name: String::new(),
                native_place: String::new(),
                birth_year: if officer.birth_year != 0 {
                    officer.birth_year.to_string()
                } else {
                    String::new()
                },
                death_year: String::new(),
                birth_year_estimated: true,
                death_year_estimated: false,
                gender: officer.gender.clone(),
                leadership: officer.stats.leadership,
                strength: officer.stats.strength,
                intelligence: officer.stats.intelligence,
                politics: officer.stats.politics,
                charm: officer.stats.charm,
                tag_ids: BTreeSet::new(),
                confidence: SourceConfidence::Medium,
                biography: String::new(),
                notes: String::new(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_officer() -> Officer {
        Officer {
            id: "test_officer".to_string(),
            name: "测试武将".to_string(),
            faction_id: "test_faction".to_string(),
            city_id: None,
            office_id: None,
            stats: OfficerStats {
                leadership: 71,
                strength: 82,
                intelligence: 63,
                politics: 54,
                charm: 75,
            },
            loyalty: 80,
            study_bonus: Default::default(),
            equipment: None,
            birth_year: 180,
            gender: OfficerGender::Female,
            status: OfficerStatus::Active,
            profile: None,
        }
    }

    #[test]
    fn officer_edit_draft_can_be_built_from_current_officer_fields() {
        let officer = test_officer();

        let draft = OfficerEditDraft::from_officer(&officer);

        assert_eq!(draft.id, "test_officer");
        assert_eq!(draft.name, "测试武将");
        assert_eq!(draft.birth_year, "180");
        assert_eq!(draft.gender, OfficerGender::Female);
        assert_eq!(draft.leadership, 71);
        assert_eq!(draft.strength, 82);
        assert_eq!(draft.confidence, SourceConfidence::Medium);
        assert!(draft.biography.is_empty());
    }

    #[test]
    fn officer_edit_draft_prefers_embedded_profile_for_portrait_context() {
        let mut officer = test_officer();
        officer.profile = Some(OfficerProfile {
            id: "test_officer".to_string(),
            name: "史料名".to_string(),
            courtesy_name: Some("文远".to_string()),
            native_place: Some("雁门".to_string()),
            birth_year: Some(169),
            death_year: Some(222),
            birth_year_estimated: false,
            death_year_estimated: false,
            gender: OfficerGender::Male,
            stats: OfficerStats {
                leadership: 90,
                strength: 91,
                intelligence: 78,
                politics: 62,
                charm: 76,
            },
            tags: vec!["famous_general".to_string()],
            confidence: SourceConfidence::High,
            biography: "以勇略闻名。".to_string(),
            relationships: Vec::new(),
            notes: "profile note".to_string(),
        });

        let draft = OfficerEditDraft::from_officer(&officer);

        assert_eq!(draft.name, "史料名");
        assert_eq!(draft.courtesy_name, "文远");
        assert_eq!(draft.birth_year, "169");
        assert_eq!(draft.death_year, "222");
        assert_eq!(draft.gender, OfficerGender::Male);
        assert_eq!(draft.leadership, 90);
        assert_eq!(
            draft.tag_ids,
            BTreeSet::from(["famous_general".to_string()])
        );
        assert_eq!(draft.confidence, SourceConfidence::High);
        assert_eq!(draft.biography, "以勇略闻名。");
    }
}
