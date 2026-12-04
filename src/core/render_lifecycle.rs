use bevy::prelude::*;
use bevy::render::{
    Render, RenderApp, RenderSystems,
    camera::ExtractedCamera,
    view::{ViewTarget, window::create_surfaces},
};

pub(super) struct RenderLifecyclePlugin;

impl Plugin for RenderLifecyclePlugin {
    fn build(&self, app: &mut App) {
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(
                Render,
                release_orphaned_view_targets
                    .in_set(RenderSystems::ManageViews)
                    .before(create_surfaces),
            );
        }
    }
}

fn release_orphaned_view_targets(
    mut commands: Commands,
    targets: Query<Entity, (With<ViewTarget>, Without<ExtractedCamera>)>,
) {
    // Bevy 0.18 removes ExtractedCamera at zero window size, but leaves ViewTarget.
    // Its resize cleanup only visits cameras that are still extracted, so an
    // orphan can retain a swap-chain TextureView and make DX12 ResizeBuffers fail.
    // The ordered system edge flushes these removals before surface configuration.
    for entity in &targets {
        commands.entity(entity).remove::<ViewTarget>();
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;
    use bevy::render::RenderPlugin;
    use bevy::winit::WinitPlugin;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    #[derive(Clone, Resource)]
    struct RecoveryProbe(Arc<Mutex<RecoveryProgress>>);

    #[derive(Debug)]
    struct RecoveryProgress {
        started: Instant,
        phase_started: Instant,
        phase: RecoveryPhase,
        frames: usize,
        completed_cycles: usize,
        zero_size_observed: bool,
        orphaned_targets_observed: bool,
    }

    #[derive(Clone, Copy, Debug)]
    enum RecoveryPhase {
        Warmup,
        Minimizing,
        Restoring,
    }

    // This exercises a real swap chain and never loads game settings or saves.
    #[test]
    #[ignore = "requires a Windows desktop and GPU; opens a temporary test window"]
    fn minimized_window_releases_targets_and_resumes_presentation() {
        let probe = RecoveryProbe(Arc::new(Mutex::new(RecoveryProgress {
            started: Instant::now(),
            phase_started: Instant::now(),
            phase: RecoveryPhase::Warmup,
            frames: 0,
            completed_cycles: 0,
            zero_size_observed: false,
            orphaned_targets_observed: false,
        })));
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(RenderPlugin {
                    render_creation: super::super::renderer_settings().into(),
                    ..default()
                })
                .set(WinitPlugin {
                    run_on_any_thread: true,
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "三国争霸：窗口恢复回归".into(),
                        resolution: (640, 400).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(RenderLifecyclePlugin)
        .insert_resource(probe.clone())
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(Update, drive_window_recovery);
        app.sub_app_mut(RenderApp)
            .insert_resource(probe.clone())
            .add_systems(
                Render,
                (
                    record_orphaned_targets.before(release_orphaned_view_targets),
                    assert_orphans_released
                        .after(release_orphaned_view_targets)
                        .before(create_surfaces),
                )
                    .in_set(RenderSystems::ManageViews),
            );

        let result = app.run();
        let progress = probe.0.lock().unwrap();
        assert_eq!(result, AppExit::Success, "{progress:?}");
        assert!(
            progress.zero_size_observed,
            "minimization must reach zero size"
        );
        assert!(
            progress.orphaned_targets_observed,
            "the regression must exercise a retained target without an extracted camera"
        );
        assert_eq!(progress.completed_cycles, 2);
    }

    fn drive_window_recovery(
        probe: Res<RecoveryProbe>,
        mut windows: Query<&mut Window>,
        mut exit: MessageWriter<AppExit>,
    ) {
        let mut progress = probe.0.lock().unwrap();
        if progress.started.elapsed() > Duration::from_secs(60) {
            exit.write(AppExit::error());
            return;
        }
        let Ok(mut window) = windows.single_mut() else {
            return;
        };
        progress.frames += 1;
        let zero_size = window.physical_width() == 0 || window.physical_height() == 0;
        match progress.phase {
            RecoveryPhase::Warmup if progress.frames >= 20 => {
                eprintln!(
                    "minimizing window for cycle {}",
                    progress.completed_cycles + 1
                );
                window.set_minimized(true);
                progress.phase = RecoveryPhase::Minimizing;
                progress.phase_started = Instant::now();
            }
            RecoveryPhase::Minimizing => {
                progress.zero_size_observed |= zero_size;
                if zero_size && progress.phase_started.elapsed() > Duration::from_millis(300) {
                    eprintln!("restoring zero-sized window");
                    window.set_minimized(false);
                    progress.phase = RecoveryPhase::Restoring;
                    progress.frames = 0;
                }
            }
            RecoveryPhase::Restoring if !zero_size && progress.frames >= 20 => {
                progress.completed_cycles += 1;
                eprintln!("completed recovery cycle {}", progress.completed_cycles);
                if progress.completed_cycles == 2 {
                    exit.write(AppExit::Success);
                } else {
                    progress.phase = RecoveryPhase::Warmup;
                    progress.frames = 0;
                }
            }
            _ => {}
        }
    }

    fn record_orphaned_targets(
        probe: Res<RecoveryProbe>,
        targets: Query<Entity, (With<ViewTarget>, Without<ExtractedCamera>)>,
    ) {
        if !targets.is_empty() {
            let mut progress = probe.0.lock().unwrap();
            if !progress.orphaned_targets_observed {
                eprintln!(
                    "retained ViewTarget without ExtractedCamera before surface configuration"
                );
            }
            progress.orphaned_targets_observed = true;
        }
    }

    fn assert_orphans_released(
        targets: Query<Entity, (With<ViewTarget>, Without<ExtractedCamera>)>,
    ) {
        assert!(
            targets.is_empty(),
            "surface configuration must not retain orphaned targets"
        );
    }
}
