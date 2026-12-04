use bevy_egui::egui;
use std::time::{Duration, Instant};

use super::actions::{TransitionAction, TransitionResult, apply_transition, transition_job};
use super::i18n::Translator;
use super::runtime::{CoreAsyncEvents, CoreAsyncRuntime};
use super::state::GameUiState;
use super::style::{war_gold, war_text};

const COVER: f32 = 0.20;
const REVEAL: f32 = 0.32;
const MIN_LOADING: f32 = 0.34;
const LAYER: &str = "screen_transition";

#[derive(Clone, Copy, Debug)]
pub(super) enum TransitionKind {
    Campaign,
    Save,
    Month,
    Menu,
}

impl TransitionKind {
    fn label(self) -> &'static str {
        match self {
            Self::Campaign => "transition-campaign",
            Self::Save => "transition-save",
            Self::Month => "transition-month",
            Self::Menu => "transition-menu",
        }
    }
}

enum Phase {
    Cover(TransitionAction),
    Waiting {
        result: Option<Result<TransitionResult, String>>,
    },
    Reveal,
}

struct Animation {
    kind: TransitionKind,
    since: Instant,
    phase: Phase,
}

#[derive(Default)]
pub(super) struct InterfaceTransition {
    current: Option<Animation>,
    events: CoreAsyncEvents<Result<TransitionResult, String>>,
}

impl InterfaceTransition {
    pub(super) fn request(&mut self, action: TransitionAction) {
        if self.current.is_none() {
            self.current = Some(Animation {
                kind: action.kind(),
                since: Instant::now(),
                phase: Phase::Cover(action),
            });
        }
    }

    pub(super) fn is_active(&self) -> bool {
        self.current.is_some()
    }

    #[cfg(test)]
    pub(super) fn take_request(&mut self) -> Option<TransitionAction> {
        match self.current.take()?.phase {
            Phase::Cover(action) => Some(action),
            _ => None,
        }
    }
}

pub(super) fn advance(ctx: &egui::Context, state: &mut GameUiState, runtime: &CoreAsyncRuntime) {
    let Some(mut animation) = state.transition.current.take() else {
        return;
    };
    let elapsed = animation.since.elapsed().as_secs_f32();
    let reduced = state.applied_settings.general.reduce_motion;
    let cover = if reduced { 0.0 } else { COVER };
    let reveal = if reduced { 0.0 } else { REVEAL };
    match &mut animation.phase {
        Phase::Cover(_) if elapsed >= cover => {
            let Phase::Cover(action) =
                std::mem::replace(&mut animation.phase, Phase::Waiting { result: None })
            else {
                unreachable!();
            };
            animation.since = Instant::now();
            let job = transition_job(state, action);
            std::mem::drop(
                runtime.spawn_event_task(&state.transition.events, async move {
                    tokio::task::spawn_blocking(job)
                        .await
                        .map_err(|error| error.to_string())
                }),
            );
        }
        Phase::Waiting { result } => {
            if result.is_none() {
                *result = state.transition.events.drain().into_iter().next();
            }
            let hold = if reduced || matches!(animation.kind, TransitionKind::Menu) {
                0.0
            } else {
                MIN_LOADING
            };
            if elapsed >= hold
                && let Some(result) = result.take()
            {
                apply_transition(state, result);
                animation.phase = Phase::Reveal;
                animation.since = Instant::now();
            }
        }
        Phase::Reveal if elapsed >= reveal => return,
        Phase::Cover(_) | Phase::Reveal => {}
    }
    let delay = if matches!(animation.phase, Phase::Waiting { .. }) {
        Duration::from_millis(24)
    } else {
        Duration::ZERO
    };
    ctx.request_repaint_after(delay);
    state.transition.current = Some(animation);
}

pub(super) fn block_input(ctx: &egui::Context) {
    ctx.memory_mut(|memory| {
        memory.set_modal_layer(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new(LAYER),
        ));
        if let Some(focus) = memory.focused() {
            memory.surrender_focus(focus);
        }
    });
}

pub(super) fn paint(
    ctx: &egui::Context,
    transition: &InterfaceTransition,
    t: &Translator,
    reduced_motion: bool,
) {
    let Some(animation) = &transition.current else {
        return;
    };
    let elapsed = animation.since.elapsed().as_secs_f32();
    let (opacity, label, sweep) = match animation.phase {
        Phase::Cover(_) | Phase::Reveal if reduced_motion => return,
        Phase::Waiting { .. } if reduced_motion => (1.0, 1.0, 0.5),
        Phase::Cover(_) => (smooth(elapsed / COVER), 0.0, 0.0),
        Phase::Waiting { .. } => (1.0, smooth(elapsed / 0.14), (elapsed * 0.85).fract()),
        Phase::Reveal => (1.0 - smooth(elapsed / REVEAL), 0.0, 0.0),
    };
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new(LAYER))
        .order(egui::Order::Tooltip)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
            let painter = ui.painter();
            painter.rect_filled(
                rect,
                0.0,
                egui::Color32::from_rgb(11, 21, 21).gamma_multiply(opacity),
            );
            if label == 0.0 || matches!(animation.kind, TransitionKind::Menu) {
                return;
            }
            let center = rect.center();
            let rule = egui::Rect::from_center_size(
                center + egui::vec2(0.0, 33.0),
                egui::vec2(168.0, 2.0),
            );
            painter.rect_filled(rule, 1.0, war_gold().gamma_multiply(label * 0.22));
            let travel = rule.left() + sweep * rule.width();
            painter.with_clip_rect(rule).rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(travel, rule.center().y),
                    egui::vec2(47.0, 2.0),
                ),
                1.0,
                war_gold().gamma_multiply(label),
            );
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                t.text(animation.kind.label()),
                egui::FontId::proportional(29.0),
                war_text().gamma_multiply(label),
            );
        });
}

fn smooth(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}
