//! The Noetic editor: Brain, World, Species and Individuals areas, built with `bevy_ui` and
//! `bevy_feathers`.
use bevy::prelude::*;

mod app;

/// Starts the editor.
fn main() -> AppExit {
    App::new().add_plugins(app::plugin).run()
}
