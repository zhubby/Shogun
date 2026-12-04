use crate::game::*;
use bevy_egui::egui;
use std::collections::BTreeSet;

use super::super::actions::open_city;
use super::super::i18n::{Translator, args};
use super::super::state::{CityListFilter, CityListOptions, CityPanelTab, GameUiState};
use super::super::style::{
    modal_title_bar, war_danger, war_gold, war_panel_frame, war_sub_panel_frame, war_success,
    war_text, war_text_muted, war_warning,
};
use super::city_list::{alert_label, attention_priority, open_garrison_planning};
use super::events::open_pending_event;
use super::save_report::{report_entry_label, report_highlight_entities};

const FEATURED_CITY_LIMIT: usize = 3;

enum SummaryAction {
    Close,
    Report,
    City(CityId),
    Garrison(CityId),
    CityList,
    Decision(String),
    RenewTruce(FactionId),
}

pub(super) fn turn_summary_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.turn_summary_open {
        return;
    }

    let Some(game) = ui_state.game.as_ref() else {
        ui_state.close_turn_summary();
        return;
    };
    let Some(report) = ui_state
        .turn_summary_report_index
        .and_then(|index| game.reports.get(index))
    else {
        ui_state.close_turn_summary();
        return;
    };

    let width = (screen.width() - 48.0).clamp(280.0, 760.0);
    let body_height = (screen.height() - 158.0).clamp(130.0, 560.0);
    let mut action = None;
    let modal = egui::Modal::new(egui::Id::new("hud_turn_summary"))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                if modal_title_bar(ui, t, &t.text("turn-summary-title")) {
                    action = Some(SummaryAction::Close);
                }
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt(("turn_summary_body", report.turn))
                    .max_height(body_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        turn_summary_content(
                            ui,
                            t,
                            game,
                            report,
                            &ui_state.turn_summary_city_alerts,
                            &mut action,
                        );
                    });
                ui.separator();
                summary_footer(ui, t, &mut action);
            });
        });
    if let Some(action) = action.or_else(|| {
        modal
            .backdrop_response
            .clicked()
            .then_some(SummaryAction::Close)
    }) {
        apply_summary_action(ui_state, action);
    }
}

fn turn_summary_content(
    ui: &mut egui::Ui,
    t: &Translator,
    game: &GameState,
    report: &TurnReport,
    city_alerts: &[(CityId, CityManagementSummary)],
    action: &mut Option<SummaryAction>,
) {
    let faction_name = game
        .factions
        .get(&game.player_faction_id)
        .map(|faction| faction.name.clone())
        .unwrap_or_else(|| t.text("unknown-faction"));
    ui.label(
        egui::RichText::new(t.text_args(
            "turn-summary-subtitle",
            &args([
                ("year", report.year.to_string()),
                ("month", report.month.to_string()),
                ("turn", report.turn.to_string()),
                ("faction", faction_name),
            ]),
        ))
        .color(war_text_muted()),
    );
    ui.add_space(8.0);
    captured_cities_section(ui, t, game, report.turn, action);
    attention_section(ui, t, game, city_alerts, action);
    summary_metrics(ui, t, &FactionTurnSummary::from_game(game));
    ui.add_space(10.0);
    report_section(ui, t, game, report);
}

fn captured_cities_section(
    ui: &mut egui::Ui,
    t: &Translator,
    game: &GameState,
    settled_turn: u32,
    action: &mut Option<SummaryAction>,
) {
    let cities = retained_captures(game, settled_turn);
    if cities.is_empty() {
        return;
    }
    war_sub_panel_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.colored_label(war_gold(), t.text("turn-summary-captured-cities"));
        for city in cities {
            ui.push_id(&city.id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(&city.name).clicked() {
                        *action = Some(SummaryAction::City(city.id.clone()));
                    }
                    ui.label(t.text_args(
                        "turn-summary-captured-garrison",
                        &args([
                            ("troops", city.troops.total().to_string()),
                            ("wounded", city.wounded_troops.total().to_string()),
                            ("order", city.order.to_string()),
                        ]),
                    ));
                    if ui.button(t.text("garrison-planning-open")).clicked() {
                        *action = Some(SummaryAction::Garrison(city.id.clone()));
                    }
                });
            });
        }
    });
    ui.add_space(10.0);
}

