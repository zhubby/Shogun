use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::{AssetServer, Assets, FromWorld, Handle, Image, Res, ResMut, Resource, World};
use bevy_egui::{EguiContexts, EguiTextureHandle, egui};

use super::style::{war_gold, war_text, war_text_muted};

const CONTEXT_KEY: &str = "shogun_ui_art_textures";
const ASSET_PATHS: [&str; 4] = [
    "ui/runtime/icons.png",
    "ui/runtime/panel.png",
    "ui/runtime/button.png",
    "ui/runtime/header.png",
];
const ASSET_SIZES: [(u32, u32); 4] = [(2048, 1280), (1024, 1024), (1024, 256), (1536, 192)];

/// Optional UI art loads once through the asset server, outside the egui frame path.
#[derive(Resource)]
pub(super) struct UiArtAssets {
    handles: [Option<Handle<Image>>; 4],
    textures: UiArtTextures,
}

#[derive(Clone, Default)]
struct UiArtTextures([Option<egui::TextureId>; 4]);

impl FromWorld for UiArtAssets {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        Self {
            handles: ASSET_PATHS.map(|path| {
                super::asset_path(path).is_file().then(|| {
                    server.load_with_settings(path, |settings: &mut ImageLoaderSettings| {
                        settings.sampler = ImageSampler::linear();
                    })
                })
            }),
            textures: UiArtTextures::default(),
        }
    }
}

/// Run in the egui primary pass before the game UI, alongside the other texture preparation.
pub(super) fn prepare_ui_art_for_egui(
    mut contexts: EguiContexts,
    mut art: ResMut<UiArtAssets>,
    images: Res<Assets<Image>>,
) {
    for (index, expected) in ASSET_SIZES.into_iter().enumerate() {
        if art.textures.0[index].is_some() {
            continue;
        }
        let Some(handle) = art.handles[index].as_ref() else {
            continue;
        };
        let Some(image) = images.get(handle) else {
            continue;
        };
        if image.width() != expected.0 || image.height() != expected.1 {
            continue;
        }
        art.textures.0[index] = Some(contexts.add_image(EguiTextureHandle::Strong(handle.clone())));
    }

    if let Ok(ctx) = contexts.ctx_mut() {
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new(CONTEXT_KEY), art.textures.clone());
        });
    }
}

/// Atlas order is part of the art manifest; keep this in row-major order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(super) enum UiIcon {
    Gold,
    Food,
    Materials,
    Troops,
    City,
    Faction,
    Diplomacy,
    Officer,
    Retainers,
    Shrine,
    Technology,
    Event,
    Guide,
    Save,
    Home,
    NewGame,
    Settings,
    Exit,
    Calendar,
    Agriculture,
    Trade,
    Recruit,
    Train,
    Transport,
    Shield,
    Fire,
    Water,
    Bridge,
    Law,
    Prestige,
    Archive,
    Formation,
    Population,
    Wounded,
}

impl UiIcon {
    fn uv(self) -> egui::Rect {
        let index = self as usize;
        // Half a source pixel inset prevents linear filtering into the next tile.
        let inset = egui::vec2(0.5 / 2048.0, 0.5 / 1280.0);
        let min = egui::pos2((index % 8) as f32 / 8.0, (index / 8) as f32 / 5.0);
        egui::Rect::from_min_max(min + inset, min + egui::vec2(0.125, 0.2) - inset)
    }

