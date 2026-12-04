use super::super::actions::open_city;
use crate::game::*;
use bevy_egui::egui;
use egui_extras::{Size, StripBuilder};
use std::cmp::Reverse;
use std::collections::BTreeSet;

use super::super::HUD_MARGIN;
use super::super::i18n::{Translator, args};
use super::super::labels::{equipment_label, item_label};
use super::super::state::{
    EventJournalFilter, EventJournalOptions, EventJournalScope, GameUiState,
};
use super::super::style::{
    modal_content_width, modal_title_bar, war_danger, war_gold, war_panel_frame,
    war_sub_panel_frame, war_success, war_text_muted, war_warning,
};

pub(super) fn end_month_confirm_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.end_month_confirm_open {
        return;
    }
    let Some(game) = ui_state.game.as_ref() else {
        ui_state.end_month_confirm_open = false;
        return;
    };
    let width = modal_content_width(screen, 520.0);
    let mut close = false;
    let mut proceed = false;
    let mut review = None;
    let modal = egui::Modal::new(egui::Id::new("hud_end_month_confirm"))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                close = modal_title_bar(ui, t, &t.text("end-month-due-title"));
                ui.separator();
                ui.label(t.text("end-month-due-message"));
                egui::ScrollArea::vertical()
                    .max_height((screen.height() * 0.4).max(85.0))
                    .show(ui, |ui| {
                        for (event, choice) in due_player_event_decisions(game) {
                            ui.horizontal_wrapped(|ui| {
                                if ui.button(&event.title).clicked() {
                                    review = Some(event.id.clone());
                                }
                                if let Some(choice) = choice {
                                    ui.label(t.text_args(
                                        "end-month-due-default",
                                        &args([("choice", choice.label.clone())]),
                                    ));
                                } else {
                                    ui.label(t.text("end-month-due-unavailable"));
                                }
                            });
                            if let Some(choice) = choice {
                                ui.label(&choice.description);
                            }
                            ui.add_space(6.0);
                        }
                    });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    proceed = ui.button(t.text("end-month-due-confirm")).clicked();
                    close |= ui.button(t.text("common-cancel")).clicked();
                });
            });
        });
    if let Some(id) = review {
        ui_state.end_month_confirm_open = false;
        open_pending_event(ui_state, id);
    } else if proceed {
        super::super::actions::confirm_end_month(ui_state);
    } else if close || modal.backdrop_response.clicked() {
        ui_state.end_month_confirm_open = false;
    }
}

pub(super) fn open_pending_event(ui_state: &mut GameUiState, id: String) {
    ui_state.event_journal = EventJournalOptions {
        filter: EventJournalFilter::Pending,
        ..Default::default()
    };
    ui_state.selected_event_id = Some(id);
    ui_state.event_message.clear();
    ui_state.events_open = true;
}

pub(in crate::core) fn toggle_event_center(ui_state: &mut GameUiState, t: &Translator) {
    ui_state.events_open = !ui_state.events_open;
    if !ui_state.events_open {
        return;
    }
    let Some((game, id)) = ui_state.game.as_ref().and_then(|game| {
        let next = game
            .events
            .iter()
            .filter(|event| {
                event.scope == GameEventScope::Player
                    && matches!(event.resolution, EventResolution::PendingDecision { .. })
            })
            .min_by_key(|event| journal_event_sort_key(event))?;
        Some((game, next.id.clone()))
    }) else {
        ensure_selected_event(ui_state, t);
        return;
    };
    let visible = journal_event_ids(game, &ui_state.event_journal, t);
    if let Some(index) = visible.iter().position(|candidate| candidate == &id) {
        ui_state.event_journal.page = index / EVENT_PAGE_SIZE;
        ui_state.selected_event_id = Some(id);
        ui_state.event_message.clear();
    } else {
        open_pending_event(ui_state, id);
    }
}

pub(super) fn event_center_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.events_open {
        return;
    }
    ensure_selected_event(ui_state, t);

    let width = (screen.width() * 0.82).clamp(760.0, 1120.0);
    let height = (screen.height() * 0.76).clamp(420.0, 680.0);
    egui::Area::new(egui::Id::new("hud_event_center"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                ui.set_min_height(height);
                if modal_title_bar(ui, t, &t.text("event-center-title")) {
                    ui_state.events_open = false;
                }
                ui.separator();
                event_center(ui, ui_state, t, width, height);
            });
        });
}