fn retained_captures(game: &GameState, settled_turn: u32) -> Vec<&City> {
    let mut seen = BTreeSet::new();
    game.events
        .iter()
        .rev()
        .take_while(|event| event.turn >= settled_turn)
        .filter(|event| event.turn == settled_turn && event.kind == GameEventKind::CityCaptured)
        .filter_map(|event| {
            let id = event.city_id.as_deref()?;
            if !seen.insert(id)
                || event.faction_id.as_deref() != Some(game.player_faction_id.as_str())
            {
                return None;
            }
            game.cities
                .get(id)
                .filter(|city| city.faction_id == game.player_faction_id)
        })
        .collect()
}

fn summary_footer(ui: &mut egui::Ui, t: &Translator, action: &mut Option<SummaryAction>) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 36.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            if ui
                .add_sized(
                    egui::vec2(108.0, 32.0),
                    egui::Button::new(t.text("turn-summary-continue")),
                )
                .clicked()
            {
                *action = Some(SummaryAction::Close);
            }
            if ui
                .add_sized(
                    egui::vec2(108.0, 32.0),
                    egui::Button::new(t.text("turn-summary-open-report")),
                )
                .clicked()
            {
                *action = Some(SummaryAction::Report);
            }
        },
    );
}

fn attention_section(
    ui: &mut egui::Ui,
    t: &Translator,
    game: &GameState,
    city_alerts: &[(CityId, CityManagementSummary)],
    action: &mut Option<SummaryAction>,
) {
    let decision = next_player_decision(game);
    let truces = expiring_truces(game);
    if city_alerts.is_empty() && decision.is_none() && truces.is_empty() {
        return;
    }
    war_sub_panel_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.colored_label(war_gold(), t.text("turn-summary-attention"));
        if let Some((event, deadline)) = decision {
            ui.horizontal_wrapped(|ui| {
                if ui.button(&event.title).clicked() {
                    *action = Some(SummaryAction::Decision(event.id.clone()));
                }
                ui.colored_label(
                    war_warning(),
                    t.text_args("event-deadline", &args([("turn", deadline.to_string())])),
                );
            });
        }
        let mut rows: Vec<_> = city_alerts
            .iter()
            .filter_map(|(id, summary)| Some((game.cities.get(id)?, summary)))
            .collect();
        rows.sort_by(|(a, a_summary), (b, b_summary)| {
            attention_priority(a_summary)
                .cmp(&attention_priority(b_summary))
                .then_with(|| {
                    a_summary
                        .next_enemy_arrival_months
                        .unwrap_or(u32::MAX)
                        .cmp(&b_summary.next_enemy_arrival_months.unwrap_or(u32::MAX))
                })
                .then_with(|| b_summary.alerts.len().cmp(&a_summary.alerts.len()))
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.id.cmp(&b.id))
        });
        for (city, summary) in rows.iter().take(FEATURED_CITY_LIMIT) {
            ui.horizontal_wrapped(|ui| {
                if ui.button(&city.name).clicked() {
                    *action = Some(SummaryAction::City(city.id.clone()));
                }
                let details = summary
                    .alerts
                    .iter()
                    .map(|&alert| alert_label(alert, summary, t))
                    .collect::<Vec<_>>()
                    .join(" · ");
                ui.label(details);
            });
        }
        for (faction, until) in truces {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(t.text_args(
                        "turn-summary-renew-truce",
                        &args([("faction", faction.name.clone())]),
                    ))
                    .clicked()
                {
                    *action = Some(SummaryAction::RenewTruce(faction.id.clone()));
                }
                ui.colored_label(
                    war_warning(),
                    t.text_args(
                        "faction-detail-truce-until",
                        &args([("turn", until.to_string())]),
                    ),
                );
            });
        }
        if rows.len() > FEATURED_CITY_LIMIT
            && ui
                .button(t.text_args(
                    "turn-summary-all-city-alerts",
                    &args([("count", rows.len().to_string())]),
                ))
                .clicked()
        {
            *action = Some(SummaryAction::CityList);
        }
    });
    ui.add_space(10.0);
}

