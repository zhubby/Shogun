use crate::game::*;
use bevy_egui::egui;

use super::super::actions::{
    confirm_return_main_menu, request_end_month, request_return_main_menu,
};
use super::super::i18n::{Translator, args};
use super::super::state::{CityListFilter, CityListOptions, GameUiState};
use super::super::style::{
    modal_content_width, modal_title_bar, primary_button, war_bar_frame, war_gold, war_panel_frame, war_success,
    war_text_muted,
};
use super::super::ui_art::{self, UiIcon};
use super::super::{HUD_MARGIN, HUD_TOP_OFFSET};
use super::events::{event_button_label, toggle_event_center};
pub(super) fn top_status_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    let width = (screen.width() - HUD_MARGIN * 2.0 - 28.0).max(320.0);
    let running = ui_state
        .game
        .as_ref()
        .is_some_and(|game| game.status == GameStatus::Running);
    let pending_count = ui_state
        .game
        .as_ref()
        .map_or(0, |game| game.player_pending_commands().count());
    let title = ui_state
        .game
        .as_ref()
        .map(GameState::scenario_title)
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| t.text("app-title"));
    let summary = ui_state.game.as_ref().map(|game| {
        let faction_name = game
            .factions
            .get(&game.player_faction_id)
            .map(|faction| faction.name.clone())
            .unwrap_or_else(|| t.text("unknown-faction"));
        let resources = FactionResourceSummary::from_game(game, &game.player_faction_id);
        let status = match &game.status {
            GameStatus::Running => None,
            GameStatus::Victory { reason } => Some((
                t.text_args("game-status-victory", &args([("reason", reason.clone())])),
                war_success(),
            )),
            GameStatus::Defeat { reason } => Some((
                t.text_args("game-status-defeat", &args([("reason", reason.clone())])),
                egui::Color32::from_rgb(200, 72, 52),
            )),
        };
        (
            game.year,
            game.month,
            game.turn,
            faction_name,
            resources,
            status,
        )
    });

    egui::Area::new(egui::Id::new("hud_top_status"))
        .order(egui::Order::Foreground)
        .anchor(
            egui::Align2::LEFT_TOP,
            egui::vec2(HUD_MARGIN, HUD_TOP_OFFSET),
        )
        .show(ctx, |ui| {
            war_bar_frame().show(ui, |ui| {
                ui.set_width(width);
                ui.horizontal_top(|ui| {
                    let identity_width = (width - 435.0).max(480.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(identity_width, 38.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(title)
                                    .size(23.0)
                                    .color(war_gold())
                                    .strong(),
                            );
                            ui.separator();
                            if let Some((year, month, turn, faction_name, resources, status)) = summary {
                                ui_art::icon(ui, UiIcon::Calendar, 19.0);
                                ui.colored_label(war_text_muted(), t.text_args(
                                    "hud-date-turn",
                                    &args([
                                        ("year", year.to_string()),
                                        ("month", month.to_string()),
                                        ("turn", turn.to_string()),
                                    ]),
                                ));
                                ui.colored_label(war_gold(), t.text_args("hud-player", &args([("faction", faction_name)])));
                                ui.separator();
                                resources.ui(ui, t);
                                if let Some((status, color)) = status {
                                    ui.colored_label(color, status);
                                }
                            }
                        });
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if running && ui
                            .add_enabled(!ui_state.blocks_end_month(), primary_button(t.text("hud-end-month")))
                            .clicked()
                        {
                            request_end_month(ui_state);
                        }
                        ui.separator();
                        if ui_art::button(ui, UiIcon::Home, t.text("hud-main-menu")).clicked() {
                            request_return_main_menu(ui_state);
                        }
                        if ui_art::toggle_button(
                            ui,
                            UiIcon::Save,
                            t.text("hud-save"),
                            ui_state.save_panel_open,
                        )
                        .clicked()
                        {
                            ui_state.save_panel_open = !ui_state.save_panel_open;
                        }
                        if running {
                            if ui_art::toggle_button(
                                ui,
                                UiIcon::Archive,
                                t.text_args(
                                    "hud-pending-orders",
                                    &args([("count", pending_count.to_string())]),
                                ),
                                ui_state.pending_orders_open,
                            )
                            .clicked()
                            {
                                ui_state.pending_orders_open = !ui_state.pending_orders_open;
                            }
                        } else if ui_state.game.is_some()
                            && ui_art::button(ui, UiIcon::Archive, t.text("campaign-result-title"))
                                .clicked()
                        {
                            ui_state.campaign_result_open = true;
                            ui_state.briefing_open = false;
                        }
                    });
                });
            });
        });
}