pub(super) fn event_popup_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if ui_state.blocks_event_popup() {
        return;
    }
    let Some(event_id) = ui_state
        .game
        .as_ref()
        .and_then(|game| popup_event_id(game).map(str::to_string))
    else {
        return;
    };
    let Some(event) = ui_state
        .game
        .as_ref()
        .and_then(|game| game.events.iter().find(|event| event.id == event_id))
        .cloned()
    else {
        return;
    };

    let width = (screen.width() * 0.42).clamp(420.0, 560.0);
    let pending = matches!(&event.resolution, EventResolution::PendingDecision { .. });
    egui::Area::new(egui::Id::new("hud_event_popup"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-HUD_MARGIN, -86.0))
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(width);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                if modal_title_bar(ui, t, &event.title)
                    && let Some(game) = &mut ui_state.game
                {
                    let _ = dismiss_event_popup(game, &event_id);
                }
                ui.separator();
                let controls_top = ui.cursor().top();
                let show_choices = event_decision_view(ui, &event, t);
                if ui.button(t.text("event-open-journal")).clicked() {
                    ui_state.event_journal = EventJournalOptions::default();
                    ui_state.selected_event_id = Some(event.id.clone());
                    ui_state.events_open = true;
                    if let Some(game) = &mut ui_state.game {
                        let _ = mark_event_viewed(game, &event.id);
                    }
                }
                let controls_height = ui.cursor().top() - controls_top;
                let max_body_height = (screen.height() - 230.0 - controls_height).max(120.0);
                let min_body_height = if pending {
                    (screen.height() * 0.36)
                        .clamp(160.0, 300.0)
                        .min(max_body_height)
                } else {
                    64.0
                };
                egui::ScrollArea::vertical()
                    .id_salt((
                        "event_popup_body",
                        &event.id,
                        &event.template_id,
                        show_choices,
                    ))
                    .max_height(max_body_height)
                    .min_scrolled_height(min_body_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(&event.summary).strong());
                        ui.colored_label(war_text_muted(), event_time_label(&event, t));
                        ui.add_space(6.0);
                        if !show_choices {
                            ui.label(&event.detail);
                            story_record_ui(ui, ui_state, &event, t);
                        }
                        if pending {
                            ui.add_space(8.0);
                            event_decision_choices(ui, ui_state, &event, t);
                        } else if ui.button(t.text("event-acknowledge")).clicked()
                            && let Some(game) = &mut ui_state.game
                        {
                            let _ = dismiss_event_popup(game, &event_id);
                        }
                        if !ui_state.event_message.is_empty() {
                            ui.colored_label(war_warning(), &ui_state.event_message);
                        }
                    });
            });
        });
}

pub(in crate::core::hud) fn event_button_label(ui_state: &GameUiState, t: &Translator) -> String {
    let Some(game) = &ui_state.game else {
        return t.text("hud-events");
    };
    let pending = pending_event_count(game);
    if pending > 0 {
        return t.text_args(
            "hud-events-pending",
            &args([("count", pending.to_string())]),
        );
    }
    let unread = unread_event_count(game);
    if unread > 0 {
        return t.text_args("hud-events-unread", &args([("count", unread.to_string())]));
    }
    t.text("hud-events")
}

fn ensure_selected_event(ui_state: &mut GameUiState, t: &Translator) {
    let Some(game) = &ui_state.game else {
        ui_state.selected_event_id = None;
        return;
    };
    let selected_exists = ui_state
        .selected_event_id
        .as_deref()
        .is_some_and(|id| game.events.iter().any(|event| event.id == id));
    if !selected_exists {
        ui_state.selected_event_id = journal_event_ids(game, &ui_state.event_journal, t)
            .first()
            .cloned();
    }
}

fn event_center(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    t: &Translator,
    width: f32,
    height: f32,
) {
    let toolbar_top = ui.cursor().top();
    let previous = ui_state.event_journal.clone();
    journal_controls(ui, &mut ui_state.event_journal, t);
    let Some(game) = ui_state.game.as_ref() else {
        ui.label(t.text("message-no-game-state"));
        return;
    };
    let ids = journal_event_ids(game, &ui_state.event_journal, t);
    let filter_changed = previous.query != ui_state.event_journal.query
        || previous.filter != ui_state.event_journal.filter
        || previous.scope != ui_state.event_journal.scope;
    if filter_changed {
        ui_state.event_journal.page = 0;
        ui_state.selected_event_id = ids.first().cloned();
    }
    let pages = ids.len().div_ceil(EVENT_PAGE_SIZE).max(1);
    ui_state.event_journal.page = ui_state.event_journal.page.min(pages - 1);
    ui.add(
        egui::Label::new(t.text_args(
            "event-journal-count",
            &args([
                ("matches", ids.len().to_string()),
                ("total", game.events.len().to_string()),
                ("pending", pending_event_count(game).to_string()),
                ("unread", unread_event_count(game).to_string()),
            ]),
        ))
        .wrap(),
    );
    let matching_ids: BTreeSet<_> = ids.iter().map(String::as_str).collect();
    let can_acknowledge = game.events.iter().any(|event| {
        matching_ids.contains(event.id.as_str())
            && !matches!(event.resolution, EventResolution::PendingDecision { .. })
            && (!event.viewed || event.popup_pending)
    });
    let previous_page = ui_state.event_journal.page;
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                previous_page > 0,
                egui::Button::new(t.text("event-page-previous")),
            )
            .clicked()
        {
            ui_state.event_journal.page -= 1;
        }
        ui.label(t.text_args(
            "event-page-count",
            &args([
                ("page", (ui_state.event_journal.page + 1).to_string()),
                ("pages", pages.to_string()),
            ]),
        ));
        if ui
            .add_enabled(
                previous_page + 1 < pages,
                egui::Button::new(t.text("event-page-next")),
            )
            .clicked()
        {
            ui_state.event_journal.page += 1;
        }
        if ui
            .add_enabled(
                can_acknowledge,
                egui::Button::new(t.text("event-mark-filtered-read")),
            )
            .on_hover_text(t.text("event-mark-filtered-hint"))
            .clicked()
            && let Some(game) = &mut ui_state.game
        {
            let count = acknowledge_event_records(game, &ids);
            ui_state.event_message = t.text_args(
                "event-records-acknowledged",
                &args([("count", count.to_string())]),
            );
        }
    });
    if previous_page != ui_state.event_journal.page {
        ui_state.selected_event_id = ids
            .get(ui_state.event_journal.page * EVENT_PAGE_SIZE)
            .cloned();
    }
    ui.add(
        egui::Label::new(
            egui::RichText::new(t.text("event-journal-hint"))
                .size(13.0)
                .color(war_text_muted()),
        )
        .wrap(),
    );
    ui.separator();
    let body_height = (height - 64.0 - (ui.cursor().top() - toolbar_top)).max(140.0);
    let left_width = width * 0.42;
    StripBuilder::new(ui)
        .size(Size::exact(left_width))
        .size(Size::exact(12.0))
        .size(Size::remainder())
        .cell_layout(egui::Layout::top_down(egui::Align::Min))
        .clip(true)
        .horizontal(|mut strip| {
            strip.cell(|ui| {
                war_sub_panel_frame().show(ui, |ui| {
                    ui.set_width(left_width - 20.0);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.label(
                        egui::RichText::new(t.text("event-list-title"))
                            .color(war_gold())
                            .strong(),
                    );
                    ui.add_space(6.0);
                    let page_ids: Vec<_> = ids
                        .iter()
                        .skip(ui_state.event_journal.page * EVENT_PAGE_SIZE)
                        .take(EVENT_PAGE_SIZE)
                        .cloned()
                        .collect();
                    event_list(ui, ui_state, t, body_height - 40.0, &page_ids);
                });
            });
            strip.empty();
            strip.cell(|ui| {
                war_sub_panel_frame().show(ui, |ui| {
                    ui.set_width((width - left_width - 32.0).max(160.0));
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.label(
                        egui::RichText::new(t.text("event-detail-title"))
                            .color(war_gold())
                            .strong(),
                    );
                    ui.add_space(6.0);
                    event_detail(ui, ui_state, t, body_height - 40.0);
                });
            });
        });
}

