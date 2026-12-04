mod actions;
mod app_icon;
mod audio;
mod city_intel;
mod city_panel;
mod hud;
mod i18n;
mod installation;
mod labels;
mod map;
mod map_terrain;
mod menu;
mod officer_history;
mod officer_portrait_ui;
mod portraits;
mod render_lifecycle;
mod runtime;
mod runtime_asset_manifest;
mod settings;
mod shortcuts;
mod state;
mod style;
mod transition;
mod ui_art;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::render::{RenderPlugin, settings::WgpuSettings};
use bevy::window::{
    EnabledButtons, Monitor, MonitorSelection, PrimaryMonitor, PrimaryWindow, VideoModeSelection,
    WindowMode, WindowPosition,
};
use bevy_asset_loader::prelude::*;
use bevy_egui::{EguiContextSettings, EguiContexts, EguiPlugin, EguiPreUpdateSet, EguiPrimaryContextPass};
use std::path::{Path, PathBuf};

use audio::MainMenuAudio;
use hud::in_game;
use i18n::{Translator, args};
use map_terrain::{MapTerrainAsset, prepare_map_terrain_for_egui};
use menu::{MainMenuAction, MainMenuAssets, main_menu, prepare_main_menu_assets_for_egui};
use runtime::CoreAsyncRuntime;
use settings::{GameSettingsStore, apply_pending_game_settings, settings_modal};
use shortcuts::{ShortcutInput, handle_shortcut_input};
use state::{GameUiState, Screen};
use style::{configure_egui_fonts, configure_egui_theme};
use ui_art::{UiArtAssets, prepare_ui_art_for_egui};

pub(super) const MAP_MIN_ZOOM: f32 = 0.65;
pub(super) const MAP_MAX_ZOOM: f32 = 5.0;
pub(super) const MAP_ZOOM_STEP: f32 = 1.2;
pub(super) const HUD_MARGIN: f32 = 16.0;
pub(super) const HUD_TOP_OFFSET: f32 = 14.0;
pub(super) const HUD_TOP_HEIGHT: f32 = 64.0;

