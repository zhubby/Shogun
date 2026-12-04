use crate::game::*;
use bevy_egui::egui;

use super::actions::withdraw_pending_command;
use super::city_intel::{
    city_development_intel, city_facility_intel, city_monthly_trend_intel, city_overview_intel,
    city_resource_intel, city_stability_intel,
};
use super::i18n::{Translator, args};
use super::labels::{
    confidence_label, development_focus_label, equipment_action_label, equipment_effect_text,
    equipment_label, facility_kind_label, item_action_label, item_label, officer_gender_label,
    officer_relationship_label, outfit_label, provision_label, troop_kind_label,
};
use super::state::{
    CityPanelTab, CommandAction, CommandCategory, GameUiState, ResupplyDraftContext,
};
use super::style::{
    war_danger, war_gold, war_sub_panel_frame, war_success, war_text_muted, war_warning,
};
use super::ui_art::{self, UiIcon};

pub(super) fn selected_city_panel(ui: &mut egui::Ui, ui_state: &mut GameUiState, t: &Translator) {
    let Some(game) = ui_state.game.as_ref().cloned() else {
        return;
    };
    let Some(city_id) = ui_state.selected_city_id.clone() else {
        ui.label(t.text("selected-city-none"));
        return;
    };
    let Some(city) = game.cities.get(&city_id).cloned() else {
        ui.label(t.text("selected-city-missing"));
        return;
    };

    let unknown = t.text("unknown");
    let faction_name = game
        .factions
        .get(&city.faction_id)
        .map(|faction| faction.name.as_str())
        .unwrap_or(unknown.as_str());
    let pending_command = pending_command_for_city(&game, &city.id).cloned();
    sync_command_selection_to_city_tab(ui_state);

    command_tent_header(ui, &game, &city, faction_name, pending_command.as_ref(), t);
    if city.governor_id.is_none() && city.faction_id == game.player_faction_id {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(war_warning(), t.text("city-governor-vacant"));
            if pending_command.is_none()
                && game.status == GameStatus::Running
                && (ui_state.selected_city_tab != CityPanelTab::Diplomacy
                    || ui_state.selected_command_action != CommandAction::AppointGovernor)
                && !available_officers_for_city(&game, &city).is_empty()
                && ui.button(t.text("command-appoint-governor")).clicked()
            {
                ui_state.selected_city_tab = CityPanelTab::Diplomacy;
                ui_state.selected_command_action = CommandAction::AppointGovernor;
                sync_command_selection_to_city_tab(ui_state);
            }
        });
    }
    if city.faction_id == game.player_faction_id
        && let Ok(available) = available_city_resources(&game, &city.id)
        && (available.gold != city.gold
            || available.food != city.food
            || available.materials != city.materials)
    {
        ui.colored_label(
            war_warning(),
            t.text_args(
                "resource-available-after-orders",
                &args([
                    ("gold", available.gold.to_string()),
                    ("food", available.food.to_string()),
                    ("materials", available.materials.to_string()),
                ]),
            ),
        );
    }
    ui.add_space(8.0);
    city_tab_bar(ui, ui_state, t);
    ui.add_space(8.0);

    match ui_state.selected_city_tab {
        CityPanelTab::Overview => overview_tab(ui, &game, &city, faction_name, t),
        CityPanelTab::Domestic | CityPanelTab::Military | CityPanelTab::Diplomacy => {
            command_tab(ui, ui_state, &game, &city, pending_command.as_ref(), t);
        }
    }
}

fn command_tent_header(
    ui: &mut egui::Ui,
    game: &GameState,
    city: &City,
    faction_name: &str,
    pending_command: Option<&Command>,
    t: &Translator,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new(&city.name)
                .size(24.0)
                .color(war_gold())
                .strong(),
        );
        ui.separator();
        ui.label(t.text_args(
            "command-tent-date",
            &args([
                ("faction", faction_name.to_string()),
                ("year", game.year.to_string()),
                ("month", game.month.to_string()),
                ("turn", game.turn.to_string()),
            ]),
        ));
        ui.separator();
        ui.label(t.text_args(
            "command-tent-resources",
            &args([
                ("gold", city.gold.to_string()),
                ("food", city.food.to_string()),
                ("materials", city.materials.to_string()),
                ("troops", city.troops.total().to_string()),
            ]),
        ));
        ui.separator();
        match pending_command {
            Some(command) => ui.colored_label(
                status_warning_color(),
                t.text_args(
                    "command-pending",
                    &args([("command", command_title(command, t))]),
                ),
            ),
            None => ui.colored_label(status_ready_color(), t.text("command-city-ready")),
        };
    });
}

fn city_tab_bar(ui: &mut egui::Ui, ui_state: &mut GameUiState, t: &Translator) {
    ui.horizontal(|ui| {
        for tab in [
            CityPanelTab::Overview,
            CityPanelTab::Domestic,
            CityPanelTab::Military,
            CityPanelTab::Diplomacy,
        ] {
            if ui_art::toggle_button(
                ui,
                city_tab_icon(tab),
                city_tab_label(tab, t),
                ui_state.selected_city_tab == tab,
            )
            .clicked()
            {
                ui_state.selected_city_tab = tab;
                sync_command_selection_to_city_tab(ui_state);
            }
        }
    });
}

fn overview_tab(
    ui: &mut egui::Ui,
    game: &GameState,
    city: &City,
    faction_name: &str,
    t: &Translator,
) {
    let projection = city_monthly_projection(game, city);
    ui.columns(3, |columns| {
        columns[0].set_width(330.0);
        war_sub_panel_frame().show(&mut columns[0], |ui| {
            section_title(ui, &t.text("city-overview-title"));
            city_overview_intel(ui, city, faction_name, t);
            ui.add_space(8.0);
            city_resource_intel(ui, city, t);
        });

        columns[1].set_width(330.0);
        war_sub_panel_frame().show(&mut columns[1], |ui| {
            section_title(ui, &t.text("city-development-title"));
            city_development_intel(ui, city, t);
            ui.add_space(8.0);
            city_stability_intel(ui, city, t);
        });

        war_sub_panel_frame().show(&mut columns[2], |ui| {
            section_title(ui, &t.text("city-monthly-facilities-title"));
            city_monthly_trend_intel(ui, &projection, t);
            ui.add_space(8.0);
            city_facility_intel(ui, city, t);
            if city.faction_id != game.player_faction_id {
                ui.add_space(8.0);
                ui.colored_label(war_text_muted(), t.text("command-view-intel-only"));
            }
        });
    });
}

fn command_tab(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    pending_command: Option<&Command>,
    t: &Translator,
) {
    let available_officers = available_officers_for_city(game, city);
    let selected_officer_id = ensure_selected_officer(ui_state, city, &available_officers);
    let selected_officer = selected_officer_id
        .as_ref()
        .and_then(|officer_id| game.officers.get(officer_id));

    let column_height = ui.available_height().max(180.0);
    ui.columns(3, |columns| {
        columns[0].set_width(300.0);
        egui::ScrollArea::vertical()
            .id_salt(("command_actions_scroll", &city.id))
            .auto_shrink([false, false])
            .max_height(column_height)
            .show(&mut columns[0], |ui| {
                command_action_column(
                    ui,
                    ui_state,
                    game,
                    city,
                    &available_officers,
                    selected_officer_id.as_ref(),
                    t,
                );
            });

        columns[1].set_width(370.0);
        let command_context = CommandPanelContext {
            game,
            city,
            selected_officer,
            selected_officer_id: selected_officer_id.as_ref(),
            available_officers: &available_officers,
            pending_command,
            t,
        };

        egui::ScrollArea::vertical()
            .id_salt((
                "command_parameters_scroll",
                &city.id,
                ui_state.selected_command_action as u8,
            ))
            .auto_shrink([false, false])
            .max_height(column_height)
            .show(&mut columns[1], |ui| {
                command_parameter_column(ui, ui_state, &command_context)
            });

        egui::ScrollArea::vertical()
            .id_salt((
                "command_preview_scroll",
                &city.id,
                ui_state.selected_command_action as u8,
            ))
            .auto_shrink([false, false])
            .max_height(column_height)
            .show(&mut columns[2], |ui| {
                command_preview_column(ui, ui_state, &command_context)
            });
    });
}

fn command_action_column(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    available_officers: &[Officer],
    selected_officer_id: Option<&OfficerId>,
    t: &Translator,
) {
    war_sub_panel_frame().show(ui, |ui| {
        section_title(ui, &t.text("command-officer-section"));
        if city.faction_id != game.player_faction_id {
            ui.colored_label(war_text_muted(), t.text("command-view-only"));
            officer_roster_list(ui, game, city, 250.0, t);
        } else if ui_state.selected_command_action == CommandAction::RecallExpedition {
            ui.label(t.text("recall-commander-hint"));
        } else if available_officers.is_empty() {
            ui.colored_label(war_text_muted(), t.text("command-no-available-officers"));
        } else {
            egui::ScrollArea::vertical()
                .id_salt(("city_command_officers", &city.id))
                .max_height(196.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for officer in available_officers {
                        let selected =
                            selected_officer_id.is_some_and(|officer_id| officer_id == &officer.id);
                        if ui
                            .selectable_label(selected, officer_command_label(officer))
                            .clicked()
                        {
                            ui_state
                                .selected_officers
                                .insert(city.id.clone(), officer.id.clone());
                        }
                    }
                });
        }
    });

    ui.add_space(8.0);
    war_sub_panel_frame().show(ui, |ui| {
        section_title(ui, &t.text("command-section"));
        ui.with_layout(
            egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
            |ui| {
                for action in command_actions(ui_state.selected_command_category) {
                    let response = ui_art::toggle_button(
                        ui,
                        command_action_icon(*action),
                        command_action_label(*action, t),
                        ui_state.selected_command_action == *action,
                    );
                    if response.clicked() {
                        ui_state.selected_command_action = *action;
                    }
                    response.on_hover_text(command_action_hint(*action, t));
                }
            },
        );
    });
}

fn sync_command_selection_to_city_tab(ui_state: &mut GameUiState) {
    let Some(category) = city_tab_command_category(ui_state.selected_city_tab) else {
        return;
    };
    ui_state.selected_command_category = category;
    ensure_command_action(ui_state);
}

fn city_tab_command_category(tab: CityPanelTab) -> Option<CommandCategory> {
    match tab {
        CityPanelTab::Overview => None,
        CityPanelTab::Domestic => Some(CommandCategory::Domestic),
        CityPanelTab::Military => Some(CommandCategory::Military),
        CityPanelTab::Diplomacy => Some(CommandCategory::Diplomacy),
    }
}

fn city_tab_label(tab: CityPanelTab, t: &Translator) -> String {
    match tab {
        CityPanelTab::Overview => t.text("city-tab-overview"),
        CityPanelTab::Domestic => t.text("city-tab-domestic"),
        CityPanelTab::Military => t.text("city-tab-military"),
        CityPanelTab::Diplomacy => t.text("city-tab-appointments-diplomacy"),
    }
}

fn city_tab_icon(tab: CityPanelTab) -> UiIcon {
    match tab {
        CityPanelTab::Overview => UiIcon::City,
        CityPanelTab::Domestic => UiIcon::Agriculture,
        CityPanelTab::Military => UiIcon::Troops,
        CityPanelTab::Diplomacy => UiIcon::Diplomacy,
    }
}

struct CommandPanelContext<'a> {
    game: &'a GameState,
    city: &'a City,
    selected_officer: Option<&'a Officer>,
    selected_officer_id: Option<&'a OfficerId>,
    available_officers: &'a [Officer],
    pending_command: Option<&'a Command>,
    t: &'a Translator,
}

fn command_parameter_column(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    context: &CommandPanelContext<'_>,
) {
    war_sub_panel_frame().show(ui, |ui| {
        let CommandPanelContext {
            game,
            city,
            selected_officer,
            selected_officer_id,
            available_officers,
            pending_command,
            t,
        } = *context;
        section_title(
            ui,
            &command_action_label(ui_state.selected_command_action, t),
        );
        ui.colored_label(
            war_text_muted(),
            command_action_hint(ui_state.selected_command_action, t),
        );
        ui.separator();

        if city.faction_id != game.player_faction_id {
            ui.colored_label(war_text_muted(), t.text("command-view-intel-only"));
            return;
        }

        if pending_command.is_some() {
            ui.colored_label(war_text_muted(), t.text("command-withdraw-before-edit"));
            return;
        }

        match ui_state.selected_command_action {
            CommandAction::RecallExpedition => {
                recall_parameter_controls(ui, ui_state, game, city, t)
            }
            CommandAction::RecruitOfficer => {
                recruit_officer_parameter_controls(ui, ui_state, game, city, selected_officer, t)
            }
            _ if selected_officer.is_none() => {
                ui.colored_label(war_text_muted(), t.text("command-select-officer"));
            }
            CommandAction::Develop => develop_parameter_controls(ui, ui_state, selected_officer, t),
            CommandAction::UpgradeCityCore => upgrade_parameter_controls(ui, city, t),
            CommandAction::BuildFacility => facility_parameter_controls(ui, ui_state, city, t),
            CommandAction::DemolishFacility => {
                demolition_parameter_controls(ui, ui_state, game, city, t)
            }
            CommandAction::Recruit => recruit_parameter_controls(ui, ui_state, game, city, t),
            CommandAction::Train => train_parameter_controls(ui, selected_officer, t),
            CommandAction::SellGrain => {
                ui.add(
                    egui::Slider::new(&mut ui_state.grain_sale_lots, 1..=GRAIN_SALE_MAX_LOTS)
                        .text(t.text("grain-sale-lots")),
                );
                if let Some(preview) = grain_sale_preview(game, &city.id) {
                    ui.label(t.text_args(
                        "grain-sale-budget",
                        &args([
                            ("available", preview.available_food.to_string()),
                            ("reserve", preview.reserve_food.to_string()),
                        ]),
                    ));
                }
            }
            CommandAction::Study => study_parameter_controls(ui, ui_state, selected_officer, t),
            CommandAction::Sortie => {
                sortie_parameter_controls(ui, ui_state, game, city, selected_officer, t)
            }
            CommandAction::ResupplyExpedition => {
                resupply_parameter_controls(ui, ui_state, game, city, t)
            }
            CommandAction::Items => item_parameter_controls(ui, ui_state, game, city, t),
            CommandAction::Equipment => {
                equipment_parameter_controls(ui, ui_state, game, city, selected_officer, t)
            }
            CommandAction::AppointGovernor => {
                appoint_parameter_controls(ui, city, selected_officer, t)
            }
            CommandAction::Transfer => transfer_parameter_controls(
                ui,
                ui_state,
                game,
                city,
                selected_officer_id,
                available_officers,
                t,
            ),
            CommandAction::Expedition => expedition_parameter_controls(
                ui,
                ui_state,
                game,
                city,
                selected_officer_id,
                available_officers,
                t,
            ),
        }
    });
}

