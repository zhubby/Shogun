use crate::game::*;
use bevy_egui::egui;
use std::collections::BTreeSet;

use super::super::actions::{load_manual_save, refresh_saves};
use super::super::i18n::{Translator, args};
use super::super::state::GameUiState;
use super::super::style::{
    collapse_icon_button, war_gold, war_panel_frame, war_text, war_text_muted, war_warning,
};
use super::super::{HUD_MARGIN, HUD_TOP_HEIGHT, HUD_TOP_OFFSET};

const DEFAULT_SAVE_SLOT_IDS: [&str; 5] = ["slot1", "slot2", "slot3", "slot4", "slot5"];

pub(super) fn save_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    _screen: egui::Rect,
) {
    if !ui_state.save_panel_open {
        return;
    }
    egui::Area::new(egui::Id::new("hud_save_panel"))
        .order(egui::Order::Foreground)
        .anchor(
            egui::Align2::RIGHT_TOP,
            egui::vec2(-HUD_MARGIN, HUD_TOP_OFFSET + HUD_TOP_HEIGHT + 14.0),
        )
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new(t.text("save-title")).color(war_gold()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if collapse_icon_button(ui, t, true).clicked() {
                            ui_state.save_panel_open = false;
                        }
                    });
                });
                save_controls(ui, ui_state, t);
            });
        });
}

pub(super) fn report_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    let width = (screen.width() * 0.34).clamp(240.0, 420.0);
    let latest = ui_state.game.as_ref().and_then(|game| game.reports.last());
    egui::Area::new(egui::Id::new("hud_report_panel"))
        .order(egui::Order::Foreground)
        .anchor(
            egui::Align2::LEFT_BOTTOM,
            egui::vec2(HUD_MARGIN, -HUD_MARGIN - 64.0),
        )
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new(t.text("report-title")).color(war_gold()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if collapse_icon_button(ui, t, ui_state.reports_open).clicked() {
                            ui_state.reports_open = !ui_state.reports_open;
                        }
                    });
                });
                if ui_state.reports_open {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if let Some(report) = latest {
                            ui.colored_label(war_text_muted(), report_date(report, t));
                            if ui.button(t.text("turn-summary-open-report")).clicked() {
                                ui_state.report_archive = Some(Default::default());
                            }
                        } else {
                            ui.colored_label(war_text_muted(), t.text("report-empty"));
                        }
                    });
                }
                if !ui_state.message.is_empty() {
                    ui.colored_label(war_gold(), &ui_state.message);
                }
            });
        });
}