pub fn run() {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments
        .first()
        .is_some_and(|argument| argument == "--stage-runtime-assets")
    {
        let result = match arguments.as_slice() {
            [_, source, destination] => {
                runtime_asset_manifest::stage(Path::new(source), Path::new(destination))
            }
            _ => {
                Err("Usage: shogun --stage-runtime-assets <source-assets> <new-destination>".into())
            }
        };
        match result
            .and_then(|report| serde_json::to_string(&report).map_err(|error| error.to_string()))
        {
            Ok(report) => println!("{report}"),
            Err(error) => {
                eprintln!("Asset staging failed: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if std::env::args_os()
        .skip(1)
        .any(|argument| argument == "--verify-installation")
    {
        match installation::verify()
            .and_then(|report| serde_json::to_string(&report).map_err(|error| error.to_string()))
        {
            Ok(report) => println!("{report}"),
            Err(error) => {
                eprintln!("Installation check failed: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let settings_store = GameSettingsStore::with_default_path();
    let loaded_settings = settings_store.load();
    let initial_display_settings = loaded_settings.settings.display;
    let asset_dir = runtime_assets_dir();
    let core_async_runtime =
        CoreAsyncRuntime::new().expect("failed to initialize core async runtime");

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(RenderPlugin {
                    render_creation: renderer_settings().into(),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: asset_dir.to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "三国争霸".to_string(),
                        resolution: initial_display_settings.window_resolution(),
                        mode: initial_display_settings.window_mode(),
                        present_mode: initial_display_settings.present_mode(),
                        resizable: false,
                        enabled_buttons: EnabledButtons {
                            maximize: false,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(render_lifecycle::RenderLifecyclePlugin)
        .add_plugins(EguiPlugin {
            // Keep per-texture bindings compatible with older integrated GPUs.
            bindless_mode_array_size: None,
            ..default()
        })
        .add_plugins(app_icon::AppIconPlugin)
        .init_collection::<MainMenuAssets>()
        .init_resource::<MapTerrainAsset>()
        .init_resource::<UiArtAssets>()
        .insert_non_send_resource(MainMenuAudio::default())
        .insert_resource(core_async_runtime)
        .insert_resource(GameUiState::new(settings_store, loaded_settings))
        .add_systems(Startup, setup_camera)
        .add_systems(Update, (sync_main_menu_bgm, sync_display_mode))
        .add_systems(
            PreUpdate,
            sync_interface_scale
                .after(EguiPreUpdateSet::InitContexts)
                .before(EguiPreUpdateSet::ProcessInput),
        )
        .add_systems(
            EguiPrimaryContextPass,
            (
                prepare_main_menu_assets_for_egui,
                prepare_map_terrain_for_egui,
                prepare_ui_art_for_egui,
                game_ui_system,
            )
                .chain(),
        )
        .run();
}

fn renderer_settings() -> WgpuSettings {
    let settings = WgpuSettings::default();
    // Some older Windows Vulkan drivers create a window but never draw the UI.
    // Prefer native D3D12 while retaining an explicit WGPU_BACKEND override.
    #[cfg(target_os = "windows")]
    let settings = WgpuSettings {
        backends: Some(
            bevy::render::settings::Backends::from_env()
                .unwrap_or(bevy::render::settings::Backends::DX12),
        ),
        ..settings
    };
    settings
}

pub(super) fn asset_path(path: impl AsRef<Path>) -> PathBuf {
    runtime_assets_dir().join(path)
}

pub(super) fn runtime_assets_dir() -> PathBuf {
    asset_dir_candidates()
        .into_iter()
        .find_map(existing_directory)
        .unwrap_or_else(|| PathBuf::from("assets"))
}

fn asset_dir_candidates() -> Vec<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let cwd = std::env::current_dir().ok();
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").ok().map(PathBuf::from);

    asset_dir_candidates_from(exe_dir.as_deref(), cwd.as_deref(), manifest_dir.as_deref())
}

fn asset_dir_candidates_from(
    exe_dir: Option<&Path>,
    cwd: Option<&Path>,
    manifest_dir: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(exe_dir) = exe_dir {
        candidates.push(exe_dir.join("../Resources/assets"));
        candidates.push(exe_dir.join("assets"));
        candidates.push(
            exe_dir
                .join("../../share")
                .join(env!("CARGO_PKG_NAME"))
                .join("assets"),
        );
    }

    if let Some(cwd) = cwd {
        candidates.push(cwd.join("assets"));
    }

    if let Some(manifest_dir) = manifest_dir {
        candidates.push(manifest_dir.join("assets"));
    }

    candidates
}

fn existing_directory(path: PathBuf) -> Option<PathBuf> {
    if !path.is_dir() {
        return None;
    }
    Some(path.canonicalize().unwrap_or(path))
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn sync_main_menu_bgm(
    mut ui_state: ResMut<GameUiState>,
    mut main_menu_audio: NonSendMut<MainMenuAudio>,
) {
    let audio_settings = ui_state.applied_settings.audio.clone();
    let t = Translator::new(ui_state.applied_settings.general.ui_language);
    match main_menu_audio.sync(
        ui_state.screen,
        ui_state.main_menu_bgm_enabled,
        &audio_settings,
    ) {
        Ok(Some(warning)) => ui_state.message = warning,
        Ok(None) => {}
        Err(error) => {
            ui_state.main_menu_bgm_enabled = false;
            ui_state.message = t.text_args("message-bgm-unavailable", &args([("error", error)]));
        }
    }
}

fn sync_interface_scale(
    window: Query<&Window, With<PrimaryWindow>>,
    mut contexts: Query<&mut EguiContextSettings>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let render_scale = interface_scale(window.physical_width(), window.physical_height());
    let scale = render_scale / window.scale_factor();
    for mut settings in &mut contexts {
        if (settings.scale_factor - scale).abs() > f32::EPSILON {
            settings.scale_factor = scale;
        }
    }
}

fn sync_display_mode(
    monitor: Query<&Monitor, With<PrimaryMonitor>>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    state: Res<GameUiState>,
) {
    let resolution = state.applied_settings.display.resolution;
    let (Ok(monitor), Ok(mut window)) = (monitor.single(), window.single_mut()) else {
        return;
    };
    if window.mode == WindowMode::Windowed {
        let requested = UVec2::new(resolution.width, resolution.height);
        let fitted = fit_window_to_monitor(requested, monitor.physical_size(), monitor.scale_factor);
        if fitted != requested
            && (window.physical_width() > fitted.x || window.physical_height() > fitted.y)
        {
            window.resolution.set_physical_resolution(fitted.x, fitted.y);
            window.position = WindowPosition::Centered(MonitorSelection::Primary);
        }
        return;
    }
    let WindowMode::Fullscreen(selection, _) = window.mode else {
        return;
    };
    let mode = monitor
        .video_modes
        .iter()
        .filter(|mode| mode.physical_size == UVec2::new(resolution.width, resolution.height))
        .max_by_key(|mode| mode.refresh_rate_millihertz)
        .copied()
        .map_or(VideoModeSelection::Current, VideoModeSelection::Specific);
    let target = WindowMode::Fullscreen(selection, mode);
    if window.mode != target {
        window.mode = target;
    }
}

fn fit_window_to_monitor(requested: UVec2, monitor: UVec2, scale: f64) -> UVec2 {
    // Leave room for the window frame and the desktop's taskbar.
    let decoration_height = (88.0 * scale).ceil() as u32;
    let width = monitor.x.saturating_sub((24.0 * scale).ceil() as u32).max(1);
    let height = monitor.y.saturating_sub(decoration_height).max(1);
    let factor = 1.0_f32
        .min(width as f32 / requested.x as f32)
        .min(height as f32 / requested.y as f32);
    (requested.as_vec2() * factor).floor().as_uvec2().max(UVec2::ONE)
}

fn interface_scale(width: u32, height: u32) -> f32 {
    (width as f32 / 1280.0).min(height as f32 / 720.0).max(0.25)
}

fn game_ui_system(
    mut contexts: EguiContexts,
    mut keyboard_input: ShortcutInput,
    async_runtime: Res<CoreAsyncRuntime>,
    mut ui_state: ResMut<GameUiState>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut app_exit_writer: MessageWriter<AppExit>,
    mut main_menu_audio: NonSendMut<MainMenuAudio>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        keyboard_input.take_presses(None);
        return;
    };
    configure_egui_fonts(ctx, &mut ui_state);
    configure_egui_theme(ctx);
    let focused_window = windows
        .single()
        .ok()
        .and_then(|(entity, window)| window.focused.then_some(entity));
    let presses = keyboard_input.take_presses(focused_window);
    transition::advance(ctx, &mut ui_state, &async_runtime);
    if ui_state.transition.is_active() {
        transition::block_input(ctx);
    } else {
        handle_shortcut_input(ctx, &presses, &mut ui_state);
    }
    let t = Translator::new(ui_state.applied_settings.general.ui_language);

    match ui_state.screen {
        Screen::MainMenu => match main_menu(ctx, &mut ui_state, async_runtime.as_ref()) {
            MainMenuAction::None => {}
            MainMenuAction::Exit => {
                main_menu_audio.stop();
                app_exit_writer.write(AppExit::Success);
            }
        },
        Screen::InGame => in_game(ctx, &mut ui_state, async_runtime.as_ref()),
    }

    if ui_state.settings_open && settings_modal(ctx, &mut ui_state) {
        match windows.single_mut() {
            Ok((_, mut window)) => {
                apply_pending_game_settings(&mut ui_state, &mut window, &mut main_menu_audio)
            }
            Err(_) => ui_state.message = t.text("message-main-window-missing"),
        }
    }
    transition::paint(
        ctx,
        &ui_state.transition,
        &t,
        ui_state.applied_settings.general.reduce_motion,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_windowed_presets_fit_with_room_for_desktop_chrome() {
        let desktop = UVec2::new(1920, 1080);
        let requested = UVec2::new(3840, 2160);
        let fitted = fit_window_to_monitor(requested, desktop, 1.0);
        assert_eq!(fitted.y, 992);
        assert!((fitted.x as f32 / fitted.y as f32 - 16.0 / 9.0).abs() < 0.002);
        let small = UVec2::new(1280, 720);
        assert_eq!(fit_window_to_monitor(small, desktop, 1.0), small);
    }

    #[test]
    fn strategy_layout_keeps_campaign_controls_visible_at_each_resolution() {
        use bevy_egui::egui;
        use crate::game::{HistoricalCatalog, SqliteHistoricalCatalog};

        let runtime = CoreAsyncRuntime::new().unwrap();
        let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
        for (width, height, expected) in [
            (1280, 720, 1.0),
            (1920, 1080, 1.5),
            (2560, 1440, 2.0),
            (3840, 2160, 3.0),
        ] {
            let scale = interface_scale(width, height);
            assert_eq!(scale, expected);
            assert!(settings::DisplayResolution::presets().contains(
                &settings::DisplayResolution::new(width, height),
            ));
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width as f32 / scale, height as f32 / scale),
            );
            let mut state = GameUiState::default();
            let t = Translator::new(state.applied_settings.general.ui_language);
            let mut frames = |state: &mut GameUiState| {
                let mut output = egui::FullOutput::default();
                for _ in 0..3 {
                    let mut input = egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    };
                    input.viewports.get_mut(&egui::ViewportId::ROOT)
                        .unwrap().native_pixels_per_point = Some(scale);
                    output = ctx.run(input, |ctx| {
                        configure_egui_fonts(ctx, state);
                        configure_egui_theme(ctx);
                        match state.screen {
                            Screen::MainMenu => { main_menu(ctx, state, &runtime); }
                            Screen::InGame => in_game(ctx, state, &runtime),
                        }
                    });
                }
                output
            };
            let visible = |output: egui::FullOutput, label: &str| {
                output.shapes.iter().any(|shape| {
                    let egui::Shape::Text(text) = &shape.shape else { return false; };
                    text.galley.job.text == label
                        && screen.contains_rect(egui::Rect::from_min_size(text.pos, text.galley.size()))
                })
            };
            assert!(visible(frames(&mut state), &t.text("main-menu-new-game")), "{width}x{height}");
            let game = catalog.build_game("ad200", "liu_bei").unwrap();
            actions::enter_game(&mut state, game, String::new());
            assert!(visible(frames(&mut state), &t.text("hud-end-month")), "{width}x{height}");
        }
    }

    #[test]
    fn runtime_assets_dir_resolves_project_assets() {
        assert!(runtime_assets_dir().join("icons/banner_logo.png").is_file());
    }

    #[test]
    fn asset_dir_candidates_cover_packaged_layouts() {
        let candidates = asset_dir_candidates_from(
            Some(Path::new("/opt/Shogun.app/Contents/MacOS")),
            Some(Path::new("/opt/shogun/share/shogun")),
            Some(Path::new("/repo/Shogun")),
        );

        assert!(candidates.contains(&PathBuf::from(
            "/opt/Shogun.app/Contents/MacOS/../Resources/assets"
        )));
        assert!(candidates.contains(&PathBuf::from("/opt/Shogun.app/Contents/MacOS/assets")));
        assert!(candidates.contains(&PathBuf::from(
            "/opt/Shogun.app/Contents/MacOS/../../share/shogun/assets"
        )));
        assert!(candidates.contains(&PathBuf::from("/opt/shogun/share/shogun/assets")));
        assert!(candidates.contains(&PathBuf::from("/repo/Shogun/assets")));
    }
}
