use bevy_egui::egui;
use egui_extras::{Size, StripBuilder};
use std::cmp::{Ordering, Reverse};

use crate::game::{
    City, CityId, CityManagementAlert, CityManagementSummary, CityReinforcementOption,
    CommandError, CommandKind, GameState, GameStatus, adjacent_expedition_targets,
    city_defense_forecast, city_garrison_options, city_management_summary,
    city_reinforcement_options, march_forecast_for_faction, queue_rear_development_orders,
    rear_development_orders,
};

use super::super::HUD_MARGIN;
use super::super::actions::open_city;
use super::super::city_intel::city_summary_intel;
use super::super::city_panel::{command_title, competing_expedition_warning, selected_city_panel};
use super::super::i18n::{Translator, args};
use super::super::labels::development_focus_label;
use super::super::map::faction_color;
use super::super::state::{
    CityListFilter, CityListOptions, CityListSort, CityPanelTab, CommandAction, GameUiState,
    ReinforcementView,
};
use super::super::style::{
    modal_title_bar, war_border, war_danger, war_gold, war_panel_frame, war_sub_panel_frame,
    war_success, war_text, war_text_muted, war_warning,
};
pub(super) fn city_list_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.city_list_open {
        ui_state.rear_development_draft = None;
        ui_state.reinforcement_view = None;
        return;
    }

    egui::Area::new(egui::Id::new("hud_city_list_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(
                rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120),
            );
            if response.clicked() {
                ui_state.city_list_open = false;
                ui_state.rear_development_draft = None;
                ui_state.reinforcement_view = None;
            }
        });

    let modal_width = (screen.width() * 0.86)
        .clamp(680.0, 1100.0)
        .min((screen.width() - HUD_MARGIN * 2.0).max(360.0));
    let modal_height = (screen.height() * 0.82)
        .clamp(460.0, 680.0)
        .min((screen.height() - HUD_MARGIN * 2.0).max(320.0));
    egui::Area::new(egui::Id::new("hud_city_list"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(modal_width);
                ui.set_min_height(modal_height);
                if modal_title_bar(ui, t, &t.text("city-list-title")) {
                    ui_state.city_list_open = false;
                    ui_state.rear_development_draft = None;
                    ui_state.reinforcement_view = None;
                    return;
                }
                ui.separator();
                if ui_state.rear_development_draft.is_some() {
                    rear_development_view(ui, ui_state, t, modal_height);
                } else if ui_state.reinforcement_view.is_some() {
                    reinforcement_view(ui, ui_state, t, modal_height);
                } else {
                    city_list(ui, ui_state, t, modal_width, modal_height);
                }
            });
        });
}

pub(super) fn city_drawer_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    if !ui_state.city_drawer_open {
        return;
    }
    let modal_width = (screen.width() - HUD_MARGIN * 2.0).clamp(760.0, 1120.0);
    let modal_height = (screen.height() - HUD_MARGIN * 2.0).clamp(520.0, 760.0);
    egui::Area::new(egui::Id::new("hud_city_drawer"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(modal_width);
                ui.set_min_height(modal_height);
                if modal_title_bar(ui, t, &t.text("command-tent-title")) {
                    ui_state.city_drawer_open = false;
                }
                ui.separator();
                ui.allocate_ui_with_layout(
                    egui::vec2(modal_width, modal_height - 54.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        selected_city_panel(ui, ui_state, t);
                    },
                );
            });
        });
}