pub(super) fn save_controls(ui: &mut egui::Ui, ui_state: &mut GameUiState, t: &Translator) {
    ui.colored_label(war_text_muted(), t.text("load-game-safety-hint"));
    ui.horizontal(|ui| {
        ui.label(t.text("save-slot"));
        let mut slot_ids: BTreeSet<_> = DEFAULT_SAVE_SLOT_IDS
            .into_iter()
            .map(str::to_string)
            .collect();
        slot_ids.extend(
            ui_state
                .save_slots
                .iter()
                .map(|entry| entry.slot_id.clone()),
        );
        slot_ids.insert(ui_state.save_slot_id.clone());
        egui::ComboBox::from_id_salt("save_slot_combo")
            .selected_text(save_slot_label(&ui_state.save_slot_id, t))
            .show_ui(ui, |ui| {
                for slot_id in slot_ids {
                    let label = save_slot_label(&slot_id, t);
                    ui.selectable_value(&mut ui_state.save_slot_id, slot_id, label);
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(t.text("save-name"));
        ui.text_edit_singleline(&mut ui_state.save_display_name);
    });
    ui.horizontal(|ui| {
        if ui.button(t.text("common-save")).clicked()
            && let Some(game) = &ui_state.game
        {
            match ui_state.save_manager.save_slot_with_report(
                &ui_state.save_slot_id,
                &ui_state.save_display_name,
                game,
            ) {
                Ok(saved) => {
                    refresh_saves(ui_state);
                    ui_state.message = t.text_args(
                        "message-save-saved",
                        &args([("name", saved.meta.display_name)]),
                    );
                    if let Some(error) = saved.directory_warning {
                        ui_state.message.push('\n');
                        ui_state.message.push_str(
                            &t.text_args("message-save-index-warning", &args([("error", error)])),
                        );
                    }
                }
                Err(error) => ui_state.message = error.to_string(),
            }
        }
        if ui.button(t.text("save-load-current-slot")).clicked() {
            let slot_id = ui_state.save_slot_id.clone();
            load_manual_save(ui_state, &slot_id, false, t);
        }
    });
    if let Some(entry) = ui_state
        .save_slots
        .iter()
        .find(|entry| entry.slot_id == ui_state.save_slot_id)
        .cloned()
    {
        super::super::menu::save_entry_status(ui, &entry, t);
        if entry.backup_meta.is_some() && ui.button(t.text("load-game-load-backup")).clicked() {
            load_manual_save(ui_state, &entry.slot_id, true, t);
        }
    }
    if !ui_state.message.is_empty() {
        ui.label(&ui_state.message);
    }
}

fn save_slot_label(slot_id: &str, t: &Translator) -> String {
    let Some(position) = DEFAULT_SAVE_SLOT_IDS.iter().position(|id| *id == slot_id) else {
        return slot_id.to_string();
    };
    t.text_args(
        "save-numbered-slot",
        &args([("number", (position + 1).to_string())]),
    )
}

pub(super) fn report_date(report: &TurnReport, t: &Translator) -> String {
    t.text_args(
        "report-turn-heading",
        &args([
            ("year", report.year.to_string()),
            ("month", report.month.to_string()),
            ("turn", report.turn.to_string()),
        ]),
    )
}

pub(super) fn report_entry_label(
    ui: &mut egui::Ui,
    entry: &ReportEntry,
    entities: &[ReportHighlightEntity],
) {
    let (prefix, color) = match entry.severity {
        ReportSeverity::Info => ("·", war_text()),
        ReportSeverity::Warning => ("!", war_warning()),
    };
    ui.label(highlighted_report_job(
        &format!("{prefix} {}", entry.message),
        entities,
        color,
    ));
}

fn highlighted_report_job(
    text: &str,
    entities: &[ReportHighlightEntity],
    base_color: egui::Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    for token in tokenize_report_message(text, entities) {
        let color = match token.kind {
            Some(ReportHighlightKind::Officer) => war_gold(),
            Some(ReportHighlightKind::City) => report_city_highlight(),
            None => base_color,
        };
        job.append(&token.text, 0.0, report_text_format(color));
    }
    job
}

fn report_text_format(color: egui::Color32) -> egui::TextFormat {
    egui::TextFormat {
        color,
        ..Default::default()
    }
}

fn report_city_highlight() -> egui::Color32 {
    egui::Color32::from_rgb(132, 184, 207)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::core::hud) struct ReportHighlightEntity {
    name: String,
    kind: ReportHighlightKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReportHighlightKind {
    Officer,
    City,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ReportHighlightToken {
    text: String,
    kind: Option<ReportHighlightKind>,
}

pub(in crate::core::hud) fn report_highlight_entities(
    game: &GameState,
) -> Vec<ReportHighlightEntity> {
    let mut seen = BTreeSet::new();
    let mut entities = Vec::new();
    for officer in game.officers.values() {
        if !officer.name.is_empty() && seen.insert(officer.name.clone()) {
            entities.push(ReportHighlightEntity {
                name: officer.name.clone(),
                kind: ReportHighlightKind::Officer,
            });
        }
    }
    for city in game.cities.values() {
        if !city.name.is_empty() && seen.insert(city.name.clone()) {
            entities.push(ReportHighlightEntity {
                name: city.name.clone(),
                kind: ReportHighlightKind::City,
            });
        }
    }
    entities
}

fn tokenize_report_message(
    message: &str,
    entities: &[ReportHighlightEntity],
) -> Vec<ReportHighlightToken> {
    if message.is_empty() {
        return Vec::new();
    }

    let mut ordered_entities: Vec<_> = entities.iter().collect();
    ordered_entities.sort_by(|a, b| {
        b.name
            .len()
            .cmp(&a.name.len())
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut tokens = Vec::new();
    let mut plain_start = 0;
    let mut index = 0;

    while index < message.len() {
        let rest = &message[index..];
        if let Some(entity) = ordered_entities
            .iter()
            .find(|entity| rest.starts_with(entity.name.as_str()))
        {
            if plain_start < index {
                tokens.push(ReportHighlightToken {
                    text: message[plain_start..index].to_string(),
                    kind: None,
                });
            }
            tokens.push(ReportHighlightToken {
                text: entity.name.clone(),
                kind: Some(entity.kind),
            });
            index += entity.name.len();
            plain_start = index;
        } else if let Some(ch) = rest.chars().next() {
            index += ch.len_utf8();
        } else {
            break;
        }
    }

    if plain_start < message.len() {
        tokens.push(ReportHighlightToken {
            text: message[plain_start..].to_string(),
            kind: None,
        });
    }

    tokens
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::super::test_support::ui_state_with_game;
    use super::*;
    #[test]
    fn report_highlight_tokenizer_matches_officers_and_cities() {
        let entities = vec![
            ReportHighlightEntity {
                name: "关羽".to_string(),
                kind: ReportHighlightKind::Officer,
            },
            ReportHighlightEntity {
                name: "平原".to_string(),
                kind: ReportHighlightKind::City,
            },
        ];

        let tokens = tokenize_report_message("关羽 进驻 平原", &entities);

        assert_eq!(
            tokens,
            vec![
                ReportHighlightToken {
                    text: "关羽".to_string(),
                    kind: Some(ReportHighlightKind::Officer),
                },
                ReportHighlightToken {
                    text: " 进驻 ".to_string(),
                    kind: None,
                },
                ReportHighlightToken {
                    text: "平原".to_string(),
                    kind: Some(ReportHighlightKind::City),
                },
            ]
        );
    }

    #[test]
    fn report_highlight_tokenizer_prefers_longest_match() {
        let entities = vec![
            ReportHighlightEntity {
                name: "关羽".to_string(),
                kind: ReportHighlightKind::Officer,
            },
            ReportHighlightEntity {
                name: "关羽改".to_string(),
                kind: ReportHighlightKind::Officer,
            },
        ];

        let tokens = tokenize_report_message("关羽改 完成训练", &entities);

        assert_eq!(
            tokens,
            vec![
                ReportHighlightToken {
                    text: "关羽改".to_string(),
                    kind: Some(ReportHighlightKind::Officer),
                },
                ReportHighlightToken {
                    text: " 完成训练".to_string(),
                    kind: None,
                },
            ]
        );
    }

    #[test]
    fn report_highlight_tokenizer_keeps_unmatched_text_plain() {
        let entities = vec![ReportHighlightEntity {
            name: "关羽".to_string(),
            kind: ReportHighlightKind::Officer,
        }];

        let tokens = tokenize_report_message("本月无事", &entities);

        assert_eq!(
            tokens,
            vec![ReportHighlightToken {
                text: "本月无事".to_string(),
                kind: None,
            }]
        );
    }

    #[test]
    fn report_highlight_entities_collect_officers_before_cities() {
        let state = ui_state_with_game();
        let game = state.game.as_ref().unwrap();

        let entities = report_highlight_entities(game);

        assert!(entities.iter().any(|entity| {
            entity.name == "刘备" && entity.kind == ReportHighlightKind::Officer
        }));
        assert!(
            entities.iter().any(|entity| {
                entity.name == "平原" && entity.kind == ReportHighlightKind::City
            })
        );
    }
}