fn next_player_decision(game: &GameState) -> Option<(&GameEvent, u32)> {
    game.events
        .iter()
        .filter_map(|event| {
            if event.scope == GameEventScope::Player
                && let EventResolution::PendingDecision { deadline_turn, .. } = event.resolution
            {
                Some((event, deadline_turn))
            } else {
                None
            }
        })
        .min_by_key(|(event, deadline)| (*deadline, std::cmp::Reverse(event.sequence)))
}

fn expiring_truces(game: &GameState) -> Vec<(&Faction, u32)> {
    let mut truces: Vec<_> = game
        .factions
        .values()
        .filter(|faction| faction.id != game.player_faction_id)
        .filter_map(|faction| {
            let until = game
                .relation(&game.player_faction_id, &faction.id)?
                .truce_until_turn?;
            (until >= game.turn
                && until <= game.turn.saturating_add(1)
                && game.faction_alive(&faction.id))
            .then_some((faction, until))
        })
        .collect();
    truces.sort_by(|(a, a_until), (b, b_until)| {
        (a_until, &a.name, &a.id).cmp(&(b_until, &b.name, &b.id))
    });
    truces
}

fn apply_summary_action(ui_state: &mut GameUiState, action: SummaryAction) {
    ui_state.close_turn_summary();
    match action {
        SummaryAction::Close => {}
        SummaryAction::Report => ui_state.report_archive = Some(Default::default()),
        SummaryAction::City(id) => {
            ui_state.selected_city_tab = CityPanelTab::Overview;
            ui_state.city_list_open = false;
            open_city(ui_state, id);
        }
        SummaryAction::Garrison(id) => open_garrison_planning(ui_state, id),
        SummaryAction::CityList => {
            ui_state.city_list_options = CityListOptions {
                filter: CityListFilter::Attention,
                ..Default::default()
            };
            ui_state.city_list_open = true;
        }
        SummaryAction::Decision(id) => open_pending_event(ui_state, id),
        SummaryAction::RenewTruce(id) => {
            ui_state.selected_diplomacy_target = Some(id);
            ui_state.selected_diplomacy_action = DiplomacyActionKind::Truce;
            ui_state.diplomacy_offer = ResourceBundle::default();
            ui_state.diplomacy_request = ResourceBundle::default();
            ui_state.diplomacy_open = true;
        }
    }
}

fn summary_metrics(ui: &mut egui::Ui, t: &Translator, summary: &FactionTurnSummary) {
    let metrics = [
        SummaryMetric::new(
            egui_phosphor::regular::BANK,
            t.text("turn-summary-cities"),
            summary.city_count.to_string(),
            war_gold(),
        ),
        SummaryMetric::new(
            egui_phosphor::regular::COINS,
            t.text("resource-gold"),
            summary.gold.to_string(),
            war_gold(),
        ),
        SummaryMetric::new(
            egui_phosphor::regular::GRAINS,
            t.text("resource-food"),
            summary.food.to_string(),
            war_success(),
        ),
        SummaryMetric::new(
            egui_phosphor::regular::STACK,
            t.text("resource-materials"),
            summary.materials.to_string(),
            egui::Color32::from_rgb(176, 153, 116),
        ),
        SummaryMetric::new(
            egui_phosphor::regular::SWORD,
            t.text("resource-troops"),
            summary.troops.to_string(),
            egui::Color32::from_rgb(185, 128, 96),
        ),
        SummaryMetric::new(
            egui_phosphor::regular::HEART,
            t.text("turn-summary-wounded-population"),
            t.text_args(
                "turn-summary-wounded-population-value",
                &args([
                    ("wounded", summary.wounded.to_string()),
                    ("population", summary.population.to_string()),
                ]),
            ),
            war_danger(),
        ),
    ];

    let column_count = if ui.available_width() >= 530.0 { 3 } else { 2 };
    for row in metrics.chunks(column_count) {
        ui.columns(column_count, |columns| {
            for (column, metric) in columns.iter_mut().zip(row) {
                metric_card(column, metric);
            }
        });
        ui.add_space(6.0);
    }
}