pub(super) fn city_list(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    t: &Translator,
    width: f32,
    height: f32,
) {
    let toolbar_top = ui.cursor().top();
    city_list_controls(ui, &mut ui_state.city_list_options, t);
    let Some(game) = &ui_state.game else {
        return;
    };
    if game.status == GameStatus::Running
        && ui_state.city_list_options.filter != CityListFilter::Frontline
        && ui.button(t.text("rear-development-open")).clicked()
    {
        ui_state.rear_development_draft = Some(
            rear_development_orders(game)
                .into_iter()
                .map(|command| (command, true))
                .collect(),
        );
        return;
    }
    let mut rows = match city_management_rows(game, t) {
        Ok(rows) => rows,
        Err(error) => {
            ui.label(error.to_string());
            return;
        }
    };
    let unordered = rows
        .iter()
        .filter(|row| row.player_owned && !row.summary.command_queued)
        .count();
    let attention = rows
        .iter()
        .filter(|row| row.player_owned && !row.summary.alerts.is_empty())
        .count();
    let frontline = ui_state.city_list_options.filter == CityListFilter::Frontline;
    filter_and_sort_rows(&mut rows, &ui_state.city_list_options);
    ui.add(
        egui::Label::new(t.text_args(
            "city-management-count",
            &args([
                ("visible", rows.len().to_string()),
                ("total", game.cities.len().to_string()),
                ("unordered", unordered.to_string()),
                ("attention", attention.to_string()),
            ]),
        ))
        .wrap(),
    );
    ui.add(
        egui::Label::new(
            egui::RichText::new(t.text(if frontline {
                "city-management-frontline-hint"
            } else {
                "city-management-forecast-hint"
            }))
            .size(13.0)
            .color(war_text_muted()),
        )
        .wrap(),
    );
    ui.separator();

    if let Some(row) = visible_selection(&rows, ui_state.selected_city_id.as_deref()) {
        ui_state.selected_city_id = Some(row.city.id.clone());
    }
    let toolbar_height = ui.cursor().top() - toolbar_top;
    let body_height = (height - toolbar_height - 58.0).max(160.0);
    let content_width = ui.available_width().min(width);
    let panel_gap = 12.0;
    let panel_inner_margin_x = 20.0;
    let panel_inner_margin_y = 16.0;
    let list_outer_width = content_width * 0.57;
    let preview_outer_width = (content_width - list_outer_width - panel_gap).max(0.0);
    let list_width = (list_outer_width - panel_inner_margin_x).max(0.0);
    let preview_width = (preview_outer_width - panel_inner_margin_x).max(0.0);
    let panel_inner_height = (body_height - panel_inner_margin_y).max(100.0);
    let mut open_request = None;
    let mut reinforcement_target = None;
    let mut garrison_target = None;

    StripBuilder::new(ui)
        .size(Size::exact(list_outer_width))
        .size(Size::exact(panel_gap))
        .size(Size::exact(preview_outer_width))
        .cell_layout(egui::Layout::top_down(egui::Align::Min))
        .clip(true)
        .horizontal(|mut strip| {
            strip.cell(|ui| {
                ui.set_height(body_height);
                war_sub_panel_frame().show(ui, |ui| {
                    ui.set_width(list_width);
                    egui::ScrollArea::vertical()
                        .id_salt("city_list")
                        .max_height(panel_inner_height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if rows.is_empty() {
                                ui.label(t.text("city-management-empty"));
                            }
                            for row in &rows {
                                let selected = ui_state.selected_city_id.as_deref()
                                    == Some(row.city.id.as_str());
                                let response = city_list_row(ui, row, selected, frontline, t);
                                if response.clicked() {
                                    ui_state.selected_city_id = Some(row.city.id.clone());
                                }
                                if response.double_clicked() {
                                    open_request = Some((
                                        row.city.id.clone(),
                                        frontline.then(|| row.military_action()),
                                    ));
                                }
                            }
                        });
                });
            });

            let preview = visible_selection(&rows, ui_state.selected_city_id.as_deref());

            strip.empty();

            strip.cell(|ui| {
                ui.set_height(body_height);
                war_sub_panel_frame().show(ui, |ui| {
                    ui.set_width(preview_width);
                    ui.set_min_height(panel_inner_height);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    if let Some(row) = preview {
                        if ui
                            .add_sized(
                                [preview_width, 30.0],
                                egui::Button::new(t.text(if frontline {
                                    "city-management-open-military"
                                } else {
                                    "open-command-tent"
                                })),
                            )
                            .clicked()
                        {
                            open_request = Some((
                                row.city.id.clone(),
                                frontline.then(|| row.military_action()),
                            ));
                        }
                        egui::ScrollArea::vertical()
                            .id_salt(("city_management_preview", &row.city.id))
                            .max_height((panel_inner_height - 40.0).max(60.0))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if row.under_threat
                                    && ui.button(t.text("reinforcement-open")).clicked()
                                {
                                    reinforcement_target = Some(row.city.id.clone());
                                }
                                if row.player_owned
                                    && game.status == GameStatus::Running
                                    && ui.button(t.text("garrison-planning-open")).clicked()
                                {
                                    garrison_target = Some(row.city.id.clone());
                                }
                                if frontline
                                    && let Some(target_id) = frontline_targets(ui, game, row, t)
                                {
                                    open_request = Some((
                                        row.city.id.clone(),
                                        Some((CommandAction::Expedition, Some(target_id))),
                                    ));
                                }
                                city_management_preview(ui, row, t);
                            });
                    } else {
                        ui.label(t.text("selected-city-none"));
                    }
                });
            });
        });
    if let Some(target) = reinforcement_target {
        let options = city_reinforcement_options(game, &target);
        ui_state.reinforcement_view = Some(ReinforcementView {
            target_id: target,
            desired_garrison: None,
            options,
        });
    } else if let Some(target) = garrison_target {
        open_garrison_planning(ui_state, target);
    } else if let Some((city_id, military)) = open_request {
        open_list_city(ui_state, city_id, military);
    }
}

pub(super) fn open_garrison_planning(state: &mut GameUiState, target_id: CityId) {
    let Some(game) = state.game.as_ref() else {
        return;
    };
    let Some(city) = game.cities.get(&target_id).filter(|city| {
        game.status == GameStatus::Running && city.faction_id == game.player_faction_id
    }) else {
        return;
    };
    let desired = city.standing_garrison_limit();
    let options = city_garrison_options(game, &target_id, desired);
    state.selected_city_id = Some(target_id.clone());
    state.city_drawer_open = false;
    state.city_list_open = true;
    state.rear_development_draft = None;
    state.reinforcement_view = Some(ReinforcementView {
        target_id,
        desired_garrison: Some(desired),
        options,
    });
}

fn reinforcement_view(ui: &mut egui::Ui, state: &mut GameUiState, t: &Translator, height: f32) {
    let (Some(game), Some(view)) = (&state.game, &mut state.reinforcement_view) else {
        return;
    };
    let target_id = &view.target_id;
    let Some(target) = game.cities.get(target_id) else {
        state.reinforcement_view = None;
        return;
    };
    let title = t.text_args(
        if view.desired_garrison.is_some() {
            "garrison-planning-title"
        } else {
            "reinforcement-title"
        },
        &args([("city", target.name.clone())]),
    );
    ui.heading(title);
    if let Some(desired) = &mut view.desired_garrison {
        ui.horizontal_wrapped(|ui| {
            ui.label(t.text_args(
                "garrison-planning-target",
                &args([("troops", target.troops.total().to_string())]),
            ));
            if ui
                .add(
                    egui::DragValue::new(desired)
                        .range(0..=u32::MAX)
                        .speed(100.0),
                )
                .changed()
            {
                view.options = city_garrison_options(game, target_id, *desired);
            }
        });
        ui.colored_label(war_text_muted(), t.text("garrison-planning-hint"));
    }
    if view.options.is_empty() {
        ui.label(t.text(if view.desired_garrison.is_some() {
            "garrison-planning-empty"
        } else {
            "reinforcement-empty"
        }));
    } else if view.desired_garrison.is_none() {
        ui.colored_label(war_text_muted(), t.text("reinforcement-hint"));
    }
    ui.separator();
    let mut chosen = None;
    let max_height = if view.desired_garrison.is_some() {
        height - 205.0
    } else {
        height - 150.0
    };
    egui::ScrollArea::vertical()
        .id_salt(("city_reinforcement", target_id))
        .max_height(max_height.max(90.0))
        .show(ui, |ui| {
            for option in &view.options {
                let Some((source, officer)) = game
                    .cities
                    .get(&option.source_city_id)
                    .zip(game.officers.get(&option.officer_id))
                else {
                    continue;
                };
                let label = t.text_args(
                    "reinforcement-option",
                    &args([
                        ("city", source.name.clone()),
                        ("officer", officer.name.clone()),
                        ("troops", option.troops.total().to_string()),
                        ("remaining", option.remaining_garrison.to_string()),
                        ("officers", option.remaining_officers.to_string()),
                    ]),
                );
                let year = option.march.arrival_year.to_string();
                let month = option.march.arrival_month.to_string();
                let date = match option.timing {
                    Some(timing) => t.text_args(
                        "reinforcement-arrival",
                        &args([
                            ("year", year),
                            ("month", month),
                            (
                                "timing",
                                t.text(match timing {
                                    Ordering::Less => "reinforcement-before",
                                    Ordering::Equal => "reinforcement-same-month",
                                    Ordering::Greater => "reinforcement-later",
                                }),
                            ),
                        ]),
                    ),
                    None => t.text_args(
                        "garrison-planning-arrival",
                        &args([("year", year), ("month", month)]),
                    ),
                };
                ui.push_id(&source.id, |ui| {
                    if ui.button(label).clicked() {
                        chosen = Some(option.clone());
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(war_text_muted(), date);
                        if option.source_borders_other_faction {
                            ui.colored_label(war_warning(), t.text("reinforcement-source-border"));
                        }
                        if option.remaining_officers == 0 {
                            ui.colored_label(
                                war_warning(),
                                t.text("reinforcement-no-officer-left"),
                            );
                        }
                    });
                    ui.separator();
                });
            }
        });
    if let Some(option) = chosen {
        let target_id = target_id.clone();
        open_reinforcement_transfer(state, target_id, option);
    } else if ui.button(t.text("rear-development-back")).clicked() {
        state.reinforcement_view = None;
    }
}