fn command_preview_column(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    context: &CommandPanelContext<'_>,
) {
    war_sub_panel_frame().show(ui, |ui| {
        let CommandPanelContext {
            game,
            city,
            selected_officer,
            selected_officer_id,
            pending_command,
            t,
            ..
        } = *context;
        section_title(ui, &t.text("command-preview-title"));
        if ui_state.selected_command_action == CommandAction::RecruitOfficer {
            recruitment_preview_column(ui, ui_state, game, city, selected_officer, t);
            return;
        }
        if let Some(command) = pending_command {
            ui.colored_label(status_warning_color(), t.text("command-existing-pending"));
            ui.label(command_summary(game, command, t));
            show_governor_departure(ui, game, city, command, t);
            ui.separator();
            if ui.button(t.text("command-withdraw-city")).clicked() {
                withdraw_pending_command(ui_state, &city.id, t);
            }
            return;
        }

        if city.faction_id != game.player_faction_id {
            ui.colored_label(war_text_muted(), t.text("command-non-owned-disabled"));
            return;
        }

        if ui_state.selected_command_action == CommandAction::ResupplyExpedition {
            let Some(draft) = &ui_state.resupply_context else {
                return;
            };
            if ui_state.resupply_food == 0 {
                if draft.available_food > 0 {
                    ui.colored_label(war_text_muted(), t.text("resupply-preview-enter-food"));
                }
                return;
            }
        }

        let Some(command) = build_candidate_command(ui_state, game, city, selected_officer_id)
        else {
            ui.colored_label(war_text_muted(), t.text("command-incomplete"));
            return;
        };

        show_governor_departure(ui, game, city, &command, t);
        for line in command_preview_lines(game, city, selected_officer, &command, t) {
            ui.label(line);
        }
        ui.separator();

        match preview_command(game, &command) {
            Ok(()) => {
                ui.colored_label(status_ready_color(), t.text("command-can-submit"));
                if ui.button(t.text("command-submit")).clicked() {
                    submit_candidate_command(ui_state, command, t);
                }
            }
            Err(message) => {
                ui.colored_label(
                    status_error_color(),
                    t.text_args("command-cannot-submit", &args([("message", message)])),
                );
                ui.add_enabled(false, egui::Button::new(t.text("command-submit")));
            }
        }
    });
}

fn show_governor_departure(
    ui: &mut egui::Ui,
    game: &GameState,
    city: &City,
    command: &Command,
    t: &Translator,
) {
    for line in governor_departure_lines(game, city, command, t) {
        ui.colored_label(war_warning(), line);
    }
}

fn governor_departure_lines(
    game: &GameState,
    city: &City,
    command: &Command,
    t: &Translator,
) -> Vec<String> {
    let Some(id) = departing_governor(city, command) else {
        return Vec::new();
    };
    let mut lines = vec![t.text_args(
        "preview-governor-departs",
        &args([("officer", officer_name(game, id))]),
    )];
    if let Some(equipment) = game.officers.get(id).and_then(|officer| officer.equipment) {
        let defense = equipment.battle_percent() + equipment.governor_defense_percent();
        for (key, amount) in [
            ("preview-governor-loses-defense", defense),
            ("preview-governor-loses-gold", equipment.governor_gold()),
            ("preview-governor-loses-food", equipment.governor_food()),
            (
                "preview-governor-loses-healing",
                equipment.wounded_recovery(),
            ),
        ] {
            if amount > 0 {
                lines.push(t.text_args(
                    key,
                    &args([
                        ("equipment", equipment_label(t, equipment)),
                        ("amount", amount.to_string()),
                    ]),
                ));
            }
        }
    }
    lines
}

fn recruitment_preview_column(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    selected_officer: Option<&Officer>,
    t: &Translator,
) {
    if city.faction_id != game.player_faction_id {
        ui.colored_label(war_text_muted(), t.text("command-non-owned-disabled"));
        return;
    }
    let active_tasks = game
        .officer_recruitments
        .iter()
        .filter(|task| task.source_city_id == city.id)
        .collect::<Vec<_>>();
    if !active_tasks.is_empty() {
        ui.label(t.text("command-recruit-officer-active-title"));
        for task in active_tasks {
            ui.horizontal_wrapped(|ui| {
                ui.label(recruitment_task_line(game, task, t));
                if ui
                    .button(t.text("command-recruit-officer-cancel"))
                    .clicked()
                {
                    cancel_recruitment_task(ui_state, &task.id, t);
                }
            });
        }
        ui.separator();
    }

    let Some(recruiter) = selected_officer else {
        ui.colored_label(war_text_muted(), t.text("command-select-officer"));
        return;
    };
    let Some(target_id) = ui_state.selected_recruitment_target.clone() else {
        ui.colored_label(war_text_muted(), t.text("command-recruit-officer-select"));
        return;
    };
    let target_name = officer_name(game, &target_id);
    ui.label(t.text_args(
        "preview-recruit-officer",
        &args([
            ("recruiter", recruiter.name.clone()),
            ("target", target_name),
        ]),
    ));
    match preview_officer_recruitment(game, &city.id, &recruiter.id, &target_id) {
        Ok(()) => {
            ui.colored_label(status_ready_color(), t.text("command-can-submit"));
            if ui
                .button(t.text("command-recruit-officer-submit"))
                .clicked()
            {
                submit_officer_recruitment(ui_state, &city.id, &recruiter.id, &target_id, t);
            }
        }
        Err(message) => {
            ui.colored_label(
                status_error_color(),
                t.text_args("command-cannot-submit", &args([("message", message)])),
            );
            ui.add_enabled(
                false,
                egui::Button::new(t.text("command-recruit-officer-submit")),
            );
        }
    }
}

const DOMESTIC_ACTIONS: [CommandAction; 9] = [
    CommandAction::Develop,
    CommandAction::UpgradeCityCore,
    CommandAction::BuildFacility,
    CommandAction::DemolishFacility,
    CommandAction::Recruit,
    CommandAction::Train,
    CommandAction::SellGrain,
    CommandAction::Items,
    CommandAction::Equipment,
];
const MILITARY_ACTIONS: [CommandAction; 5] = [
    CommandAction::Transfer,
    CommandAction::Expedition,
    CommandAction::ResupplyExpedition,
    CommandAction::RecallExpedition,
    CommandAction::Sortie,
];
const DIPLOMACY_ACTIONS: [CommandAction; 3] = [
    CommandAction::AppointGovernor,
    CommandAction::RecruitOfficer,
    CommandAction::Study,
];

fn ensure_command_action(ui_state: &mut GameUiState) {
    if !command_actions(ui_state.selected_command_category)
        .contains(&ui_state.selected_command_action)
    {
        ui_state.selected_command_action =
            default_action_for_category(ui_state.selected_command_category);
    }
}

fn command_actions(category: CommandCategory) -> &'static [CommandAction] {
    match category {
        CommandCategory::Domestic => &DOMESTIC_ACTIONS,
        CommandCategory::Military => &MILITARY_ACTIONS,
        CommandCategory::Diplomacy => &DIPLOMACY_ACTIONS,
    }
}

fn default_action_for_category(category: CommandCategory) -> CommandAction {
    command_actions(category)[0]
}

fn command_action_label(action: CommandAction, t: &Translator) -> String {
    match action {
        CommandAction::Develop => t.text("command-develop"),
        CommandAction::UpgradeCityCore => t.text("command-upgrade-core"),
        CommandAction::BuildFacility => t.text("command-build-facility"),
        CommandAction::DemolishFacility => t.text("command-demolish-facility"),
        CommandAction::Recruit => t.text("command-recruit"),
        CommandAction::RecruitOfficer => t.text("command-recruit-officer"),
        CommandAction::Train => t.text("command-train"),
        CommandAction::SellGrain => t.text("command-sell-grain"),
        CommandAction::Study => t.text("command-study"),
        CommandAction::Items => t.text("command-items"),
        CommandAction::Equipment => t.text("command-equipment"),
        CommandAction::AppointGovernor => t.text("command-appoint-governor"),
        CommandAction::Transfer => t.text("command-transfer"),
        CommandAction::Expedition => t.text("command-expedition"),
        CommandAction::ResupplyExpedition => t.text("command-resupply-expedition"),
        CommandAction::RecallExpedition => t.text("command-recall"),
        CommandAction::Sortie => t.text("command-sortie"),
    }
}

fn command_action_icon(action: CommandAction) -> UiIcon {
    match action {
        CommandAction::Develop => UiIcon::Agriculture,
        CommandAction::UpgradeCityCore => UiIcon::City,
        CommandAction::BuildFacility | CommandAction::DemolishFacility => UiIcon::Materials,
        CommandAction::Recruit => UiIcon::Recruit,
        CommandAction::RecruitOfficer => UiIcon::Retainers,
        CommandAction::Train => UiIcon::Train,
        CommandAction::SellGrain => UiIcon::Trade,
        CommandAction::Study => UiIcon::Technology,
        CommandAction::Items => UiIcon::Archive,
        CommandAction::Equipment => UiIcon::Shield,
        CommandAction::AppointGovernor => UiIcon::Officer,
        CommandAction::Transfer => UiIcon::Transport,
        CommandAction::Expedition => UiIcon::Troops,
        CommandAction::ResupplyExpedition => UiIcon::Food,
        CommandAction::RecallExpedition => UiIcon::Home,
        CommandAction::Sortie => UiIcon::Formation,
    }
}

fn command_action_hint(action: CommandAction, t: &Translator) -> String {
    match action {
        CommandAction::Develop => t.text("command-develop-hint"),
        CommandAction::UpgradeCityCore => t.text("command-upgrade-core-hint"),
        CommandAction::BuildFacility => t.text("command-build-facility-hint"),
        CommandAction::DemolishFacility => t.text("command-demolish-facility-hint"),
        CommandAction::Recruit => t.text("command-recruit-hint"),
        CommandAction::RecruitOfficer => t.text("command-recruit-officer-hint"),
        CommandAction::Train => t.text("command-train-hint"),
        CommandAction::SellGrain => t.text("command-sell-grain-hint"),
        CommandAction::Study => t.text("command-study-hint"),
        CommandAction::Items => t.text("command-items-hint"),
        CommandAction::Equipment => t.text("command-equipment-hint"),
        CommandAction::AppointGovernor => t.text("command-appoint-governor-hint"),
        CommandAction::Transfer => t.text("command-transfer-hint"),
        CommandAction::Expedition => t.text("command-expedition-hint"),
        CommandAction::ResupplyExpedition => t.text("command-resupply-expedition-hint"),
        CommandAction::RecallExpedition => t.text("command-recall-hint"),
        CommandAction::Sortie => t.text("command-sortie-hint"),
    }
}

fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).color(war_gold()).strong());
}

fn status_ready_color() -> egui::Color32 {
    war_success()
}

fn status_warning_color() -> egui::Color32 {
    war_warning()
}

fn status_error_color() -> egui::Color32 {
    war_danger()
}

fn pending_command_for_city<'a>(game: &'a GameState, city_id: &str) -> Option<&'a Command> {
    game.player_pending_commands()
        .find(|command| command.city_id == city_id)
}

fn available_officers_for_city(game: &GameState, city: &City) -> Vec<Officer> {
    if city.faction_id != game.player_faction_id {
        return Vec::new();
    }
    let pending_officers = game.pending_officer_ids();
    game.officers_in_city(&city.id)
        .into_iter()
        .filter(|officer| {
            officer.faction_id == game.player_faction_id
                && !pending_officers.contains(officer.id.as_str())
        })
        .cloned()
        .collect()
}

fn ensure_selected_officer(
    ui_state: &mut GameUiState,
    city: &City,
    available_officers: &[Officer],
) -> Option<OfficerId> {
    if available_officers.is_empty() {
        ui_state.selected_officers.remove(&city.id);
        return None;
    }
    let selected_officer = ui_state
        .selected_officers
        .entry(city.id.clone())
        .or_insert_with(|| available_officers[0].id.clone());
    if !available_officers
        .iter()
        .any(|officer| officer.id == *selected_officer)
    {
        *selected_officer = available_officers[0].id.clone();
    }
    Some(selected_officer.clone())
}

fn officer_command_label(officer: &Officer) -> String {
    format!(
        "{}  统{} 武{} 智{} 政{} 魅{}",
        officer.name,
        officer.effective_stats().leadership,
        officer.effective_stats().strength,
        officer.effective_stats().intelligence,
        officer.effective_stats().politics,
        officer.effective_stats().charm
    )
}

fn recall_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    t: &Translator,
) {
    let armies: Vec<_> = game
        .army_movements
        .iter()
        .filter(|army| {
            army.issuer_faction_id == game.player_faction_id
                && army.kind == ArmyMovementKind::Expedition
                && army.siege_started_turn.is_some()
        })
        .collect();
    if !armies
        .iter()
        .any(|army| Some(&army.commander_id) == ui_state.selected_recall_commander.as_ref())
    {
        ui_state.selected_recall_commander = armies.first().map(|army| army.commander_id.clone());
    }
    if armies.is_empty() {
        ui.label(t.text("recall-no-army"));
        return;
    }
    egui::ComboBox::from_id_salt(("recall_commander", &city.id))
        .selected_text(
            ui_state
                .selected_recall_commander
                .as_deref()
                .map(|id| officer_name(game, id))
                .unwrap_or_else(|| t.text("none")),
        )
        .show_ui(ui, |ui| {
            for army in &armies {
                ui.selectable_value(
                    &mut ui_state.selected_recall_commander,
                    Some(army.commander_id.clone()),
                    officer_name(game, &army.commander_id),
                );
            }
        });
    if let Some(army) = armies
        .iter()
        .find(|army| Some(&army.commander_id) == ui_state.selected_recall_commander.as_ref())
    {
        ui.label(t.text_args(
            "recall-army-state",
            &args([
                ("city", city_name(game, &army.target_city_id)),
                ("troops", army.troops.total().to_string()),
                ("wounded", army.wounded_troops.total().to_string()),
                ("food", army.food_supply.to_string()),
            ]),
        ));
        ui.label(t.text_args("recall-destination", &args([("city", city.name.clone())])));
        if let Some(distance) = route_distance_li_for_faction(
            game,
            &game.player_faction_id,
            &army.target_city_id,
            &city.id,
            false,
        ) {
            ui.label(
                t.text_args(
                    "travel-summary",
                    &args([
                        ("distance", distance.to_string()),
                        (
                            "months",
                            travel_months_for_faction(game, &game.player_faction_id, distance)
                                .to_string(),
                        ),
                    ]),
                ),
            );
        }
    }
}

fn item_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    t: &Translator,
) {
    ui.horizontal(|ui| {
        for action in [ItemAction::Purchase, ItemAction::Use, ItemAction::Sell] {
            ui.selectable_value(
                &mut ui_state.selected_item_action,
                action,
                item_action_label(t, action),
            );
        }
    });
    egui::ComboBox::from_id_salt(("city_item", &city.id))
        .selected_text(item_label(t, ui_state.selected_item))
        .show_ui(ui, |ui| {
            for item in ItemKind::ALL {
                ui.selectable_value(&mut ui_state.selected_item, item, item_label(t, item));
            }
        });
    let item = ui_state.selected_item;
    ui.label(t.text_args(
        "item-price-stock",
        &args([
            ("gold", item.price().to_string()),
            ("count", game.item_count(&city.id, item).to_string()),
            ("limit", ITEM_STACK_LIMIT.to_string()),
        ]),
    ));
    if ui_state.selected_item_action == ItemAction::Sell {
        ui.label(stock_sale_preview(t, item.sale_price(), "份"));
    } else {
        ui.label(item_effect_text(t, item));
    }
    ui.colored_label(war_text_muted(), t.text("item-storage-hint"));
    ui.separator();
    for item in ItemKind::ALL {
        ui.label(t.text_args(
            "item-stock-row",
            &args([
                ("item", item_label(t, item)),
                ("count", game.item_count(&city.id, item).to_string()),
            ]),
        ));
    }
}