fn metric_card(ui: &mut egui::Ui, metric: &SummaryMetric) {
    war_sub_panel_frame().show(ui, |ui| {
        ui.set_min_height(54.0);
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(metric.icon)
                    .size(19.0)
                    .color(metric.color),
            );
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(&metric.label)
                        .size(12.0)
                        .color(war_text_muted()),
                );
                ui.label(
                    egui::RichText::new(&metric.value)
                        .size(18.0)
                        .color(war_text())
                        .strong(),
                );
            });
        });
    });
}

fn report_section(ui: &mut egui::Ui, t: &Translator, game: &GameState, report: &TurnReport) {
    egui::CollapsingHeader::new(t.text("turn-summary-report-section"))
        .id_salt(("turn_summary_report_entries", report.turn))
        .show(ui, |ui| {
            let highlight_entities = report_highlight_entities(game);
            for entry in &report.entries {
                report_entry_label(ui, entry, &highlight_entities);
            }
        });
}

#[derive(Default)]
struct FactionTurnSummary {
    city_count: usize,
    gold: i64,
    food: i64,
    materials: i64,
    troops: u64,
    wounded: u64,
    population: u64,
}

impl FactionTurnSummary {
    fn from_game(game: &GameState) -> Self {
        let mut summary = Self::default();
        for city in game
            .cities
            .values()
            .filter(|city| city.faction_id == game.player_faction_id)
        {
            summary.city_count += 1;
            summary.gold += i64::from(city.gold);
            summary.food += i64::from(city.food);
            summary.materials += i64::from(city.materials);
            summary.troops += u64::from(city.troops.total());
            summary.wounded += u64::from(city.wounded_troops.total());
            summary.population += u64::from(city.population);
        }
        summary
    }
}

struct SummaryMetric {
    icon: &'static str,
    label: String,
    value: String,
    color: egui::Color32,
}

impl SummaryMetric {
    fn new(icon: &'static str, label: String, value: String, color: egui::Color32) -> Self {
        Self {
            icon,
            label,
            value,
            color,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::hud::test_support::ui_state_with_game;
    use crate::core::state::EventJournalFilter;

    #[test]
    fn summary_offers_garrison_planning_for_cities_still_held_after_capture() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        let record_capture = |game: &mut GameState, city: &str, faction: &str| {
            record_game_event(
                game,
                GameEventDraft {
                    kind: GameEventKind::CityCaptured,
                    severity: GameEventSeverity::Critical,
                    scope: GameEventScope::World,
                    title: String::new(),
                    summary: String::new(),
                    detail: String::new(),
                    city_id: Some(city.into()),
                    faction_id: Some(faction.into()),
                    officer_id: None,
                    resolution: EventResolution::NoneRequired,
                },
            );
        };
        record_capture(game, "xiapi", "liu_bei");
        game.advance_month();
        let settled_turn = game.turn;
        record_capture(game, "pingyuan", "liu_bei");
        record_capture(game, "pingyuan", "cao_cao");
        record_capture(game, "pingyuan", "liu_bei");
        record_capture(game, "xuchang", "liu_bei");
        record_capture(game, "xuchang", "cao_cao");
        game.advance_month();
        record_capture(game, "xiapi", "liu_bei");
        let cities = retained_captures(game, settled_turn);
        assert_eq!(
            cities
                .iter()
                .map(|city| city.id.as_str())
                .collect::<Vec<_>>(),
            ["pingyuan"]
        );
        let desired = cities[0].standing_garrison_limit();
        state.turn_summary_open = true;
        apply_summary_action(&mut state, SummaryAction::Garrison("pingyuan".into()));
        assert!(!state.turn_summary_open);
        assert!(state.city_list_open);
        let view = state.reinforcement_view.as_ref().unwrap();
        assert_eq!(view.target_id, "pingyuan");
        assert_eq!(view.desired_garrison, Some(desired));
        assert!(state.game.as_ref().unwrap().pending_commands.is_empty());
    }

    #[test]
    fn summary_links_only_live_player_truces_in_their_last_two_turns() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.turn = 8;
        game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(8);
        game.relation_mut("liu_bei", "sun_quan").truce_until_turn = Some(9);
        game.relation_mut("liu_bei", "yuan_shao").truce_until_turn = Some(10);
        game.relation_mut("liu_bei", "liu_biao").truce_until_turn = Some(7);
        game.relation_mut("liu_bei", "dong_zhuo").truce_until_turn = Some(8);
        game.relation_mut("cao_cao", "sun_quan").truce_until_turn = Some(8);
        let reminders: Vec<_> = expiring_truces(game)
            .into_iter()
            .map(|(faction, until)| (faction.id.as_str(), until))
            .collect();
        assert_eq!(reminders, [("cao_cao", 8), ("sun_quan", 9)]);

        state.turn_summary_open = true;
        state.selected_diplomacy_action = DiplomacyActionKind::DeclareWar;
        state.diplomacy_offer.gold = 500;
        state.diplomacy_request.food = 300;
        apply_summary_action(&mut state, SummaryAction::RenewTruce("cao_cao".into()));
        assert!(!state.turn_summary_open);
        assert!(state.diplomacy_open);
        assert_eq!(state.selected_diplomacy_target.as_deref(), Some("cao_cao"));
        assert_eq!(state.selected_diplomacy_action, DiplomacyActionKind::Truce);
        assert!(state.diplomacy_offer.is_empty() && state.diplomacy_request.is_empty());
        assert!(state.game.as_ref().unwrap().pending_diplomacy.is_empty());
    }