fn open_reinforcement_transfer(
    state: &mut GameUiState,
    target_id: CityId,
    option: CityReinforcementOption,
) {
    state.reinforcement_view = None;
    state
        .selected_officers
        .insert(option.source_city_id.clone(), option.officer_id);
    open_list_city(
        state,
        option.source_city_id,
        Some((CommandAction::Transfer, None)),
    );
    state.selected_transfer_target = Some(target_id);
    state.transfer_troops = option.troops;
    state.transfer_resources = Default::default();
    state.transfer_stock = Default::default();
    state.transfer_officer_ids.clear();
}

fn rear_development_view(
    ui: &mut egui::Ui,
    ui_state: &mut GameUiState,
    t: &Translator,
    height: f32,
) {
    let (Some(game), Some(draft)) = (&mut ui_state.game, &mut ui_state.rear_development_draft)
    else {
        return;
    };
    ui.heading(t.text("rear-development-open"));
    ui.label(t.text("rear-development-hint"));
    ui.separator();
    if draft.is_empty() {
        ui.label(t.text("rear-development-empty"));
    } else {
        egui::ScrollArea::vertical()
            .id_salt("rear_development_draft")
            .max_height((height - 155.0).max(90.0))
            .show(ui, |ui| {
                for (command, selected) in draft.iter_mut() {
                    let CommandKind::Develop { focus } = &command.kind else {
                        continue;
                    };
                    let Some((city, officer)) = game.cities.get(&command.city_id).zip(
                        command
                            .officer_id
                            .as_ref()
                            .and_then(|id| game.officers.get(id)),
                    ) else {
                        continue;
                    };
                    ui.push_id(&command.city_id, |ui| {
                        ui.checkbox(
                            selected,
                            t.text_args(
                                "rear-development-row",
                                &args([
                                    ("city", city.name.clone()),
                                    ("officer", officer.name.clone()),
                                    ("focus", development_focus_label(t, focus)),
                                ]),
                            ),
                        );
                    });
                }
            });
    }
    ui.separator();
    let count = draft.iter().filter(|(_, selected)| *selected).count();
    let mut close = false;
    ui.horizontal_wrapped(|ui| {
        if ui.button(t.text("rear-development-back")).clicked() {
            close = true;
        }
        if ui
            .add_enabled(
                count > 0,
                egui::Button::new(t.text_args(
                    "rear-development-submit",
                    &args([("count", count.to_string())]),
                )),
            )
            .clicked()
        {
            let selected: Vec<_> = draft
                .iter()
                .filter(|(_, selected)| *selected)
                .map(|(command, _)| command.clone())
                .collect();
            let queued = queue_rear_development_orders(game, &selected);
            ui_state.message = if queued == count {
                t.text_args(
                    "rear-development-result",
                    &args([("queued", queued.to_string())]),
                )
            } else {
                t.text_args(
                    "rear-development-result-partial",
                    &args([
                        ("queued", queued.to_string()),
                        ("skipped", (count - queued).to_string()),
                    ]),
                )
            };
            ui_state.city_list_open = false;
            ui_state.pending_orders_open = true;
            close = true;
        }
    });
    if close {
        ui_state.rear_development_draft = None;
    }
}

fn open_list_city(
    ui_state: &mut GameUiState,
    city_id: CityId,
    military: Option<(CommandAction, Option<CityId>)>,
) {
    open_city(ui_state, city_id);
    ui_state.city_list_open = false;
    if let Some((action, target)) = military {
        ui_state.selected_city_tab = CityPanelTab::Military;
        ui_state.selected_command_action = action;
        ui_state.selected_expedition_target = target;
    }
}

struct CityManagementRow<'a> {
    city: &'a City,
    faction_name: String,
    color: egui::Color32,
    player_owned: bool,
    summary: CityManagementSummary,
    command_label: String,
    adjacent_targets: Vec<&'a City>,
    under_threat: bool,
    frontline_ready: bool,
}

impl CityManagementRow<'_> {
    fn military_action(&self) -> (CommandAction, Option<CityId>) {
        if self.summary.besieging_armies > 0 {
            (CommandAction::Sortie, None)
        } else if self.summary.incoming_armies > 0 {
            (CommandAction::Transfer, None)
        } else {
            (
                CommandAction::Expedition,
                self.adjacent_targets.first().map(|city| city.id.clone()),
            )
        }
    }
}