    fn fallback(self) -> &'static str {
        use egui_phosphor::regular as glyph;
        match self {
            Self::Gold => glyph::COINS,
            Self::Food => glyph::GRAINS,
            Self::Materials => glyph::STACK,
            Self::Troops => glyph::SWORD,
            Self::City => glyph::CASTLE_TURRET,
            Self::Faction => glyph::FLAG,
            Self::Diplomacy => glyph::SCALES,
            Self::Officer => glyph::IDENTIFICATION_CARD,
            Self::Retainers => glyph::USERS_THREE,
            Self::Shrine => glyph::FLOWER_LOTUS,
            Self::Technology => glyph::LIGHTBULB,
            Self::Event => glyph::SCROLL,
            Self::Guide => glyph::BOOK_OPEN,
            Self::Save => glyph::ARCHIVE,
            Self::Home => glyph::HOUSE,
            Self::NewGame => glyph::FLAG_BANNER,
            Self::Settings => glyph::GEAR,
            Self::Exit => glyph::SIGN_OUT,
            Self::Calendar => glyph::CALENDAR,
            Self::Agriculture => glyph::PLANT,
            Self::Trade => glyph::COINS,
            Self::Recruit => glyph::USER_PLUS,
            Self::Train => glyph::BARBELL,
            Self::Transport => glyph::TRUCK,
            Self::Shield => glyph::SHIELD,
            Self::Fire => glyph::FIRE,
            Self::Water => glyph::DROP,
            Self::Bridge => glyph::BRIDGE,
            Self::Law => glyph::SCALES,
            Self::Prestige => glyph::MEDAL,
            Self::Archive => glyph::ARCHIVE,
            Self::Formation => glyph::STRATEGY,
            Self::Population => glyph::USERS,
            Self::Wounded => glyph::FIRST_AID,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum UiSurface {
    Panel,
    Button,
    Header,
}

fn texture(ctx: &egui::Context, index: usize) -> Option<egui::TextureId> {
    ctx.data(|data| {
        data.get_temp::<UiArtTextures>(egui::Id::new(CONTEXT_KEY))
            .and_then(|textures| textures.0[index])
    })
}

pub(super) fn paint_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    icon: UiIcon,
    tint: egui::Color32,
) -> bool {
    let Some(texture_id) = texture(painter.ctx(), 0) else {
        return false;
    };
    let side = rect.width().min(rect.height());
    painter.image(
        texture_id,
        egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(side)),
        icon.uv(),
        tint,
    );
    true
}

pub(super) fn icon(ui: &mut egui::Ui, icon: UiIcon, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    let tint = if ui.is_enabled() {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_gray(110)
    };
    if !paint_icon(ui.painter(), rect, icon, tint) {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon.fallback(),
            egui::FontId::proportional(size * 0.85),
            war_gold(),
        );
    }
    response
}

pub(super) fn paint_surface(
    painter: &egui::Painter,
    rect: egui::Rect,
    surface: UiSurface,
    tint: egui::Color32,
) -> bool {
    let Some((texture_id, source, source_border, screen_border)) =
        surface_data(painter.ctx(), surface)
    else {
        return false;
    };
    paint_nine_slice(
        painter,
        rect,
        texture_id,
        source,
        source_border,
        screen_border,
        tint,
    );
    true
}

pub(super) fn surface_shapes(
    painter: &egui::Painter,
    rect: egui::Rect,
    surface: UiSurface,
    tint: egui::Color32,
) -> Option<Vec<egui::Shape>> {
    let (texture, source, source_border, screen_border) = surface_data(painter.ctx(), surface)?;
    Some(nine_slice_shapes(
        rect,
        texture,
        source,
        source_border,
        screen_border,
        tint,
    ))
}

fn surface_data(
    ctx: &egui::Context,
    surface: UiSurface,
) -> Option<(egui::TextureId, egui::Vec2, egui::Vec2, egui::Vec2)> {
    let (index, source_border, screen_border) = match surface {
        UiSurface::Panel => (1, egui::vec2(96.0, 96.0), egui::vec2(18.0, 18.0)),
        UiSurface::Button => (2, egui::vec2(96.0, 64.0), egui::vec2(14.0, 9.0)),
        UiSurface::Header => (3, egui::vec2(96.0, 48.0), egui::vec2(18.0, 8.0)),
    };
    let source = ASSET_SIZES[index];
    Some((
        texture(ctx, index)?,
        egui::vec2(source.0 as f32, source.1 as f32),
        source_border,
        screen_border,
    ))
}