const EVENT_PAGE_SIZE: usize = 30;

fn event_list(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    t: &Translator,
    max_height: f32,
    ids: &[String],
) {
    egui::ScrollArea::vertical()
        .id_salt((
            "event_center_list",
            &ui_state.event_journal.query,
            journal_filter_key(ui_state.event_journal.filter),
            journal_scope_key(ui_state.event_journal.scope),
            ui_state.event_journal.page,
        ))
        .max_height(max_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if ids.is_empty() {
                ui.label(t.text("event-no-matches"));
            }
            for id in ids {
                let Some(event) = ui_state
                    .game
                    .as_ref()
                    .and_then(|game| game.events.iter().find(|event| &event.id == id))
                else {
                    continue;
                };
                let selected = ui_state.selected_event_id.as_deref() == Some(event.id.as_str());
                let response = ui.selectable_label(
                    selected,
                    format!(
                        "{} · {}\n{}",
                        event_status_label(event, t),
                        event_time_label(event, t),
                        event.summary
                    ),
                );
                if response.clicked() {
                    ui_state.selected_event_id = Some(id.clone());
                    if let Some(game) = &mut ui_state.game {
                        let _ = mark_event_viewed(game, id);
                    }
                }
            }
        });
}

fn event_detail(ui: &mut egui::Ui, ui_state: &mut GameUiState, t: &Translator, max_height: f32) {
    let Some(event_id) = ui_state.selected_event_id.clone() else {
        ui.label(t.text("event-none-selected"));
        return;
    };
    let Some(event) = ui_state
        .game
        .as_ref()
        .and_then(|game| game.events.iter().find(|event| event.id == event_id))
        .cloned()
    else {
        ui.label(t.text("event-none-selected"));
        return;
    };

    let controls_top = ui.cursor().top();
    let show_choices = event_decision_view(ui, &event, t);
    let controls_height = ui.cursor().top() - controls_top;
    egui::ScrollArea::vertical()
        .id_salt((
            "event_center_detail",
            &event.id,
            &event.template_id,
            show_choices,
        ))
        .max_height((max_height - controls_height).max(80.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.heading(egui::RichText::new(&event.title).color(war_gold()));
            ui.horizontal_wrapped(|ui| {
                ui.label(event_time_label(&event, t));
                ui.separator();
                ui.label(event_kind_label(&event.kind, t));
                ui.separator();
                ui.colored_label(
                    event_severity_color(&event.severity),
                    event_status_label(&event, t),
                );
            });
            ui.add_space(8.0);
            if show_choices {
                ui.label(egui::RichText::new(&event.summary).strong());
                event_decision_choices(ui, ui_state, &event, t);
            } else {
                if !event.viewed
                    && ui.button(t.text("event-mark-read")).clicked()
                    && let Some(game) = &mut ui_state.game
                {
                    let _ = mark_event_viewed(game, &event.id);
                }
                ui.label(egui::RichText::new(&event.summary).strong());
                ui.add_space(6.0);
                ui.label(&event.detail);
                story_record_ui(ui, ui_state, &event, t);
                ui.add_space(8.0);
                event_related_objects(ui, ui_state, &event, t);
                ui.add_space(10.0);
                event_resolution_detail(ui, ui_state, &event, t);
                if !event.outcome_text.is_empty() {
                    ui.separator();
                    ui.strong(t.text("event-outcome-title"));
                    ui.label(&event.outcome_text);
                }
            }
            if !ui_state.event_message.is_empty() {
                ui.add_space(8.0);
                ui.colored_label(war_warning(), &ui_state.event_message);
            }
        });
}