fn equipment_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    officer: Option<&Officer>,
    t: &Translator,
) {
    ui.horizontal(|ui| {
        for action in [
            EquipmentAction::Purchase,
            EquipmentAction::Equip,
            EquipmentAction::Unequip,
            EquipmentAction::Sell,
        ] {
            ui.selectable_value(
                &mut ui_state.selected_equipment_action,
                action,
                equipment_action_label(t, action),
            );
        }
    });
    let unequip = ui_state.selected_equipment_action == EquipmentAction::Unequip;
    if unequip && let Some(equipment) = officer.and_then(|officer| officer.equipment) {
        ui_state.selected_equipment = equipment;
    }
    ui.add_enabled_ui(!unequip, |ui| {
        egui::ComboBox::from_id_salt(("city_equipment", &city.id))
            .height(320.0)
            .selected_text(equipment_label(t, ui_state.selected_equipment))
            .show_ui(ui, |ui| {
                for equipment in EquipmentKind::ALL {
                    ui.selectable_value(
                        &mut ui_state.selected_equipment,
                        equipment,
                        equipment_label(t, equipment),
                    );
                }
            });
    });
    let equipment = ui_state.selected_equipment;
    ui.label(t.text_args(
        "item-price-stock",
        &args([
            ("gold", equipment.price().to_string()),
            (
                "count",
                game.equipment_count(&city.id, equipment).to_string(),
            ),
            ("limit", EQUIPMENT_STOCK_LIMIT.to_string()),
        ]),
    ));
    if ui_state.selected_equipment_action == EquipmentAction::Sell {
        ui.label(stock_sale_preview(t, equipment.sale_price(), "件"));
        ui.label(t.text("equipment-sale-hint"));
    } else {
        ui.label(equipment_effect_text(t, equipment));
    }
    ui.label(
        t.text_args(
            "equipment-current",
            &args([(
                "item",
                officer
                    .and_then(|officer| officer.equipment)
                    .map(|kind| equipment_label(t, kind))
                    .unwrap_or_else(|| t.text("none")),
            )]),
        ),
    );
    ui.colored_label(war_text_muted(), t.text("equipment-storage-hint"));
    ui.separator();
    for equipment in EquipmentKind::ALL {
        ui.label(t.text_args(
            "item-stock-row",
            &args([
                ("item", equipment_label(t, equipment)),
                (
                    "count",
                    game.equipment_count(&city.id, equipment).to_string(),
                ),
            ]),
        ));
    }
}

fn item_effect_text(t: &Translator, item: ItemKind) -> String {
    t.text_args(
        &format!("item-{}-effect", item.id()),
        &args([("amount", item.effect_amount().to_string())]),
    )
}

fn stock_sale_preview(t: &Translator, gold: i32, unit: &str) -> String {
    t.text_args(
        "stock-sale-preview",
        &args([("gold", gold.to_string()), ("unit", unit.to_string())]),
    )
}

fn develop_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    selected_officer: Option<&Officer>,
    t: &Translator,
) {
    egui::ComboBox::from_id_salt("command_develop_focus")
        .selected_text(development_focus_label(t, &ui_state.selected_focus))
        .show_ui(ui, |ui| {
            for focus in [
                DevelopmentFocus::Agriculture,
                DevelopmentFocus::Commerce,
                DevelopmentFocus::Defense,
                DevelopmentFocus::Order,
            ] {
                ui.selectable_value(
                    &mut ui_state.selected_focus,
                    focus.clone(),
                    development_focus_label(t, &focus),
                );
            }
        });
    if let Some(officer) = selected_officer {
        ui.label(t.text_args(
            "command-develop-cost-hint",
            &args([("officer", officer.name.clone())]),
        ));
    }
}

fn upgrade_parameter_controls(ui: &mut egui::Ui, city: &City, t: &Translator) {
    ui.label(t.text_args(
        "command-upgrade-current",
        &args([
            ("level", city.level.to_string()),
            ("slots", city.facility_slots().to_string()),
        ]),
    ));
    if city.level >= CITY_MAX_LEVEL {
        ui.colored_label(war_text_muted(), t.text("command-upgrade-max-level"));
        return;
    }
    let next_level = city.level + 1;
    let cost = city_core_upgrade_cost(next_level);
    ui.label(t.text_args(
        "command-upgrade-cost",
        &args([
            ("level", next_level.to_string()),
            ("gold", cost.gold.to_string()),
            ("food", cost.food.to_string()),
            ("materials", cost.materials.to_string()),
        ]),
    ));
    ui.label(t.text("command-upgrade-order-hint"));
}

fn facility_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    city: &City,
    t: &Translator,
) {
    egui::ComboBox::from_id_salt("command_facility_kind")
        .selected_text(facility_kind_label(t, ui_state.selected_facility_kind))
        .show_ui(ui, |ui| {
            for kind in ALL_FACILITY_KINDS {
                ui.selectable_value(
                    &mut ui_state.selected_facility_kind,
                    kind,
                    facility_kind_label(t, kind),
                );
            }
        });

    match facility_build_preview(city, ui_state.selected_facility_kind) {
        Ok((target_level, cost, action)) => {
            ui.label(t.text_args(
                "command-facility-cost",
                &args([
                    ("action", t.text(action)),
                    ("level", target_level.to_string()),
                    ("gold", cost.gold.to_string()),
                    ("food", cost.food.to_string()),
                    ("materials", cost.materials.to_string()),
                ]),
            ));
        }
        Err(message) => {
            ui.colored_label(war_text_muted(), t.text(message));
        }
    }
}

fn demolition_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    t: &Translator,
) {
    if !city.has_facility(ui_state.selected_facility_kind)
        && let Some(facility) = city.facilities.first()
    {
        ui_state.selected_facility_kind = facility.kind;
    }
    egui::ComboBox::from_id_salt("command_demolish_kind")
        .selected_text(facility_kind_label(t, ui_state.selected_facility_kind))
        .show_ui(ui, |ui| {
            for facility in &city.facilities {
                ui.selectable_value(
                    &mut ui_state.selected_facility_kind,
                    facility.kind,
                    format!(
                        "{} {} 级",
                        facility_kind_label(t, facility.kind),
                        facility.level
                    ),
                );
            }
        });
    ui.colored_label(war_warning(), t.text("command-demolish-facility-hint"));
    match facility_demolition_preview(game, &city.id, ui_state.selected_facility_kind) {
        Ok(preview) => {
            for line in demolition_preview_lines(preview, t) {
                ui.label(line);
            }
        }
        Err(error) => {
            ui.colored_label(war_text_muted(), error.to_string());
        }
    }
}

fn demolition_preview_lines(preview: FacilityDemolitionPreview, t: &Translator) -> Vec<String> {
    vec![
        t.text_args(
            "demolition-refund",
            &args([
                ("level", preview.level.to_string()),
                ("materials", preview.recovered_materials.to_string()),
            ]),
        ),
        t.text_args(
            "demolition-income",
            &args([
                ("gold_before", format!("{:+}", preview.before.net_gold)),
                ("gold_after", format!("{:+}", preview.after.net_gold)),
                ("food_before", format!("{:+}", preview.before.net_food)),
                ("food_after", format!("{:+}", preview.after.net_food)),
                (
                    "materials_before",
                    format!("{:+}", preview.before.net_materials),
                ),
                (
                    "materials_after",
                    format!("{:+}", preview.after.net_materials),
                ),
            ]),
        ),
        t.text_args(
            "demolition-effects",
            &args([
                ("order_before", format!("{:+}", preview.before.order_delta)),
                ("order_after", format!("{:+}", preview.after.order_delta)),
                (
                    "training_before",
                    format!("{:+}", preview.before.training_delta),
                ),
                (
                    "training_after",
                    format!("{:+}", preview.after.training_delta),
                ),
                (
                    "defense_before",
                    format!("{:+}", preview.before.defense_delta),
                ),
                (
                    "defense_after",
                    format!("{:+}", preview.after.defense_delta),
                ),
            ]),
        ),
        t.text_args(
            "demolition-personnel",
            &args([
                ("troops_before", preview.before.troop_delta.to_string()),
                ("troops_after", preview.after.troop_delta.to_string()),
                (
                    "healing_before",
                    preview.before.wounded_recovery.to_string(),
                ),
                ("healing_after", preview.after.wounded_recovery.to_string()),
                (
                    "population_before",
                    format!("{:+}", preview.before.population_delta),
                ),
                (
                    "population_after",
                    format!("{:+}", preview.after.population_delta),
                ),
            ]),
        ),
    ]
}

fn sortie_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    officer: Option<&Officer>,
    t: &Translator,
) {
    let targets = sortie_targets(game, &city.id);
    if targets.is_empty() {
        ui_state.selected_sortie_target = None;
        ui.colored_label(war_text_muted(), t.text("sortie-no-targets"));
        return;
    }
    if !targets
        .iter()
        .any(|army| Some(&army.commander_id) == ui_state.selected_sortie_target.as_ref())
    {
        ui_state.selected_sortie_target = targets.first().map(|army| army.commander_id.clone());
    }
    egui::ComboBox::from_id_salt("sortie_target")
        .selected_text(
            ui_state
                .selected_sortie_target
                .as_deref()
                .map(|id| officer_name(game, id))
                .unwrap_or_default(),
        )
        .show_ui(ui, |ui| {
            for army in &targets {
                ui.selectable_value(
                    &mut ui_state.selected_sortie_target,
                    Some(army.commander_id.clone()),
                    t.text_args(
                        "sortie-target-entry",
                        &args([
                            ("officer", officer_name(game, &army.commander_id)),
                            ("faction", faction_name(game, &army.issuer_faction_id)),
                            ("troops", army.troops.total().to_string()),
                        ]),
                    ),
                );
            }
        });
    egui::ComboBox::from_id_salt("sortie_kind")
        .selected_text(troop_kind_label(t, ui_state.sortie_kind))
        .show_ui(ui, |ui| {
            for kind in TroopKind::ALL {
                ui.selectable_value(&mut ui_state.sortie_kind, kind, troop_kind_label(t, kind));
            }
        });
    let maximum = city
        .troops
        .get(ui_state.sortie_kind)
        .min(officer.map(command_capacity_for_officer).unwrap_or(0));
    if maximum == 0 {
        ui_state.sortie_amount = 0;
        ui.colored_label(war_text_muted(), t.text("sortie-no-troops"));
    } else {
        ui_state.sortie_amount = ui_state.sortie_amount.clamp(1, maximum);
        ui.add(
            egui::Slider::new(&mut ui_state.sortie_amount, 1..=maximum)
                .text(t.text("sortie-amount")),
        );
    }
    ui.label(t.text_args("sortie-capacity", &args([("amount", maximum.to_string())])));
}

fn resupply_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    t: &Translator,
) {
    let targets = expedition_resupply_targets(game, &city.id);
    let Some(first) = targets.first() else {
        ui_state.selected_resupply_target = None;
        ui_state.resupply_context = None;
        ui_state.resupply_food = 0;
        ui.colored_label(war_text_muted(), t.text("resupply-no-targets"));
        return;
    };
    let current = targets
        .iter()
        .copied()
        .find(|army| ui_state.selected_resupply_target.as_ref() == Some(&army.commander_id))
        .unwrap_or(first);
    let target_label = |army: &ArmyMovement| {
        t.text_args(
            "resupply-target-entry",
            &args([
                ("officer", officer_name(game, &army.commander_id)),
                ("city", city_name(game, &army.target_city_id)),
            ]),
        )
    };
    let mut selected = current;
    egui::ComboBox::from_id_salt("resupply_target")
        .selected_text(target_label(current))
        .show_ui(ui, |ui| {
            for army in targets {
                if ui
                    .selectable_label(
                        selected.commander_id == army.commander_id,
                        target_label(army),
                    )
                    .clicked()
                {
                    selected = army;
                }
            }
        });
    let monthly = expedition_monthly_supply_for_troops(selected.troops);
    ui.label(t.text_args(
        "army-food-status",
        &args([
            ("food", selected.food_supply.to_string()),
            ("monthly", monthly.to_string()),
            ("months", (selected.food_supply / monthly).to_string()),
        ]),
    ));
    let budget = match expedition_resupply_budget(game, &city.id, &selected.commander_id) {
        Ok(budget) => budget,
        Err(error) => {
            ui_state.selected_resupply_target = Some(selected.commander_id.clone());
            ui_state.resupply_context = None;
            ui_state.resupply_food = 0;
            ui.colored_label(status_warning_color(), error.to_string());
            return;
        }
    };
    let ExpeditionResupplyBudget {
        food_before,
        monthly_food,
        available_food: available,
    } = budget;
    if food_before > selected.food_supply {
        ui.label(t.text_args(
            "resupply-pending-food",
            &args([("food", (food_before - selected.food_supply).to_string())]),
        ));
    }
    let context = ResupplyDraftContext {
        city_id: city.id.clone(),
        turn: game.turn,
        food_before,
        monthly_food,
        available_food: available,
    };
    if ui_state.selected_resupply_target.as_ref() != Some(&selected.commander_id)
        || ui_state.resupply_context.as_ref() != Some(&context)
    {
        ui_state.resupply_food = monthly_food.saturating_mul(6).saturating_sub(food_before);
    }
    ui_state.selected_resupply_target = Some(selected.commander_id.clone());
    ui_state.resupply_context = Some(context);
    ui_state.resupply_food = ui_state.resupply_food.min(available);
    ui.label(t.text_args(
        "resupply-available-food",
        &args([("food", available.to_string())]),
    ));
    ui.horizontal_wrapped(|ui| {
        ui.label(t.text("resupply-food-amount"));
        ui.add_enabled(
            available > 0,
            egui::DragValue::new(&mut ui_state.resupply_food).range(0..=available),
        );
    });
}

fn recruit_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    t: &Translator,
) {
    egui::ComboBox::from_id_salt("command_recruit_kind")
        .selected_text(troop_kind_label(t, ui_state.selected_recruit_kind))
        .show_ui(ui, |ui| {
            for kind in TroopKind::ALL {
                ui.selectable_value(
                    &mut ui_state.selected_recruit_kind,
                    kind,
                    troop_kind_label(t, kind),
                );
            }
        });
    ui_state.recruit_amount = ui_state.recruit_amount.clamp(100, 5000);
    ui.add(
        egui::Slider::new(&mut ui_state.recruit_amount, 100..=5000)
            .text(t.text("command-recruit-amount")),
    );
    let cost = recruit_cost_for_faction_kind(
        game,
        &city.faction_id,
        ui_state.selected_recruit_kind,
        ui_state.recruit_amount,
    );
    ui.label(t.text_args(
        "command-recruit-cost",
        &args([
            ("gold", cost.gold.to_string()),
            ("food", cost.food.to_string()),
            ("population", (ui_state.recruit_amount * 2).to_string()),
        ]),
    ));
    ui.label(t.text_args(
        "command-recruit-current",
        &args([
            ("population", city.population.to_string()),
            ("troops", troop_pool_summary(city.troops, t)),
        ]),
    ));
}

fn recruit_officer_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    selected_officer: Option<&Officer>,
    t: &Translator,
) {
    let candidates = wild_recruitment_candidates(game);
    if candidates.is_empty() {
        ui.colored_label(war_text_muted(), t.text("command-recruit-officer-none"));
        ui_state.selected_recruitment_target = None;
        return;
    }
    ensure_selected_recruitment_target(ui_state, &candidates);
    let selected_target_id = ui_state.selected_recruitment_target.clone();
    egui::ComboBox::from_id_salt("command_recruitment_target")
        .selected_text(
            selected_target_id
                .as_deref()
                .and_then(|id| game.officers.get(id))
                .map(|officer| wild_officer_label(game, officer, t))
                .unwrap_or_else(|| t.text("common-none-selected")),
        )
        .show_ui(ui, |ui| {
            for officer in &candidates {
                ui.selectable_value(
                    &mut ui_state.selected_recruitment_target,
                    Some(officer.id.clone()),
                    wild_officer_label(game, officer, t),
                );
            }
        });

    if let Some(task) = active_recruitment_for_source(game, &city.id) {
        ui.separator();
        ui.colored_label(war_warning(), t.text("command-recruit-officer-active"));
        ui.label(recruitment_task_line(game, task, t));
    }

    let Some(target_id) = ui_state.selected_recruitment_target.as_deref() else {
        return;
    };
    if let Some(target) = game.officers.get(target_id) {
        ui.label(t.text_args(
            "command-recruit-officer-target",
            &args([
                ("officer", target.name.clone()),
                ("city", officer_city_name(game, target, t)),
                ("charm", target.effective_stats().charm.to_string()),
            ]),
        ));
    }
    if let Some(recruiter) = selected_officer {
        let preview_task = OfficerRecruitmentTask {
            id: "preview".to_string(),
            issuer_faction_id: game.player_faction_id.clone(),
            source_city_id: city.id.clone(),
            recruiter_officer_id: recruiter.id.clone(),
            target_officer_id: target_id.to_string(),
            progress: 0,
            attempt_months: 0,
            started_turn: game.turn,
        };
        if let Some(gain) = officer_recruitment_progress_gain(game, &preview_task) {
            ui.label(t.text_args(
                "command-recruit-officer-gain",
                &args([("gain", gain.to_string())]),
            ));
        }
    }
}

