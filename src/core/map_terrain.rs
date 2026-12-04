use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::{AssetServer, Assets, FromWorld, Handle, Image, Res, ResMut, Resource, World};
use bevy_egui::{EguiContexts, EguiTextureHandle, egui};

use crate::game::CITY_MAX_LEVEL;

use super::state::GameUiState;

const MAP_TERRAIN_ASSET_PATH: &str = "maps/terrain/national-runtime.png";
const CITY_ART_PATH: &str = "maps/city-icons/city-levels.png";
const CITY_ART_COLUMNS: u8 = 5;
const CITY_ART_TILE: f32 = 128.0;

#[derive(Resource)]
pub(super) struct MapTerrainAsset {
    terrain: Option<Handle<Image>>,
    city_art: Option<Handle<Image>>,
}

impl FromWorld for MapTerrainAsset {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        Self {
            terrain: super::asset_path(MAP_TERRAIN_ASSET_PATH)
                .is_file()
                .then(|| server.load(MAP_TERRAIN_ASSET_PATH)),
            city_art: super::asset_path(CITY_ART_PATH).is_file().then(|| {
                server.load_with_settings(CITY_ART_PATH, |settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::linear();
                })
            }),
        }
    }
}

pub(super) fn prepare_map_terrain_for_egui(
    mut contexts: EguiContexts,
    mut ui_state: ResMut<GameUiState>,
    terrain: Res<MapTerrainAsset>,
    images: Res<Assets<Image>>,
) {
    if ui_state.map_terrain_texture.is_none()
        && let Some(handle) = &terrain.terrain
        && images.contains(handle)
    {
        ui_state.map_terrain_texture =
            Some(contexts.add_image(EguiTextureHandle::Strong(handle.clone())));
    }
    if ui_state.map_city_texture.is_none()
        && let Some(handle) = &terrain.city_art
        && let Some(image) = images.get(handle)
        && (image.width(), image.height()) == (640, 256)
    {
        ui_state.map_city_texture =
            Some(contexts.add_image(EguiTextureHandle::Strong(handle.clone())));
    }
}

pub(super) fn city_icon_uv(level: u8) -> egui::Rect {
    let index = level.clamp(1, CITY_MAX_LEVEL) - 1;
    let x = f32::from(index % CITY_ART_COLUMNS) * CITY_ART_TILE;
    let y = f32::from(index / CITY_ART_COLUMNS) * CITY_ART_TILE;
    // Sample within the tile to keep linear filtering away from neighboring sprites.
    egui::Rect::from_min_max(
        egui::pos2((x + 0.5) / 640.0, (y + 0.5) / 256.0),
        egui::pos2(
            (x + CITY_ART_TILE - 0.5) / 640.0,
            (y + CITY_ART_TILE - 0.5) / 256.0,
        ),
    )
}
