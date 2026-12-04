use bevy_egui::egui;

use crate::game::{CityId, GameStatus};

use super::super::actions::{clear_pending_commands, open_city, withdraw_pending_command};
use super::super::city_panel::command_summary;
use super::super::i18n::Translator;
use super::super::state::{CityPanelTab, GameUiState};
use super::super::style::{modal_title_bar, war_panel_frame, war_text_muted};

enum OrdersAction {
    Close,
    OpenCity(CityId),
    Withdraw(CityId),
    Clear,
}

pub(super) fn pending_orders_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.pending_orders_open {
        return;
    }
    let Some(game) = ui_state
        .game
        .as_ref()
        .filter(|game| game.status == GameStatus::Running)
    else {
        ui_state.pending_orders_open = false;
        return;
    };

    let width = (screen.width() - 48.0).clamp(280.0, 720.0);
    let list_height = (screen.height() - 160.0).clamp(140.0, 520.0);
    let has_orders = game.player_pending_commands().next().is_some();
    let mut action = None;
    let modal = egui::Modal::new(egui::Id::new("hud_pending_orders"))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                if modal_title_bar(ui, t, &t.text("pending-orders-title")) {
                    action = Some(OrdersAction::Close);
                }
                ui.separator();

                if !ui_state.message.is_empty() {
                    ui.label(&ui_state.message);
                }
                if !has_orders {
                    ui.colored_label(war_text_muted(), t.text("pending-orders-empty"));
                    return;
                }
                egui::ScrollArea::vertical()
                    .id_salt("pending_orders_list")
                    .max_height(list_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for command in game.player_pending_commands() {
                            ui.push_id(&command.city_id, |ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.button(t.text("pending-orders-withdraw")).clicked() {
                                            action = Some(OrdersAction::Withdraw(
                                                command.city_id.clone(),
                                            ));
                                        }
                                        if ui.button(t.text("pending-orders-open-city")).clicked() {
                                            action = Some(OrdersAction::OpenCity(
                                                command.city_id.clone(),
                                            ));
                                        }
                                        ui.with_layout(
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.add(
                                                    egui::Label::new(command_summary(
                                                        game, command, t,
                                                    ))
                                                    .wrap(),
                                                );
                                            },
                                        );
                                    },
                                );
                            });
                            ui.separator();
                        }
                    });
                if ui.button(t.text("hud-clear-commands")).clicked() {
                    action = Some(OrdersAction::Clear);
                }
            });
        });

    match action {
        Some(OrdersAction::OpenCity(city_id)) => {
            ui_state.pending_orders_open = false;
            ui_state.city_list_open = false;
            ui_state.selected_city_tab = CityPanelTab::Overview;
            open_city(ui_state, city_id);
        }
        Some(OrdersAction::Withdraw(city_id)) => withdraw_pending_command(ui_state, &city_id, t),
        Some(OrdersAction::Clear) => clear_pending_commands(ui_state),
        Some(OrdersAction::Close) => ui_state.pending_orders_open = false,
        None if modal.backdrop_response.clicked() => ui_state.pending_orders_open = false,
        None => {}
    }
}