fn city_management_rows<'a>(
    game: &'a GameState,
    t: &Translator,
) -> Result<Vec<CityManagementRow<'a>>, CommandError> {
    game.cities
        .values()
        .map(|city| {
            let faction = game.factions.get(&city.faction_id);
            let command_label = game
                .pending_commands
                .iter()
                .find(|command| {
                    command.city_id == city.id && command.issuer_faction_id == city.faction_id
                })
                .map(|command| command_title(command, t))
                .unwrap_or_else(|| t.text("city-management-unordered"));
            let summary = city_management_summary(game, &city.id)?;
            let player_owned = city.faction_id == game.player_faction_id;
            let adjacent_targets = if player_owned && game.status == GameStatus::Running {
                adjacent_expedition_targets(game, city)
            } else {
                Vec::new()
            };
            let under_threat = player_owned
                && game.status == GameStatus::Running
                && city_defense_forecast(game, city)
                    .first_contact_turn
                    .is_some();
            let frontline_ready = under_threat
                || (can_prepare_expedition(city, &summary) && !adjacent_targets.is_empty());
            Ok(CityManagementRow {
                city,
                faction_name: faction
                    .map(|faction| faction.name.clone())
                    .unwrap_or_else(|| t.text("unknown")),
                color: faction.map(faction_color).unwrap_or_else(war_border),
                player_owned,
                summary,
                command_label,
                adjacent_targets,
                under_threat,
                frontline_ready,
            })
        })
        .collect()
}

fn can_prepare_expedition(city: &City, summary: &CityManagementSummary) -> bool {
    !summary.command_queued
        && summary.besieging_armies == 0
        && summary.idle_officers > 0
        && !city.troops.is_empty()
        && summary.available_resources.food > 0
}

fn filter_and_sort_rows(rows: &mut Vec<CityManagementRow<'_>>, options: &CityListOptions) {
    let query = options.query.trim().to_lowercase();
    rows.retain(|row| {
        let matches_filter = match options.filter {
            CityListFilter::All => true,
            CityListFilter::Owned => row.player_owned,
            CityListFilter::Unordered => row.player_owned && !row.summary.command_queued,
            CityListFilter::Frontline => row.frontline_ready,
            CityListFilter::Attention => row.player_owned && !row.summary.alerts.is_empty(),
            CityListFilter::NoLocalOfficers => row.player_owned && row.summary.local_officers == 0,
        };
        matches_filter
            && (query.is_empty()
                || [
                    &row.city.name,
                    &row.city.id,
                    &row.faction_name,
                    &row.city.faction_id,
                ]
                .iter()
                .any(|value| value.to_lowercase().contains(&query)))
    });
    rows.sort_by(|a, b| {
        let order = match options.sort {
            CityListSort::Attention => attention_priority(&a.summary)
                .cmp(&attention_priority(&b.summary))
                .then_with(|| b.summary.alerts.len().cmp(&a.summary.alerts.len())),
            CityListSort::Name => std::cmp::Ordering::Equal,
            CityListSort::GoldBalance => a
                .summary
                .projection
                .net_gold
                .cmp(&b.summary.projection.net_gold),
            CityListSort::FoodBalance => a
                .summary
                .projection
                .net_food
                .cmp(&b.summary.projection.net_food),
            CityListSort::IdleOfficers => {
                Reverse(a.summary.idle_officers).cmp(&Reverse(b.summary.idle_officers))
            }
        };
        order
            .then_with(|| a.city.name.cmp(&b.city.name))
            .then_with(|| a.city.id.cmp(&b.city.id))
    });
}

pub(super) fn attention_priority(summary: &CityManagementSummary) -> u8 {
    summary
        .alerts
        .iter()
        .map(|alert| match alert {
            CityManagementAlert::UnderSiege => 0,
            CityManagementAlert::GoldShortfall
            | CityManagementAlert::FoodShortfall
            | CityManagementAlert::MaterialsShortfall => 1,
            CityManagementAlert::IncomingArmy => 2,
            CityManagementAlert::LowOrder => 3,
            CityManagementAlert::NoLocalOfficers => 4,
        })
        .min()
        .unwrap_or(5)
}

fn visible_selection<'a, 'g>(
    rows: &'a [CityManagementRow<'g>],
    selected: Option<&str>,
) -> Option<&'a CityManagementRow<'g>> {
    rows.iter()
        .find(|row| Some(row.city.id.as_str()) == selected)
        .or_else(|| rows.first())
}

fn city_list_controls(ui: &mut egui::Ui, options: &mut CityListOptions, t: &Translator) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut options.query)
                .id_salt("city_management_search")
                .hint_text(t.text("city-management-search"))
                .desired_width((ui.available_width() - 150.0).max(120.0)),
        );
        if ui.button(t.text("city-management-reset")).clicked() {
            *options = CityListOptions::default();
        }
    });
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt("city_management_filter")
            .width(190.0)
            .selected_text(t.text(filter_key(options.filter)))
            .show_ui(ui, |ui| {
                for filter in [
                    CityListFilter::Owned,
                    CityListFilter::Unordered,
                    CityListFilter::Frontline,
                    CityListFilter::Attention,
                    CityListFilter::NoLocalOfficers,
                    CityListFilter::All,
                ] {
                    ui.selectable_value(&mut options.filter, filter, t.text(filter_key(filter)));
                }
            });
        egui::ComboBox::from_id_salt("city_management_sort")
            .width(220.0)
            .selected_text(t.text(sort_key(options.sort)))
            .show_ui(ui, |ui| {
                for sort in [
                    CityListSort::Attention,
                    CityListSort::Name,
                    CityListSort::GoldBalance,
                    CityListSort::FoodBalance,
                    CityListSort::IdleOfficers,
                ] {
                    ui.selectable_value(&mut options.sort, sort, t.text(sort_key(sort)));
                }
            });
    });
}

fn filter_key(filter: CityListFilter) -> &'static str {
    match filter {
        CityListFilter::Owned => "city-management-filter-owned",
        CityListFilter::Unordered => "city-management-filter-unordered",
        CityListFilter::Frontline => "city-management-filter-frontline",
        CityListFilter::Attention => "city-management-filter-attention",
        CityListFilter::NoLocalOfficers => "city-management-filter-unstaffed",
        CityListFilter::All => "city-management-filter-all",
    }
}