fn study_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    officer: Option<&Officer>,
    t: &Translator,
) {
    ui.label(t.text_args(
        "study-rules",
        &args([
            ("gold", OFFICER_STUDY_GOLD.to_string()),
            ("limit", OFFICER_STUDY_LIMIT.to_string()),
            ("ceiling", OFFICER_STUDY_CEILING.to_string()),
        ]),
    ));
    egui::ComboBox::from_id_salt("study_focus")
        .selected_text(ui_state.selected_study_focus.label())
        .show_ui(ui, |ui| {
            for focus in StudyFocus::ALL {
                ui.selectable_value(&mut ui_state.selected_study_focus, focus, focus.label());
            }
        });
    if let Some(officer) = officer {
        let focus = ui_state.selected_study_focus;
        ui.label(t.text_args(
            "study-current",
            &args([
                ("base", focus.value(officer.stats).to_string()),
                ("learned", focus.value(officer.study_bonus).to_string()),
                (
                    "unassisted",
                    focus.value(officer.unassisted_stats()).to_string(),
                ),
                (
                    "effective",
                    focus.value(officer.effective_stats()).to_string(),
                ),
            ]),
        ));
    }
}

fn train_parameter_controls(ui: &mut egui::Ui, selected_officer: Option<&Officer>, t: &Translator) {
    ui.label(t.text("command-train-cost-hint"));
    if let Some(officer) = selected_officer {
        let gain = (6 + officer.effective_stats().leadership / 12).min(15);
        ui.label(t.text_args(
            "command-train-estimate",
            &args([
                ("gain", gain.to_string()),
                ("officer", officer.name.clone()),
            ]),
        ));
    }
}

fn appoint_parameter_controls(
    ui: &mut egui::Ui,
    city: &City,
    selected_officer: Option<&Officer>,
    t: &Translator,
) {
    if let Some(officer) = selected_officer {
        ui.label(t.text_args(
            "command-appoint-target",
            &args([
                ("officer", officer.name.clone()),
                ("city", city.name.clone()),
            ]),
        ));
        ui.label(t.text("command-appoint-hint"));
    }
}

fn transfer_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    selected_officer_id: Option<&OfficerId>,
    available_officers: &[Officer],
    t: &Translator,
) {
    let targets = reachable_target_cities(game, city, true);
    if targets.is_empty() {
        ui_state.selected_transfer_target = None;
        ui.colored_label(war_text_muted(), t.text("command-transfer-no-targets"));
        return;
    }
    let Some(selected_target_id) =
        ensure_selected_target(&mut ui_state.selected_transfer_target, &targets)
    else {
        return;
    };
    egui::ComboBox::from_id_salt("command_transfer_target")
        .selected_text(target_travel_label(game, &city.id, &selected_target_id, t))
        .show_ui(ui, |ui| {
            for target in &targets {
                ui.selectable_value(
                    &mut ui_state.selected_transfer_target,
                    Some(target.id.clone()),
                    target_travel_label(game, &city.id, &target.id, t),
                );
            }
        });
    ui.label(travel_summary_line(game, &city.id, &selected_target_id, t));
    if city.troops.is_empty() {
        ui_state.transfer_troops = TroopPool::default();
        ui.colored_label(war_text_muted(), t.text("command-transfer-no-troops"));
    } else {
        ui.label(t.text_args(
            "command-city-garrison",
            &args([("troops", troop_pool_summary(city.troops, t))]),
        ));
        troop_pool_sliders(ui, &mut ui_state.transfer_troops, city.troops, true, t);
    }
    ui.separator();
    ui.label(t.text("transfer-resource-heading"));
    for (amount, available, label) in [
        (
            &mut ui_state.transfer_resources.gold,
            city.gold,
            t.text("resource-gold"),
        ),
        (
            &mut ui_state.transfer_resources.food,
            city.food,
            t.text("resource-food"),
        ),
        (
            &mut ui_state.transfer_resources.materials,
            city.materials,
            t.text("resource-materials"),
        ),
    ] {
        *amount = (*amount).clamp(0, available.max(0));
        ui.horizontal(|ui| {
            ui.label(label);
            ui.add(
                egui::DragValue::new(amount)
                    .range(0..=available.max(0))
                    .speed(10),
            );
            ui.label(t.text_args(
                "transfer-resource-available",
                &args([("amount", available.to_string())]),
            ));
        });
    }
    transfer_stock_controls(
        ui,
        &mut ui_state.transfer_stock,
        game,
        city,
        &selected_target_id,
        t,
    );
    ui_state.transfer_officer_ids.retain(|id| {
        selected_officer_id != Some(id)
            && available_officers.iter().any(|officer| &officer.id == id)
    });
    ui.separator();
    ui.label(t.text("transfer-officer-heading"));
    ui.colored_label(war_text_muted(), t.text("transfer-commander-hint"));
    egui::ScrollArea::vertical()
        .id_salt(("transfer_officers", &city.id))
        .max_height(84.0)
        .show(ui, |ui| {
            for officer in available_officers {
                if selected_officer_id == Some(&officer.id) {
                    continue;
                }
                let mut selected = ui_state.transfer_officer_ids.contains(&officer.id);
                if ui.checkbox(&mut selected, &officer.name).changed() {
                    if selected {
                        ui_state.transfer_officer_ids.insert(officer.id.clone());
                    } else {
                        ui_state.transfer_officer_ids.remove(&officer.id);
                    }
                }
            }
        });
}

fn transfer_stock_controls(
    ui: &mut egui::Ui,
    selected: &mut StockCargo,
    game: &GameState,
    city: &City,
    target_id: &str,
    t: &Translator,
) {
    selected.items.retain(|item, count| {
        *count = (*count)
            .min(game.item_count(&city.id, *item))
            .min(ITEM_STACK_LIMIT);
        *count > 0
    });
    selected.equipment.retain(|equipment, count| {
        *count = (*count)
            .min(game.equipment_count(&city.id, *equipment))
            .min(EQUIPMENT_STOCK_LIMIT);
        *count > 0
    });
    ui.separator();
    egui::CollapsingHeader::new(t.text("transfer-stock-heading"))
        .id_salt(("transfer_stock", &city.id))
        .show(ui, |ui| {
            ui.label(t.text("transfer-stock-hint"));
            egui::ScrollArea::vertical()
                .id_salt(("stock_choices", &city.id))
                .max_height(180.0)
                .show(ui, |ui| {
                    for item in ItemKind::ALL {
                        let available = game.item_count(&city.id, item).min(ITEM_STACK_LIMIT);
                        if available == 0 {
                            continue;
                        }
                        let count = selected.items.entry(item).or_default();
                        ui.horizontal(|ui| {
                            ui.label(item_label(t, item));
                            ui.add(egui::DragValue::new(count).range(0..=available));
                            ui.label(t.text_args(
                                "transfer-stock-counts",
                                &args([
                                    ("available", available.to_string()),
                                    ("target", game.item_count(target_id, item).to_string()),
                                ]),
                            ));
                        });
                    }
                    for equipment in EquipmentKind::ALL {
                        let available = game
                            .equipment_count(&city.id, equipment)
                            .min(EQUIPMENT_STOCK_LIMIT);
                        if available == 0 {
                            continue;
                        }
                        let count = selected.equipment.entry(equipment).or_default();
                        ui.horizontal(|ui| {
                            ui.label(equipment_label(t, equipment));
                            ui.add(egui::DragValue::new(count).range(0..=available));
                            ui.label(t.text_args(
                                "transfer-stock-counts",
                                &args([
                                    ("available", available.to_string()),
                                    (
                                        "target",
                                        game.equipment_count(target_id, equipment).to_string(),
                                    ),
                                ]),
                            ));
                        });
                    }
                    if !ItemKind::ALL
                        .iter()
                        .any(|&item| game.item_count(&city.id, item) > 0)
                        && !EquipmentKind::ALL
                            .iter()
                            .any(|&equipment| game.equipment_count(&city.id, equipment) > 0)
                    {
                        ui.label(t.text("transfer-stock-empty"));
                    }
                });
        });
    if !selected.is_empty() {
        ui.label(t.text_args(
            "transfer-stock-summary",
            &args([("goods", selected.summary())]),
        ));
        if let Some(goods) = transfer_stock_room_shortage(game, target_id, selected) {
            ui.colored_label(
                war_warning(),
                t.text_args("transfer-stock-room-warning", &args([("goods", goods)])),
            );
        }
    }
}

fn troop_pool_sliders(
    ui: &mut egui::Ui,
    selected: &mut TroopPool,
    available: TroopPool,
    allow_zero_total: bool,
    t: &Translator,
) {
    for kind in TroopKind::ALL {
        let max = available.get(kind);
        let mut value = selected.get(kind).min(max);
        ui.add(egui::Slider::new(&mut value, 0..=max).text(troop_kind_label(t, kind)));
        selected.set(kind, value);
    }
    if !allow_zero_total && selected.is_empty() && !available.is_empty() {
        for fallback in TroopKind::ALL {
            let amount = available.get(fallback).min(1);
            if amount > 0 {
                selected.add(fallback, amount);
                break;
            }
        }
    }
}

fn expedition_parameter_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    selected_officer_id: Option<&OfficerId>,
    available_officers: &[Officer],
    t: &Translator,
) {
    let targets = selectable_expedition_targets(game, city);
    if targets.is_empty() {
        ui_state.selected_expedition_target = None;
        ui.colored_label(war_text_muted(), t.text("command-expedition-no-targets"));
        return;
    }
    let Some(selected_target_id) =
        ensure_selected_target(&mut ui_state.selected_expedition_target, &targets)
    else {
        return;
    };
    let Some(selected_target) = game.cities.get(&selected_target_id) else {
        return;
    };
    egui::ComboBox::from_id_salt("command_expedition_target")
        .selected_text(expedition_target_label(
            target_travel_label(game, &city.id, &selected_target_id, t),
            game,
            city,
            selected_target,
            t,
        ))
        .show_ui(ui, |ui| {
            let unknown = t.text("unknown");
            for target in &targets {
                let faction_name = game
                    .factions
                    .get(&target.faction_id)
                    .map(|faction| faction.name.as_str())
                    .unwrap_or(unknown.as_str());
                ui.selectable_value(
                    &mut ui_state.selected_expedition_target,
                    Some(target.id.clone()),
                    expedition_target_label(
                        t.text_args(
                            "target-travel-with-faction",
                            &args([
                                ("city", target.name.clone()),
                                ("faction", faction_name.to_string()),
                                ("travel", travel_summary(game, &city.id, &target.id, t)),
                            ]),
                        ),
                        game,
                        city,
                        target,
                        t,
                    ),
                );
            }
        });
    ui.label(travel_summary_line(game, &city.id, &selected_target_id, t));
    if let Some(target) = game.cities.get(&selected_target_id) {
        ui.label(
            t.text_args(
                "command-expedition-target-summary",
                &args([
                    ("troops", troop_pool_summary(target.troops, t)),
                    ("defense", target.defense.to_string()),
                    (
                        "governor",
                        target
                            .governor_id
                            .as_deref()
                            .map(|officer_id| officer_name(game, officer_id))
                            .unwrap_or_else(|| t.text("none")),
                    ),
                ]),
            ),
        );
    }
    if city.troops.is_empty() {
        ui_state.expedition_main_troops = 0;
        ui_state.expedition_deputy_one_troops = 0;
        ui_state.expedition_deputy_two_troops = 0;
        ui.colored_label(war_text_muted(), t.text("command-expedition-no-troops"));
        return;
    }

    let Some(main_id) = selected_officer_id else {
        return;
    };
    ui.separator();
    ui.label(t.text_args(
        "command-city-garrison",
        &args([("troops", troop_pool_summary(city.troops, t))]),
    ));
    if let Some(main) = game.officers.get(main_id) {
        expedition_assignment_controls(
            ui,
            &t.text("expedition-role-commander"),
            main,
            ExpeditionAssignmentControls {
                available: city.troops,
                kind: &mut ui_state.expedition_main_kind,
                troops: &mut ui_state.expedition_main_troops,
                required: true,
            },
            t,
        );
    }

    normalize_deputy_selection(
        &mut ui_state.expedition_deputy_one,
        available_officers,
        &[
            Some(main_id.as_str()),
            ui_state.expedition_deputy_two.as_deref(),
        ],
    );
    normalize_deputy_selection(
        &mut ui_state.expedition_deputy_two,
        available_officers,
        &[
            Some(main_id.as_str()),
            ui_state.expedition_deputy_one.as_deref(),
        ],
    );
    officer_option_combo(
        ui,
        &t.text("expedition-role-deputy-one"),
        "command_expedition_deputy_one",
        &mut ui_state.expedition_deputy_one,
        available_officers,
        &[
            Some(main_id.as_str()),
            ui_state.expedition_deputy_two.as_deref(),
        ],
        t,
    );
    if let Some(officer) = ui_state
        .expedition_deputy_one
        .as_ref()
        .and_then(|id| game.officers.get(id))
    {
        expedition_assignment_controls(
            ui,
            &t.text("expedition-role-deputy-one"),
            officer,
            ExpeditionAssignmentControls {
                available: city.troops,
                kind: &mut ui_state.expedition_deputy_one_kind,
                troops: &mut ui_state.expedition_deputy_one_troops,
                required: false,
            },
            t,
        );
    } else {
        ui_state.expedition_deputy_one_troops = 0;
    }
    officer_option_combo(
        ui,
        &t.text("expedition-role-deputy-two"),
        "command_expedition_deputy_two",
        &mut ui_state.expedition_deputy_two,
        available_officers,
        &[
            Some(main_id.as_str()),
            ui_state.expedition_deputy_one.as_deref(),
        ],
        t,
    );
    if let Some(officer) = ui_state
        .expedition_deputy_two
        .as_ref()
        .and_then(|id| game.officers.get(id))
    {
        expedition_assignment_controls(
            ui,
            &t.text("expedition-role-deputy-two"),
            officer,
            ExpeditionAssignmentControls {
                available: city.troops,
                kind: &mut ui_state.expedition_deputy_two_kind,
                troops: &mut ui_state.expedition_deputy_two_troops,
                required: false,
            },
            t,
        );
    } else {
        ui_state.expedition_deputy_two_troops = 0;
    }

    let Some(march) =
        march_forecast_for_faction(game, &city.faction_id, &city.id, &selected_target_id, true)
    else {
        return;
    };
    expedition_reserve_controls(ui, ui_state, game, city, main_id, &march, t);
    let assignments = expedition_assignments_from_ui(ui_state, main_id);
    let departing_troops = expedition_assignment_pool(&assignments);
    let monthly_supply = expedition_monthly_supply_for_troops(departing_troops);
    let max_supply = available_city_resources(game, &city.id)
        .map(|resources| resources.food.max(0) as u32)
        .unwrap_or(0);
    if max_supply == 0 {
        ui_state.expedition_food_supply = 0;
        ui.colored_label(war_text_muted(), t.text("command-expedition-no-food"));
        return;
    }
    let supply = expedition_supply_forecast(
        departing_troops,
        march.travel_months,
        ui_state.expedition_food_supply,
    );
    let recommended_supply = supply.recommended_food.max(1);
    if ui_state.expedition_food_supply == 0 || ui_state.expedition_food_supply > max_supply {
        ui_state.expedition_food_supply = recommended_supply.min(max_supply);
    }
    ui.add(
        egui::Slider::new(&mut ui_state.expedition_food_supply, 1..=max_supply)
            .text(t.text("command-expedition-food-supply")),
    );
    if ui
        .button(t.text("march-use-recommendation"))
        .on_hover_text(t.text_args(
            "march-use-recommendation-hint",
            &args([("months", EXPEDITION_SIEGE_RESERVE_MONTHS.to_string())]),
        ))
        .clicked()
    {
        ui_state.expedition_food_supply = recommended_supply.min(max_supply);
    }
    let supported_months = ui_state.expedition_food_supply / monthly_supply.max(1);
    ui.label(t.text_args(
        "command-expedition-supply-estimate",
        &args([
            ("monthly", monthly_supply.to_string()),
            ("months", supported_months.to_string()),
            ("recommended", recommended_supply.to_string()),
            ("reserve", EXPEDITION_SIEGE_RESERVE_MONTHS.to_string()),
        ]),
    ));
    let supply = expedition_supply_forecast(
        departing_troops,
        march.travel_months,
        ui_state.expedition_food_supply,
    );
    if !supply.can_reach_target {
        ui.colored_label(war_warning(), t.text("march-food-insufficient"));
    }
}

