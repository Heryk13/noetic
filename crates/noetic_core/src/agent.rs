//! One animal of a species, as the simulation keeps it: its needs, fear, health, memory
//! and what it is doing.
use enum_map::EnumMap;
use glam::Vec2;

use crate::model::{Need, Species, Trait};
use crate::personality::generate_personality;
use crate::rng::Rng;
use crate::world::SimWorld;
use memory::Memory;
use needs::Needs;

pub mod memory;
pub mod needs;

// ==== Config =================================================================

// the needs a newborn animal starts with, drawn from its seed (from the prototype)
/// Range of the hunger an animal is born with.
const START_HUNGER: (f32, f32) = (30.0, 80.0);
/// Range of the thirst an animal is born with.
const START_THIRST: (f32, f32) = (30.0, 85.0);
/// Range of the fatigue an animal is born with.
const START_FATIGUE: (f32, f32) = (10.0, 40.0);
/// The feeling of safety an animal is born with.
const START_SAFETY: f32 = 60.0;

// ==== Agent ==================================================================

/// The personality one animal is born with, 0–100 per trait (ALG-09).
pub type TraitMap = EnumMap<Trait, u8>;

/// TYP-12 What the animal is doing now: choosing, in an activity at one of its steps
/// with `t_left` seconds to go, or reacting to danger at a node of its reaction graph;
/// fighting and dead join with their code.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum AgentState {
    #[default]
    Choosing,
    InActivity {
        act: String,
        step: usize,
        t_left: f32,
    },
    Reacting {
        node: String,
        t_left: f32,
    },
}

/// TYP-11 One animal in the simulation, of the species named by `species`; only the
/// fields the code reads so far, the rest of TYP-11 joins as the code that uses it does.
#[derive(Debug, Clone, PartialEq)]
pub struct Agent {
    pub species: String,
    pub needs: Needs,
    pub traits: TraitMap,
    pub quirks: Vec<String>,
    pub limping: bool,
    pub fear: f32,
    pub rng: Rng,
    pub state: AgentState,
    pub pos: Vec2,
    /// Where the animal faces, kept at length 1 so the vision cone (ALG-03) can take
    /// the angle to a target straight from it.
    pub heading: Vec2,
    /// Where the current step wants the body to go; `None` while it stays put.
    pub goal: Option<Vec2>,
    /// Where the animal last noticed what scared it most, to flee from it.
    pub threat: Option<Vec2>,
    /// The seed it was born from (ENT-08), so a saved animal is born again the same.
    pub seed: u64,
    /// What it remembers: how used it is to the player, where it took fright (ALG-04).
    pub memory: Memory,
}

impl Agent {
    /// A newborn animal of `species` at `pos`, facing east, with every need and trait
    /// at 0, drawing its numbers from `seed`.
    pub fn new(species: &str, seed: u64, pos: Vec2) -> Self {
        Agent {
            species: species.to_string(),
            needs: Needs::default(),
            traits: TraitMap::default(),
            quirks: Vec::new(),
            limping: false,
            fear: 0.0,
            rng: Rng::seed(seed),
            state: AgentState::default(),
            pos,
            heading: Vec2::X,
            goal: None,
            threat: None,
            seed,
            memory: Memory::default(),
        }
    }

    /// An animal of `species` (named `name`) born at `pos` from `seed`: its
    /// personality and quirks drawn from the species (ALG-09), its first needs drawn
    /// around the prototype's, and its own numbers seeded from the seed and the
    /// species name, so two species never move in step (API-COR-017).
    pub fn spawn(name: &str, species: &Species, seed: u64, pos: Vec2) -> Self {
        let (traits, quirks) = generate_personality(&species.personality, &species.quirks, seed);
        let mut agent = Agent::new(name, seed ^ name_hash(name), pos);
        agent.seed = seed;
        agent.traits = traits;
        agent.quirks = quirks;
        agent.needs[Need::Hunger] = agent.rng.range(START_HUNGER.0, START_HUNGER.1);
        agent.needs[Need::Thirst] = agent.rng.range(START_THIRST.0, START_THIRST.1);
        agent.needs[Need::Fatigue] = agent.rng.range(START_FATIGUE.0, START_FATIGUE.1);
        agent.needs[Need::Safety] = START_SAFETY;
        agent
    }
}

/// API-WLD-005 Adds an animal of `species` at `pos`, born from `seed` (API-IND-001), to
/// `world` and returns its index there; `None`, and the world unchanged, when the
/// world has no such species.
pub fn spawn_agent(world: &mut SimWorld, species: &str, pos: Vec2, seed: u64) -> Option<usize> {
    let model = world.species.get(species)?;
    world.agents.push(Agent::spawn(species, model, seed, pos));
    Some(world.agents.len() - 1)
}

// ==== Helpers ================================================================

/// FNV-1a of a species name: a hash written here, since `DefaultHasher` may change
/// between Rust releases and with it every seed.
fn name_hash(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

// ==== Tests ==================================================================

#[cfg(test)]
impl Agent {
    /// A calm animal of a `test` species for the tests of every file: every need and
    /// trait at 0, no fear, not limping, seed 1, at the origin and still choosing.
    pub(crate) fn calm() -> Self {
        Agent::new("test", 1, Vec2::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- spawn --------------------------------------------------------------

    /// UT-097 The same seed spawns the same animal, and two species born from one seed
    /// draw different numbers.
    #[test]
    fn a_seed_spawns_the_same_animal_and_species_differ() {
        let species = Species::diurnal(10.0);
        let first = Agent::spawn("rabbit", &species, 3, Vec2::ZERO);
        assert_eq!(first, Agent::spawn("rabbit", &species, 3, Vec2::ZERO));
        let deer = Agent::spawn("deer", &species, 3, Vec2::ZERO);
        assert_ne!(first.needs, deer.needs);
        let hunger = first.needs[Need::Hunger];
        assert!((START_HUNGER.0..START_HUNGER.1).contains(&hunger));
    }

    // ---- spawn_agent --------------------------------------------------------

    /// UT-109 An unknown species spawns nothing and leaves the world as it was, and
    /// the same seed spawns the same animal.
    #[test]
    fn an_unknown_species_spawns_nothing_and_a_seed_repeats() {
        use std::collections::BTreeMap;

        use crate::world::{Clock, Env, Wind};

        let mut world = SimWorld {
            env: Env {
                clock: Clock {
                    hour: 0.0,
                    secs_per_game_hour: 1.0,
                },
                features: Vec::new(),
                stimuli: Vec::new(),
                wind: Wind::default(),
            },
            agents: Vec::new(),
            species: BTreeMap::from([("rabbit".to_string(), Species::diurnal(10.0))]),
        };
        assert_eq!(spawn_agent(&mut world, "deer", Vec2::ZERO, 1), None);
        assert!(world.agents.is_empty());
        assert_eq!(spawn_agent(&mut world, "rabbit", Vec2::ONE, 5), Some(0));
        assert_eq!(spawn_agent(&mut world, "rabbit", Vec2::ONE, 5), Some(1));
        assert_eq!(world.agents.first(), world.agents.get(1));
    }
}
