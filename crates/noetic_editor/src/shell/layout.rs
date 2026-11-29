//! MOD-045 The window frame: a top bar, a body of four columns (the area rail, the
//! Project panel, the main view and the Details panel) and a status bar, at the sizes
//! of the prototype. Each part carries the object name and item of the External Design.
use bevy::feathers::theme::{ThemeBackgroundColor, ThemeBorderColor};
use bevy::feathers::tokens;
use bevy::prelude::*;

use crate::theme::{UiItem, text, text_dim};

// ==== Config =================================================================

/// The least height of the top bar and of the status bar.
const TOP_BAR_MIN_PX: f32 = 50.0;
const STATUS_BAR_MIN_PX: f32 = 28.0;
/// The space at either end of the two bars, and between the groups of the top bar.
const BAR_PAD_PX: f32 = 12.0;
const TOP_BAR_GAP_PX: f32 = 14.0;
/// The widths of the columns around the main view.
const RAIL_W_PX: f32 = 72.0;
const PROJECT_W_PX: f32 = 270.0;
const DETAILS_W_PX: f32 = 340.0;
/// The space inside the rail and the panels.
const PANEL_PAD_PX: f32 = 8.0;
/// The lines between the parts of the frame.
const LINE_PX: f32 = 1.0;

// ==== Plugin =================================================================

/// Spawns the frame once, when the editor starts (SYS-12).
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_shell);
}

// ==== Systems ================================================================

/// API-APP-008 Spawns the frame: the top bar with the logo, the rail, the Project
/// panel, the main view, the Details panel and the status bar.
fn spawn_shell(mut commands: Commands) {
    commands.spawn_scene(shell());
}

// ==== Helpers ================================================================

/// The whole window: the top bar, the body and the status bar, one under the other.
fn shell() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
        Children [
            @top_bar()
            --
            @body()
            --
            @status_bar()
        ]
    }
}

/// SCR-01-01 The top bar, with the logo and product name (API-APP-010). The logo is
/// text until the editor has an image of it.
fn top_bar() -> impl Scene {
    bsn! {
        #hdrTop
        UiItem("SCR-01-01")
        Node {
            min_height: px(TOP_BAR_MIN_PX),
            padding: UiRect::horizontal(px(BAR_PAD_PX)),
            align_items: AlignItems::Center,
            column_gap: px(TOP_BAR_GAP_PX),
            border: UiRect::bottom(px(LINE_PX)),
        }
        ThemeBackgroundColor(tokens::PANE_HEADER_BG)
        ThemeBorderColor(tokens::PANE_HEADER_BORDER)
        Children [
            @text("SCR-01-02.label")
            #imgLogo
            UiItem("SCR-01-02")
        ]
    }
}

/// The four columns between the two bars; the main view takes the width left over.
fn body() -> impl Scene {
    bsn! {
        Node {
            flex_grow: 1.0,
            min_height: px(0),
        }
        Children [
            #navAreaBar
            UiItem("SCR-01-11")
            Node {
                width: px(RAIL_W_PX),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(PANEL_PAD_PX)),
                border: UiRect::right(px(LINE_PX)),
            }
            ThemeBackgroundColor(tokens::PANE_HEADER_BG)
            ThemeBorderColor(tokens::PANE_HEADER_BORDER)
            --
            #pnlProject
            UiItem("SCR-01-16")
            Node {
                width: px(PROJECT_W_PX),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(PANEL_PAD_PX)),
                border: UiRect::right(px(LINE_PX)),
            }
            ThemeBackgroundColor(tokens::PANE_BODY_BG)
            ThemeBorderColor(tokens::PANE_HEADER_BORDER)
            Children [ @text_dim("SCR-01-16.label") ]
            --
            #pnlMain
            UiItem("SCR-01-18")
            Node {
                flex_grow: 1.0,
                min_width: px(0),
            }
            --
            #pnlDetails
            UiItem("SCR-01-19")
            Node {
                width: px(DETAILS_W_PX),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(PANEL_PAD_PX)),
                border: UiRect::left(px(LINE_PX)),
            }
            ThemeBackgroundColor(tokens::PANE_BODY_BG)
            ThemeBorderColor(tokens::PANE_HEADER_BORDER)
            Children [ @text_dim("SCR-01-19.label") ]
        ]
    }
}

/// SCR-01-21 The status bar; what it says joins with the simulation (API-APP-007).
fn status_bar() -> impl Scene {
    bsn! {
        #barStatus
        UiItem("SCR-01-21")
        Node {
            min_height: px(STATUS_BAR_MIN_PX),
            padding: UiRect::horizontal(px(BAR_PAD_PX)),
            align_items: AlignItems::Center,
            border: UiRect::top(px(LINE_PX)),
        }
        ThemeBackgroundColor(tokens::PANE_HEADER_BG)
        ThemeBorderColor(tokens::PANE_HEADER_BORDER)
    }
}