fn expedition_reserve_controls(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    game: &GameState,
    city: &City,
    commander_id: &OfficerId,
    march: &MarchForecast,
    t: &Translator,
) {
    let Some(reserve) = city_defense_reserve(game, &city.id) else {
        return;
    };
    let assignments = expedition_assignments_from_ui(ui_state, commander_id);
    let mut reduced = assignments.clone();
    reserve.limit_expedition(city.troops, &mut reduced);
    ui.label(t.text_args(
        "expedition-defense-reserve",
        &args([
            ("enemy", reserve.enemy_troops.to_string()),
            ("reinforcements", reserve.timely_reinforcements.to_string()),
            ("garrison", reserve.recommended_garrison.to_string()),
        ]),
    ));
    if reserve.queued_timely_reinforcements > 0 {
        ui.label(t.text_args(
            "expedition-defense-queued-aid",
            &args([("troops", reserve.queued_timely_reinforcements.to_string())]),
        ));
    }
    if reduced[0].troops == 0 {
        ui.colored_label(war_warning(), t.text("expedition-defense-no-spare"));
        return;
    }
    if assignments == reduced {
        return;
    }
    reduced.retain(|assignment| assignment.troops > 0);
    for line in
        expedition_reserve_comparison(game, city, commander_id, march, &assignments, &reduced, t)
    {
        ui.label(line);
    }
    if ui
        .button(t.text("expedition-use-defense-reserve"))
        .clicked()
    {
        let troops_for = |id: Option<&OfficerId>| {
            reduced
                .iter()
                .find(|assignment| Some(&assignment.officer_id) == id)
                .map_or(0, |assignment| assignment.troops)
        };
        ui_state.expedition_main_troops = reduced[0].troops;
        ui_state.expedition_deputy_one_troops = troops_for(ui_state.expedition_deputy_one.as_ref());
        ui_state.expedition_deputy_two_troops = troops_for(ui_state.expedition_deputy_two.as_ref());
    }
}

fn expedition_reserve_comparison(
    game: &GameState,
    city: &City,
    commander_id: &OfficerId,
    march: &MarchForecast,
    current: &[ExpeditionAssignment],
    reduced: &[ExpeditionAssignment],
    t: &Translator,
) -> Vec<String> {
    let Some(target_id) = march.city_ids.last() else {
        return Vec::new();
    };
    [
        ("expedition-defense-current", current),
        ("expedition-defense-reduced", reduced),
    ]
    .into_iter()
    .flat_map(|(label, assignments)| {
        let troops = expedition_assignment_pool(assignments);
        let garrison = city.troops.total().saturating_sub(troops.total());
        let food = expedition_supply_forecast(troops, march.travel_months, 0).recommended_food;
        let command = Command {
            issuer_faction_id: city.faction_id.clone(),
            city_id: city.id.clone(),
            officer_id: Some(commander_id.clone()),
            kind: CommandKind::Expedition {
                target_city_id: target_id.clone(),
                assignments: assignments.to_vec(),
                food_supply: food,
            },
        };
        let summary = t.text_args(
            "expedition-defense-comparison",
            &args([
                ("plan", t.text(label)),
                ("departing", troops.total().to_string()),
                ("garrison", garrison.to_string()),
                ("food", food.to_string()),
            ]),
        );
        let siege = expedition_siege_forecast(game, &command).map(|forecast| {
            t.text_args(
                "march-siege-forecast",
                &args([
                    ("attacker", forecast.attacker_loss.to_string()),
                    ("defender", forecast.defender_loss.to_string()),
                    ("remaining", forecast.defender_remaining.to_string()),
                ]),
            )
        });
        std::iter::once(summary).chain(siege)
    })
    .collect()
}

struct ExpeditionAssignmentControls<'a> {
    available: TroopPool,
    kind: &'a mut TroopKind,
    troops: &'a mut u32,
    required: bool,
}

fn expedition_assignment_controls(
    ui: &mut egui::Ui,
    label: &str,
    officer: &Officer,
    assignment: ExpeditionAssignmentControls<'_>,
    t: &Translator,
) {
    let ExpeditionAssignmentControls {
        available,
        kind,
        troops,
        required,
    } = assignment;
    let capacity = command_capacity_for_officer(officer);
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{label}: {}", officer.name));
            ui.colored_label(
                war_text_muted(),
                t.text_args(
                    "expedition-capacity",
                    &args([("capacity", capacity.to_string())]),
                ),
            );
        });
        egui::ComboBox::from_id_salt(("expedition_kind", label, &officer.id))
            .selected_text(troop_kind_label(t, *kind))
            .show_ui(ui, |ui| {
                for troop_kind in TroopKind::ALL {
                    ui.selectable_value(kind, troop_kind, troop_kind_label(t, troop_kind));
                }
            });
        let max_troops = available.get(*kind).min(capacity);
        if max_troops == 0 {
            *troops = 0;
            ui.colored_label(war_text_muted(), t.text("expedition-kind-no-troops"));
            return;
        }
        let min_troops = u32::from(required);
        *troops = (*troops).clamp(min_troops, max_troops);
        ui.add(
            egui::Slider::new(troops, min_troops..=max_troops).text(t.text_args(
                "expedition-kind-troops",
                &args([("kind", troop_kind_label(t, *kind))]),
            )),
        );
    });
}

fn normalize_deputy_selection(
    selected: &mut Option<OfficerId>,
    available_officers: &[Officer],
    excluded: &[Option<&str>],
) {
    let Some(selected_id) = selected.as_deref() else {
        return;
    };
    let valid = available_officers.iter().any(|officer| {
        officer.id == selected_id
            && !excluded
                .iter()
                .flatten()
                .any(|excluded_id| *excluded_id == officer.id)
    });
    if !valid {
        *selected = None;
    }
}

fn officer_option_combo(
    ui: &mut egui::Ui,
    label: &str,
    id_salt: &'static str,
    selected: &mut Option<OfficerId>,
    available_officers: &[Officer],
    excluded: &[Option<&str>],
    t: &Translator,
) {
    let selected_text = selected
        .as_deref()
        .and_then(|id| available_officers.iter().find(|officer| officer.id == id))
        .map(|officer| officer.name.clone())
        .unwrap_or_else(|| t.text("common-none-selected"));
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(t.text_args(
            "officer-option-selected",
            &args([("label", label.to_string()), ("selected", selected_text)]),
        ))
        .show_ui(ui, |ui| {
            ui.selectable_value(selected, None, t.text("common-none-selected"));
            for officer in available_officers {
                if excluded
                    .iter()
                    .flatten()
                    .any(|excluded_id| *excluded_id == officer.id)
                {
                    continue;
                }
                ui.selectable_value(
                    selected,
                    Some(officer.id.clone()),
                    officer_command_label(officer),
                );
            }
        });
}

fn reachable_target_cities(game: &GameState, city: &City, own: bool) -> Vec<City> {
    let mut targets: Vec<_> = game
        .cities
        .values()
        .filter(|target| {
            let ownership_matches = if own {
                target.faction_id == city.faction_id
            } else {
                target.faction_id != city.faction_id
            };
            target.id != city.id
                && ownership_matches
                && route_distance_li_for_faction(game, &city.faction_id, &city.id, &target.id, !own)
                    .is_some()
        })
        .cloned()
        .collect();
    targets.sort_by(|a, b| a.name.cmp(&b.name));
    targets
}

fn selectable_expedition_targets(game: &GameState, city: &City) -> Vec<City> {
    let mut targets = reachable_target_cities(game, city, false);
    targets.sort_by_cached_key(|target| {
        expedition_target_block(game, &city.faction_id, target).is_some()
    });
    targets
}

fn expedition_target_label(
    label: String,
    game: &GameState,
    source: &City,
    target: &City,
    t: &Translator,
) -> String {
    let reason = match expedition_target_block(game, &source.faction_id, target) {
        Some(ExpeditionTargetBlock::OtherFactionSiege) => "command-expedition-target-other-siege",
        Some(ExpeditionTargetBlock::Truce) => "command-expedition-target-truce",
        None => return label,
    };
    t.text_args(
        "command-expedition-target-blocked",
        &args([("target", label), ("reason", t.text(reason))]),
    )
}

fn ensure_selected_target(selected: &mut Option<CityId>, targets: &[City]) -> Option<CityId> {
    if targets.is_empty() {
        *selected = None;
        return None;
    }
    let needs_reset = selected
        .as_ref()
        .is_none_or(|city_id| !targets.iter().any(|target| target.id == *city_id));
    if needs_reset {
        *selected = Some(targets[0].id.clone());
    }
    selected.clone()
}

fn target_travel_label(
    game: &GameState,
    from_city_id: &str,
    target_city_id: &str,
    t: &Translator,
) -> String {
    t.text_args(
        "target-travel-label",
        &args([
            ("city", city_name(game, target_city_id)),
            (
                "travel",
                travel_summary(game, from_city_id, target_city_id, t),
            ),
        ]),
    )
}

fn travel_summary_line(
    game: &GameState,
    from_city_id: &str,
    target_city_id: &str,
    t: &Translator,
) -> String {
    t.text_args(
        "travel-summary-line",
        &args([(
            "travel",
            travel_summary(game, from_city_id, target_city_id, t),
        )]),
    )
}

fn travel_summary(
    game: &GameState,
    from_city_id: &str,
    target_city_id: &str,
    t: &Translator,
) -> String {
    match selected_march_forecast(game, from_city_id, target_city_id) {
        Some(forecast) => t.text_args(
            "travel-summary",
            &args([
                ("distance", forecast.distance_li.to_string()),
                ("months", forecast.travel_months.to_string()),
            ]),
        ),
        _ => t.text("travel-unknown"),
    }
}

fn selected_march_forecast(game: &GameState, from: &str, target: &str) -> Option<MarchForecast> {
    let source = game.cities.get(from)?;
    let hostile = game.cities.get(target)?.faction_id != source.faction_id;
    march_forecast_for_faction(game, &source.faction_id, from, target, hostile)
}

fn march_preview_lines(game: &GameState, from: &str, target: &str, t: &Translator) -> Vec<String> {
    let Some(forecast) = selected_march_forecast(game, from, target) else {
        return vec![t.text("travel-unknown")];
    };
    let source_faction = game.cities.get(from).map(|city| city.faction_id.as_str());
    let route = forecast
        .city_ids
        .iter()
        .map(|id| {
            let name = city_name(game, id);
            match game.cities.get(id) {
                Some(city)
                    if id != from
                        && id != target
                        && Some(city.faction_id.as_str()) != source_faction =>
                {
                    t.text_args(
                        "march-passage-city",
                        &args([
                            ("city", name),
                            ("faction", faction_name(game, &city.faction_id)),
                        ]),
                    )
                }
                _ => name,
            }
        })
        .collect::<Vec<_>>()
        .join(" → ");
    vec![
        travel_summary_line(game, from, target, t),
        t.text_args("march-route", &args([("route", route)])),
        t.text_args(
            "march-arrival",
            &args([
                ("year", forecast.arrival_year.to_string()),
                ("month", forecast.arrival_month.to_string()),
                ("turn", forecast.arrival_turn.to_string()),
            ]),
        ),
        t.text("march-preview-hint"),
    ]
}

fn supply_preview_lines(game: &GameState, command: &Command, t: &Translator) -> Vec<String> {
    let CommandKind::Expedition {
        target_city_id,
        assignments,
        food_supply,
    } = &command.kind
    else {
        return Vec::new();
    };
    let Some(march) = selected_march_forecast(game, &command.city_id, target_city_id) else {
        return Vec::new();
    };
    let supply = expedition_supply_forecast(
        expedition_assignment_pool(assignments),
        march.travel_months,
        *food_supply,
    );
    let mut lines = vec![t.text_args(
        "march-food-preview",
        &args([
            ("required", supply.food_to_arrive.to_string()),
            ("remaining", supply.food_after_arrival.to_string()),
        ]),
    )];
    if !supply.can_reach_target {
        lines.push(t.text("march-food-insufficient"));
    } else if let Some(forecast) = expedition_siege_forecast(game, command) {
        if forecast.defender_loss == 0 && forecast.defender_remaining == 0 {
            lines.push(t.text("march-siege-undefended"));
        } else {
            lines.push(t.text_args(
                "march-siege-forecast",
                &args([
                    ("attacker", forecast.attacker_loss.to_string()),
                    ("defender", forecast.defender_loss.to_string()),
                    ("remaining", forecast.defender_remaining.to_string()),
                ]),
            ));
        }
    }
    if let Some(warning) = competing_expedition_warning(
        game,
        &command.issuer_faction_id,
        target_city_id,
        march.arrival_turn,
        t,
    ) {
        lines.push(warning);
    }
    lines
}

pub(super) fn competing_expedition_warning(
    game: &GameState,
    faction_id: &str,
    target_city_id: &str,
    arrival_turn: u32,
    t: &Translator,
) -> Option<String> {
    let rival =
        competing_expedition_before_arrival(game, faction_id, target_city_id, arrival_turn)?;
    let (year, month) = campaign_date_at_turn(game, rival.arrival_turn)?;
    let faction = game
        .factions
        .get(&rival.issuer_faction_id)
        .map(|faction| faction.name.clone())
        .unwrap_or_else(|| t.text("unknown-faction"));
    Some(t.text_args(
        "march-competing-expedition",
        &args([
            ("faction", faction),
            ("year", year.to_string()),
            ("month", month.to_string()),
        ]),
    ))
}

