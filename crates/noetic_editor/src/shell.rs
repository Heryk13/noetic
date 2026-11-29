//! The frame every area shares (SCR-01): the top bar, the area rail, the Project and
//! Details panels around the main view, and the status bar.
use bevy::prelude::*;

mod input;
mod layout;
mod nav;
mod status;
mod tooltip;

pub(crate) use layout::{DetailsBody, MainView, ProjectBody};
pub(crate) use nav::AreaView;

// ==== Plugin =================================================================

/// Builds the shell: its layout, and the parts that join it step by step.
pub(super) fn plugin(app: &mut App) {
    app.add_plugins((
        layout::plugin,
        nav::plugin,
        input::plugin,
        status::plugin,
        tooltip::plugin,
    ));
}
