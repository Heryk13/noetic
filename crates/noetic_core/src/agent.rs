//! One animal of a species, as the simulation keeps it: its needs, fear, health, memory
//! and what it is doing.
use enum_map::EnumMap;
use glam::Vec2;

use crate::model::Trait;
use crate::rng::Rng;
use needs::Needs;

pub mod needs;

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
}

impl Agent {
    /// A newborn animal of `species` at `pos`, facing east, with every need and trait
    /// at 0, drawing its numbers from `seed`.
    pub fn new(species: &str, seed: u64, pos: Vec2) -> Self {
        Agent {
            species: species.to_string(),
            needs: Needs::default(),
            traits: TraitMap::default(),
            limping: false,
            fear: 0.0,
            rng: Rng::seed(seed),
            state: AgentState::default(),
            pos,
            heading: Vec2::X,
            goal: None,
            threat: None,
        }
    }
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