fn build_candidate_command(
    ui_state: &GameUiState,
    game: &GameState,
    city: &City,
    selected_officer_id: Option<&OfficerId>,
) -> Option<Command> {
    let officer_id = if ui_state.selected_command_action == CommandAction::RecallExpedition {
        ui_state.selected_recall_commander.clone()?
    } else {
        selected_officer_id?.clone()
    };
    let kind = match ui_state.selected_command_action {
        CommandAction::RecallExpedition => CommandKind::RecallExpedition,
        CommandAction::ResupplyExpedition => CommandKind::ResupplyExpedition {
            target_commander_id: ui_state.selected_resupply_target.clone()?,
            food: ui_state.resupply_food,
        },
        CommandAction::Sortie => CommandKind::Sortie {
            target_commander_id: ui_state.selected_sortie_target.clone()?,
            kind: ui_state.sortie_kind,
            amount: ui_state.sortie_amount,
        },
        CommandAction::Develop => CommandKind::Develop {
            focus: ui_state.selected_focus.clone(),
        },
        CommandAction::UpgradeCityCore => CommandKind::UpgradeCityCore,
        CommandAction::BuildFacility => CommandKind::BuildFacility {
            kind: ui_state.selected_facility_kind,
        },
        CommandAction::DemolishFacility => CommandKind::DemolishFacility {
            kind: ui_state.selected_facility_kind,
        },
        CommandAction::Recruit => CommandKind::Recruit {
            kind: ui_state.selected_recruit_kind,
            amount: ui_state.recruit_amount,
        },
        CommandAction::RecruitOfficer => return None,
        CommandAction::Train => CommandKind::Train,
        CommandAction::SellGrain => CommandKind::SellGrain {
            lots: ui_state.grain_sale_lots,
        },
        CommandAction::Study => CommandKind::Study {
            focus: ui_state.selected_study_focus,
        },
        CommandAction::Items => CommandKind::Provision {
            item: ui_state.selected_item,
            action: ui_state.selected_item_action,
        },
        CommandAction::Equipment => CommandKind::Outfit {
            equipment: if ui_state.selected_equipment_action == EquipmentAction::Unequip {
                game.officers
                    .get(&officer_id)?
                    .equipment
                    .unwrap_or(ui_state.selected_equipment)
            } else {
                ui_state.selected_equipment
            },
            action: ui_state.selected_equipment_action,
        },
        CommandAction::AppointGovernor => CommandKind::AppointGovernor {
            target_officer_id: officer_id.clone(),
        },
        CommandAction::Transfer => CommandKind::Transfer {
            target_city_id: ui_state.selected_transfer_target.clone()?,
            troops: ui_state.transfer_troops,
            officer_ids: ui_state.transfer_officer_ids.iter().cloned().collect(),
            resources: ui_state.transfer_resources.clone(),
            stock: ui_state.transfer_stock.clone(),
        },
        CommandAction::Expedition => CommandKind::Expedition {
            target_city_id: ui_state.selected_expedition_target.clone()?,
            assignments: expedition_assignments_from_ui(ui_state, &officer_id),
            food_supply: ui_state.expedition_food_supply,
        },
    };
    Some(Command {
        issuer_faction_id: game.player_faction_id.clone(),
        city_id: city.id.clone(),
        officer_id: Some(officer_id),
        kind,
    })
}

fn expedition_assignments_from_ui(
    ui_state: &GameUiState,
    commander_id: &OfficerId,
) -> Vec<ExpeditionAssignment> {
    let mut assignments = vec![ExpeditionAssignment::commander(
        commander_id.clone(),
        ui_state.expedition_main_kind,
        ui_state.expedition_main_troops,
    )];
    if let Some(officer_id) = &ui_state.expedition_deputy_one
        && ui_state.expedition_deputy_one_troops > 0
    {
        assignments.push(ExpeditionAssignment::deputy(
            officer_id.clone(),
            ui_state.expedition_deputy_one_kind,
            ui_state.expedition_deputy_one_troops,
        ));
    }
    if let Some(officer_id) = &ui_state.expedition_deputy_two
        && ui_state.expedition_deputy_two_troops > 0
    {
        assignments.push(ExpeditionAssignment::deputy(
            officer_id.clone(),
            ui_state.expedition_deputy_two_kind,
            ui_state.expedition_deputy_two_troops,
        ));
    }
    assignments
}

fn preview_command(game: &GameState, command: &Command) -> Result<(), String> {
    let mut preview = game.clone();
    queue_player_command(&mut preview, command.clone()).map_err(|error| error.to_string())
}

fn submit_candidate_command(ui_state: &mut GameUiState, command: Command, t: &Translator) {
    let Some(game) = &mut ui_state.game else {
        ui_state.message = t.text("message-game-not-started");
        return;
    };
    let city_name = city_name(game, &command.city_id);
    match queue_player_command(game, command) {
        Ok(()) => {
            ui_state.message =
                t.text_args("message-command-submitted", &args([("city", city_name)]))
        }
        Err(error) => ui_state.message = error.to_string(),
    }
}

fn preview_officer_recruitment(
    game: &GameState,
    source_city_id: &str,
    recruiter_officer_id: &str,
    target_officer_id: &str,
) -> Result<(), String> {
    let mut preview = game.clone();
    start_officer_recruitment(
        &mut preview,
        &game.player_faction_id,
        source_city_id,
        recruiter_officer_id,
        target_officer_id,
    )
    .map(|_| ())
    .map_err(|error| error.to_string())
}

fn submit_officer_recruitment(
    ui_state: &mut GameUiState,
    source_city_id: &str,
    recruiter_officer_id: &str,
    target_officer_id: &str,
    t: &Translator,
) {
    let Some(game) = &mut ui_state.game else {
        ui_state.message = t.text("message-game-not-started");
        return;
    };
    match start_officer_recruitment(
        game,
        &game.player_faction_id.clone(),
        source_city_id,
        recruiter_officer_id,
        target_officer_id,
    ) {
        Ok(task) => {
            ui_state.message = t.text_args(
                "message-recruitment-started",
                &args([
                    ("recruiter", officer_name(game, &task.recruiter_officer_id)),
                    ("target", officer_name(game, &task.target_officer_id)),
                ]),
            );
        }
        Err(error) => ui_state.message = error.to_string(),
    }
}

fn cancel_recruitment_task(ui_state: &mut GameUiState, task_id: &str, t: &Translator) {
    let Some(game) = &mut ui_state.game else {
        ui_state.message = t.text("message-game-not-started");
        return;
    };
    match cancel_officer_recruitment(game, task_id) {
        Ok(task) => {
            ui_state.message = t.text_args(
                "message-recruitment-cancelled",
                &args([("target", officer_name(game, &task.target_officer_id))]),
            );
        }
        Err(error) => ui_state.message = error.to_string(),
    }
}

fn active_recruitment_for_source<'a>(
    game: &'a GameState,
    city_id: &str,
) -> Option<&'a OfficerRecruitmentTask> {
    game.officer_recruitments
        .iter()
        .find(|task| task.source_city_id == city_id)
}

fn command_preview_lines(
    game: &GameState,
    city: &City,
    officer: Option<&Officer>,
    command: &Command,
    t: &Translator,
) -> Vec<String> {
    let officer = if command.kind == CommandKind::RecallExpedition {
        command
            .officer_id
            .as_ref()
            .and_then(|id| game.officers.get(id))
    } else {
        officer
    };
    let mut lines = vec![
        t.text_args("preview-city", &args([("city", city.name.clone())])),
        t.text_args(
            "preview-officer",
            &args([(
                "officer",
                officer
                    .map(|officer| officer.name.clone())
                    .unwrap_or_else(|| t.text("common-none-selected")),
            )]),
        ),
        t.text_args(
            "preview-command",
            &args([("command", command_title(command, t))]),
        ),
    ];
    match &command.kind {
        CommandKind::RecallExpedition => lines.push(t.text("recall-resolution-hint")),
        CommandKind::ResupplyExpedition {
            target_commander_id,
            ..
        } => {
            lines.push(t.text_args(
                "resupply-preview-target",
                &args([("officer", officer_name(game, target_commander_id))]),
            ));
            if let Ok(forecast) = expedition_resupply_forecast(game, command) {
                lines.push(t.text_args(
                    "resupply-preview-food",
                    &args([
                        ("before", forecast.food_before.to_string()),
                        ("after", forecast.food_after.to_string()),
                        ("monthly", forecast.monthly_food.to_string()),
                    ]),
                ));
                if forecast.food_after < forecast.monthly_food {
                    lines.push(t.text("resupply-preview-insufficient"));
                }
            }
            lines.push(t.text("resupply-resolution-hint"));
        }
        CommandKind::SellGrain { lots } => lines.push(t.text_args(
            "grain-sale-preview",
            &args([
                (
                    "food",
                    (i32::from(*lots) * GRAIN_SALE_FOOD_PER_LOT).to_string(),
                ),
                (
                    "gold",
                    (i32::from(*lots) * GRAIN_SALE_GOLD_PER_LOT).to_string(),
                ),
            ]),
        )),
        CommandKind::Sortie {
            target_commander_id,
            ..
        } => {
            lines.push(t.text_args(
                "sortie-preview-target",
                &args([("officer", officer_name(game, target_commander_id))]),
            ));
            if let Ok(forecast) = sortie_forecast(game, command) {
                lines.push(t.text_args(
                    "sortie-preview-losses",
                    &args([
                        ("own", forecast.sortie_losses.total().to_string()),
                        ("own_wounded", forecast.sortie_wounded.total().to_string()),
                        ("enemy", forecast.enemy_losses.total().to_string()),
                        ("enemy_wounded", forecast.enemy_wounded.total().to_string()),
                    ]),
                ));
                lines.push(t.text_args(
                    "sortie-preview-remaining",
                    &args([
                        ("garrison", forecast.garrison_remaining.to_string()),
                        ("enemy", forecast.enemy_remaining.to_string()),
                        ("food", forecast.food_cost.to_string()),
                    ]),
                ));
            }
            lines.push(t.text("sortie-resolution-hint"));
        }
        CommandKind::Develop { focus } => {
            lines.push(t.text_args(
                "preview-develop-target",
                &args([("focus", development_focus_label(t, focus))]),
            ));
            lines.push(t.text_args(
                "resource-cost-gold-only",
                &args([("gold", "80".to_string())]),
            ));
        }
        CommandKind::UpgradeCityCore => {
            if city.level < CITY_MAX_LEVEL {
                let cost = city_core_upgrade_cost(city.level + 1);
                lines.push(t.text_args(
                    "preview-upgrade-target",
                    &args([("level", (city.level + 1).to_string())]),
                ));
                lines.push(resource_cost_line("resource-cost", cost, t));
            }
        }
        CommandKind::BuildFacility { kind } => match facility_build_preview(city, *kind) {
            Ok((target_level, cost, action)) => {
                lines.push(t.text_args(
                    "preview-facility-target",
                    &args([
                        ("action", t.text(action)),
                        ("facility", facility_kind_label(t, *kind)),
                        ("level", target_level.to_string()),
                    ]),
                ));
                lines.push(resource_cost_line("resource-cost", cost, t));
            }
            Err(message) => lines.push(t.text(message)),
        },
        CommandKind::DemolishFacility { kind } => {
            match facility_demolition_preview(game, &city.id, *kind) {
                Ok(preview) => lines.extend(demolition_preview_lines(preview, t)),
                Err(error) => lines.push(error.to_string()),
            }
        }
        CommandKind::Recruit { kind, amount } => {
            lines.push(t.text_args(
                "preview-troop-kind",
                &args([("kind", troop_kind_label(t, *kind))]),
            ));
            lines.push(t.text_args(
                "preview-troops-add",
                &args([("amount", amount.to_string())]),
            ));
            lines.push(resource_cost_line(
                "resource-cost",
                recruit_cost_for_faction_kind(game, &command.issuer_faction_id, *kind, *amount),
                t,
            ));
            lines.push(t.text_args(
                "preview-population-cost",
                &args([("population", (amount * 2).to_string())]),
            ));
        }
        CommandKind::Train => {
            lines.push(t.text_args(
                "resource-cost-gold-only",
                &args([("gold", "40".to_string())]),
            ));
            lines.push(t.text("preview-train-effect"));
        }
        CommandKind::Study { focus } => {
            lines.push(t.text_args(
                "resource-cost-gold-only",
                &args([("gold", OFFICER_STUDY_GOLD.to_string())]),
            ));
            if let Some(officer) = officer
                && let Ok(forecast) = officer_study_forecast(officer, *focus)
            {
                lines.push(t.text_args(
                    "study-preview",
                    &args([
                        ("focus", focus.label().to_string()),
                        ("before", forecast.unassisted_before.to_string()),
                        ("after", forecast.unassisted_after.to_string()),
                        ("effective_before", forecast.effective_before.to_string()),
                        ("effective_after", forecast.effective_after.to_string()),
                    ]),
                ));
            }
        }
        CommandKind::Provision { item, action } => {
            lines.push(t.text_args(
                "item-price-stock",
                &args([
                    ("gold", item.price().to_string()),
                    ("count", game.item_count(&city.id, *item).to_string()),
                    ("limit", ITEM_STACK_LIMIT.to_string()),
                ]),
            ));
            match action {
                ItemAction::Use => lines.push(item_effect_text(t, *item)),
                ItemAction::Purchase => lines.push(t.text("item-purchase-preview")),
                ItemAction::Sell => lines.push(stock_sale_preview(t, item.sale_price(), "份")),
            }
        }
        CommandKind::Outfit { equipment, action } => {
            lines.push(outfit_label(t, *equipment, *action));
            if *action == EquipmentAction::Sell {
                lines.push(stock_sale_preview(t, equipment.sale_price(), "件"));
                lines.push(t.text("equipment-sale-hint"));
            } else if *action == EquipmentAction::Purchase {
                lines.push(t.text_args(
                    "resource-cost-gold-only",
                    &args([("gold", equipment.price().to_string())]),
                ));
                lines.push(t.text("equipment-purchase-preview"));
            } else {
                let effect = equipment_effect_text(t, *equipment);
                lines.push(if *action == EquipmentAction::Unequip {
                    t.text_args("equipment-remove-preview", &args([("effect", effect)]))
                } else {
                    effect
                });
                lines.push(t.text("equipment-change-preview"));
            }
        }
        CommandKind::AppointGovernor { target_officer_id } => {
            lines.push(t.text_args(
                "preview-appoint-target",
                &args([("officer", officer_name(game, target_officer_id))]),
            ));
        }
        CommandKind::Transfer {
            target_city_id,
            troops,
            officer_ids,
            resources,
            stock,
        } => {
            lines.push(t.text_args(
                "preview-target",
                &args([("target", city_name(game, target_city_id))]),
            ));
            lines.extend(march_preview_lines(
                game,
                &command.city_id,
                target_city_id,
                t,
            ));
            lines.push(t.text_args(
                "preview-departing-troops",
                &args([("troops", troop_pool_summary(*troops, t))]),
            ));
            append_garrison_preview(&mut lines, game, city, *troops, t);
            if let Some(target) = game.cities.get(target_city_id) {
                let draft_arrival = if troops.is_empty() || target.faction_id != city.faction_id {
                    None
                } else {
                    selected_march_forecast(game, &city.id, target_city_id)
                        .map(|march| march.arrival_turn)
                };
                append_city_defense_preview(&mut lines, game, target, draft_arrival, t);
            }
            lines.push(t.text_args(
                "transfer-resource-summary",
                &args([
                    ("gold", resources.gold.to_string()),
                    ("food", resources.food.to_string()),
                    ("materials", resources.materials.to_string()),
                ]),
            ));
            lines.push(
                t.text_args(
                    "transfer-officer-count",
                    &args([(
                        "count",
                        (officer_ids
                            .iter()
                            .filter(|id| Some(*id) != command.officer_id.as_ref())
                            .count()
                            + 1)
                        .to_string(),
                    )]),
                ),
            );
            lines.push(t.text("transfer-arrival-hint"));
            if !stock.is_empty() {
                lines.push(t.text_args(
                    "transfer-stock-summary",
                    &args([("goods", stock.summary())]),
                ));
                lines.push(t.text("transfer-stock-hint"));
                if let Some(goods) = transfer_stock_room_shortage(game, target_city_id, stock) {
                    lines.push(
                        t.text_args("transfer-stock-room-warning", &args([("goods", goods)])),
                    );
                }
            }
        }
        CommandKind::Expedition {
            target_city_id,
            assignments,
            food_supply,
        } => {
            let target = game.cities.get(target_city_id);
            lines.push(t.text_args(
                "preview-target",
                &args([("target", city_name(game, target_city_id))]),
            ));
            if let Some(target) = target {
                lines.push(t.text_args(
                    "preview-enemy",
                    &args([("faction", faction_name(game, &target.faction_id))]),
                ));
            }
            lines.extend(march_preview_lines(
                game,
                &command.city_id,
                target_city_id,
                t,
            ));
            let departing = expedition_assignment_pool(assignments);
            lines.push(t.text_args(
                "preview-departing-troops",
                &args([("troops", troop_pool_summary(departing, t))]),
            ));
            append_garrison_preview(&mut lines, game, city, departing, t);
            let monthly_supply = expedition_monthly_supply_for_troops(departing);
            lines.push(t.text_args(
                "preview-expedition-supply",
                &args([
                    ("supply", food_supply.to_string()),
                    ("monthly", monthly_supply.to_string()),
                    ("months", (food_supply / monthly_supply.max(1)).to_string()),
                ]),
            ));
            lines.extend(supply_preview_lines(game, command, t));
            for assignment in assignments {
                lines.push(t.text_args(
                    "preview-assignment",
                    &args([
                        ("officer", officer_name(game, &assignment.officer_id)),
                        ("kind", troop_kind_label(t, assignment.troop_kind)),
                        ("troops", assignment.troops.to_string()),
                    ]),
                ));
            }
        }
    }
    lines
}

