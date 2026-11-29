//! How afraid an animal is: fear rises with what it notices, by its personality, and
//! fades on its own (ALG-05).
use crate::agent::Agent;
use crate::agent::needs::{NEED_MAX, NEED_MIN};
use crate::model::Trait;
use crate::perception::Percepts;

// ==== Config =================================================================

/// Fear gain of an animal born with no fear at all (ALG-05, from the prototype).
const FEAR_GAIN_BASE: f32 = 0.4;
/// Gain added by a fear trait of 100.
const FEAR_GAIN_PER_TRAIT: f32 = 1.2;
/// Fear per second a percept of strength 1 brings, before the gain.
const FEAR_PER_PERCEPT_S: f32 = 60.0;
/// Fear that fades per second in an animal of average fear, before its trait.
const FEAR_DECAY_PER_S: f32 = 8.0;
/// Decay factor of an animal born with all the fear there is; less fear fades faster.
const FEAR_DECAY_BASE: f32 = 0.5;

// ==== Systems ================================================================

/// API-COR-005 Moves the fear of the animal for `dt` seconds (ALG-05): it rises by the
/// strongest percept, more in a fearful animal, and fades at a rate that is slower the
/// more fearful the animal was born; it stays within 0–100. The scare spots of memory
/// (M4) and the safe marks (M8) join with their code.
pub fn update_fear(agent: &mut Agent, percepts: &Percepts, dt: f32) {
    let trait_fear = f32::from(agent.traits[Trait::Fear]) / 100.0;
    let gain = percepts.best
        * (FEAR_GAIN_BASE + trait_fear * FEAR_GAIN_PER_TRAIT)
        * FEAR_PER_PERCEPT_S
        * dt;
    let decay = FEAR_DECAY_PER_S * (FEAR_DECAY_BASE + (1.0 - trait_fear));
    agent.fear = (agent.fear + gain - decay * dt).clamp(NEED_MIN, NEED_MAX);
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f32 = 1e-4;

    /// What the animal noticed, all of it at `best`.
    fn noticed(best: f32) -> Percepts {
        Percepts {
            best,
            items: Vec::new(),
        }
    }

    // ---- update_fear --------------------------------------------------------

    /// UT-022 The most fearful animal, seeing a threat at full strength for 0.1 s,
    /// gains 9.6 fear before it fades.
    #[test]
    fn a_full_percept_scares_a_fearful_animal_fast() {
        let mut agent = Agent::calm();
        agent.traits[Trait::Fear] = 100;
        let dt = 0.1;
        update_fear(&mut agent, &noticed(1.0), dt);
        let decay = FEAR_DECAY_PER_S * FEAR_DECAY_BASE * dt;
        assert!((agent.fear - (9.6 - decay)).abs() <= TOLERANCE);
    }

    /// UT-082 With nothing noticed fear fades, and never below zero.
    #[test]
    fn fear_fades_down_to_zero() {
        let mut agent = Agent::calm();
        agent.fear = 1.0;
        update_fear(&mut agent, &noticed(0.0), 1.0);
        assert!((agent.fear - NEED_MIN).abs() <= TOLERANCE);
    }
}
