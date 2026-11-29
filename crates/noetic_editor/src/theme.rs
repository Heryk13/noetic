//! The one place the editor builds Feathers widgets, with the default dark theme
//! unchanged (DP-05): the Feathers API moves between Bevy versions, and this file
//! absorbs it. Every helper takes an i18n key, never the words.
use bevy::feathers::display::{label, label_dim};
use bevy::prelude::*;

use crate::i18n::tr;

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