fn append_garrison_preview(
    lines: &mut Vec<String>,
    game: &GameState,
    city: &City,
    departing: TroopPool,
    t: &Translator,
) {
    if let Some(remaining) = city.troops.checked_sub_pool(departing) {
        lines.push(t.text_args(
            "preview-remaining-garrison",
            &args([("troops", troop_pool_summary(remaining, t))]),
        ));
        append_city_defense_preview(lines, game, city, None, t);
    }
}

fn append_city_defense_preview(
    lines: &mut Vec<String>,
    game: &GameState,
    city: &City,
    draft_arrival: Option<u32>,
    t: &Translator,
) {
    let forecast = city_defense_forecast(game, city);
    if forecast.besieging.armies > 0 {
        lines.push(t.text_args(
            "preview-active-siege",
            &args([
                ("city", city.name.clone()),
                ("count", forecast.besieging.armies.to_string()),
                ("troops", forecast.besieging.troops.to_string()),
            ]),
        ));
    }
    if let Some(turn) = forecast.next_enemy_turn
        && let Some((year, month)) = campaign_date_at_turn(game, turn)
    {
        lines.push(t.text_args(
            "preview-incoming-armies",
            &args([
                ("city", city.name.clone()),
                ("count", forecast.incoming.armies.to_string()),
                ("troops", forecast.incoming.troops.to_string()),
                ("year", year.to_string()),
                ("month", month.to_string()),
            ]),
        ));
    }
    if let Some(contact) = forecast.first_contact_turn {
        for (key, force) in [
            (
                "preview-reinforcements-before",
                forecast.reinforcements_before_contact,
            ),
            (
                "preview-reinforcements-same-month",
                forecast.reinforcements_after_contact_that_month,
            ),
            (
                "preview-reinforcements-later",
                forecast.reinforcements_in_later_months,
            ),
        ] {
            if force.armies > 0 {
                lines.push(t.text_args(
                    key,
                    &args([
                        ("city", city.name.clone()),
                        ("count", force.armies.to_string()),
                        ("troops", force.troops.to_string()),
                    ]),
                ));
            }
        }
        if let Some(arrival) = draft_arrival {
            // New transfers are appended to the existing movement queue.
            let key = match arrival.cmp(&contact) {
                std::cmp::Ordering::Less => "preview-transfer-before-contact",
                std::cmp::Ordering::Equal => "preview-transfer-after-contact-same-month",
                std::cmp::Ordering::Greater => "preview-transfer-after-contact",
            };
            lines.push(t.text_args(key, &args([("city", city.name.clone())])));
        }
        lines.push(t.text("preview-defense-forecast-hint"));
    } else if let Some(turn) = forecast.next_reinforcement_turn
        && let Some((year, month)) = campaign_date_at_turn(game, turn)
    {
        let force = forecast.reinforcements_before_contact;
        lines.push(t.text_args(
            "preview-reinforcements-in-transit",
            &args([
                ("city", city.name.clone()),
                ("count", force.armies.to_string()),
                ("troops", force.troops.to_string()),
                ("year", year.to_string()),
                ("month", month.to_string()),
            ]),
        ));
    }
}

fn resource_cost_line(key: &str, cost: ResourceCost, t: &Translator) -> String {
    t.text_args(
        key,
        &args([
            ("gold", cost.gold.to_string()),
            ("food", cost.food.to_string()),
            ("materials", cost.materials.to_string()),
        ]),
    )
}

fn troop_pool_summary(troops: TroopPool, t: &Translator) -> String {
    t.text_args(
        "troop-pool-total",
        &args([
            ("total", troops.total().to_string()),
            ("infantry", troops.infantry.to_string()),
            ("cavalry", troops.cavalry.to_string()),
            ("archers", troops.archers.to_string()),
        ]),
    )
}

