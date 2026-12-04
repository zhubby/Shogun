use crate::game::{ReportEntry, ReportSeverity, TurnReport};
use bevy_egui::egui;

use super::super::i18n::{Translator, args};
use super::super::state::{GameUiState, ReportArchive};
use super::super::style::{
    modal_content_width, modal_title_bar, war_gold, war_panel_frame, war_text_muted,
};
use super::save_report::{report_date, report_entry_label, report_highlight_entities};

pub(super) fn report_archive_hud(
    ctx: &egui::Context,
    ui_state: &mut GameUiState,
    t: &Translator,
    screen: egui::Rect,
) {
    let (Some(game), Some(archive)) = (&ui_state.game, &mut ui_state.report_archive) else {
        return;
    };
    let body_height = (screen.height() - 240.0).clamp(140.0, 460.0);
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::new("hud_report_archive"))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            war_panel_frame().show(ui, |ui| {
                ui.set_width(modal_content_width(screen, 760.0));
                ui.set_min_height(body_height + 170.0);
                close = modal_title_bar(ui, t, &t.text("report-title"));
                ui.separator();
                let opening = archive.month_number == 0 && archive.matching_months.is_none();
                let filter_changed = report_filters(ui, archive, t, opening);
                if opening || filter_changed {
                    archive.refresh(&game.reports);
                }
                let report_count = archive.month_count(&game.reports);
                if report_count == 0 {
                    let message = if game.reports.is_empty() {
                        "report-empty"
                    } else {
                        "report-filter-empty"
                    };
                    ui.colored_label(war_text_muted(), t.text(message));
                    return;
                }
                let previous_number = archive.month_number;
                report_navigation(ui, archive, report_count, t);
                let Some(report) = archive.selected_report(&game.reports) else {
                    return;
                };
                ui.colored_label(war_gold(), report_date(report, t));
                ui.separator();
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt("report_archive_entries")
                    .max_height(body_height)
                    .min_scrolled_height(body_height)
                    .auto_shrink([false, false]);
                if opening || filter_changed || previous_number != archive.month_number {
                    scroll = scroll.vertical_scroll_offset(0.0);
                }
                scroll.show(ui, |ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    let entities = report_highlight_entities(game);
                    let query = archive.query.trim();
                    for entry in &report.entries {
                        if matches_filter(entry, query, archive.warnings_only) {
                            report_entry_label(ui, entry, &entities);
                        }
                    }
                });
            });
        });
    if close || modal.backdrop_response.clicked() {
        ui_state.report_archive = None;
    }
}

fn report_filters(
    ui: &mut egui::Ui,
    archive: &mut ReportArchive,
    t: &Translator,
    opening: bool,
) -> bool {
    ui.horizontal_wrapped(|ui| {
        let query = ui.add(
            egui::TextEdit::singleline(&mut archive.query)
                .hint_text(t.text("report-search"))
                .desired_width(260.0),
        );
        if opening {
            query.request_focus();
        }
        let warnings = ui.checkbox(&mut archive.warnings_only, t.text("report-warnings-only"));
        let clear = ui.add_enabled(
            !archive.query.is_empty() || archive.warnings_only,
            egui::Button::new(t.text("report-clear-filters")),
        );
        if clear.clicked() {
            archive.query.clear();
            archive.warnings_only = false;
        }
        query.changed() || warnings.changed() || clear.clicked()
    })
    .inner
}

fn report_navigation(ui: &mut egui::Ui, archive: &mut ReportArchive, count: usize, t: &Translator) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                archive.month_number > 1,
                egui::Button::new(t.text("report-older-month")),
            )
            .clicked()
        {
            archive.month_number -= 1;
        }
        if ui
            .add_enabled(
                archive.month_number < count,
                egui::Button::new(t.text("report-newer-month")),
            )
            .clicked()
        {
            archive.month_number += 1;
        }
        if ui
            .add_enabled(
                archive.month_number < count,
                egui::Button::new(t.text("report-latest-month")),
            )
            .clicked()
        {
            archive.month_number = count;
        }
        ui.label(t.text("report-month-number"));
        ui.add(egui::DragValue::new(&mut archive.month_number).range(1..=count))
            .on_hover_text(t.text("report-month-number-hint"));
        ui.label(t.text_args("report-month-count", &args([("total", count.to_string())])));
    });
}

impl ReportArchive {
    fn refresh(&mut self, reports: &[TurnReport]) {
        let query = self.query.trim();
        self.matching_months = if query.is_empty() && !self.warnings_only {
            None
        } else {
            Some(
                reports
                    .iter()
                    .enumerate()
                    .filter_map(|(index, report)| {
                        report
                            .entries
                            .iter()
                            .any(|entry| matches_filter(entry, query, self.warnings_only))
                            .then_some(index)
                    })
                    .collect(),
            )
        };
        self.month_number = self.month_count(reports);
    }

    fn month_count(&self, reports: &[TurnReport]) -> usize {
        self.matching_months
            .as_ref()
            .map_or(reports.len(), Vec::len)
    }

    fn selected_report<'a>(&self, reports: &'a [TurnReport]) -> Option<&'a TurnReport> {
        let position = self.month_number.checked_sub(1)?;
        let index = match &self.matching_months {
            Some(months) => *months.get(position)?,
            None => position,
        };
        reports.get(index)
    }
}

fn matches_filter(entry: &ReportEntry, query: &str, warnings_only: bool) -> bool {
    (!warnings_only || entry.severity == ReportSeverity::Warning) && entry.message.contains(query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_early_reports_and_combines_search_with_warning_filter() {
        let reports: Vec<_> = (1..=2_229)
            .map(|turn| {
                let mut report = TurnReport {
                    turn,
                    year: 208 + (turn as i32 - 1) / 12,
                    month: ((turn - 1) % 12 + 1) as u8,
                    entries: Vec::new(),
                };
                match turn {
                    2 => report.warning("江夏遭到围攻"),
                    720 => report.info("江夏商旅来往"),
                    2_229 => report.warning("成都短缺粮草"),
                    _ => report.info("已结算"),
                }
                report
            })
            .collect();
        let mut archive = ReportArchive::default();
        archive.refresh(&reports);
        assert_eq!(archive.selected_report(&reports).unwrap().turn, 2_229);
        archive.month_number = 1;
        assert_eq!(archive.selected_report(&reports).unwrap().turn, 1);

        archive.query = " 江夏 ".into();
        archive.refresh(&reports);
        assert_eq!(archive.month_count(&reports), 2);
        assert_eq!(archive.selected_report(&reports).unwrap().turn, 720);
        archive.warnings_only = true;
        archive.refresh(&reports);
        assert_eq!(archive.month_count(&reports), 1);
        assert_eq!(archive.selected_report(&reports).unwrap().turn, 2);

        archive.query = "襄平".into();
        archive.refresh(&reports);
        assert_eq!(archive.month_count(&reports), 0);
        assert!(archive.selected_report(&reports).is_none());
        archive.query.clear();
        archive.warnings_only = false;
        archive.refresh(&reports);
        assert_eq!(archive.month_count(&reports), 2_229);
    }
}