fn event_related_objects(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    event: &GameEvent,
    t: &Translator,
) {
    let Some(game) = &ui_state.game else {
        return;
    };
    let city = event
        .city_id
        .as_deref()
        .and_then(|id| game.cities.get(id))
        .map(|city| city.name.clone());
    let faction = event
        .faction_id
        .as_deref()
        .and_then(|id| game.factions.get(id))
        .map(|faction| faction.name.clone());
    let officer = event
        .officer_id
        .as_deref()
        .and_then(|id| game.officers.get(id))
        .map(|officer| officer.name.clone());
    if city.is_none() && faction.is_none() && officer.is_none() {
        return;
    }
    ui.label(egui::RichText::new(t.text("event-related")).color(war_text_muted()));
    ui.horizontal_wrapped(|ui| {
        if let Some(city) = city
            && ui
                .button(t.text_args("event-related-city", &args([("city", city)])))
                .clicked()
            && let Some(id) = &event.city_id
        {
            open_city(ui_state, id.clone());
            ui_state.events_open = false;
        }
        if let Some(faction) = faction
            && ui
                .button(t.text_args("event-related-faction", &args([("faction", faction)])))
                .clicked()
        {
            ui_state.faction_detail_id = event.faction_id.clone();
            ui_state.events_open = false;
        }
        if let Some(officer) = officer
            && ui
                .button(t.text_args("event-related-officer", &args([("officer", officer)])))
                .clicked()
        {
            ui_state.officer_detail_id = event.officer_id.clone();
            ui_state.events_open = false;
        }
    });
}

fn story_record_ui(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    event: &GameEvent,
    t: &Translator,
) {
    let Some(story) = &event.story else {
        return;
    };
    let Some(game) = &ui_state.game else {
        return;
    };
    ui.add_space(6.0);
    ui.colored_label(
        war_gold(),
        t.text_args(
            "story-chapter",
            &args([
                ("title", story.chapter.title.clone()),
                ("chapter", story.chapter.chapter.to_string()),
            ]),
        ),
    );
    ui.label(story_progress_label(game, event, t));
    let next = match story_progress(game, event) {
        Some(StoryProgress::Continued { event_id }) => Some(event_id),
        _ => None,
    };
    ui.horizontal_wrapped(|ui| {
        for (id, key) in [
            (story.previous_event_id.as_ref(), "story-previous"),
            (next.as_ref(), "story-next"),
        ] {
            if let Some(id) = id
                && ui.button(t.text(key)).clicked()
            {
                ui_state.selected_event_id = Some(id.clone());
                ui_state.events_open = true;
            }
        }
    });
}

fn story_progress_label(game: &GameState, event: &GameEvent, t: &Translator) -> String {
    match story_progress(game, event) {
        Some(StoryProgress::Pending) => t.text("story-pending"),
        Some(StoryProgress::Waiting { due_turn }) => {
            t.text_args("story-waiting", &args([("turn", due_turn.to_string())]))
        }
        Some(StoryProgress::Continued { .. }) => t.text("story-continued"),
        Some(StoryProgress::Finished) => t.text("story-finished"),
        Some(StoryProgress::Interrupted { reason }) => {
            t.text_args("story-interrupted", &args([("reason", reason)]))
        }
        None => String::new(),
    }
}

fn event_decision_view(ui: &mut egui::Ui, event: &GameEvent, t: &Translator) -> bool {
    let EventResolution::PendingDecision {
        deadline_turn,
        choices,
        ..
    } = &event.resolution
    else {
        return false;
    };
    let view_id = ui.make_persistent_id(("event_decision_view", &event.id, &event.template_id));
    let mut show_choices = ui.data(|data| data.get_temp(view_id)).unwrap_or(false);
    ui.horizontal_wrapped(|ui| {
        let label = if show_choices {
            t.text("event-show-details")
        } else {
            t.text_args(
                "event-show-choices",
                &args([("count", choices.len().to_string())]),
            )
        };
        if ui.button(label).clicked() {
            show_choices = !show_choices;
            ui.data_mut(|data| data.insert_temp(view_id, show_choices));
        }
        ui.colored_label(
            war_warning(),
            t.text_args(
                "event-deadline",
                &args([("turn", deadline_turn.to_string())]),
            ),
        );
    });
    show_choices
}

fn event_decision_choices(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    event: &GameEvent,
    t: &Translator,
) {
    let EventResolution::PendingDecision { choices, .. } = &event.resolution else {
        return;
    };
    event_decision_hint(ui, ui_state, event, t);
    for choice in choices {
        event_choice_card(ui, ui_state, event, choice, t);
    }
}

fn event_resolution_detail(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    event: &GameEvent,
    t: &Translator,
) {
    match &event.resolution {
        EventResolution::NoneRequired => {
            ui.colored_label(war_text_muted(), t.text("event-no-decision"));
        }
        EventResolution::PendingDecision { .. } => {
            event_decision_choices(ui, ui_state, event, t);
        }
        EventResolution::Resolved { label, turn, .. } => {
            ui.colored_label(
                war_success(),
                t.text_args(
                    "event-resolved-detail",
                    &args([("label", label.clone()), ("turn", turn.to_string())]),
                ),
            );
        }
        EventResolution::Expired { label, turn, .. } => {
            ui.colored_label(
                war_warning(),
                t.text_args(
                    "event-expired-detail",
                    &args([("label", label.clone()), ("turn", turn.to_string())]),
                ),
            );
        }
        EventResolution::Cancelled { reason, turn } => {
            ui.colored_label(
                war_danger(),
                t.text_args(
                    "event-cancelled-detail",
                    &args([("reason", reason.clone()), ("turn", turn.to_string())]),
                ),
            );
        }
    }
}

