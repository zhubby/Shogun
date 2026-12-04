use bevy_egui::egui;
use std::fs;
use std::path::PathBuf;

use super::asset_path;
use super::i18n::Translator;
use super::state::GameUiState;
use super::ui_art::{self, UiSurface};

pub(super) fn configure_egui_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.override_text_color = Some(war_text());
    style.visuals.weak_text_color = Some(war_text_muted());
    style.visuals.window_fill = war_panel_fill();
    style.visuals.panel_fill = egui::Color32::TRANSPARENT;
    style.visuals.extreme_bg_color = egui::Color32::from_rgb(11, 21, 21);
    style.visuals.faint_bg_color = egui::Color32::from_rgb(34, 48, 45);
    style.visuals.hyperlink_color = war_gold();
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(94, 53, 39);
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, war_gold());
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(33, 48, 44);
    style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(38, 53, 48);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, war_border());
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(55, 74, 64);
    style.visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(55, 74, 64);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, war_gold());
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(110, 53, 37);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, war_gold());
    style.visuals.widgets.open.bg_fill = egui::Color32::from_rgb(42, 63, 53);
    style.visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, war_gold());
    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, war_border());
    style.visuals.widgets.inactive.corner_radius = 5.into();
    style.visuals.widgets.hovered.corner_radius = 5.into();
    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    ctx.set_style(style);
}

pub(super) struct WarFrame {
    frame: egui::Frame,
    surface: UiSurface,
    tint: egui::Color32,
}

impl WarFrame {
    pub(super) fn show<R>(
        self,
        ui: &mut egui::Ui,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let mut prepared = self.frame.begin(ui);
        let background = prepared.content_ui.painter().add(egui::Shape::Noop);
        let result = add_contents(&mut prepared.content_ui);
        let rect = self.frame.widget_rect(prepared.content_ui.min_rect());
        // A reserved shape keeps the skin below every child, without covering text.
        let painter = prepared.content_ui.painter().clone();
        let shapes = ui_art::surface_shapes(&painter, rect, self.surface, self.tint);
        if let Some(shapes) = shapes {
            painter.set(background, egui::Shape::Vec(shapes));
        }
        let response = prepared.end(ui);
        egui::InnerResponse {
            inner: result,
            response,
        }
    }
}

pub(super) fn war_panel_frame() -> WarFrame {
    WarFrame {
        frame: egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(14, 12))
            .fill(war_panel_fill())
            .stroke(egui::Stroke::new(1.0_f32, war_border()))
            .corner_radius(4),
        surface: UiSurface::Panel,
        tint: egui::Color32::WHITE.gamma_multiply(0.19),
    }
}

pub(super) fn war_bar_frame() -> WarFrame {
    WarFrame {
        frame: egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(14, 9))
            .fill(egui::Color32::from_rgba_unmultiplied(13, 25, 24, 246))
            .stroke(egui::Stroke::new(1.0_f32, war_border()))
            .corner_radius(4),
        surface: UiSurface::Header,
        tint: egui::Color32::WHITE.gamma_multiply(0.20),
    }
}

pub(super) fn war_sub_panel_frame() -> WarFrame {
    WarFrame {
        frame: egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(10, 8))
            .fill(egui::Color32::from_rgba_unmultiplied(31, 48, 44, 226))
            .stroke(egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgba_unmultiplied(117, 130, 109, 126),
            ))
            .corner_radius(4),
        surface: UiSurface::Panel,
        tint: egui::Color32::WHITE.gamma_multiply(0.14),
    }
}

pub(super) fn war_panel_fill() -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(18, 31, 30, 248)
}

pub(super) fn war_text() -> egui::Color32 {
    egui::Color32::from_rgb(242, 232, 208)
}

pub(super) fn war_text_muted() -> egui::Color32 {
    egui::Color32::from_rgb(186, 190, 177)
}

pub(super) fn war_gold() -> egui::Color32 {
    egui::Color32::from_rgb(223, 190, 125)
}

pub(super) fn war_border() -> egui::Color32 {
    egui::Color32::from_rgb(83, 100, 87)
}

pub(super) fn horizontal_scrim(painter: &egui::Painter, rect: egui::Rect, dark: egui::Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), dark);
    mesh.colored_vertex(rect.right_top(), egui::Color32::TRANSPARENT);
    mesh.colored_vertex(rect.right_bottom(), egui::Color32::TRANSPARENT);
    mesh.colored_vertex(rect.left_bottom(), dark);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

pub(super) fn primary_button(text: String) -> egui::Button<'static> {
    egui::Button::new(text)
        .fill(egui::Color32::from_rgb(123, 59, 43))
        .stroke(egui::Stroke::new(1.0_f32, war_gold().gamma_multiply(0.72)))
        .min_size(egui::vec2(122.0, 34.0))
}

pub(super) fn war_success() -> egui::Color32 {
    egui::Color32::from_rgb(118, 186, 122)
}

pub(super) fn war_warning() -> egui::Color32 {
    egui::Color32::from_rgb(218, 174, 88)
}

pub(super) fn war_danger() -> egui::Color32 {
    egui::Color32::from_rgb(218, 95, 76)
}

