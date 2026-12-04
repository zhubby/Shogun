use bevy::ecs::system::SystemParam;
use bevy::input::{
    ButtonState,
    keyboard::{KeyboardFocusLost, KeyboardInput},
};
use bevy::prelude::{Entity, KeyCode, Local, MessageReader};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ShortcutModifiers {
    pub(super) ctrl: bool,
    pub(super) shift: bool,
    pub(super) alt: bool,
    pub(super) super_key: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::core) struct ShortcutPress {
    pub(super) key: KeyCode,
    pub(super) modifiers: ShortcutModifiers,
}

/// Read each physical press once, retaining modifiers at the time of the press.
/// A frame-end ButtonInput snapshot loses modifiers released in the same frame.
#[derive(SystemParam)]
pub(in crate::core) struct ShortcutInput<'w, 's> {
    keyboard: MessageReader<'w, 's, KeyboardInput>,
    focus_lost: MessageReader<'w, 's, KeyboardFocusLost>,
    held: Local<'s, BTreeSet<KeyCode>>,
}

impl ShortcutInput<'_, '_> {
    pub(in crate::core) fn take_presses(
        &mut self,
        focused_window: Option<Entity>,
    ) -> Vec<ShortcutPress> {
        let lost_focus = !self.focus_lost.is_empty();
        self.focus_lost.clear();
        let Some(window) = focused_window.filter(|_| !lost_focus) else {
            self.held.clear();
            self.keyboard.clear();
            return Vec::new();
        };

        let mut presses = Vec::new();
        for event in self.keyboard.read() {
            if event.window != window {
                continue;
            }
            match event.state {
                ButtonState::Released => {
                    self.held.remove(&event.key_code);
                }
                ButtonState::Pressed => {
                    let fresh_press = self.held.insert(event.key_code);
                    if fresh_press && !event.repeat {
                        let any_held =
                            |left, right| self.held.contains(&left) || self.held.contains(&right);
                        presses.push(ShortcutPress {
                            key: event.key_code,
                            modifiers: ShortcutModifiers {
                                ctrl: any_held(KeyCode::ControlLeft, KeyCode::ControlRight),
                                shift: any_held(KeyCode::ShiftLeft, KeyCode::ShiftRight),
                                alt: any_held(KeyCode::AltLeft, KeyCode::AltRight),
                                super_key: any_held(KeyCode::SuperLeft, KeyCode::SuperRight),
                            },
                        });
                    }
                }
            }
        }
        presses
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        ShortcutAction, ShortcutSettings, binding_from_key_presses, handle_shortcut_input,
    };
    use super::*;
    use crate::core::state::{GameUiState, Screen};
    use bevy::input::keyboard::{Key, NativeKey};
    use bevy::prelude::{App, ResMut, Resource, Update};

    #[derive(Default, Resource)]
    struct Captured {
        window: Option<Entity>,
        first_pass: Vec<ShortcutPress>,
        second_pass: Vec<ShortcutPress>,
    }

    fn capture(mut input: ShortcutInput, mut output: ResMut<Captured>) {
        output.first_pass = input.take_presses(output.window);
        output.second_pass = input.take_presses(output.window);
    }