fn event_decision_hint(
    ui: &mut egui::Ui,
    ui_state: &GameUiState,
    event: &GameEvent,
    t: &Translator,
) {
    ui.colored_label(war_text_muted(), t.text("event-immediate-choice-hint"));
    if let Some(game) = &ui_state.game
        && let Some(city_id) = &event.city_id
        && let Ok(available) = available_city_resources(game, city_id)
    {
        ui.colored_label(
            war_text_muted(),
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
}

fn event_choice_card(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    event: &GameEvent,
    choice: &EventChoice,
    t: &Translator,
) {
    war_sub_panel_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(&choice.label).strong());
            if matches!(&event.resolution, EventResolution::PendingDecision { default_choice_id, .. } if default_choice_id == &choice.id) {
                ui.colored_label(war_warning(), t.text("event-default-choice"));
            }
        });
        ui.colored_label(war_text_muted(), &choice.description);
        if let Some(story) = &event.story {
            let label = if let Some(link) = story.chapter.next.get(&choice.id) {
                t.text_args("story-branch-followup", &args([("months", link.delay_turns.to_string())]))
            } else { t.text("story-branch-end") };
            ui.colored_label(war_gold(), label);
        }
        let status = ui_state.game.as_ref().map(|game| validate_event_decision(game, &event.id, &choice.id));
        if let Some(game) = &ui_state.game && let Some(city_id) = &event.city_id {
            for item in ItemKind::ALL {
                let required = choice.requirements.city_items.get(&item).copied().unwrap_or(0);
                let delta = choice.effects.city_items.get(&item).copied().unwrap_or(0);
                if required == 0 && delta == 0 { continue; }
                let needed = required.max(if delta < 0 { delta.unsigned_abs() } else { 0 });
                ui.label(t.text_args("event-choice-item-stock", &args([
                    ("item", item_label(t, item)), ("stock", game.item_count(city_id, item).to_string()),
                    ("available", available_city_item_count(game, city_id, item).to_string()),
                    ("required", needed.to_string()), ("change", format!("{delta:+}")),
                ])));
            }
            for (equipment, count) in &choice.effects.city_equipment {
                if *count == 0 { continue; }
                ui.label(t.text_args("story-equipment-stock", &args([
                    ("equipment", equipment_label(t, *equipment)),
                    ("stock", game.equipment_count(city_id, *equipment).to_string()),
                    ("change", count.to_string()),
                ])));
            }
        }
        let can_choose = matches!(status, Some(Ok(())));
        if let Some(Err(error)) = status {
            ui.colored_label(war_warning(), error.to_string());
        }
        if ui.add_enabled(can_choose, egui::Button::new(t.text("event-choose"))).clicked() {
            resolve_event_from_ui(ui_state, &event.id, &choice.id);
        }
    });
    ui.add_space(4.0);
}

fn resolve_event_from_ui(ui_state: &mut GameUiState, event_id: &str, choice_id: &str) {
    let Some(game) = &mut ui_state.game else {
        return;
    };
    match resolve_event_decision(game, event_id, choice_id) {
        Ok(()) => {
            ui_state.event_message.clear();
            ui_state.selected_event_id = Some(event_id.to_string());
            ui_state.events_open = true;
        }
        Err(error) => {
            ui_state.event_message = error.to_string();
        }
    }
}

fn event_time_label(event: &GameEvent, t: &Translator) -> String {
    t.text_args(
        "event-time",
        &args([
            ("year", event.year.to_string()),
            ("month", event.month.to_string()),
            ("turn", event.turn.to_string()),
        ]),
    )
}

fn journal_event_ids(
    game: &GameState,
    options: &EventJournalOptions,
    t: &Translator,
) -> Vec<String> {
    let query = options.query.trim().to_lowercase();
    let mut events: Vec<_> =
        game.events
            .iter()
            .filter(|event| {
                let pending = matches!(event.resolution, EventResolution::PendingDecision { .. });
                let scope = match options.scope {
                    EventJournalScope::All => true,
                    EventJournalScope::Player => event.scope == GameEventScope::Player,
                    EventJournalScope::World => event.scope == GameEventScope::World,
                };
                let filter = match options.filter {
                    EventJournalFilter::Recent => {
                        pending
                            || matches!(
                                story_progress(game, event),
                                Some(StoryProgress::Waiting { .. })
                            )
                            || (event_activity_turn(event) <= game.turn
                                && game.turn.saturating_sub(event_activity_turn(event)) < 12)
                    }
                    EventJournalFilter::Pending => pending && event.scope == GameEventScope::Player,
                    EventJournalFilter::Unread => !event.viewed,
                    EventJournalFilter::All => true,
                };
                if !scope || !filter {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                let names =
                    [
                        event
                            .city_id
                            .as_deref()
                            .and_then(|id| game.cities.get(id).map(|city| city.name.as_str())),
                        event.faction_id.as_deref().and_then(|id| {
                            game.factions.get(id).map(|faction| faction.name.as_str())
                        }),
                        event.officer_id.as_deref().and_then(|id| {
                            game.officers.get(id).map(|officer| officer.name.as_str())
                        }),
                    ];
                [
                    &event.title,
                    &event.summary,
                    &event.detail,
                    &event.outcome_text,
                    &event_kind_label(&event.kind, t),
                ]
                .iter()
                .any(|value| value.to_lowercase().contains(&query))
                    || [
                        event.city_id.as_deref(),
                        event.faction_id.as_deref(),
                        event.officer_id.as_deref(),
                        event.template_id.as_deref(),
                        event.story.as_ref().map(|s| s.chapter.title.as_str()),
                        event.story.as_ref().map(|s| s.chapter.story_id.as_str()),
                    ]
                    .into_iter()
                    .chain(names)
                    .flatten()
                    .any(|value| value.to_lowercase().contains(&query))
            })
            .collect();
    events.sort_by_key(|event| journal_event_sort_key(event));
    events.into_iter().map(|event| event.id.clone()).collect()
}

fn journal_event_sort_key(event: &GameEvent) -> (bool, u32, Reverse<u64>) {
    let (resolved, deadline) = match event.resolution {
        EventResolution::PendingDecision { deadline_turn, .. } => (false, deadline_turn),
        _ => (true, 0),
    };
    (resolved, deadline, Reverse(event.sequence))
}

fn journal_controls(ui: &mut egui::Ui, options: &mut EventJournalOptions, t: &Translator) {
    ui.add(
        egui::TextEdit::singleline(&mut options.query)
            .id_salt("event_journal_search")
            .desired_width(ui.available_width())
            .hint_text(t.text("event-search")),
    );
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt("event_journal_filter")
            .width(180.0)
            .selected_text(t.text(journal_filter_key(options.filter)))
            .show_ui(ui, |ui| {
                for filter in [
                    EventJournalFilter::Recent,
                    EventJournalFilter::Pending,
                    EventJournalFilter::Unread,
                    EventJournalFilter::All,
                ] {
                    ui.selectable_value(
                        &mut options.filter,
                        filter,
                        t.text(journal_filter_key(filter)),
                    );
                }
            });
        egui::ComboBox::from_id_salt("event_journal_scope")
            .width(160.0)
            .selected_text(t.text(journal_scope_key(options.scope)))
            .show_ui(ui, |ui| {
                for scope in [
                    EventJournalScope::All,
                    EventJournalScope::Player,
                    EventJournalScope::World,
                ] {
                    ui.selectable_value(
                        &mut options.scope,
                        scope,
                        t.text(journal_scope_key(scope)),
                    );
                }
            });
        if ui.button(t.text("city-management-reset")).clicked() {
            *options = EventJournalOptions::default();
        }
    });
}