pub(super) fn modal_title_bar(ui: &mut egui::Ui, t: &Translator, title: &str) -> bool {
    let row_width = ui.available_width();
    let button_size = egui::vec2(30.0, 30.0);
    let mut close_clicked = false;

    ui_art::paint_surface(
        ui.painter(),
        egui::Rect::from_min_size(ui.next_widget_position(), egui::vec2(row_width, 34.0)),
        UiSurface::Header,
        egui::Color32::WHITE.gamma_multiply(0.20),
    );

    ui.allocate_ui_with_layout(
        egui::vec2(row_width, 34.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            close_clicked = square_icon_button(
                ui,
                egui_phosphor::regular::X,
                t.text("common-close"),
                button_size,
            )
            .clicked();

            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_width((row_width - button_size.x - ui.spacing().item_spacing.x).max(0.0));
                ui.add_space(16.0);
                ui.heading(egui::RichText::new(title).color(war_gold()));
            });
        },
    );

    close_clicked
}

pub(super) fn modal_content_width(screen: egui::Rect, target_width: f32) -> f32 {
    let max_width = (screen.width() - 56.0).max(360.0);
    target_width.min(max_width)
}

pub(super) fn collapse_icon_button(
    ui: &mut egui::Ui,
    t: &Translator,
    expanded: bool,
) -> egui::Response {
    let (icon, tooltip) = if expanded {
        (egui_phosphor::regular::CARET_UP, t.text("common-collapse"))
    } else {
        (egui_phosphor::regular::CARET_DOWN, t.text("common-expand"))
    };

    square_icon_button(ui, icon, tooltip, egui::vec2(30.0, 30.0))
}

pub(super) fn square_icon_button(
    ui: &mut egui::Ui,
    icon: &str,
    tooltip: String,
    size: egui::Vec2,
) -> egui::Response {
    ui.add_sized(
        size,
        egui::Button::new(egui::RichText::new(icon).size(18.0).color(war_gold())),
    )
    .on_hover_text(tooltip)
}

pub(super) fn draw_strategy_map_background(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(35, 39, 29));

    let mut x = rect.left() - rect.left().rem_euclid(72.0);
    while x < rect.right() {
        painter.line_segment(
            [
                egui::pos2(x, rect.top()),
                egui::pos2(x + 44.0, rect.bottom()),
            ],
            egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgba_unmultiplied(120, 104, 65, 24),
            ),
        );
        x += 72.0;
    }

    let mut y = rect.top() - rect.top().rem_euclid(58.0);
    while y < rect.bottom() {
        painter.line_segment(
            [
                egui::pos2(rect.left(), y),
                egui::pos2(rect.right(), y + 18.0),
            ],
            egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgba_unmultiplied(94, 120, 93, 18),
            ),
        );
        y += 58.0;
    }

    let river_y = rect.center().y + rect.height() * 0.12;
    let river = [
        egui::pos2(rect.left() - 80.0, river_y - 28.0),
        egui::pos2(rect.left() + rect.width() * 0.22, river_y + 22.0),
        egui::pos2(rect.left() + rect.width() * 0.44, river_y - 10.0),
        egui::pos2(rect.left() + rect.width() * 0.68, river_y + 30.0),
        egui::pos2(rect.right() + 80.0, river_y - 18.0),
    ];
    for segment in river.windows(2) {
        painter.line_segment(
            [segment[0], segment[1]],
            egui::Stroke::new(
                15.0_f32,
                egui::Color32::from_rgba_unmultiplied(40, 83, 84, 48),
            ),
        );
        painter.line_segment(
            [segment[0], segment[1]],
            egui::Stroke::new(
                3.0_f32,
                egui::Color32::from_rgba_unmultiplied(111, 143, 126, 74),
            ),
        );
    }

    painter.rect_stroke(
        rect.shrink(8.0),
        0.0,
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(180, 132, 74, 76),
        ),
        egui::StrokeKind::Inside,
    );
}

pub(super) fn configure_egui_fonts(ctx: &egui::Context, ui_state: &mut GameUiState) {
    if ui_state.egui_font_configured {
        return;
    }
    ui_state.egui_font_configured = true;

    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);

    if let Some(bytes) = load_cjk_font_bytes() {
        fonts.font_data.insert(
            "shogun_cjk".to_string(),
            egui::FontData::from_owned(bytes).into(),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.push("shogun_cjk".to_string());
        }
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            family.push("shogun_cjk".to_string());
        }
    }

    ctx.set_fonts(fonts);
}

pub(super) fn load_cjk_font_bytes() -> Option<Vec<u8>> {
    let candidates = vec![
        asset_path("fonts/LXGWWenKai-Regular.ttf"),
        PathBuf::from("/System/Library/Fonts/PingFang.ttc"),
        PathBuf::from("/System/Library/Fonts/STHeiti Light.ttc"),
        PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
        PathBuf::from("/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc"),
        PathBuf::from("C:/Windows/Fonts/msyh.ttc"),
    ];

    candidates.into_iter().find_map(|path| fs::read(path).ok())
}