    fn test_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_message::<KeyboardInput>()
            .add_message::<KeyboardFocusLost>();
        let window = app.world_mut().spawn_empty().id();
        app.insert_resource(Captured {
            window: Some(window),
            ..Default::default()
        });
        app.add_systems(Update, capture);
        (app, window)
    }

    fn send(app: &mut App, window: Entity, key: KeyCode, state: ButtonState, repeat: bool) {
        app.world_mut().write_message(KeyboardInput {
            key_code: key,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat,
            window,
        });
    }

    fn tap(app: &mut App, window: Entity, key: KeyCode) {
        send(app, window, key, ButtonState::Pressed, false);
        send(app, window, key, ButtonState::Released, false);
    }

    fn chord(app: &mut App, window: Entity, modifier: KeyCode, key: KeyCode) {
        send(app, window, modifier, ButtonState::Pressed, false);
        tap(app, window, key);
        send(app, window, modifier, ButtonState::Released, false);
    }

    fn action(app: &App) -> Option<ShortcutAction> {
        ShortcutSettings::default().action_for_input(&app.world().resource::<Captured>().first_pass)
    }

    #[test]
    fn fast_ctrl_enter_does_not_become_plain_enter() {
        let (mut app, window) = test_app();
        chord(&mut app, window, KeyCode::ControlLeft, KeyCode::Enter);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::EndMonth));
    }

    #[test]
    fn fast_ctrl_s_and_rebinding_keep_the_modifier_after_release() {
        let (mut app, window) = test_app();
        chord(&mut app, window, KeyCode::ControlRight, KeyCode::KeyS);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::ToggleSavePanel));
        let captured = &app.world().resource::<Captured>().first_pass;
        let binding = binding_from_key_presses(captured).unwrap().unwrap();
        assert_eq!(binding.display_name().as_deref(), Some("Ctrl+S"));
    }

    #[test]
    fn modifiers_pressed_after_enter_do_not_retroactively_change_the_action() {
        let (mut app, window) = test_app();
        tap(&mut app, window, KeyCode::Enter);
        send(
            &mut app,
            window,
            KeyCode::ControlLeft,
            ButtonState::Pressed,
            false,
        );
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::OpenCouncilHall));
    }

    #[test]
    fn modifiers_held_between_frames_and_two_control_keys_are_tracked_separately() {
        let (mut app, window) = test_app();
        send(
            &mut app,
            window,
            KeyCode::ControlLeft,
            ButtonState::Pressed,
            false,
        );
        send(
            &mut app,
            window,
            KeyCode::ControlRight,
            ButtonState::Pressed,
            false,
        );
        app.update();
        send(
            &mut app,
            window,
            KeyCode::ControlLeft,
            ButtonState::Released,
            false,
        );
        tap(&mut app, window, KeyCode::Enter);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::EndMonth));
        send(
            &mut app,
            window,
            KeyCode::ControlRight,
            ButtonState::Released,
            false,
        );
        tap(&mut app, window, KeyCode::Enter);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::OpenCouncilHall));
    }

    #[test]
    fn repeat_and_release_events_cannot_replay_discrete_actions() {
        let (mut app, window) = test_app();
        send(&mut app, window, KeyCode::KeyC, ButtonState::Pressed, false);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::ToggleCityList));
        send(&mut app, window, KeyCode::KeyC, ButtonState::Pressed, true);
        send(&mut app, window, KeyCode::KeyC, ButtonState::Pressed, false);
        app.update();
        assert_eq!(action(&app), None);
        send(
            &mut app,
            window,
            KeyCode::KeyC,
            ButtonState::Released,
            false,
        );
        app.update();
        assert_eq!(action(&app), None);
        tap(&mut app, window, KeyCode::KeyC);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::ToggleCityList));
    }

    #[test]
    fn a_second_ui_pass_cannot_replay_input_or_defer_a_blocked_shortcut() {
        let (mut app, window) = test_app();
        chord(&mut app, window, KeyCode::ControlLeft, KeyCode::KeyS);
        app.update();
        let output = app.world().resource::<Captured>();
        assert!(output.second_pass.is_empty());
        let mut state = GameUiState {
            screen: Screen::InGame,
            settings_open: true,
            ..GameUiState::default()
        };
        handle_shortcut_input(
            &bevy_egui::egui::Context::default(),
            &output.first_pass,
            &mut state,
        );
        assert!(!state.save_panel_open);
        state.settings_open = false;
        app.update();
        handle_shortcut_input(
            &bevy_egui::egui::Context::default(),
            &app.world().resource::<Captured>().first_pass,
            &mut state,
        );
        assert!(!state.save_panel_open);
    }

    #[test]
    fn lost_focus_drops_pending_input_and_clears_held_modifiers() {
        let (mut app, window) = test_app();
        send(
            &mut app,
            window,
            KeyCode::ControlLeft,
            ButtonState::Pressed,
            false,
        );
        app.update();
        tap(&mut app, window, KeyCode::Enter);
        app.world_mut().write_message(KeyboardFocusLost);
        app.update();
        assert_eq!(action(&app), None);
        tap(&mut app, window, KeyCode::Enter);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::OpenCouncilHall));
    }

    #[test]
    fn other_windows_and_unfocused_input_cannot_activate_shortcuts() {
        let (mut app, window) = test_app();
        let other_window = app.world_mut().spawn_empty().id();
        chord(&mut app, other_window, KeyCode::ControlLeft, KeyCode::Enter);
        app.update();
        assert_eq!(action(&app), None);
        app.world_mut().resource_mut::<Captured>().window = None;
        chord(&mut app, window, KeyCode::ControlLeft, KeyCode::Enter);
        app.update();
        assert_eq!(action(&app), None);
        app.world_mut().resource_mut::<Captured>().window = Some(window);
        tap(&mut app, window, KeyCode::Enter);
        app.update();
        assert_eq!(action(&app), Some(ShortcutAction::OpenCouncilHall));
    }
}
