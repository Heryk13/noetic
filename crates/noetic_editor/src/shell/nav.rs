//! MOD-046 Switching areas: a rail button sets the area, the main view shows that
//! area's view, and the rail lights the area shown.
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::layout::MainView;
use crate::app::Area;
use crate::theme::{ButtonVariant, highlight, text_dim};

// ==== Plugin =================================================================

/// Switches areas on a rail click and keeps the main view and the rail in step.
pub(super) fn plugin(app: &mut App) {
    for area in [Area::Brain, Area::World] {
        app.add_systems(OnEnter(area), spawn_area_view);
    }
    // the first OnEnter runs before Startup, when there is no main view to fill yet
    app.add_systems(PostStartup, spawn_area_view)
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

/// API-APP-001 step 3 Spawns the view of the area just entered in the main view. Each
/// area fills it in as it is built; until then it shows the area's name.
fn spawn_area_view(
    mut commands: Commands,
    area: Res<State<Area>>,
    main: Single<Entity, With<MainView>>,
) {
    let area = *area.get();
    let title = match area {
        Area::Brain => "SCR-02.name",
        Area::World => "SCR-05.name",
    };
    commands.spawn_scene(text_dim(title)).insert((
        AreaView(area),
        DespawnOnExit(area),
        ChildOf(*main),
    ));
}

/// API-APP-001 step 4 Lights the rail button of the area shown.
fn light_area(area: Res<State<Area>>, mut buttons: Query<(&GoToArea, &mut ButtonVariant)>) {
    for (GoToArea(target), mut variant) in &mut buttons {
        *variant = highlight(target == area.get());
    }
}