pub(super) fn bottom_map_actions_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
) {
    egui::Area::new(egui::Id::new("hud_bottom_map_actions"))
        .order(egui::Order::Foreground)
        .anchor(
            egui::Align2::RIGHT_BOTTOM,
            egui::vec2(-HUD_MARGIN, -HUD_MARGIN),
        )
        .show(ctx, |ui| {
            war_bar_frame().show(ui, |ui| {
                ui.set_max_width((ctx.content_rect().width() - 70.0).max(320.0));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.spacing_mut().button_padding = egui::vec2(7.0, 5.0);
                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Guide,
                        t.text("hud-guide"),
                        ui_state.briefing_open,
                    )
                    .clicked()
                    {
                        ui_state.briefing_open = !ui_state.briefing_open;
                    }
                    let frontline_selected =
                        ui_state.city_list_options.filter == CityListFilter::Frontline;
                    if ui_art::toggle_button(
                        ui,
                        UiIcon::City,
                        t.text("hud-cities"),
                        ui_state.city_list_open && !frontline_selected,
                    )
                    .clicked()
                    {
                        if frontline_selected {
                            ui_state.city_list_options = CityListOptions::default();
                            ui_state.city_list_open = true;
                        } else {
                            ui_state.city_list_open = !ui_state.city_list_open;
                        }
                    }
                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Shield,
                        t.text("hud-frontline"),
                        ui_state.city_list_open && frontline_selected,
                    )
                    .clicked()
                    {
                        ui_state.city_list_open = !ui_state.city_list_open || !frontline_selected;
                        if ui_state.city_list_open {
                            ui_state.city_list_options = CityListOptions {
                                filter: CityListFilter::Frontline,
                                ..Default::default()
                            };
                        }
                    }
                    ui.separator();

                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Faction,
                        t.text("hud-factions"),
                        ui_state.faction_overview_open,
                    )
                    .clicked()
                    {
                        ui_state.faction_overview_open = !ui_state.faction_overview_open;
                    }

                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Diplomacy,
                        t.text("hud-diplomacy"),
                        ui_state.diplomacy_open,
                    )
                    .clicked()
                    {
                        ui_state.diplomacy_open = !ui_state.diplomacy_open;
                    }
                    ui.separator();

                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Officer,
                        t.text("hud-officers"),
                        ui_state.officer_browser_open,
                    )
                    .clicked()
                    {
                        ui_state.officer_browser_open = !ui_state.officer_browser_open;
                    }

                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Retainers,
                        t.text("hud-retainers"),
                        ui_state.retainers_open,
                    )
                    .clicked()
                    {
                        ui_state.retainers_open = !ui_state.retainers_open;
                    }

                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Shrine,
                        t.text("hud-shrine"),
                        ui_state.shrine_open,
                    )
                    .clicked()
                    {
                        ui_state.shrine_open = !ui_state.shrine_open;
                    }
                    ui.separator();

                    if ui_art::toggle_button(
                        ui,
                        UiIcon::Technology,
                        t.text("hud-technology"),
                        ui_state.technology_open,
                    )
                    .clicked()
                    {
                        ui_state.technology_open = !ui_state.technology_open;
                    }

                    let event_label = event_button_label(ui_state, t);
                    if ui_art::toggle_button(ui, UiIcon::Event, event_label, ui_state.events_open)
                        .clicked()
                    {
                        toggle_event_center(ui_state, t);
                    }
                });
            });
        });
}