fn wild_recruitment_candidates(game: &GameState) -> Vec<Officer> {
    let tasked_targets = game
        .officer_recruitments
        .iter()
        .map(|task| task.target_officer_id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let mut officers = game
        .officers
        .values()
        .filter(|officer| {
            officer.status == OfficerStatus::Wild
                && officer.faction_id == WILD_FACTION_ID
                && officer.is_adult_at(game.year)
                && officer.city_id.is_some()
                && !tasked_targets.contains(officer.id.as_str())
        })
        .cloned()
        .collect::<Vec<_>>();
    officers.sort_by(|a, b| {
        a.city_id
            .cmp(&b.city_id)
            .then_with(|| b.effective_stats().charm.cmp(&a.effective_stats().charm))
            .then_with(|| a.name.cmp(&b.name))
    });
    officers
}

fn ensure_selected_recruitment_target(
    ui_state: &mut GameUiState,
    candidates: &[Officer],
) -> Option<OfficerId> {
    if candidates.is_empty() {
        ui_state.selected_recruitment_target = None;
        return None;
    }
    let selected = ui_state
        .selected_recruitment_target
        .get_or_insert_with(|| candidates[0].id.clone());
    if !candidates.iter().any(|officer| officer.id == *selected) {
        *selected = candidates[0].id.clone();
    }
    Some(selected.clone())
}

fn wild_officer_label(game: &GameState, officer: &Officer, t: &Translator) -> String {
    t.text_args(
        "wild-officer-label",
        &args([
            ("officer", officer.name.clone()),
            ("city", officer_city_name(game, officer, t)),
            (
                "leadership",
                officer.effective_stats().leadership.to_string(),
            ),
            ("politics", officer.effective_stats().politics.to_string()),
            ("charm", officer.effective_stats().charm.to_string()),
        ]),
    )
}

fn officer_city_name(game: &GameState, officer: &Officer, t: &Translator) -> String {
    officer
        .city_id
        .as_deref()
        .map(|city_id| city_name(game, city_id))
        .unwrap_or_else(|| t.text("officer-city-unassigned"))
}

fn recruitment_task_line(
    game: &GameState,
    task: &OfficerRecruitmentTask,
    t: &Translator,
) -> String {
    t.text_args(
        "recruitment-task-line",
        &args([
            ("recruiter", officer_name(game, &task.recruiter_officer_id)),
            ("target", officer_name(game, &task.target_officer_id)),
            ("progress", task.progress.to_string()),
            ("months", task.attempt_months.to_string()),
        ]),
    )
}

fn expedition_assignment_pool(assignments: &[ExpeditionAssignment]) -> TroopPool {
    let mut troops = TroopPool::default();
    for assignment in assignments {
        troops.add(assignment.troop_kind, assignment.troops);
    }
    troops
}

pub(super) fn command_summary(game: &GameState, command: &Command, t: &Translator) -> String {
    let mut summary = t.text_args(
        "command-summary",
        &args([
            ("city", city_name(game, &command.city_id)),
            (
                "officer",
                command
                    .officer_id
                    .as_deref()
                    .map(|officer_id| officer_name(game, officer_id))
                    .unwrap_or_else(|| t.text("common-none-selected")),
            ),
            ("command", command_title(command, t)),
        ]),
    );
    match &command.kind {
        CommandKind::Transfer { target_city_id, .. }
        | CommandKind::Expedition { target_city_id, .. } => {
            summary = t.text_args(
                "command-summary-with-travel",
                &args([
                    ("summary", summary),
                    ("target", city_name(game, target_city_id)),
                    (
                        "travel",
                        travel_summary(game, &command.city_id, target_city_id, t),
                    ),
                ]),
            );
        }
        CommandKind::ResupplyExpedition {
            target_commander_id,
            ..
        } => {
            summary.push_str(" · ");
            summary.push_str(&t.text_args(
                "resupply-preview-target",
                &args([("officer", officer_name(game, target_commander_id))]),
            ));
        }
        _ => {}
    }
    summary
}

pub(super) fn command_title(command: &Command, t: &Translator) -> String {
    match &command.kind {
        CommandKind::RecallExpedition => t.text("command-recall"),
        CommandKind::ResupplyExpedition { food, .. } => t.text_args(
            "command-title-resupply-expedition",
            &args([("food", food.to_string())]),
        ),
        CommandKind::SellGrain { lots } => t.text_args(
            "command-title-sell-grain",
            &args([("lots", lots.to_string())]),
        ),
        CommandKind::Sortie { kind, amount, .. } => t.text_args(
            "command-title-sortie",
            &args([
                ("kind", troop_kind_label(t, *kind)),
                ("amount", amount.to_string()),
            ]),
        ),
        CommandKind::Develop { focus } => t.text_args(
            "command-title-develop",
            &args([("focus", development_focus_label(t, focus))]),
        ),
        CommandKind::UpgradeCityCore => t.text("command-upgrade-core"),
        CommandKind::BuildFacility { kind } => t.text_args(
            "command-title-build-facility",
            &args([("facility", facility_kind_label(t, *kind))]),
        ),
        CommandKind::DemolishFacility { kind } => t.text_args(
            "command-title-demolish-facility",
            &args([("facility", facility_kind_label(t, *kind))]),
        ),
        CommandKind::Recruit { kind, amount } => t.text_args(
            "command-title-recruit",
            &args([
                ("kind", troop_kind_label(t, *kind)),
                ("amount", amount.to_string()),
            ]),
        ),
        CommandKind::Train => t.text("command-train"),
        CommandKind::Study { focus } => format!("{}{}", t.text("command-study"), focus.label()),
        CommandKind::Provision { item, action } => provision_label(t, *item, *action),
        CommandKind::Outfit { equipment, action } => outfit_label(t, *equipment, *action),
        CommandKind::AppointGovernor { .. } => t.text("command-appoint-governor"),
        CommandKind::Transfer { .. } => super::labels::transfer_command_label(t, command),
        CommandKind::Expedition { assignments, .. } => {
            let total: u32 = assignments.iter().map(|assignment| assignment.troops).sum();
            t.text_args(
                "command-title-expedition",
                &args([("troops", total.to_string())]),
            )
        }
    }
}

fn city_name(game: &GameState, city_id: &str) -> String {
    game.cities
        .get(city_id)
        .map(|city| city.name.clone())
        .unwrap_or_else(|| city_id.to_string())
}

fn faction_name(game: &GameState, faction_id: &str) -> String {
    game.factions
        .get(faction_id)
        .map(|faction| faction.name.clone())
        .unwrap_or_else(|| faction_id.to_string())
}

fn officer_name(game: &GameState, officer_id: &str) -> String {
    game.officers
        .get(officer_id)
        .map(|officer| officer.name.clone())
        .unwrap_or_else(|| officer_id.to_string())
}

fn officer_roster_list(
    ui: &mut egui::Ui,
    game: &GameState,
    city: &City,
    max_height: f32,
    t: &Translator,
) {
    let officers = game.officers_in_city(&city.id);
    if officers.is_empty() {
        ui.label(t.text("officer-none"));
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt(("city_officer_roster", &city.id))
        .max_height(max_height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for officer in officers {
                officer_row(ui, officer, t);
            }
        });
}

fn facility_build_preview(
    city: &City,
    kind: FacilityKind,
) -> Result<(u8, ResourceCost, &'static str), &'static str> {
    if let Some(facility) = city.facility(kind) {
        if facility.level >= FACILITY_MAX_LEVEL {
            return Err("facility-error-max-level");
        }
        let target_level = facility.level + 1;
        if target_level > city.level {
            return Err("facility-error-level-exceeds-core");
        }
        return Ok((
            target_level,
            facility_upgrade_cost(kind, target_level),
            "facility-action-upgrade",
        ));
    }
    if city.facilities.len() >= city.facility_slots() {
        return Err("facility-error-slots-full");
    }
    Ok((1, facility_upgrade_cost(kind, 1), "facility-action-build"))
}

pub(super) fn officer_row(ui: &mut egui::Ui, officer: &Officer, t: &Translator) {
    let title = format!(
        "{} 统{} 武{} 智{} 政{} 魅{}",
        officer.name,
        officer.effective_stats().leadership,
        officer.effective_stats().strength,
        officer.effective_stats().intelligence,
        officer.effective_stats().politics,
        officer.effective_stats().charm
    );
    ui.collapsing(title, |ui| {
        ui.label(t.text_args(
            "officer-loyalty",
            &args([("loyalty", officer.loyalty.to_string())]),
        ));
        if let Some(profile) = &officer.profile {
            let courtesy = profile
                .courtesy_name
                .clone()
                .unwrap_or_else(|| t.text("none"));
            let native_place = profile
                .native_place
                .clone()
                .unwrap_or_else(|| t.text("unknown"));
            let birth = profile
                .birth_year
                .map(|year| year.to_string())
                .unwrap_or_else(|| t.text("unknown"));
            let death = profile
                .death_year
                .map(|year| year.to_string())
                .unwrap_or_else(|| t.text("unknown"));
            ui.label(t.text_args(
                "officer-profile-line",
                &args([
                    ("gender", officer_gender_label(t, &profile.gender)),
                    ("courtesy", courtesy),
                    ("native_place", native_place),
                ]),
            ));
            ui.label(t.text_args(
                "officer-life-confidence-line",
                &args([
                    ("birth", birth),
                    ("death", death),
                    ("confidence", confidence_label(t, &profile.confidence)),
                ]),
            ));
            if !profile.tags.is_empty() {
                ui.label(t.text_args("officer-tags", &args([("tags", profile.tags.join(", "))])));
            }
            if !profile.biography.is_empty() {
                ui.separator();
                ui.label(t.text("officer-biography"));
                egui::ScrollArea::vertical()
                    .id_salt(format!("officer_bio_{}", profile.id))
                    .max_height(96.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.label(&profile.biography);
                    });
            }
            if !profile.relationships.is_empty() {
                ui.separator();
                ui.label(t.text("officer-relationships"));
                for relationship in &profile.relationships {
                    let notes = if relationship.notes.is_empty() {
                        String::new()
                    } else {
                        format!(" - {}", relationship.notes)
                    };
                    ui.label(format!(
                        "{}: {}{}",
                        officer_relationship_label(t, &relationship.kind),
                        relationship.target_name,
                        notes
                    ));
                }
            }
            if !profile.notes.is_empty() {
                ui.label(&profile.notes);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn test_game() -> GameState {
        SqliteHistoricalCatalog::in_memory_from_seed()
            .unwrap()
            .build_game("ad200", "liu_bei")
            .unwrap()
    }

    fn test_command(city_id: &str, officer_id: &str, kind: CommandKind) -> Command {
        Command {
            issuer_faction_id: "liu_bei".to_string(),
            city_id: city_id.to_string(),
            officer_id: Some(officer_id.to_string()),
            kind,
        }
    }

    #[test]
    fn resupply_uses_the_selected_local_officer_and_names_the_recipient() {
        let game = test_game();
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        let ui_state = GameUiState {
            selected_command_action: CommandAction::ResupplyExpedition,
            selected_resupply_target: Some("guan_yu".to_string()),
            resupply_food: 120,
            ..Default::default()
        };
        let city = &game.cities["pingyuan"];
        let officer = "liu_bei".to_string();
        let command = build_candidate_command(&ui_state, &game, city, Some(&officer)).unwrap();

        assert_eq!(
            command,
            test_command(
                "pingyuan",
                "liu_bei",
                CommandKind::ResupplyExpedition {
                    target_commander_id: "guan_yu".to_string(),
                    food: 120,
                },
            ),
        );
        let summary = command_summary(&game, &command, &t);
        assert!(summary.contains("补给围城部队 120 粮"));
        assert!(summary.contains("受援主将 关羽"));
    }

    #[test]
    fn sale_previews_show_real_return_and_no_purchase_or_outfit_effects() {
        let game = test_game();
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        for (kind, gold, unit) in [
            (
                CommandKind::Provision {
                    item: ItemKind::Medicine,
                    action: ItemAction::Sell,
                },
                ItemKind::Medicine.sale_price(),
                "份",
            ),
            (
                CommandKind::Outfit {
                    equipment: EquipmentKind::FineSword,
                    action: EquipmentAction::Sell,
                },
                EquipmentKind::FineSword.sale_price(),
                "件",
            ),
        ] {
            let command = test_command("pingyuan", "liu_bei", kind);
            let lines = command_preview_lines(
                &game,
                &game.cities["pingyuan"],
                game.officers.get("liu_bei"),
                &command,
                &t,
            );
            assert!(
                lines
                    .iter()
                    .any(|line| line == &stock_sale_preview(&t, gold, unit))
            );
            assert!(!lines.contains(&t.text("item-purchase-preview")));
            assert!(!lines.contains(&t.text("equipment-purchase-preview")));
            assert!(!lines.contains(&t.text("equipment-change-preview")));
            assert!(
                lines
                    .iter()
                    .all(|line| !line.contains("stock-sale-preview") && !line.contains('$'))
            );
        }
    }

    #[test]
    fn stock_transport_preview_shows_goods_and_waiting_condition_in_chinese() {
        let mut game = test_game();
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        game.city_items
            .entry("xiapi".into())
            .or_default()
            .insert(ItemKind::Medicine, 9);
        let stock = StockCargo {
            items: BTreeMap::from([(ItemKind::Medicine, 2)]),
            equipment: BTreeMap::from([(EquipmentKind::FineSword, 1)]),
        };
        let command = test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Transfer {
                target_city_id: "xiapi".into(),
                troops: TroopPool::default(),
                officer_ids: vec![],
                resources: ResourceBundle::default(),
                stock,
            },
        );
        let lines = command_preview_lines(
            &game,
            &game.cities["pingyuan"],
            game.officers.get("liu_bei"),
            &command,
            &t,
        )
        .join("\n");
        assert!(lines.contains("伤药2份"));
        assert!(lines.contains("精制佩剑1件"));
        assert!(lines.contains("府库货物等待交付"));
        assert!(lines.contains("不自动使用或装备"));
        assert!(!lines.contains("transfer-stock-"));
        assert!(!lines.contains('$'));
    }

    #[test]
    fn governor_departure_preview_covers_deputies_and_personnel_only_transfers() {
        let mut game = test_game();
        let city = game.cities.get_mut("pingyuan").unwrap();
        city.governor_id = Some("guan_yu".into());
        game.officers.get_mut("guan_yu").unwrap().equipment = Some(EquipmentKind::DefensePlans);
        let city = &game.cities["pingyuan"];
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        let transfer = test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Transfer {
                target_city_id: "xiapi".into(),
                troops: TroopPool::default(),
                officer_ids: vec!["guan_yu".into()],
                resources: ResourceBundle::default(),
                stock: StockCargo::default(),
            },
        );
        let commander = ExpeditionAssignment::commander("liu_bei".into(), TroopKind::Infantry, 100);
        let mut expedition = test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Expedition {
                target_city_id: "xuchang".into(),
                assignments: vec![
                    commander.clone(),
                    ExpeditionAssignment::deputy("guan_yu".into(), TroopKind::Infantry, 100),
                ],
                food_supply: 100,
            },
        );
        let warnings = governor_departure_lines(&game, city, &transfer, &t);
        assert_eq!(
            warnings,
            governor_departure_lines(&game, city, &expedition, &t)
        );
        assert!(warnings[0].contains("关羽") && warnings[0].contains("空缺"));
        assert!(warnings[1].contains("守城图册") && warnings[1].contains("12%"));
        if let CommandKind::Expedition { assignments, .. } = &mut expedition.kind {
            *assignments = vec![commander];
        }
        assert!(governor_departure_lines(&game, city, &expedition, &t).is_empty());
    }

    #[test]
    fn troop_transfer_preview_shows_retained_garrison_and_threats_at_both_ends() {
        let mut game = test_game();
        game.cities.get_mut("pingyuan").unwrap().troops = TroopPool::new(2400, 80, 90);
        for (target, siege) in [("pingyuan", None), ("xiapi", Some(game.turn))] {
            game.army_movements.push(ArmyMovement {
                kind: ArmyMovementKind::Expedition,
                issuer_faction_id: "cao_cao".into(),
                source_city_id: "xuchang".into(),
                target_city_id: target.into(),
                commander_id: "xiahou_dun".into(),
                officer_ids: vec![],
                troops: TroopPool::new(1000, 0, 0),
                cargo: ResourceBundle::default(),
                stock: StockCargo::default(),
                stock_delivery_waiting: false,
                food_supply: 100,
                wounded_troops: TroopPool::default(),
                assignments: vec![],
                siege_started_turn: siege,
                training: 70,
                distance_li: 350,
                departure_turn: game.turn.saturating_sub(1),
                arrival_turn: game.turn,
            });
        }
        let command = test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Transfer {
                target_city_id: "xiapi".into(),
                troops: TroopPool::new(1500, 0, 0),
                officer_ids: vec![],
                resources: ResourceBundle::default(),
                stock: StockCargo::default(),
            },
        );
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        let lines = command_preview_lines(&game, &game.cities["pingyuan"], None, &command, &t);
        assert!(
            lines
                .iter()
                .any(|line| line.contains("留守兵力") && line.contains("900"))
        );
        assert!(lines.iter().any(|line| line.contains("平原")
            && line.contains("敌军正在接近")
            && line.contains("1000")));
        assert!(
            lines.iter().any(|line| line.contains("下邳")
                && line.contains("围攻")
                && line.contains("1000"))
        );
    }

    #[test]
    fn defense_preview_matches_settlement_order_for_same_month_reinforcements() {
        let mut game = test_game();
        game.diplomacy.clear();
        game.turn = 10;
        game.cities.get_mut("pingyuan").unwrap().troops = TroopPool::new(5_000, 0, 0);
        let enemy = ArmyMovement {
            kind: ArmyMovementKind::Expedition,
            issuer_faction_id: "cao_cao".into(),
            source_city_id: "xuchang".into(),
            target_city_id: "pingyuan".into(),
            commander_id: "xiahou_dun".into(),
            officer_ids: vec!["xiahou_dun".into()],
            troops: TroopPool::new(1_000, 0, 0),
            cargo: ResourceBundle::default(),
            stock: StockCargo::default(),
            stock_delivery_waiting: false,
            food_supply: 100,
            wounded_troops: TroopPool::default(),
            assignments: vec![],
            siege_started_turn: None,
            training: 70,
            distance_li: 350,
            departure_turn: 9,
            arrival_turn: 10,
        };
        let relief = ArmyMovement {
            kind: ArmyMovementKind::Transfer,
            issuer_faction_id: "liu_bei".into(),
            source_city_id: "xiapi".into(),
            commander_id: "zhang_fei".into(),
            officer_ids: vec!["zhang_fei".into()],
            troops: TroopPool::new(0, 650, 0),
            ..enemy.clone()
        };
        let late = ArmyMovement {
            kind: ArmyMovementKind::Retreat,
            arrival_turn: 11,
            troops: TroopPool::new(0, 0, 230),
            ..relief.clone()
        };
        let awaiting_delivery = ArmyMovement {
            stock_delivery_waiting: true,
            troops: TroopPool::default(),
            ..relief.clone()
        };
        game.army_movements = vec![relief, enemy, late, awaiting_delivery];
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        for relief_first in [true, false] {
            if !relief_first {
                game.army_movements.swap(0, 1);
            }
            let mut lines = Vec::new();
            append_city_defense_preview(
                &mut lines,
                &game,
                &game.cities["pingyuan"],
                Some(game.turn),
                &t,
            );
            assert!(lines.iter().any(|line| {
                line.contains("650")
                    && line.contains(if relief_first {
                        "最早交战前入城"
                    } else {
                        "最早交战后入城"
                    })
            }));
            assert!(
                lines
                    .iter()
                    .any(|line| line.contains("230") && line.contains("后续月份"))
            );
            assert!(
                lines
                    .iter()
                    .any(|line| line.contains("本次调动") && line.contains("之后结算"))
            );

            let mut settled = game.clone();
            let report = resolve_command_batch(&mut settled, Vec::new());
            let transfer = report
                .entries
                .iter()
                .position(|entry| entry.message.contains("调动队抵达 平原"))
                .unwrap();
            let battle = report
                .entries
                .iter()
                .position(|entry| entry.message.contains("围攻 平原："))
                .unwrap();
            assert_eq!(transfer < battle, relief_first);
        }

        game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(game.turn);
        let forecast = city_defense_forecast(&game, &game.cities["pingyuan"]);
        assert_eq!(forecast.first_contact_turn, None);
        assert_eq!(forecast.reinforcements_before_contact.troops, 880);
        assert_eq!(forecast.reinforcements_before_contact.armies, 2);
    }

    #[test]
    fn pending_command_for_city_finds_only_matching_city() {
        let mut game = test_game();
        game.pending_commands.push(test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Agriculture,
            },
        ));

        let pending = pending_command_for_city(&game, "pingyuan");
        assert!(pending.is_some());
        assert!(pending_command_for_city(&game, "xiapi").is_none());
    }

    fn march_test_game() -> GameState {
        let mut game = test_game();
        game.year = 200;
        game.month = 11;
        game.turn = 10;
        game.diplomacy.clear();
        for (id, faction, x) in [
            ("pingyuan", "liu_bei", 0.0),
            ("xiapi", "cao_cao", 200.0),
            ("xuchang", "liu_bei", 400.0),
        ] {
            let city = game.cities.get_mut(id).unwrap();
            city.faction_id = faction.into();
            city.position = MapPosition { x, y: 0.0 };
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
        game.relation_mut("liu_bei", "cao_cao")
            .passage_rights
            .insert("liu_bei".into(), 30);
        game
    }

    #[test]
    fn transfer_targets_exclude_the_source_and_replace_a_stale_self_selection() {
        let game = march_test_game();
        let source = &game.cities["pingyuan"];
        let targets = reachable_target_cities(&game, source, true);
        assert_eq!(
            targets
                .iter()
                .map(|city| city.id.as_str())
                .collect::<Vec<_>>(),
            ["xuchang"]
        );
        let mut selected = Some(source.id.clone());
        assert_eq!(
            ensure_selected_target(&mut selected, &targets).as_deref(),
            Some("xuchang")
        );
        assert!(reachable_target_cities(&game, &game.cities["xiapi"], true).is_empty());
        assert_eq!(ensure_selected_target(&mut selected, &[]), None);
    }

    #[test]
    fn expedition_target_defaults_to_an_unblocked_city_and_keeps_manual_selection() {
        let mut game = march_test_game();
        game.cities.get_mut("xiapi").unwrap().name = "一城".into();
        let second_target = game.cities.get_mut("xuchang").unwrap();
        second_target.name = "二城".into();
        second_target.faction_id = "sun_quan".into();
        let turn = game.turn;
        game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(turn);

        let source = &game.cities["pingyuan"];
        assert_eq!(reachable_target_cities(&game, source, false)[0].id, "xiapi");
        let targets = selectable_expedition_targets(&game, source);
        let mut selected = None;
        assert_eq!(
            ensure_selected_target(&mut selected, &targets).as_deref(),
            Some("xuchang")
        );
        selected = Some("xiapi".into());
        assert_eq!(
            ensure_selected_target(&mut selected, &targets).as_deref(),
            Some("xiapi")
        );
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        assert!(
            expedition_target_label("一城".into(), &game, source, &game.cities["xiapi"], &t,)
                .contains("停战中")
        );
    }

    #[test]
    fn march_preview_translates_passage_cities_and_end_of_month_arrival() {
        let game = march_test_game();
        for language in super::super::i18n::UiLanguage::available() {
            let t = Translator::new(*language);
            let lines = march_preview_lines(&game, "pingyuan", "xuchang", &t);
            assert!(lines[0].contains("1600"));
            assert!(
                lines[1].contains("平原") && lines[1].contains("许昌") && lines[1].contains("下邳")
            );
            assert!(lines[1].contains(&faction_name(&game, "cao_cao")));
            assert!(lines[2].contains("201") && lines[2].contains("13"));
            assert!(lines.iter().all(|line| !line.contains("march-")));
            assert_ne!(lines[3], t.text("travel-unknown"));
        }
    }

    #[test]
    fn expedition_preview_warns_when_multi_city_march_cannot_be_supplied() {
        let mut game = march_test_game();
        game.cities.get_mut("xuchang").unwrap().faction_id = "sun_quan".into();
        let command = test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Expedition {
                target_city_id: "xuchang".into(),
                assignments: vec![ExpeditionAssignment::commander(
                    "liu_bei".into(),
                    TroopKind::Infantry,
                    3000,
                )],
                food_supply: 17,
            },
        );
        for language in super::super::i18n::UiLanguage::available() {
            let t = Translator::new(*language);
            let lines = supply_preview_lines(&game, &command, &t);
            assert!(lines[0].contains("18"));
            assert_eq!(lines[1], t.text("march-food-insufficient"));
            assert!(lines.iter().all(|line| !line.contains("march-")));
        }
    }

    #[test]
    fn study_preview_separates_learned_and_equipment_capped_values() {
        let mut game = test_game();
        let officer = game.officers.get_mut("liu_bei").unwrap();
        officer.stats.intelligence = 92;
        officer.equipment = Some(EquipmentKind::StrategyNotes);
        let command = test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Study {
                focus: StudyFocus::Intelligence,
            },
        );
        let t = Translator::new(super::super::i18n::UiLanguage::SimplifiedChinese);
        let lines = command_preview_lines(
            &game,
            &game.cities["pingyuan"],
            game.officers.get("liu_bei"),
            &command,
            &t,
        );
        assert!(lines.iter().any(|line| line.contains("120")));
        assert!(
            lines
                .iter()
                .any(|line| line.contains("92 → 93") && line.contains("100 → 100"))
        );
        assert_eq!(command_title(&command, &t), "武将研修智力");
        assert!(DIPLOMACY_ACTIONS.contains(&CommandAction::Study));
    }

    #[test]
    fn preview_command_uses_pending_command_reservations() {
        let mut game = test_game();
        game.pending_commands.push(test_command(
            "pingyuan",
            "liu_bei",
            CommandKind::Develop {
                focus: DevelopmentFocus::Agriculture,
            },
        ));
        let command = test_command("pingyuan", "guan_yu", CommandKind::Train);

        let result = preview_command(&game, &command);

        assert!(result.unwrap_err().contains("平原 本月已经有命令"));
    }

    #[test]
    fn demolition_preview_resolves_chinese_with_all_monthly_changes() {
        let game = test_game();
        let preview =
            facility_demolition_preview(&game, "pingyuan", FacilityKind::Barracks).unwrap();
        for language in super::super::i18n::UiLanguage::available() {
            let t = Translator::new(*language);
            let lines = demolition_preview_lines(preview, &t);
            assert_eq!(lines.len(), 4);
            assert!(lines[0].contains(&preview.recovered_materials.to_string()));
            assert!(
                lines
                    .iter()
                    .all(|line| !line.contains("demolition-") && !line.contains("{$"))
            );
        }
    }
}
