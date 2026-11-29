//! What an animal notices around it, and how strongly (ALG-03). Vision only so far;
//! hearing, smell with the wind and habituation join in M4.
use crate::agent::Agent;
use crate::model::Species;
use crate::world::{Motion, Stimulus, WorldView};

// ==== Config =================================================================

/// How much easier a target is to see by how it moves (ALG-03).
const STILL_VISIBILITY: f32 = 0.6;
const WALK_VISIBILITY: f32 = 1.0;
const RUN_VISIBILITY: f32 = 1.3;
/// What tall grass leaves visible of a target that keeps still.
const COVER_VISIBILITY: f32 = 0.35;

// ==== Percepts ===============================================================

/// One stimulus the animal noticed: where it is and how strongly it was noticed, 0–1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percept {
    pub stimulus: Stimulus,
    pub strength: f32,
}

/// TYP-15 What the animal noticed in one think: the strongest percept and every one
/// above zero, in the order the world listed them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Percepts {
    pub best: f32,
    pub items: Vec<Percept>,
}

impl Percepts {
    /// The strongest percept, the first one on a tie; `None` when nothing was noticed.
    pub fn strongest(&self) -> Option<&Percept> {
        self.items
            .iter()
            .fold(None, |best: Option<&Percept>, p| match best {
                Some(b) if b.strength >= p.strength => Some(b),
                _ => Some(p),
            })
    }
}

// ==== Systems ================================================================

/// API-COR-003 What the animal sees now (ALG-03, vision): every stimulus inside its
/// vision cone and range, the range shrinking with the light down to its night vision,
/// a moving target easier to see and a still one in tall grass harder.
pub fn perceive(agent: &Agent, species: &Species, view: &dyn WorldView) -> Percepts {
    let senses = &species.senses;
    let light_k = senses.night_vision + (1.0 - senses.night_vision) * view.light();
    let range = senses.vision * light_k;
    let mut percepts = Percepts::default();
    for stimulus in view.stimuli() {
        let strength = sight(agent, senses.angle, range, stimulus);
        if strength > 0.0 {
            percepts.best = percepts.best.max(strength);
            percepts.items.push(Percept {
                stimulus: *stimulus,
                strength,
            });
        }
    }
    percepts
}

// ==== Helpers ================================================================

/// How strongly the animal sees one stimulus, 0–1: nothing outside its cone of
/// `angle_deg` or past `range` metres, more the nearer it is (ALG-03).
fn sight(agent: &Agent, angle_deg: f32, range: f32, stimulus: &Stimulus) -> f32 {
    if range <= 0.0 {
        return 0.0;
    }
    let to_target = stimulus.pos - agent.pos;
    let distance = to_target.length();
    // a target on top of the animal is seen whatever way it faces
    let off_heading = if distance > f32::EPSILON {
        agent.heading.angle_to(to_target).abs().to_degrees()
    } else {
        0.0
    };
    if off_heading > angle_deg / 2.0 {
        return 0.0;
    }
    let motion = match stimulus.motion {
        Motion::Still => STILL_VISIBILITY,
        Motion::Walk => WALK_VISIBILITY,
        Motion::Run => RUN_VISIBILITY,
    };
    let cover = if stimulus.in_cover && stimulus.motion == Motion::Still {
        COVER_VISIBILITY
    } else {
        1.0
    };
    ((1.0 - distance / range).clamp(0.0, 1.0) * motion * cover).min(1.0)
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::world::{Clock, Env, StimulusKind};

    const TOLERANCE: f32 = 1e-4;

    /// A world at noon, in full light, with `stimuli` in it.
    fn noon_with(stimuli: Vec<Stimulus>) -> Env {
        Env {
            clock: Clock {
                hour: 12.0,
                secs_per_game_hour: 60.0,
            },
            features: Vec::new(),
            stimuli,
        }
    }

    /// The player at `pos`, moving as `motion`, in tall grass or not.
    fn player(pos: Vec2, motion: Motion, in_cover: bool) -> Stimulus {
        Stimulus {
            kind: StimulusKind::Player,
            pos,
            motion,
            in_cover,
        }
    }

    /// A rabbit's eyes: 30 m and 340°, with night vision 0.55.
    fn rabbit() -> Species {
        let mut species = Species::diurnal(0.0);
        species.senses.vision = 30.0;
        species.senses.angle = 340.0;
        species.senses.night_vision = 0.55;
        species
    }

    // ---- perceive -----------------------------------------------------------

    /// UT-023 A rabbit sees a target 160° off its heading: its blind spot is only the
    /// 20° straight behind.
    #[test]
    fn a_rabbit_sees_almost_all_around() {
        let pos = Vec2::from_angle(160_f32.to_radians()) * 10.0;
        let world = noon_with(vec![player(pos, Motion::Walk, false)]);
        assert!(perceive(&Agent::calm(), &rabbit(), &world).best > 0.0);
        let behind = noon_with(vec![player(-Vec2::X * 10.0, Motion::Walk, false)]);
        assert_eq!(perceive(&Agent::calm(), &rabbit(), &behind).best, 0.0);
    }

    /// UT-024 A still player in tall grass is seen at 0.35 of a still player in the
    /// open.
    #[test]
    fn tall_grass_hides_a_still_player() {
        let at = Vec2::X * 20.0;
        let open = perceive(
            &Agent::calm(),
            &rabbit(),
            &noon_with(vec![player(at, Motion::Still, false)]),
        );
        let grass = perceive(
            &Agent::calm(),
            &rabbit(),
            &noon_with(vec![player(at, Motion::Still, true)]),
        );
        assert!(open.best > 0.0);
        assert!((grass.best - open.best * COVER_VISIBILITY).abs() <= TOLERANCE);
    }

    /// UT-081 At night the range shrinks to the night vision of the species.
    #[test]
    fn the_dark_shortens_the_sight() {
        let species = rabbit();
        // just past the night range, well inside the day range
        let at = Vec2::X * species.senses.vision * (species.senses.night_vision + 0.05);
        let mut world = noon_with(vec![player(at, Motion::Walk, false)]);
        assert!(perceive(&Agent::calm(), &species, &world).best > 0.0);
        world.clock.hour = 0.0;
        assert_eq!(perceive(&Agent::calm(), &species, &world).best, 0.0);
    }
}