fn nine_slice_shapes(
    rect: egui::Rect,
    texture_id: egui::TextureId,
    source: egui::Vec2,
    source_border: egui::Vec2,
    screen_border: egui::Vec2,
    tint: egui::Color32,
) -> Vec<egui::Shape> {
    let border = egui::vec2(
        screen_border.x.min(rect.width() * 0.5),
        screen_border.y.min(rect.height() * 0.5),
    );
    let x = [
        rect.left(),
        rect.left() + border.x,
        rect.right() - border.x,
        rect.right(),
    ];
    let y = [
        rect.top(),
        rect.top() + border.y,
        rect.bottom() - border.y,
        rect.bottom(),
    ];
    let u = [
        0.0,
        source_border.x / source.x,
        1.0 - source_border.x / source.x,
        1.0,
    ];
    let v = [
        0.0,
        source_border.y / source.y,
        1.0 - source_border.y / source.y,
        1.0,
    ];
    let mut shapes = Vec::with_capacity(9);
    for row in 0..3 {
        for col in 0..3 {
            let part = egui::Rect::from_min_max(
                egui::pos2(x[col], y[row]),
                egui::pos2(x[col + 1], y[row + 1]),
            );
            if part.is_positive() {
                let uv = egui::Rect::from_min_max(
                    egui::pos2(u[col], v[row]),
                    egui::pos2(u[col + 1], v[row + 1]),
                );
                shapes.push(egui::Shape::image(texture_id, part, uv, tint));
            }
        }
    }
    shapes
}

fn paint_nine_slice(
    painter: &egui::Painter,
    rect: egui::Rect,
    texture_id: egui::TextureId,
    source: egui::Vec2,
    source_border: egui::Vec2,
    screen_border: egui::Vec2,
    tint: egui::Color32,
) {
    painter.extend(nine_slice_shapes(
        rect,
        texture_id,
        source,
        source_border,
        screen_border,
        tint,
    ));
}

pub(super) fn button(
    ui: &mut egui::Ui,
    icon: UiIcon,
    text: impl Into<egui::WidgetText>,
) -> egui::Response {
    art_button(ui, None, icon, text.into(), false)
}

pub(super) fn toggle_button(
    ui: &mut egui::Ui,
    icon: UiIcon,
    text: impl Into<egui::WidgetText>,
    selected: bool,
) -> egui::Response {
    art_button(ui, None, icon, text.into(), selected)
}

fn art_button(
    ui: &mut egui::Ui,
    size: Option<egui::Vec2>,
    icon: UiIcon,
    text: egui::WidgetText,
    selected: bool,
) -> egui::Response {
    let icon_size = if size.is_some_and(|size| size.x >= 200.0 && size.y >= 36.0) {
        28.0
    } else {
        20.0
    };
    let enabled = ui.is_enabled();
    let label = text.color(if enabled {
        war_text()
    } else {
        war_text_muted()
    });
    // Reserve the background before the native button, so its image/text always stays on top.
    let background = ui.painter().add(egui::Shape::Noop);
    let generated_surface = surface_data(ui.ctx(), UiSurface::Button);
    let widget = if let Some(texture_id) = texture(ui.ctx(), 0) {
        let image = egui::Image::from_texture((texture_id, egui::Vec2::splat(icon_size)))
            .uv(icon.uv())
            .tint(if enabled {
                egui::Color32::WHITE
            } else {
                egui::Color32::from_gray(110)
            });
        // Atom construction keeps our explicit icon size instead of shrinking it to the font.
        egui::Button::new((image, label))
    } else {
        egui::Button::new((
            egui::RichText::new(icon.fallback())
                .size(icon_size)
                .color(if enabled {
                    war_gold()
                } else {
                    war_text_muted()
                }),
            label,
        ))
    }
    .selected(selected)
    .min_size(egui::vec2(0.0, 34.0));
    let widget = if generated_surface.is_some() {
        widget.fill(egui::Color32::TRANSPARENT)
    } else {
        widget
    };
    let response = if let Some(size) = size {
        ui.add_sized(size, widget)
    } else {
        ui.add(widget)
    };
    if let Some((texture_id, source, source_border, screen_border)) = generated_surface {
        let tint = if !enabled {
            egui::Color32::from_rgb(100, 104, 101)
        } else if response.is_pointer_button_down_on() {
            egui::Color32::from_rgb(210, 157, 113)
        } else if selected {
            egui::Color32::from_rgb(225, 199, 154)
        } else if response.hovered() {
            egui::Color32::WHITE
        } else {
            egui::Color32::from_rgb(204, 211, 203)
        };
        ui.painter().set(
            background,
            egui::Shape::Vec(nine_slice_shapes(
                response.rect,
                texture_id,
                source,
                source_border,
                screen_border,
                tint,
            )),
        );
    }
    if selected || response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            3,
            egui::Stroke::new(
                if response.has_focus() {
                    2.0_f32
                } else {
                    1.0_f32
                },
                war_gold(),
            ),
            egui::StrokeKind::Inside,
        );
    }
    response
}
