//! The one place the editor builds Feathers widgets, with the default dark theme
//! unchanged (DP-05): the Feathers API moves between Bevy versions, and this file
//! absorbs it. Every helper takes an i18n key, never the words.
use bevy::feathers::controls::{FeathersButton, FeathersToolButton};
use bevy::feathers::display::{caption, label, label_dim};
use bevy::prelude::*;

use crate::i18n::tr;

/// How a button is drawn; a system sets it to light up the selected one.
pub(crate) use bevy::feathers::controls::ButtonVariant;

// ==== Components =============================================================

/// CMP-12 The External Design item an entity of the UI is, such as `"SCR-01-16"`, so
/// a test or a review can go from the screen to the design and back.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct UiItem(pub &'static str);

// ==== Widgets ================================================================

/// A line of text in the main colour.
pub(crate) fn text(key: &'static str) -> impl Scene {
    label(tr(key))
}

/// A line of text in the dimmed colour, for headers and secondary facts.
pub(crate) fn text_dim(key: &'static str) -> impl Scene {
    label_dim(tr(key))
}

/// A button with a caption, in the accent colour while `selected`: the area shown, a
/// panel that is open.
pub(crate) fn button(key: &'static str, selected: bool) -> impl Scene {
    bsn! {
        @FeathersButton {
            @caption: bsn! { @caption(tr(key)) },
            @variant: {ButtonVariant::selected(selected)},
        }
    }
}

/// A small button with no background until hovered, for a panel header.
pub(crate) fn tool_button(key: &'static str) -> impl Scene {
    bsn! {
        @FeathersToolButton {
            @caption: bsn! { @caption(tr(key)) },
            @variant: ButtonVariant::Plain,
        }
    }
}

/// Lights up a button while `selected`.
pub(crate) fn highlight(selected: bool) -> ButtonVariant {
    ButtonVariant::selected(selected)
}
