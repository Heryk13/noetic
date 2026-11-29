//! What the core asks of the world an animal lives in. The editor answers it from its
//! `SimWorld` and a game from its own scene, so the core never depends on either.
use std::collections::BTreeMap;

use glam::Vec2;

use crate::agent::Agent;
use crate::model::Species;

// ==== Config =================================================================

/// Light at night, from 20 h to 5 h (API-SIM-006).
const NIGHT_LIGHT: f32 = 0.05;
/// Hours of dawn: the light rises from night to day between them.
const DAWN_HOURS: (f32, f32) = (5.0, 7.0);
/// Hours of dusk: the light falls from day to night between them.
const DUSK_HOURS: (f32, f32) = (18.0, 20.0);
/// Below this speed (m/s) a stimulus counts as standing still (ALG-03).
const STILL_BELOW_M_S: f32 = 0.5;
/// From this speed a stimulus counts as running.
const RUN_FROM_M_S: f32 = 3.0;

// ==== World View =============================================================

/// TYP-14 The read-only questions an animal asks its world; the rest of TYP-14 joins
/// as the code that asks it does. Only the clock is required, so a bare `Clock` is a
/// world with nothing in it.
pub trait WorldView {
    /// The hour of the game day, from 0.0 up to 24.0.
    fn hour(&self) -> f32;
    /// How many real seconds one game hour lasts, to turn a step's seconds into the
    /// game hours the needs rise by.
    fn secs_per_game_hour(&self) -> f32;
    /// The closest point of the nearest feature of `kind` within `radius` metres of
    /// `pos`: `pos` itself when it is already inside one, `None` when there is none.
    fn nearest(&self, kind: FeatureKind, pos: Vec2, radius: f32) -> Option<Vec2> {
        let _ = (kind, pos, radius);
        None
    }
    /// How light it is, 0.05 at night to 1.0 by day (API-SIM-006).
    fn light(&self) -> f32 {
        light_level(self.hour())
    }
    /// What an animal may notice: the player, noises and other animals it fears.
    fn stimuli(&self) -> &[Stimulus] {
        &[]
    }
}

// ==== Features ===============================================================

/// CMP-03 The kinds of place an animal looks for; the game marks them with components
/// of the same names, and unmarked ground is open (FR-604).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FeatureKind {
    Water,
    Food,
    Burrow,
    Bush,
    Tree,
    Mud,
    Cover,
}

/// One marked place of the world: a zone of `kind` with its centre and radius in
/// metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feature {
    pub kind: FeatureKind,
    pub pos: Vec2,
    pub radius: f32,
}

// ==== Stimuli ================================================================

/// What a stimulus is, so the animal knows what it fears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StimulusKind {
    Player,
    Noise,
}

/// How a stimulus moves: a moving one is easier to see and louder (ALG-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Motion {
    #[default]
    Still,
    Walk,
    Run,
}

/// Something an animal may notice: what it is, where, how it moves and whether it is
/// in tall grass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stimulus {
    pub kind: StimulusKind,
    pub pos: Vec2,
    pub motion: Motion,
    pub in_cover: bool,
}

// ==== Clock ==================================================================

/// The world's clock: the hour of the game day now and how long a game hour lasts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    pub hour: f32,
    pub secs_per_game_hour: f32,
}

impl WorldView for Clock {
    fn hour(&self) -> f32 {
        self.hour
    }

    fn secs_per_game_hour(&self) -> f32 {
        self.secs_per_game_hour
    }
}

/// The game hours that `dt` real seconds make in this world; none when a game hour has
/// no length.
pub fn game_hours(view: &dyn WorldView, dt: f32) -> f32 {
    // a game hour of no length means game time stands still, not a division by zero
    let secs = view.secs_per_game_hour();
    if secs > 0.0 { dt / secs } else { 0.0 }
}

// ==== Env ====================================================================

/// The part of the editor's world an animal sees: its clock and its marked places.
/// `tick` holds the animals mutably, so the view is this, the rest of the world, in a
/// field of its own (TYP-14).
#[derive(Debug, Clone, PartialEq)]
pub struct Env {
    pub clock: Clock,
    pub features: Vec<Feature>,
    pub stimuli: Vec<Stimulus>,
}

impl WorldView for Env {
    fn hour(&self) -> f32 {
        self.clock.hour
    }

    fn secs_per_game_hour(&self) -> f32 {
        self.clock.secs_per_game_hour
    }

    fn nearest(&self, kind: FeatureKind, pos: Vec2, radius: f32) -> Option<Vec2> {
        nearest_in(&self.features, kind, pos, radius)
    }

    fn stimuli(&self) -> &[Stimulus] {
        &self.stimuli
    }
}

// ==== Sim World ==============================================================

/// TYP-13 The world the editor simulates: what the animals see of it, its animals in
/// id order and the species they belong to, by name. Wind, terrain, marks, stimuli and
/// the spatial grid join `env` with perception.
#[derive(Debug, Clone, PartialEq)]
pub struct SimWorld {
    pub env: Env,
    pub agents: Vec<Agent>,
    pub species: BTreeMap<String, Species>,
}

