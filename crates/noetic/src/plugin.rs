//! `NoeticPlugin`, the one plugin a game adds: its settings, its clock and the order
//! its systems run in inside `FixedUpdate`.
use bevy::prelude::*;
use noetic_core::world::light_level;

use crate::{asset, sync, think};

// ==== Config =================================================================

/// How often each animal thinks per second by default (RES-01).
const THINK_HZ: f32 = 10.0;
/// Real seconds one game hour lasts by default: a day of 20 real minutes.
const SECS_PER_GAME_HOUR: f32 = 20.0 * 60.0 / 24.0;
/// The hour the game day starts at by default.
const START_HOUR: f32 = 8.0;

// ==== Plugin =================================================================

/// API-RT-001 Runs Noetic animals in a game: loads `.noetic.ron` species, keeps the
/// world view up to date, and has every animal think and act inside `FixedUpdate` in
/// the order of `NoeticSet`. Insert a `NoeticConfig` before it to change its settings.
/// With the `debug` feature it also answers the editor's remote debug (API-RT-007).
pub struct NoeticPlugin;

impl Plugin for NoeticPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NoeticConfig>();
        let hour = app.world().resource::<NoeticConfig>().start_hour;
        app.insert_resource(NoeticClock {
            hour,
            light: light_level(hour),
            step: 0,
        });
        app.configure_sets(
            FixedUpdate,
            (
                NoeticSet::Sync,
                NoeticSet::Think,
                NoeticSet::Act,
                NoeticSet::Apply,
                NoeticSet::Events,
            )
                .chain(),
        );
        app.add_plugins((asset::plugin, sync::plugin, think::plugin));
        #[cfg(feature = "debug")]
        app.add_plugins(crate::debug::plugin);
    }
}

// ==== Sets ===================================================================

/// SYS-02…05 The order of one fixed step: the world view is synced, the animals that
/// are due think, every animal acts, the effects between animals apply and the events
/// go out to the game.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoeticSet {
    Sync,
    Think,
    Act,
    Apply,
    Events,
}

// ==== Resources ==============================================================

/// RES-01 The settings of Noetic in a game: how often animals think, how long a game
/// hour lasts, the hour the day starts at, and which plane of the game is the ground.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct NoeticConfig {
    pub think_hz: f32,
    pub secs_per_game_hour: f32,
    pub start_hour: f32,
    pub ground: Ground,
}

impl Default for NoeticConfig {
    fn default() -> Self {
        NoeticConfig {
            think_hz: THINK_HZ,
            secs_per_game_hour: SECS_PER_GAME_HOUR,
            start_hour: START_HOUR,
            ground: Ground::Xz,
        }
    }
}

/// Which plane of the game the animals walk on: `Xz` for a 3D game with Y up, `Xy`
/// for a 2D one. Noetic thinks in 2D on that plane (TYP-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ground {
    #[default]
    Xz,
    Xy,
}

impl Ground {
    /// The point of the ground under a position of the game.
    pub fn to_ground(self, pos: Vec3) -> Vec2 {
        match self {
            Ground::Xz => Vec2::new(pos.x, pos.z),
            Ground::Xy => pos.truncate(),
        }
    }

    /// A position of the game on the ground at `point`, at `height` off it.
    pub fn to_world(self, point: Vec2, height: f32) -> Vec3 {
        match self {
            Ground::Xz => Vec3::new(point.x, height, point.y),
            Ground::Xy => point.extend(height),
        }
    }
}

/// RES-14 The game day as Noetic counts it: the hour, its light, and the fixed steps
/// run so far. The game may set the hour; sync advances it every fixed step (PRC-01).
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct NoeticClock {
    pub hour: f32,
    pub light: f32,
    pub step: u64,
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Ground -------------------------------------------------------------

    /// UT-099 A point goes to the ground plane and back unchanged, on either plane.
    #[test]
    fn the_ground_plane_round_trips() {
        let point = Vec2::new(3.0, -4.0);
        for ground in [Ground::Xz, Ground::Xy] {
            assert_eq!(ground.to_ground(ground.to_world(point, 1.5)), point);
        }
        assert_eq!(Ground::Xz.to_world(point, 0.0), Vec3::new(3.0, 0.0, -4.0));
    }
}