pub(super) fn return_main_menu_confirm_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.return_main_menu_confirm_open {
        return;
    }

    egui::Area::new(egui::Id::new("hud_return_main_menu_confirm_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(
                rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 150),
            );
            if response.clicked() {
                ui_state.return_main_menu_confirm_open = false;
            }
        });

    let width = modal_content_width(screen, 420.0);
    let button_size = egui::vec2(112.0, 34.0);
    egui::Area::new(egui::Id::new("hud_return_main_menu_confirm"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                if modal_title_bar(ui, t, &t.text("hud-main-menu-confirm-title")) {
                    ui_state.return_main_menu_confirm_open = false;
                }
                ui.separator();
                ui.set_max_width(width);
                ui.label(egui::RichText::new(t.text("hud-main-menu-confirm-heading")).strong());
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(t.text("hud-main-menu-confirm-message"))
                            .color(war_text_muted()),
                    )
                    .wrap(),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(button_size, egui::Button::new(t.text("common-confirm")))
                        .clicked()
                    {
                        confirm_return_main_menu(ui_state);
                    }
                    if ui
                        .add_sized(button_size, egui::Button::new(t.text("common-cancel")))
                        .clicked()
                    {
                        ui_state.return_main_menu_confirm_open = false;
                    }
                });
            });
        });
}

#[derive(Clone, Debug, Default)]
struct FactionResourceSummary {
    city_count: usize,
    gold: i64,
    food: i64,
    materials: i64,
    troops: u64,
    population: u64,
    wounded: u64,
}

impl FactionResourceSummary {
    fn from_game(game: &GameState, faction_id: &str) -> Self {
        let mut summary = Self::default();
        for city in game
            .cities
            .values()
            .filter(|city| city.faction_id == faction_id)
        {
            summary.city_count += 1;
            summary.gold += i64::from(city.gold);
            summary.food += i64::from(city.food);
            summary.materials += i64::from(city.materials);
            summary.troops += u64::from(city.troops.total());
            summary.population += u64::from(city.population);
            summary.wounded += u64::from(city.wounded_troops.total());
        }
        summary
    }

    fn ui(&self, ui: &mut egui::Ui, t: &Translator) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            self.resource_badge(
                ui,
                UiIcon::Gold,
                self.gold.to_string(),
                war_gold(),
                &t.text("resource-gold"),
            );
            self.resource_badge(
                ui,
                UiIcon::Food,
                self.food.to_string(),
                war_success(),
                &t.text("resource-food"),
            );
            self.resource_badge(
                ui,
                UiIcon::Materials,
                self.materials.to_string(),
                egui::Color32::from_rgb(176, 153, 116),
                &t.text("resource-materials"),
            );
            self.resource_badge(
                ui,
                UiIcon::Troops,
                self.troops.to_string(),
                egui::Color32::from_rgb(185, 128, 96),
                &t.text("resource-troops"),
            );
        })
        .response
        .on_hover_text(self.tooltip(t));
    }

    fn resource_badge(
        &self,
        ui: &mut egui::Ui,
        icon: UiIcon,
        value: String,
        color: egui::Color32,
        tooltip: &str,
    ) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui_art::icon(ui, icon, 22.0);
            ui.label(egui::RichText::new(value).color(color).monospace().strong());
        })
        .response
        .on_hover_text(tooltip);
    }

    fn tooltip(&self, t: &Translator) -> String {
        t.text_args(
            "hud-faction-resources-tooltip",
            &args([
                ("cities", self.city_count.to_string()),
                ("population", self.population.to_string()),
                ("wounded", self.wounded.to_string()),
            ]),
        )
    }
}