fn sort_key(sort: CityListSort) -> &'static str {
    match sort {
        CityListSort::Attention => "city-management-sort-attention",
        CityListSort::Name => "city-management-sort-name",
        CityListSort::GoldBalance => "city-management-sort-gold",
        CityListSort::FoodBalance => "city-management-sort-food",
        CityListSort::IdleOfficers => "city-management-sort-idle",
    }
}

pub(super) fn alert_label(
    alert: CityManagementAlert,
    summary: &CityManagementSummary,
    t: &Translator,
) -> String {
    let key = match alert {
        CityManagementAlert::UnderSiege => "city-management-alert-siege",
        CityManagementAlert::GoldShortfall => "city-management-alert-gold",
        CityManagementAlert::FoodShortfall => "city-management-alert-food",
        CityManagementAlert::MaterialsShortfall => "city-management-alert-materials",
        CityManagementAlert::IncomingArmy if summary.next_enemy_arrival_months == Some(0) => {
            "city-management-alert-incoming-this-month"
        }
        CityManagementAlert::IncomingArmy => "city-management-alert-incoming",
        CityManagementAlert::LowOrder => "city-management-alert-order",
        CityManagementAlert::NoLocalOfficers => "city-management-alert-unstaffed",
    };
    t.text_args(
        key,
        &args([
            ("sieges", summary.besieging_armies.to_string()),
            ("armies", summary.incoming_armies.to_string()),
            (
                "months",
                summary
                    .next_enemy_arrival_months
                    .unwrap_or_default()
                    .to_string(),
            ),
        ]),
    )
}

fn staffing_label(row: &CityManagementRow<'_>, t: &Translator) -> String {
    t.text_args(
        "city-management-staff",
        &args([
            ("idle", row.summary.idle_officers.to_string()),
            ("total", row.summary.local_officers.to_string()),
            ("command", row.command_label.clone()),
        ]),
    )
}

fn city_list_row(
    ui: &mut egui::Ui,
    row: &CityManagementRow<'_>,
    selected: bool,
    frontline: bool,
    t: &Translator,
) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    let mut line = |text: String, size: f32, color: egui::Color32| {
        job.append(
            &text,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(size),
                color,
                ..Default::default()
            },
        );
    };
    line(
        format!("{} · {}\n", row.city.name, row.faction_name),
        18.0,
        if selected { war_gold() } else { war_text() },
    );
    line(
        format!(
            "{}\n",
            t.text_args(
                "city-management-stocks",
                &args([
                    ("gold", row.city.gold.to_string()),
                    ("food", row.city.food.to_string()),
                    ("materials", row.city.materials.to_string()),
                    ("troops", row.city.troops.total().to_string()),
                ])
            )
        ),
        14.0,
        war_text_muted(),
    );
    line(
        format!(
            "{}\n",
            t.text_args(
                "city-management-balance",
                &args([
                    ("gold", format!("{:+}", row.summary.projection.net_gold)),
                    ("food", format!("{:+}", row.summary.projection.net_food)),
                    (
                        "materials",
                        format!("{:+}", row.summary.projection.net_materials)
                    ),
                ])
            )
        ),
        14.0,
        war_text(),
    );
    line(staffing_label(row, t), 14.0, war_text());
    if frontline && !row.adjacent_targets.is_empty() {
        line(
            format!(
                "\n{}",
                t.text_args(
                    "city-management-nearby-target-count",
                    &args([("count", row.adjacent_targets.len().to_string())]),
                )
            ),
            14.0,
            war_text_muted(),
        );
    }
    if !row.summary.alerts.is_empty() {
        let alerts = row
            .summary
            .alerts
            .iter()
            .map(|alert| alert_label(*alert, &row.summary, t))
            .collect::<Vec<_>>()
            .join(" · ");
        line(format!("\n{alerts}"), 14.0, war_warning());
    }
    ui.add(
        egui::Button::new(job)
            .wrap()
            .selected(selected)
            .min_size(egui::vec2(ui.available_width(), 104.0))
            .stroke(egui::Stroke::new(
                if selected { 1.6 } else { 1.0_f32 },
                if selected {
                    war_gold()
                } else {
                    row.color.gamma_multiply(0.65)
                },
            )),
    )
}

fn frontline_targets(
    ui: &mut egui::Ui,
    game: &GameState,
    row: &CityManagementRow<'_>,
    t: &Translator,
) -> Option<CityId> {
    if row.adjacent_targets.is_empty() {
        return None;
    }
    ui.strong(t.text("city-management-nearby-targets"));
    let can_prepare = can_prepare_expedition(row.city, &row.summary);
    let mut selected = None;
    for target in &row.adjacent_targets {
        let Some(march) =
            march_forecast_for_faction(game, &row.city.faction_id, &row.city.id, &target.id, true)
        else {
            continue;
        };
        ui.push_id(&target.id, |ui| {
            let label = t.text_args(
                "city-management-prepare-expedition",
                &args([("city", target.name.clone())]),
            );
            if ui
                .add_enabled(can_prepare, egui::Button::new(label))
                .clicked()
            {
                selected = Some(target.id.clone());
            }
            ui.label(t.text_args(
                "city-management-target-intel",
                &args([
                    ("troops", target.troops.total().to_string()),
                    ("defense", target.defense.to_string()),
                    ("year", march.arrival_year.to_string()),
                    ("month", march.arrival_month.to_string()),
                ]),
            ));
            if let Some(warning) = competing_expedition_warning(
                game,
                &row.city.faction_id,
                &target.id,
                march.arrival_turn,
                t,
            ) {
                ui.colored_label(war_warning(), warning);
            }
            ui.separator();
        });
    }
    selected
}

