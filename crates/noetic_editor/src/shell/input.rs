//! MOD-044 Keyboard shortcuts (KEY-xx): which keys do what, and nothing while a text
//! field is being typed in.
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;

use super::layout::{PanelSide, ShellLayout, toggle_panel};
use crate::sim_host::{SimHost, toggle_running};

// ==== Plugin =================================================================

/// Runs the shortcuts every frame.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, run_shortcuts);
}

// ==== Systems ================================================================

/// API-APP-009 Does what the keys pressed this frame ask for: Space pauses or runs
/// the simulation (KEY-01), Ctrl+B and Ctrl+I hide or show the Project and Details
/// panels (KEY-02, KEY-03).
fn run_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    text_fields: Query<(), With<EditableText>>,
    mut layout: ResMut<ShellLayout>,
    mut host: ResMut<SimHost>,
) {
    let typing = focus
        .get()
        .is_some_and(|entity| text_fields.contains(entity));
    match shortcut_for(&keys, typing) {
        Some(Shortcut::ToggleRunning) => toggle_running(&mut host),
        Some(Shortcut::TogglePanel(side)) => toggle_panel(&mut layout, side),
        None => {}
    }
}

// ==== Helpers ================================================================

/// What a shortcut does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shortcut {
    ToggleRunning,
    TogglePanel(PanelSide),
}

/// The shortcut the keys pressed this frame make, if any; none while `typing` in a
/// text field, so a letter typed into a name never fires one.
fn shortcut_for(keys: &ButtonInput<KeyCode>, typing: bool) -> Option<Shortcut> {
    if typing {
        return None;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if !ctrl && keys.just_pressed(KeyCode::Space) {
        Some(Shortcut::ToggleRunning)
    } else if ctrl && keys.just_pressed(KeyCode::KeyB) {
        Some(Shortcut::TogglePanel(PanelSide::Left))
    } else if ctrl && keys.just_pressed(KeyCode::KeyI) {
        Some(Shortcut::TogglePanel(PanelSide::Right))
    } else {
        None
    }
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// The keys, all pressed this frame.
    fn pressed(keys: &[KeyCode]) -> ButtonInput<KeyCode> {
        let mut input = ButtonInput::default();
        for &key in keys {
            input.press(key);
        }
        input
    }

    // ---- shortcut_for -------------------------------------------------------

    /// UT-103 Space runs or pauses, Ctrl+B and Ctrl+I toggle the two panels, B alone
    /// does nothing, and nothing fires while typing in a text field.
    #[test]
    fn shortcuts_need_ctrl_and_never_fire_while_typing() {
        let ctrl_b = pressed(&[KeyCode::ControlLeft, KeyCode::KeyB]);
        assert_eq!(
            shortcut_for(&ctrl_b, false),
            Some(Shortcut::TogglePanel(PanelSide::Left))
        );
        assert_eq!(
            shortcut_for(&pressed(&[KeyCode::ControlRight, KeyCode::KeyI]), false),
            Some(Shortcut::TogglePanel(PanelSide::Right))
        );
        assert_eq!(shortcut_for(&pressed(&[KeyCode::KeyB]), false), None);
        let space = pressed(&[KeyCode::Space]);
        assert_eq!(shortcut_for(&space, false), Some(Shortcut::ToggleRunning));
        assert_eq!(shortcut_for(&space, true), None);
        assert_eq!(shortcut_for(&ctrl_b, true), None);
    }
}
