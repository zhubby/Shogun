use crate::game::GameStatus;
use bevy_egui::egui;

use super::super::actions::request_return_main_menu;
use super::super::i18n::{Translator, args};
use super::super::state::GameUiState;
use super::super::style::{
    modal_content_width, modal_title_bar, war_danger, war_panel_frame, war_success, war_text_muted,
};

pub(super) fn campaign_result_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.campaign_result_open {
        return;
    }
    let Some(game) = &ui_state.game else {
        return;
    };
    let (heading, reason, color) = match &game.status {
        GameStatus::Running => return,
        GameStatus::Victory { reason } => ("campaign-result-victory", reason, war_success()),
        GameStatus::Defeat { reason } => ("campaign-result-defeat", reason, war_danger()),
    };
    let faction = game
        .factions
        .get(&game.player_faction_id)
        .map(|faction| faction.name.clone())
        .unwrap_or_else(|| t.text("unknown-faction"));
    let date = t.text_args(
        "hud-date-turn",
        &args([
            ("year", game.year.to_string()),
            ("month", game.month.to_string()),
            ("turn", game.turn.to_string()),
        ]),
    );
    let cities = t.text_args(
        "campaign-result-cities",
        &args([
            (
                "owned",
                game.cities_for_faction(&game.player_faction_id)
                    .len()
                    .to_string(),
            ),
            ("total", game.cities.len().to_string()),
        ]),
    );
    let scenario = game.scenario_title();
    let has_reports = !game.reports.is_empty();
    let mut return_to_menu = false;

    egui::Modal::new(egui::Id::new("hud_campaign_result"))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(modal_content_width(screen, 480.0));
                if modal_title_bar(ui, t, &t.text("campaign-result-title")) {
                    ui_state.campaign_result_open = false;
                }
                ui.separator();
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(t.text(heading))
                        .size(26.0)
                        .strong()
                        .color(color),
                );
                ui.label(reason);
                ui.add_space(8.0);
                ui.colored_label(war_text_muted(), format!("{scenario} · {faction}"));
                ui.colored_label(war_text_muted(), date);
                ui.label(cities);
                ui.add_space(10.0);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.button(t.text("campaign-result-map")).clicked() {
                        ui_state.campaign_result_open = false;
                        ui_state.reports_open = false;
                    }
                    if ui
                        .add_enabled(
                            has_reports,
                            egui::Button::new(t.text("turn-summary-open-report")),
                        )
                        .clicked()
                    {
                        ui_state.campaign_result_open = false;
                        ui_state.report_archive = Some(Default::default());
                    }
                    if ui.button(t.text("hud-save")).clicked() {
                        ui_state.campaign_result_open = false;
                        ui_state.save_panel_open = true;
                    }
                    if ui.button(t.text("hud-main-menu")).clicked() {
                        ui_state.campaign_result_open = false;
                        return_to_menu = true;
                    }
                });
            });
        });
    if return_to_menu {
        request_return_main_menu(ui_state);
    }
}
