//! Fights between animals, the damage they take and how they heal (MOD-004, ALG-11b):
//! pain frightens an animal, a hurt one limps, one with no health left dies, and
//! health comes back with the game hours, faster at rest.
use crate::agent::needs::NEED_MAX;
use crate::agent::{Agent, AgentState};
use crate::model::Species;
use crate::steps::is_resting;

// ==== Config =================================================================

/// How much fear one point of damage gives an animal that feels all its pain.
const FEAR_PER_DAMAGE: f32 = 2.0;
/// How much faster an animal heals while it rests.
const REST_HEAL_FACTOR: f32 = 2.0;

// ==== Systems ================================================================

/// API-COR-014 Hurts the animal by `dmg` (ALG-11b): its health drops, the pain
/// frightens it by what its species does not shrug off, it limps below the species'
/// share of health, and at no health left it dies. A dead animal takes no more.
pub fn apply_damage(agent: &mut Agent, species: &Species, dmg: f32) {
    if agent.state == AgentState::Dead {
        return;
    }
    let health = &species.health;
    agent.health -= dmg;
    let pain = dmg * (1.0 - health.pain_resist) * FEAR_PER_DAMAGE;
    agent.fear = (agent.fear + pain).min(NEED_MAX);
    agent.limping = agent.health / health.max < health.limp_below;
    if agent.health <= 0.0 {
        agent.health = 0.0;
        agent.goal = None;
        agent.state = AgentState::Dead;
    }
}

/// API-COR-014 Heals the animal for `delta_hours` game hours (ALG-11b): by the
/// species' rate, twice as fast at rest, never past its full health; it stops limping
/// once healed past the limp share. A dead animal stays dead.
pub fn heal(agent: &mut Agent, species: &Species, delta_hours: f32) {
    if agent.state == AgentState::Dead {
        return;
    }
    let health = &species.health;
    let rate = if is_resting(agent, species) {
        health.heal_per_h * REST_HEAL_FACTOR
    } else {
        health.heal_per_h
    };
    agent.health = (agent.health + rate * delta_hours).min(health.max);
    agent.limping = agent.health / health.max < health.limp_below;
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::HealthSpec;

    const TOLERANCE: f32 = 1e-4;

    /// A species with `max` health that feels half its pain, limps below 40 % and
    /// heals 4 a game hour.
    fn hardy(max: f32) -> Species {
        let mut species = Species::diurnal(0.0);
        species.health = HealthSpec {
            max,
            pain_resist: 0.5,
            heal_per_h: 4.0,
            limp_below: 0.4,
        };
        species
    }

    // ---- apply_damage -------------------------------------------------------

    /// UT-165 Damage takes health and frightens by the pain felt, an animal below its
    /// limp share limps, and one with no health left dies and takes no more.
    #[test]
    fn damage_hurts_frightens_lames_and_kills() {
        let species = hardy(30.0);
        let mut agent = Agent::calm();
        agent.health = 30.0;
        apply_damage(&mut agent, &species, 10.0);
        assert!((agent.health - 20.0).abs() <= TOLERANCE);
        assert!((agent.fear - 10.0 * 0.5 * FEAR_PER_DAMAGE).abs() <= TOLERANCE);
        assert!(!agent.limping);
        apply_damage(&mut agent, &species, 10.0);
        assert!(agent.limping);
        apply_damage(&mut agent, &species, 15.0);
        assert_eq!((agent.health, &agent.state), (0.0, &AgentState::Dead));
        let fear = agent.fear;
        apply_damage(&mut agent, &species, 10.0);
        assert_eq!((agent.health, agent.fear), (0.0, fear));
    }

    // ---- heal ---------------------------------------------------------------

    /// UT-166 Health comes back by the species' rate, never past full, and the animal
    /// stops limping once healed past its limp share; a dead one stays dead.
    #[test]
    fn health_comes_back_up_to_full() {
        let species = hardy(30.0);
        let mut agent = Agent::calm();
        agent.health = 6.0;
        agent.limping = true;
        heal(&mut agent, &species, 1.0);
        assert!((agent.health - 10.0).abs() <= TOLERANCE);
        assert!(agent.limping);
        heal(&mut agent, &species, 1.0);
        assert!(!agent.limping);
        heal(&mut agent, &species, 100.0);
        assert!((agent.health - 30.0).abs() <= TOLERANCE);
        agent.health = 0.0;
        agent.state = AgentState::Dead;
        heal(&mut agent, &species, 1.0);
        assert_eq!(agent.health, 0.0);
    }
}