    #[test]
    fn summary_selects_the_nearest_player_deadline_and_opens_the_pending_journal() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.events.clear();
        let mut add_decision = |scope, deadline_turn| {
            record_game_event(
                game,
                GameEventDraft {
                    kind: GameEventKind::Opportunity,
                    severity: GameEventSeverity::Important,
                    scope,
                    title: "测试来信".into(),
                    summary: "测试".into(),
                    detail: "测试".into(),
                    city_id: None,
                    faction_id: None,
                    officer_id: None,
                    resolution: EventResolution::PendingDecision {
                        deadline_turn,
                        default_choice_id: String::new(),
                        choices: Vec::new(),
                    },
                },
            )
        };
        add_decision(GameEventScope::World, 2);
        add_decision(GameEventScope::Player, 7);
        let deadline_id = add_decision(GameEventScope::Player, 4);
        add_decision(GameEventScope::Player, 5);
        assert_eq!(
            next_player_decision(game).map(|(event, deadline)| (event.id.as_str(), deadline)),
            Some((deadline_id.as_str(), 4))
        );

        state.turn_summary_open = true;
        state.turn_summary_report_index = Some(0);
        state.event_journal.query = "旧筛选".into();
        state.event_journal.page = 3;
        apply_summary_action(&mut state, SummaryAction::Decision(deadline_id.clone()));

        assert!(!state.turn_summary_open);
        assert!(state.events_open);
        assert_eq!(state.event_journal.filter, EventJournalFilter::Pending);
        assert!(state.event_journal.query.is_empty());
        assert_eq!(state.event_journal.page, 0);
        assert_eq!(state.selected_event_id, Some(deadline_id));
    }

    #[test]
    fn summary_city_links_open_the_filtered_list_or_the_city_overview() {
        let mut state = ui_state_with_game();
        state.turn_summary_open = true;
        state.turn_summary_report_index = Some(0);
        state.city_list_options.query = "旧筛选".into();
        apply_summary_action(&mut state, SummaryAction::CityList);
        assert!(state.city_list_open);
        assert!(!state.turn_summary_open);
        assert_eq!(state.city_list_options.filter, CityListFilter::Attention);
        assert!(state.city_list_options.query.is_empty());

        state.turn_summary_open = true;
        state.selected_city_tab = CityPanelTab::Diplomacy;
        apply_summary_action(&mut state, SummaryAction::City("pingyuan".into()));
        assert!(!state.turn_summary_open);
        assert!(!state.city_list_open);
        assert!(state.city_drawer_open);
        assert_eq!(state.selected_city_id.as_deref(), Some("pingyuan"));
        assert_eq!(state.selected_city_tab, CityPanelTab::Overview);
        assert_eq!(state.turn_summary_report_index, None);
    }
}
