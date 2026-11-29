//! MOD-046 Switching areas: a rail button sets the area, the main view shows that
//! area's view, and the rail lights the area shown.
use bevy::feathers::theme::ThemeBackgroundColor;
use bevy::feathers::tokens;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::layout::MainView;
use crate::app::Area;
use crate::theme::{ButtonVariant, highlight, text_dim};

// ==== Plugin =================================================================

/// Switches areas on a rail click and keeps the main view and the rail in step. The
/// World area spawns its own view.
pub(super) fn plugin(app: &mut App) {
    // the first OnEnter runs before Startup, when there is no main view to fill yet
    app.add_systems(OnEnter(Area::Brain), spawn_brain_view)
        .add_systems(PostStartup, spawn_brain_view)
        .add_systems(Update, light_area.run_if(state_changed::<Area>))
        .add_observer(set_area_on_click);
}

// ==== Components =============================================================

/// A rail button: the area it opens.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct GoToArea(pub Area);

/// CMP-16 The root of the view an area spawns in the main view; leaving the area
/// despawns it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct AreaView(pub Area);

// ==== Systems ================================================================

/// API-APP-001 A rail button was clicked: the editor switches to its area.
fn set_area_on_click(
    activate: On<Activate>,
    buttons: Query<&GoToArea>,
    mut next: ResMut<NextState<Area>>,
) {
    if let Ok(GoToArea(area)) = buttons.get(activate.entity) {
        next.set(*area);
    }
}

/// API-APP-001 step 3 Spawns the view of the Brain area in the main view: its name,
/// until the graph is built.
fn spawn_brain_view(mut commands: Commands, main: Single<Entity, With<MainView>>) {
    commands.spawn_scene(brain_placeholder()).insert((
        AreaView(Area::Brain),
        DespawnOnExit(Area::Brain),
        ChildOf(*main),
    ));
}

/// API-APP-001 step 4 Lights the rail button of the area shown.
fn light_area(area: Res<State<Area>>, mut buttons: Query<(&GoToArea, &mut ButtonVariant)>) {
    for (GoToArea(target), mut variant) in &mut buttons {
        *variant = highlight(target == area.get());
    }
}

// ==== Helpers ================================================================

/// The Brain view until the graph is built: the area's name on the window colour.
fn brain_placeholder() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
        Children [ @text_dim("SCR-02.name") ]
    }
}