fn city_management_preview(ui: &mut egui::Ui, row: &CityManagementRow<'_>, t: &Translator) {
    city_summary_intel(ui, row.city, &row.faction_name, t);
    ui.separator();
    ui.label(staffing_label(row, t))
        .on_hover_text(t.text("city-management-staff-hint"));
    ui.label(t.text_args(
        "city-management-order",
        &args([("order", row.city.order.to_string())]),
    ));
    ui.label(t.text_args(
        "resource-available-after-orders",
        &args([
            ("gold", row.summary.available_resources.gold.to_string()),
            ("food", row.summary.available_resources.food.to_string()),
            (
                "materials",
                row.summary.available_resources.materials.to_string(),
            ),
        ]),
    ));
    for alert in &row.summary.alerts {
        ui.colored_label(war_warning(), alert_label(*alert, &row.summary, t));
    }
    ui.label(
        egui::RichText::new(t.text("city-management-alert-hint"))
            .size(13.0)
            .color(war_text_muted()),
    );
    ui.separator();
    ui.strong(t.text("city-section-monthly-trend"));
    let projection = &row.summary.projection;
    egui::Grid::new(("city_management_monthly", &row.city.id))
        .num_columns(2)
        .min_col_width(120.0)
        .spacing(egui::vec2(16.0, 6.0))
        .show(ui, |ui| {
            for (key, value) in [
                ("resource-gold", projection.net_gold),
                ("resource-food", projection.net_food),
                ("resource-materials", projection.net_materials),
                ("resource-population", projection.population_delta),
                ("resource-troops", projection.troop_delta),
                ("resource-wounded-recovery", projection.wounded_recovery),
            ] {
                ui.add(egui::Label::new(t.text(key)).wrap_mode(egui::TextWrapMode::Extend));
                ui.add(
                    egui::Label::new(egui::RichText::new(format!("{value:+}")).color(
                        if value < 0 {
                            war_danger()
                        } else {
                            war_success()
                        },
                    ))
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
                ui.end_row();
            }
        });
    ui.label(t.text("city-manpower-hint"));
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{ui_state_with_game, zh};
    use super::*;
    use crate::core::actions::enter_game;
    use crate::core::i18n::UiLanguage;
    use crate::game::{
        ArmyMovement, ArmyMovementKind, Command, CommandKind, DevelopmentFocus,
        OfficerRecruitmentTask, ResourceBundle, Road, StockCargo, TroopPool, queue_player_command,
    };

    #[test]
    fn city_search_covers_chinese_names_and_case_insensitive_ids() {
        let state = ui_state_with_game();
        let game = state.game.as_ref().unwrap();
        for query in ["平原", " PINGYUAN "] {
            let mut rows = city_management_rows(game, &zh()).unwrap();
            filter_and_sort_rows(
                &mut rows,
                &CityListOptions {
                    query: query.into(),
                    ..Default::default()
                },
            );
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].city.id, "pingyuan");
        }
        for query in ["曹操", " CAO_CAO "] {
            let mut rows = city_management_rows(game, &zh()).unwrap();
            filter_and_sort_rows(
                &mut rows,
                &CityListOptions {
                    query: query.into(),
                    filter: CityListFilter::All,
                    ..Default::default()
                },
            );
            assert!(!rows.is_empty());
            assert!(rows.iter().all(|row| row.city.faction_id == "cao_cao"));
        }
    }

    #[test]
    fn management_filters_keep_enemy_cities_out_of_player_worklists() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.cities.get_mut("xiapi").unwrap().faction_id = "liu_bei".into();
        for officer in game.officers.values_mut() {
            if officer.city_id.as_deref() == Some("xiapi") {
                officer.city_id = None;
            }
        }
        game.cities.get_mut("pingyuan").unwrap().order = 44;
        queue_player_command(
            game,
            Command {
                issuer_faction_id: "liu_bei".into(),
                city_id: "pingyuan".into(),
                officer_id: Some("liu_bei".into()),
                kind: CommandKind::Develop {
                    focus: DevelopmentFocus::Order,
                },
            },
        )
        .unwrap();
        for filter in [
            CityListFilter::Owned,
            CityListFilter::Unordered,
            CityListFilter::Attention,
            CityListFilter::NoLocalOfficers,
        ] {
            let mut rows = city_management_rows(game, &zh()).unwrap();
            filter_and_sort_rows(
                &mut rows,
                &CityListOptions {
                    filter,
                    ..Default::default()
                },
            );
            assert!(rows.iter().all(|row| row.player_owned));
            assert!(rows.iter().any(|row| row.city.id == "xiapi"));
            assert_eq!(
                rows.iter().any(|row| row.city.id == "pingyuan"),
                matches!(filter, CityListFilter::Owned | CityListFilter::Attention)
            );
        }
    }

    #[test]
    fn frontline_follows_roads_treaties_and_this_months_available_officers() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.roads = vec![Road {
            from: "xuchang".into(),
            to: "pingyuan".into(),
        }];
        let options = CityListOptions {
            filter: CityListFilter::Frontline,
            ..Default::default()
        };
        let listed = |game: &GameState| {
            let mut rows = city_management_rows(game, &zh()).unwrap();
            filter_and_sort_rows(&mut rows, &options);
            rows.iter().any(|row| row.city.id == "pingyuan")
        };
        assert!(listed(game));

        let food = game.cities["pingyuan"].food;
        game.cities.get_mut("pingyuan").unwrap().food = 0;
        assert!(!listed(game));
        game.cities.get_mut("pingyuan").unwrap().food = food;

        game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(game.turn);
        assert!(!listed(game));
        game.relation_mut("liu_bei", "cao_cao").truce_until_turn = None;

        game.army_movements.push(ArmyMovement {
            kind: ArmyMovementKind::Expedition,
            issuer_faction_id: "sun_quan".into(),
            source_city_id: "jianye".into(),
            target_city_id: "xuchang".into(),
            commander_id: "zhou_yu".into(),
            officer_ids: vec!["zhou_yu".into()],
            troops: TroopPool::from_total(1_000),
            cargo: ResourceBundle::default(),
            stock: StockCargo::default(),
            stock_delivery_waiting: false,
            food_supply: 1_000,
            wounded_troops: TroopPool::default(),
            assignments: vec![],
            siege_started_turn: Some(game.turn),
            training: 50,
            distance_li: 500,
            departure_turn: game.turn,
            arrival_turn: game.turn,
        });
        assert!(!listed(game));
        let army = game.army_movements.last_mut().unwrap();
        army.target_city_id = "pingyuan".into();
        army.siege_started_turn = None;
        army.arrival_turn = game.turn + 1;
        game.relation_mut("liu_bei", "cao_cao").truce_until_turn = Some(game.turn);
        assert!(listed(game));
        game.army_movements.last_mut().unwrap().siege_started_turn = Some(game.turn);
        game.army_movements.last_mut().unwrap().arrival_turn = game.turn;
        let rows = city_management_rows(game, &zh()).unwrap();
        let row = rows.iter().find(|row| row.city.id == "pingyuan").unwrap();
        assert_eq!(row.military_action(), (CommandAction::Sortie, None));

        let queued = Command {
            issuer_faction_id: "liu_bei".into(),
            city_id: "pingyuan".into(),
            officer_id: Some("liu_bei".into()),
            kind: CommandKind::Train,
        };
        queue_player_command(game, queued).unwrap();
        assert!(listed(game));
        game.pending_commands.clear();
        let busy = game
            .officers_in_city("pingyuan")
            .into_iter()
            .filter(|officer| officer.faction_id == "liu_bei")
            .map(|officer| OfficerRecruitmentTask {
                id: officer.id.clone(),
                issuer_faction_id: "liu_bei".into(),
                source_city_id: "pingyuan".into(),
                recruiter_officer_id: officer.id.clone(),
                target_officer_id: "cao_cao".into(),
                progress: 0,
                attempt_months: 0,
                started_turn: game.turn,
            })
            .collect();
        game.officer_recruitments = busy;
        assert!(listed(game));
        game.officer_recruitments.clear();
        assert!(listed(game));
        game.cities.get_mut("pingyuan").unwrap().faction_id = "cao_cao".into();
        assert!(!listed(game));
    }

    #[test]
    fn opening_a_frontline_city_preselects_an_adjacent_target_without_queuing_an_order() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        game.roads = vec![Road {
            from: "pingyuan".into(),
            to: "xuchang".into(),
        }];
        let rows = city_management_rows(game, &zh()).unwrap();
        let row = rows.iter().find(|row| row.city.id == "pingyuan").unwrap();
        assert!(row.frontline_ready);
        let action = row.military_action();
        state.city_list_open = true;
        open_list_city(&mut state, "pingyuan".into(), Some(action));
        assert!(state.city_drawer_open && !state.city_list_open);
        assert_eq!(state.selected_city_id.as_deref(), Some("pingyuan"));
        assert_eq!(state.selected_city_tab, CityPanelTab::Military);
        assert_eq!(state.selected_command_action, CommandAction::Expedition);
        assert_eq!(state.selected_expedition_target.as_deref(), Some("xuchang"));
        assert!(state.game.as_ref().unwrap().pending_commands.is_empty());
    }

    #[test]
    fn frontline_compares_targets_and_opens_the_clicked_expedition_draft() {
        let mut state = ui_state_with_game();
        state.city_list_open = true;
        state.city_list_options.filter = CityListFilter::Frontline;
        state.selected_city_id = Some("pingyuan".into());
        let game = state.game.as_mut().unwrap();
        game.diplomacy.clear();
        game.roads = ["xuchang", "ye"]
            .into_iter()
            .map(|target| Road {
                from: "pingyuan".into(),
                to: target.into(),
            })
            .collect();
        let targets = adjacent_expedition_targets(game, &game.cities["pingyuan"]);
        assert_eq!(targets.len(), 2);
        let target_id = targets[1].id.clone();
        let target_name = targets[1].name.clone();
        let target = game.cities.get_mut(&target_id).unwrap();
        target.troops = TroopPool::new(4321, 0, 0);
        target.defense = 67;
        let march =
            march_forecast_for_faction(game, "liu_bei", "pingyuan", &target_id, true).unwrap();
        game.army_movements.push(ArmyMovement {
            kind: ArmyMovementKind::Expedition,
            issuer_faction_id: "sun_quan".into(),
            source_city_id: "jianye".into(),
            target_city_id: target_id.clone(),
            commander_id: "sun_quan".into(),
            officer_ids: vec![],
            troops: TroopPool::new(1000, 0, 0),
            cargo: ResourceBundle::default(),
            stock: StockCargo::default(),
            stock_delivery_waiting: false,
            food_supply: 100,
            wounded_troops: TroopPool::default(),
            assignments: vec![],
            siege_started_turn: None,
            training: 70,
            distance_li: 600,
            departure_turn: game.turn,
            arrival_turn: march.arrival_turn,
        });
        let t = zh();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 820.0));
        let ctx = egui::Context::default();
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| city_list_hud(ctx, &mut state, &t, screen),
            )
        };
        for _ in 0..4 {
            let _ = frame(vec![]);
        }
        let output = frame(vec![]);
        let visible_text = |predicate: &dyn Fn(&str) -> bool| {
            output.shapes.iter().find_map(|shape| {
                let egui::Shape::Text(text) = &shape.shape else {
                    return None;
                };
                let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                (predicate(&text.galley.job.text) && shape.clip_rect.contains_rect(rect))
                    .then_some(rect.center())
            })
        };
        let summary = format!(
            "驻军 4321 · 城防 67 · 预计 {} 年 {} 月末抵达",
            march.arrival_year, march.arrival_month
        );
        assert!(visible_text(&|text| text == summary).is_some());
        assert!(visible_text(&|text| text.contains("先到或同月抵达")).is_some());
        let action = format!("出征 {target_name}");
        let button_pos = visible_text(&|text| text == action).unwrap();
        let _ = frame(vec![egui::Event::PointerMoved(button_pos)]);
        for pressed in [true, false] {
            let _ = frame(vec![egui::Event::PointerButton {
                pos: button_pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        assert!(state.city_drawer_open && !state.city_list_open);
        assert_eq!(state.selected_city_id.as_deref(), Some("pingyuan"));
        assert_eq!(state.selected_command_action, CommandAction::Expedition);
        assert_eq!(state.selected_expedition_target, Some(target_id));
        assert!(state.game.as_ref().unwrap().pending_commands.is_empty());
    }

    #[test]
    fn choosing_reinforcements_overwrites_old_transfer_fields_without_queuing() {
        let mut state = ui_state_with_game();
        state.city_list_open = true;
        state.transfer_resources.gold = 100;
        state.transfer_officer_ids.insert("zhang_fei".into());
        let troops = TroopPool::from_total(750);
        let option = CityReinforcementOption {
            source_city_id: "pingyuan".into(),
            officer_id: "guan_yu".into(),
            troops,
            remaining_garrison: 1_500,
            remaining_officers: 1,
            source_borders_other_faction: false,
            march: crate::game::MarchForecast {
                city_ids: vec!["pingyuan".into(), "xuchang".into()],
                distance_li: 500,
                travel_months: 1,
                arrival_turn: 2,
                arrival_year: 200,
                arrival_month: 2,
            },
            timing: Some(Ordering::Less),
        };
        open_reinforcement_transfer(&mut state, "xuchang".into(), option);
        assert!(state.city_drawer_open && !state.city_list_open);
        assert_eq!(state.selected_city_id.as_deref(), Some("pingyuan"));
        assert_eq!(state.selected_city_tab, CityPanelTab::Military);
        assert_eq!(state.selected_command_action, CommandAction::Transfer);
        assert_eq!(state.selected_transfer_target.as_deref(), Some("xuchang"));
        assert_eq!(state.selected_officers["pingyuan"], "guan_yu");
        assert_eq!(state.transfer_troops, troops);
        assert!(state.transfer_resources.is_empty());
        assert!(state.transfer_stock.is_empty());
        assert!(state.transfer_officer_ids.is_empty());
        assert!(state.game.as_ref().unwrap().pending_commands.is_empty());
    }

    #[test]
    fn filtering_selects_a_visible_city_and_empty_search_has_no_preview() {
        let state = ui_state_with_game();
        let game = state.game.as_ref().unwrap();
        let mut rows = city_management_rows(game, &zh()).unwrap();
        filter_and_sort_rows(
            &mut rows,
            &CityListOptions {
                filter: CityListFilter::All,
                query: "XIAPI".into(),
                ..Default::default()
            },
        );
        assert_eq!(
            visible_selection(&rows, Some("pingyuan")).unwrap().city.id,
            "xiapi"
        );
        filter_and_sort_rows(
            &mut rows,
            &CityListOptions {
                query: "no_such_city".into(),
                ..Default::default()
            },
        );
        assert!(visible_selection(&rows, Some("xiapi")).is_none());
    }

    #[test]
    fn balance_and_staff_sorts_follow_labels_with_stable_ties() {
        let state = ui_state_with_game();
        let game = state.game.as_ref().unwrap();
        for sort in [
            CityListSort::GoldBalance,
            CityListSort::FoodBalance,
            CityListSort::IdleOfficers,
            CityListSort::Attention,
        ] {
            let mut rows = city_management_rows(game, &zh()).unwrap();
            let options = CityListOptions {
                filter: CityListFilter::All,
                sort,
                ..Default::default()
            };
            filter_and_sort_rows(&mut rows, &options);
            assert!(rows.windows(2).all(|pair| match sort {
                CityListSort::GoldBalance =>
                    pair[0].summary.projection.net_gold <= pair[1].summary.projection.net_gold,
                CityListSort::FoodBalance =>
                    pair[0].summary.projection.net_food <= pair[1].summary.projection.net_food,
                CityListSort::IdleOfficers =>
                    pair[0].summary.idle_officers >= pair[1].summary.idle_officers,
                CityListSort::Attention =>
                    attention_priority(&pair[0].summary) <= attention_priority(&pair[1].summary),
                CityListSort::Name => unreachable!(),
            }));
            let first: Vec<_> = rows.iter().map(|row| row.city.id.clone()).collect();
            rows.reverse();
            filter_and_sort_rows(&mut rows, &options);
            assert_eq!(
                first,
                rows.iter()
                    .map(|row| row.city.id.clone())
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn entering_a_game_resets_management_filters() {
        let mut state = ui_state_with_game();
        state.city_list_options = CityListOptions {
            query: "old campaign".into(),
            filter: CityListFilter::All,
            sort: CityListSort::Name,
        };
        let game = state.game.take().unwrap();
        enter_game(&mut state, game, String::new());
        assert_eq!(state.city_list_options, CityListOptions::default());
    }

    #[test]
    fn management_copy_and_queued_command_are_localized() {
        let mut state = ui_state_with_game();
        let game = state.game.as_mut().unwrap();
        queue_player_command(
            game,
            Command {
                issuer_faction_id: "liu_bei".into(),
                city_id: "pingyuan".into(),
                officer_id: Some("liu_bei".into()),
                kind: CommandKind::Train,
            },
        )
        .unwrap();
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            let rows = city_management_rows(game, &t).unwrap();
            let row = rows.iter().find(|row| row.city.id == "pingyuan").unwrap();
            assert_eq!(row.command_label, t.text("command-train"));
            assert!(!staffing_label(row, &t).contains("{$"));
            for filter in [
                CityListFilter::Owned,
                CityListFilter::Unordered,
                CityListFilter::Frontline,
                CityListFilter::Attention,
                CityListFilter::NoLocalOfficers,
                CityListFilter::All,
            ] {
                assert_ne!(t.text(filter_key(filter)), filter_key(filter));
            }
            for alert in [
                CityManagementAlert::UnderSiege,
                CityManagementAlert::GoldShortfall,
                CityManagementAlert::FoodShortfall,
                CityManagementAlert::MaterialsShortfall,
                CityManagementAlert::IncomingArmy,
                CityManagementAlert::LowOrder,
                CityManagementAlert::NoLocalOfficers,
            ] {
                let label = alert_label(alert, &row.summary, &t);
                assert!(!label.starts_with("city-management-"));
                assert!(!label.contains("{$"));
            }
            for key in [
                "city-management-search",
                "city-management-empty",
                "city-management-forecast-hint",
                "city-management-alert-hint",
                "city-management-reset",
            ] {
                assert_ne!(t.text(key), key);
            }
        }
    }
}