fn journal_filter_key(filter: EventJournalFilter) -> &'static str {
    match filter {
        EventJournalFilter::Recent => "event-filter-recent",
        EventJournalFilter::Pending => "event-filter-pending",
        EventJournalFilter::Unread => "event-filter-unread",
        EventJournalFilter::All => "event-filter-all",
    }
}

fn journal_scope_key(scope: EventJournalScope) -> &'static str {
    match scope {
        EventJournalScope::All => "event-scope-all",
        EventJournalScope::Player => "event-scope-player",
        EventJournalScope::World => "event-scope-world",
    }
}

fn event_status_label(event: &GameEvent, t: &Translator) -> String {
    match &event.resolution {
        EventResolution::PendingDecision { .. } => t.text("event-status-pending"),
        EventResolution::Resolved { .. } => t.text("event-status-resolved"),
        EventResolution::Expired { .. } => t.text("event-status-expired"),
        EventResolution::Cancelled { .. } => t.text("event-status-cancelled"),
        EventResolution::NoneRequired if !event.viewed => t.text("event-status-unread"),
        EventResolution::NoneRequired => t.text("event-status-recorded"),
    }
}

fn event_kind_label(kind: &GameEventKind, t: &Translator) -> String {
    match kind {
        GameEventKind::CityDevelopment => t.text("event-kind-city-development"),
        GameEventKind::Battle => t.text("event-kind-battle"),
        GameEventKind::CityCaptured => t.text("event-kind-city-captured"),
        GameEventKind::FactionDestroyed => t.text("event-kind-faction-destroyed"),
        GameEventKind::TechnologyCompleted => t.text("event-kind-technology-completed"),
        GameEventKind::HistoricalLife => t.text("event-kind-historical-life"),
        GameEventKind::OfficerLifecycle => t.text("event-kind-officer-lifecycle"),
        GameEventKind::Succession => t.text("event-kind-succession"),
        GameEventKind::Famine => t.text("event-kind-famine"),
        GameEventKind::NaturalDisaster => t.text("event-kind-natural-disaster"),
        GameEventKind::PublicOrder => t.text("event-kind-public-order"),
        GameEventKind::Economy => t.text("event-kind-economy"),
        GameEventKind::Military => t.text("event-kind-military"),
        GameEventKind::Diplomacy => t.text("event-kind-diplomacy"),
        GameEventKind::Opportunity => t.text("event-kind-opportunity"),
        GameEventKind::GameStatus => t.text("event-kind-game-status"),
    }
}

