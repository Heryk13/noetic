//! The World area (SCR-05): the test playground, the simulation seen from above, with
//! its toolbar over the map.
use bevy::feathers::theme::ThemeBackgroundColor;
use bevy::feathers::tokens;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::app::Area;
use crate::shell::{AreaView, MainView};
use crate::theme::{Tooltip, UiItem, tool_button};

mod camera;
mod view;

use camera::CameraAction;

// ==== Config =================================================================

/// The space around and between the tools of the toolbar.
const TOOLBAR_PAD_PX: f32 = 6.0;
const TOOLBAR_GAP_PX: f32 = 4.0;

// ==== Plugin =================================================================

/// Builds the World area: its view, its camera and what the map draws.
pub(super) fn plugin(app: &mut App) {
    app.add_plugins((camera::plugin, view::plugin))
        .add_systems(OnEnter(Area::World), spawn_world_area);
}

// ==== Components =============================================================

/// SCR-05-08 The part of the World view the map shows through.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
struct WorldCanvas;

// ==== Systems ================================================================

/// Spawns the World view in the main view: the toolbar, then the map below it.
fn spawn_world_area(mut commands: Commands, main: Single<Entity, With<MainView>>) {
    commands.spawn_scene(world_area()).insert((
        AreaView(Area::World),
        DespawnOnExit(Area::World),
        ChildOf(*main),
    ));
}

// ==== Helpers ================================================================

/// The World view: a toolbar row, and the canvas the map camera draws into.
fn world_area() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
        }
        Children [
            Node {
                padding: UiRect::all(px(TOOLBAR_PAD_PX)),
                column_gap: px(TOOLBAR_GAP_PX),
                align_items: AlignItems::Center,
            }
            ThemeBackgroundColor(tokens::PANE_HEADER_BG)
            Children [
                @tool_button("SCR-05-13.out")
                #btnWorldZoomOut
                UiItem("SCR-05-13")
                Tooltip
                CameraAction::ZoomOut
                --
                @tool_button("SCR-05-13.in")
                #btnWorldZoomIn
                UiItem("SCR-05-13")
                Tooltip
                CameraAction::ZoomIn
                --
                @tool_button("SCR-05-14.label")
                #btnWorldFit
                UiItem("SCR-05-14")
                Tooltip
                CameraAction::Fit
            ]
            --
            #cnvWorld
            UiItem("SCR-05-08")
            WorldCanvas
            Hovered
            Node { flex_grow: 1.0 }
        ]
    }
}