// ==== Helpers ================================================================

/// API-SIM-006 How light it is at `hour`: 0.05 at night, 1.0 by day, a smooth step
/// between them at dawn and at dusk.
pub fn light_level(hour: f32) -> f32 {
    let hour = hour.rem_euclid(24.0);
    let day = if hour < DAWN_HOURS.1 {
        smoothstep(DAWN_HOURS.0, DAWN_HOURS.1, hour)
    } else {
        1.0 - smoothstep(DUSK_HOURS.0, DUSK_HOURS.1, hour)
    };
    NIGHT_LIGHT + (1.0 - NIGHT_LIGHT) * day
}

/// 0 up to `start`, 1 from `end`, an S-curve between.
fn smoothstep(start: f32, end: f32, x: f32) -> f32 {
    let t = ((x - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The closest point of the nearest feature of `kind` within `radius` of `pos`, or
/// `pos` itself inside one; a tie goes to the feature listed first.
pub fn nearest_in(features: &[Feature], kind: FeatureKind, pos: Vec2, radius: f32) -> Option<Vec2> {
    // ponytail: a linear scan over every feature, the spatial grid (cell 8 m, RES-02)
    // when a world holds thousands
    let mut best: Option<(f32, Vec2)> = None;
    for feature in features.iter().filter(|f| f.kind == kind) {
        let to_pos = pos - feature.pos;
        let from_rim = (to_pos.length() - feature.radius).max(0.0);
        if from_rim > radius || best.is_some_and(|(d, _)| d <= from_rim) {
            continue;
        }
        let point = if from_rim == 0.0 {
            pos
        } else {
            feature.pos + to_pos.normalize_or_zero() * feature.radius
        };
        best = Some((from_rim, point));
    }
    best.map(|(_, point)| point)
}

/// How a stimulus moving at `speed` m/s moves, as perception reads it: still, at a
/// walk, or running.
pub fn motion_at(speed: f32) -> Motion {
    if speed < STILL_BELOW_M_S {
        Motion::Still
    } else if speed < RUN_FROM_M_S {
        Motion::Walk
    } else {
        Motion::Run
    }
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f32 = 1e-4;

    fn pond(x: f32, radius: f32) -> Feature {
        Feature {
            kind: FeatureKind::Water,
            pos: Vec2::new(x, 0.0),
            radius,
        }
    }

    // ---- light_level --------------------------------------------------------

    /// UT-031 Night is 0.05, noon 1.0, and dawn and dusk halfway between.
    #[test]
    fn light_follows_the_day() {
        let halfway = NIGHT_LIGHT + (1.0 - NIGHT_LIGHT) / 2.0;
        assert!((light_level(0.0) - NIGHT_LIGHT).abs() <= TOLERANCE);
        assert!((light_level(6.0) - halfway).abs() <= TOLERANCE);
        assert!((light_level(12.0) - 1.0).abs() <= TOLERANCE);
        assert!((light_level(19.0) - halfway).abs() <= TOLERANCE);
    }

    // ---- nearest_in ---------------------------------------------------------

    /// UT-077 The nearest feature of the kind wins, and the point is on its rim, toward
    /// the animal.
    #[test]
    fn the_nearest_feature_is_reached_at_its_rim() {
        let features = [pond(20.0, 2.0), pond(10.0, 3.0)];
        let point = nearest_in(&features, FeatureKind::Water, Vec2::ZERO, 50.0);
        assert!(point.is_some_and(|p| (p - Vec2::new(7.0, 0.0)).length() <= TOLERANCE));
    }

    /// UT-078 Inside a feature the animal is already there; past the radius, or with
    /// no feature of the kind, there is none.
    #[test]
    fn inside_is_here_and_too_far_is_nothing() {
        let features = [pond(1.0, 3.0)];
        assert_eq!(
            nearest_in(&features, FeatureKind::Water, Vec2::ZERO, 1.0),
            Some(Vec2::ZERO)
        );
        let far = [pond(100.0, 1.0)];
        assert_eq!(nearest_in(&far, FeatureKind::Water, Vec2::ZERO, 50.0), None);
        assert_eq!(
            nearest_in(&features, FeatureKind::Food, Vec2::ZERO, 50.0),
            None
        );
    }

    // ---- motion_at ----------------------------------------------------------

    /// UT-100 A stimulus stands, walks or runs by how fast it moves.
    #[test]
    fn a_stimulus_moves_by_speed() {
        assert_eq!(motion_at(STILL_BELOW_M_S / 2.0), Motion::Still);
        assert_eq!(
            motion_at((STILL_BELOW_M_S + RUN_FROM_M_S) / 2.0),
            Motion::Walk
        );
        assert_eq!(motion_at(RUN_FROM_M_S * 2.0), Motion::Run);
    }
}