fn event_severity_color(severity: &GameEventSeverity) -> egui::Color32 {
    match severity {
        GameEventSeverity::Info => war_text_muted(),
        GameEventSeverity::Important => war_gold(),
        GameEventSeverity::Warning => war_warning(),
        GameEventSeverity::Critical => war_danger(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{ui_state_with_game, zh};
    use super::*;
    use crate::core::i18n::UiLanguage;
    use crate::core::shortcuts::close_top_panel;
    use crate::core::state::Screen;

    fn add_event(game: &mut GameState, resolution: EventResolution) -> String {
        record_game_event(
            game,
            GameEventDraft {
                kind: GameEventKind::Military,
                severity: GameEventSeverity::Important,
                scope: GameEventScope::Player,
                title: "军属缝衣".into(),
                summary: "平原军报".into(),
                detail: "地方见闻".into(),
                city_id: Some("pingyuan".into()),
                faction_id: Some("liu_bei".into()),
                officer_id: Some("liu_bei".into()),
                resolution,
            },
        )
    }

    #[test]
    fn long_event_choices_can_be_reached_from_the_fixed_header() {
        for (width, height) in [(1280.0, 820.0), (960.0, 540.0)] {
            for journal in [false, true] {
                let mut state = ui_state_with_game();
                let game = state.game.as_mut().unwrap();
                game.events.clear();
                let choice_label = "公验量器";
                let id = add_event(
                    game,
                    EventResolution::PendingDecision {
                        deadline_turn: 3,
                        default_choice_id: "measure".into(),
                        choices: vec![EventChoice {
                            id: "measure".into(),
                            label: choice_label.into(),
                            description: "府中请粮铺与船户同时带来量器。".into(),
                            outcome_text: String::new(),
                            requirements: EventChoiceRequirements::default(),
                            effects: EventChoiceEffects::default(),
                        }],
                    },
                );
                game.events.last_mut().unwrap().detail = "交趾渡口的故事正文。\n".repeat(70);
                state.screen = Screen::InGame;
                state.events_open = journal;
                state.selected_event_id = Some(id);
                let t = zh();
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
                let ctx = egui::Context::default();
                let mut frame = |events| {
                    ctx.run(
                        egui::RawInput {
                            screen_rect: Some(screen),
                            events,
                            ..Default::default()
                        },
                        |ctx| {
                            if journal {
                                event_center_hud(ctx, &mut state, &t, screen);
                            } else {
                                event_popup_hud(ctx, &mut state, &t, screen);
                            }
                        },
                    )
                };
                for _ in 0..4 {
                    let _ = frame(vec![]);
                }
                let initial = frame(vec![]);
                let shortcut = t.text_args("event-show-choices", &args([("count", "1".into())]));
                let button_pos = visible_text_center(&initial, &shortcut).unwrap_or_else(|| {
                    panic!("shortcut hidden at {width}x{height}, journal={journal}")
                });
                assert!(visible_text_center(&initial, choice_label).is_none());
                let _ = frame(vec![egui::Event::PointerMoved(button_pos)]);
                for pressed in [true, false] {
                    let _ = frame(vec![egui::Event::PointerButton {
                        pos: button_pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    }]);
                }
                let _ = frame(vec![]);
                let _ = frame(vec![]);
                let scrolled = frame(vec![]);
                assert!(
                    visible_text_center(&scrolled, &t.text("event-show-details")).is_some(),
                    "decision view did not open at {width}x{height}, journal={journal}"
                );
                assert!(
                    visible_text_center(&scrolled, choice_label).is_some(),
                    "option hidden after jump at {width}x{height}, journal={journal}"
                );
                assert_eq!(pending_event_count(state.game.as_ref().unwrap()), 1);
            }
        }
    }

    fn visible_text_center(output: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
        output.shapes.iter().find_map(|clipped| {
            let egui::Shape::Text(text) = &clipped.shape else {
                return None;
            };
            let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
            (text.galley.job.text == label && clipped.clip_rect.contains_rect(rect))
                .then_some(rect.center())
        })
    }

    #[test]
    fn journal_filters_search_both_ids_and_names_and_prioritize_pending_decisions() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.events.clear();
        let old = add_event(game, EventResolution::NoneRequired);
        game.turn = 100;
        let urgent = add_event(
            game,
            EventResolution::PendingDecision {
                deadline_turn: 101,
                default_choice_id: "wait".into(),
                choices: vec![],
            },
        );
        let new = add_event(game, EventResolution::NoneRequired);
        let recent = journal_event_ids(game, &Default::default(), &zh());
        assert_eq!(recent, vec![urgent.clone(), new.clone()]);
        for query in [" PINGYUAN ", "刘备", "军属", "LIU_BEI"] {
            assert_eq!(
                journal_event_ids(
                    game,
                    &EventJournalOptions {
                        query: query.into(),
                        ..Default::default()
                    },
                    &zh()
                ),
                recent
            );
        }
        assert_eq!(
            journal_event_ids(
                game,
                &EventJournalOptions {
                    filter: EventJournalFilter::Pending,
                    ..Default::default()
                },
                &zh()
            ),
            vec![urgent.clone()]
        );
        mark_event_viewed(game, &new).unwrap();
        assert_eq!(
            journal_event_ids(
                game,
                &EventJournalOptions {
                    filter: EventJournalFilter::Unread,
                    ..Default::default()
                },
                &zh()
            ),
            vec![urgent, old]
        );
        assert!(
            journal_event_ids(
                game,
                &EventJournalOptions {
                    scope: EventJournalScope::World,
                    ..Default::default()
                },
                &zh()
            )
            .is_empty()
        );
    }

    #[test]
    fn thousands_of_records_remain_searchable_and_have_a_bounded_page() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.events.clear();
        for _ in 0..4001 {
            add_event(game, EventResolution::NoneRequired);
        }
        let ids = journal_event_ids(game, &Default::default(), &zh());
        assert_eq!(ids.len(), 4001);
        assert_eq!(ids.first(), Some(&game.events.last().unwrap().id));
        assert_eq!(
            ids.iter()
                .skip(EVENT_PAGE_SIZE)
                .take(EVENT_PAGE_SIZE)
                .count(),
            30
        );
        assert_eq!(ids.len().div_ceil(EVENT_PAGE_SIZE), 134);
    }

    #[test]
    fn automatic_selection_does_not_acknowledge_records_or_resolve_decisions() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        let urgent = add_event(
            game,
            EventResolution::PendingDecision {
                deadline_turn: 2,
                default_choice_id: "wait".into(),
                choices: vec![],
            },
        );
        add_event(game, EventResolution::NoneRequired);
        let before = game.clone();
        ensure_selected_event(&mut state, &zh());
        assert_eq!(state.selected_event_id, Some(urgent));
        assert_eq!(state.game.as_ref().unwrap(), &before);
        state.selected_event_id = None;
        state.event_journal.query = "no such record".into();
        ensure_selected_event(&mut state, &zh());
        assert!(state.selected_event_id.is_none());
    }

    #[test]
    fn reopening_event_center_focuses_the_next_player_decision() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        let decision = |deadline_turn| EventResolution::PendingDecision {
            deadline_turn,
            default_choice_id: "wait".into(),
            choices: vec![EventChoice {
                id: "wait".into(),
                label: "暂缓".into(),
                description: String::new(),
                outcome_text: "静候回报".into(),
                requirements: EventChoiceRequirements::default(),
                effects: EventChoiceEffects::default(),
            }],
        };
        let turn = game.turn;
        let handled = add_event(game, decision(turn + 1));
        let next = add_event(game, decision(turn + 2));
        add_event(game, decision(turn + 3));
        add_event(game, decision(turn + 1));
        game.events.last_mut().unwrap().scope = GameEventScope::World;
        let t = zh();

        open_pending_event(&mut state, handled.clone());
        state.event_journal.query = "平原".into();
        resolve_event_from_ui(&mut state, &handled, "wait");
        assert!(state.events_open);
        assert!(state.game.as_ref().unwrap().events.iter().any(|event| {
            event.id == handled && matches!(event.resolution, EventResolution::Resolved { .. })
        }));
        ensure_selected_event(&mut state, &t);
        assert_eq!(state.selected_event_id.as_deref(), Some(handled.as_str()));

        toggle_event_center(&mut state, &t);
        assert!(!state.events_open);
        toggle_event_center(&mut state, &t);
        assert!(state.events_open);
        assert_eq!(state.selected_event_id.as_deref(), Some(next.as_str()));
        assert_eq!(state.event_journal.query, "平原");

        toggle_event_center(&mut state, &t);
        state.event_journal.query = "找不到待办的筛选条件".into();
        toggle_event_center(&mut state, &t);
        assert_eq!(state.selected_event_id.as_deref(), Some(next.as_str()));
        assert_eq!(state.event_journal.filter, EventJournalFilter::Pending);
        assert!(state.event_journal.query.is_empty());
    }

    #[test]
    fn escape_closes_the_open_panel_without_dismissing_a_hidden_popup() {
        for journal in [false, true] {
            let mut state = ui_state_with_game();
            state.screen = Screen::InGame;
            add_event(state.game.as_mut().unwrap(), EventResolution::NoneRequired);
            state.events_open = journal;
            state.city_list_open = !journal;
            let before = state.game.clone();
            assert!(state.blocks_event_popup());
            assert!(close_top_panel(&mut state));
            assert!(!state.events_open && !state.city_list_open);
            assert_eq!(state.game, before);
        }
    }

    #[test]
    fn journal_labels_and_dates_are_translated() {
        let mut state = ui_state_with_game();
        add_event(state.game.as_mut().unwrap(), EventResolution::NoneRequired);
        let event = &state.game.as_ref().unwrap().events[0];
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            for filter in [
                EventJournalFilter::Recent,
                EventJournalFilter::Pending,
                EventJournalFilter::Unread,
                EventJournalFilter::All,
            ] {
                assert_ne!(
                    t.text(journal_filter_key(filter)),
                    journal_filter_key(filter)
                );
            }
            for scope in [
                EventJournalScope::All,
                EventJournalScope::Player,
                EventJournalScope::World,
            ] {
                assert_ne!(t.text(journal_scope_key(scope)), journal_scope_key(scope));
            }
            assert!(event_time_label(event, &t).contains("200"));
            for key in [
                "event-open-journal",
                "event-outcome-title",
                "event-search",
                "event-journal-hint",
                "event-mark-filtered-hint",
            ] {
                assert_ne!(t.text(key), key);
            }
        }
    }

    #[test]
    fn story_progress_is_translated_searchable_and_waiting_chapters_remain_visible() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.events.clear();
        let id = add_event(
            game,
            EventResolution::Resolved {
                choice_id: Some("follow".into()),
                label: "继续".into(),
                turn: 1,
            },
        );
        game.events[0].story = Some(StoryRecord {
            chapter: StoryChapter {
                story_id: "test_story".into(),
                title: "旧营薪火".into(),
                chapter: 1,
                subject_officer_id: None,
                next: std::collections::BTreeMap::from([(
                    "follow".into(),
                    StoryLink {
                        template_id: "next".into(),
                        delay_turns: 2,
                    },
                )]),
            },
            previous_event_id: None,
            interruption: None,
            interrupted_turn: None,
        });
        game.turn = 30;
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            let label = story_progress_label(game, &game.events[0], &t);
            assert!(label.contains('3'));
            assert_ne!(label, "story-waiting");
            for query in ["旧营薪火", "test_story"] {
                let options = EventJournalOptions {
                    query: query.into(),
                    ..Default::default()
                };
                assert_eq!(journal_event_ids(game, &options, &t), vec![id.clone()]);
            }
            for key in [
                "story-previous",
                "story-next",
                "story-pending",
                "story-finished",
                "story-branch-end",
            ] {
                assert_ne!(t.text(key), key);
            }
        }
        game.events[0].story.as_mut().unwrap().chapter.next.clear();
        assert!(!story_progress_label(game, &game.events[0], &zh()).is_empty());
        assert!(journal_event_ids(game, &EventJournalOptions::default(), &zh()).is_empty());
    }
}
