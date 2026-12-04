use bevy_egui::egui;

use super::super::i18n::{Translator, args};
use super::super::state::GameUiState;
use super::super::style::{modal_title_bar, war_gold, war_panel_frame, war_text_muted};

pub(super) fn briefing_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.briefing_open {
        return;
    }
    let Some(game) = ui_state.game.as_ref() else {
        return;
    };
    let width = (screen.width() - 64.0).clamp(240.0, 800.0);
    let height = (screen.height() - 100.0).clamp(200.0, 650.0);
    let background = chinese_background(game, t);
    let mut close = false;
    egui::Modal::new(egui::Id::new("hud_campaign_briefing"))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                if modal_title_bar(ui, t, &t.text("guide-title")) {
                    close = true;
                }
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("campaign_guide_scroll")
                    .max_height(height - 100.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(game.scenario_full_name())
                                .size(21.0)
                                .color(war_gold()),
                        );
                        let faction = game.factions.get(&game.player_faction_id);
                        let ruler =
                            faction.and_then(|faction| game.officers.get(&faction.ruler_id));
                        ui.label(
                            t.text_args(
                                "guide-position",
                                &args([
                                    (
                                        "faction",
                                        faction
                                            .map(|faction| faction.name.clone())
                                            .unwrap_or_else(|| t.text("unknown-faction")),
                                    ),
                                    (
                                        "ruler",
                                        ruler
                                            .map(|officer| officer.name.clone())
                                            .unwrap_or_else(|| t.text("none")),
                                    ),
                                    (
                                        "owned",
                                        game.cities_for_faction(&game.player_faction_id)
                                            .len()
                                            .to_string(),
                                    ),
                                    ("total", game.cities.len().to_string()),
                                ]),
                            ),
                        );
                        ui.add_space(10.0);
                        ui.label(&background);
                        ui.add_space(6.0);
                        ui.colored_label(war_text_muted(), t.text("guide-history-note"));
                        ui.add_space(12.0);
                        section(ui, t, "guide-goal-title", "guide-goal");
                        ui.add_space(12.0);
                        section(ui, t, "guide-start-title", "guide-start");
                        ui.add_space(8.0);
                        for key in [
                            "guide-orders",
                            "guide-economy",
                            "guide-small-factions",
                            "guide-logistics",
                            "guide-equipment",
                            "guide-study",
                            "guide-war",
                            "guide-resupply",
                            "guide-retreat",
                            "guide-sortie",
                            "guide-events",
                            "guide-saves",
                        ] {
                            ui.label(t.text(key));
                            ui.add_space(6.0);
                        }
                    });
                ui.add_space(10.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 34.0],
                        egui::Button::new(t.text("guide-return")),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
        });
    if close {
        ui_state.briefing_open = false;
    }
}

fn section(ui: &mut egui::Ui, t: &Translator, title: &str, body: &str) {
    ui.label(
        egui::RichText::new(t.text(title))
            .strong()
            .color(war_gold()),
    );
    ui.label(t.text(body));
}

fn chinese_background(game: &crate::game::GameState, t: &Translator) -> String {
    if game.scenario_briefing.background_zh.trim().is_empty() {
        t.text("guide-background-fallback")
    } else {
        game.scenario_briefing.background_zh.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::i18n::UiLanguage;
    use crate::game::{HistoricalCatalog, SqliteHistoricalCatalog};

    #[test]
    fn guide_displays_the_scenario_background_or_the_default_text() {
        let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
        let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
        let translator = Translator::new(UiLanguage::SimplifiedChinese);
        assert_eq!(
            chinese_background(&game, &translator),
            game.scenario_briefing.background_zh
        );
        game.scenario_briefing.background_zh.clear();
        assert_eq!(
            chinese_background(&game, &translator),
            translator.text("guide-background-fallback")
        );
    }
}
