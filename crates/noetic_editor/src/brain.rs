//! The Brain area (SCR-02): a species' brain as a graph of blocks to edit, compiled
//! back into the `Brain` the species runs.
use std::collections::BTreeMap;

use bevy::prelude::*;

mod activity;
mod camera;
mod compile;
mod details;
mod edit;
mod library;
mod live;
mod model;
mod rules;
mod steps;
mod view;

use model::BrainGraph;

// ==== Plugin =================================================================

/// Builds the Brain area: its graph view, the camera over it, its edits, the details
/// of the selected block, the libraries and the animal followed live.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<BrainGraphs>().add_plugins((
        camera::plugin,
        details::plugin,
        edit::plugin,
        library::plugin,
        live::plugin,
        steps::plugin,
        view::plugin,
    ));
}

// ==== Resources ==============================================================

/// The brain graphs being edited, by species name. A species' graph is built from the
/// project the first time it is shown, and keeps its layout from then on.
#[derive(Resource, Debug, Clone, PartialEq, Default)]
pub(crate) struct BrainGraphs {
    pub by_species: BTreeMap<String, BrainGraph>,
}
