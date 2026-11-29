//! The species as a `.noetic.ron` file describes it: needs, brain, activities and the
//! rest of what an animal of that species is.
use std::collections::BTreeMap;

use enum_map::Enum;

// ==== Enums ==================================================================

/// TYP-10 What an animal can want; each activity lowers one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Enum)]
pub enum Need {
    Hunger,
    Thirst,
    Fatigue,
    Fear,
    Safety,
    Company,
    Curiosity,
    Boredom,
    Mark,
    Fight,
    Sing,
    Heat,
    Calm,
}

/// TYP-10 How the value of a need turns into the urge to do an activity (ALG-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    Linear,
    Accelerating,
    FastStart,
    Step,
}

/// TYP-10 The hours a species is active; outside them rest weighs more (API-COR-018).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Routine {
    #[default]
    Diurnal,
    Crepuscular,
    Nocturnal,
    MorningAfternoon,
}

/// TYP-10 A personality trait, 0–100: how fearful, curious, social, hungry,
/// energetic, stubborn or aggressive one animal is born (ALG-09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Enum)]
pub enum Trait {
    Fear,
    Curiosity,
    Social,
    Appetite,
    Energy,
    Stubborn,
    Aggro,
}

/// TYP-10 Whether a species walks the ground or flies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LocomotionKind {
    #[default]
    Ground,
    Bird,
}

/// TYP-10 Where a species goes to rest and to hide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shelter {
    #[default]
    Burrow,
    Bush,
    Tree,
}

/// TYP-10 How an animal warns the others: a rabbit thumps its foot, a deer raises its
/// white tail, a bird chirps (ALG-08).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlarmKind {
    Thump,
    TailFlag,
    Chirp,
}

/// TYP-10 Where a fleeing animal runs: to the shelter of its species, to a burrow, bush
/// or tree, or straight away from the threat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FleeTarget {
    Shelter,
    Burrow,
    Bush,
    Tree,
    Away,
}

/// TYP-06 What an animal does at one node of its reaction graph; `Custom` reactions
/// come from the extension traits (M9) and only wait their time until then.
#[derive(Debug, Clone, PartialEq)]
pub enum Reaction {
    Freeze { secs: f32 },
    Alarm(AlarmKind),
    Flee { to: FleeTarget },
    Hide,
    SniffAir,
    Charge,
    TakeOff,
    Custom(String),
}

/// TYP-10 Where a `GoTo` step takes the animal; the world says which spot of that kind
/// is the one to go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoToTarget {
    Food,
    Water,
    Shelter,
    MarkSpot,
    Mud,
    Rival,
    Perch,
}

/// TYP-10 What one step of an activity does; `Custom` steps from the extension traits
/// join with them (M9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Wander,
    GoTo(GoToTarget),
    Sniff,
    Watch,
    Eat,
    Drink,
    Rest,
    Groom,
    Dig,
    Mark,
    Wallow,
    Rub,
    Fight,
    Sing,
    Perch,
}

// ==== Species ================================================================

/// TYP-01 A species as its `.noetic.ron` file describes it; only the needs, routine,
/// brain and activities so far, the rest of the schema joins as the code that reads it
/// does.
#[derive(Debug, Clone, PartialEq)]
pub struct Species {
    pub locomotion: Locomotion,
    pub shelter: Shelter,
    pub senses: Senses,
    pub needs: NeedRates,
    pub routine: Routine,
    pub brain: Brain,
    pub activities: BTreeMap<String, Activity>,
}

/// How a species moves: on the ground or in the air, hopping or not, and its normal
/// and flee speeds in m/s (0.2–8 and 1–20).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Locomotion {
    pub kind: LocomotionKind,
    pub hop: bool,
    pub speed: f32,
    pub flee_speed: f32,
}

/// How far a species sees (m, 0–100), how wide (°, 30–360), how far it hears and
/// smells (m, 0–100) and what it keeps of its sight at night (0–1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Senses {
    pub vision: f32,
    pub angle: f32,
    pub hearing: f32,
    pub smell: f32,
    pub night_vision: f32,
}

/// How fast hunger, thirst and fatigue rise per game hour (0–60 each), and the fear
/// (0–100) above which the animal reacts; the other needs follow their driver
/// (PRC-04).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeedRates {
    pub hunger_per_h: f32,
    pub thirst_per_h: f32,
    pub fatigue_per_h: f32,
    pub fear_threshold: f32,
}

/// TYP-02 How a species decides: how it reacts to danger (`threat`) and what it does
/// when all is calm (`choose`).
#[derive(Debug, Clone, PartialEq)]
pub struct Brain {
    pub threat: ThreatBranch,
    pub choose: ChooseSpec,
}

/// TYP-05 A link to a reaction by its id, with the chance (0–100) of taking it.
pub type WeightedRef = (String, u8);

/// TYP-03 The reaction graph: the first reactions to pick from, by weight, once fear
/// passes the threshold, and every reaction by id. It has no cycles (V-02).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ThreatBranch {
    pub first: Vec<WeightedRef>,
    pub reactions: BTreeMap<String, ReactionNode>,
}

/// TYP-04 One node of the reaction graph: what the animal does and the reactions that
/// may follow, by weight; none ends the reaction. The field is `do_` because `do` is a
/// reserved word; the file calls it `do`.
#[derive(Debug, Clone, PartialEq)]
pub struct ReactionNode {
    pub do_: Reaction,
    pub next: Vec<WeightedRef>,
}

/// TYP-07 Which activities the Utility choice weighs, and how much noise it adds to
/// their scores so that animals of one species do not move in step (ALG-10).
#[derive(Debug, Clone, PartialEq)]
pub struct ChooseSpec {
    pub noise: f32,
    pub options: Vec<String>,
}

/// TYP-08 Something a species knows how to do, scored by the need it lowers and done
/// as its steps in order; its name is its key in the species' activity map.
#[derive(Debug, Clone, PartialEq)]
pub struct Activity {
    pub need: Need,
    pub curve: Curve,
    pub weight: f32,
    pub steps: Vec<Step>,
}

/// TYP-09 One step of an activity: what it does, how long it lasts (drawn between
/// the two seconds of `secs`) and its animation, if any. The field is `do_` because
/// `do` is a reserved word; the file calls it `do`.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub do_: StepKind,
    pub secs: (f32, f32),
    pub anim: Option<String>,
}

// ==== Tests ==================================================================

#[cfg(test)]
impl Species {
    /// A diurnal species for the tests of every file: hunger, thirst and fatigue all rise
    /// at `rate_per_h`, it offers nothing to choose and it never reacts.
    pub(crate) fn diurnal(rate_per_h: f32) -> Self {
        Species {
            locomotion: Locomotion {
                kind: LocomotionKind::Ground,
                hop: false,
                speed: 1.0,
                flee_speed: 2.0,
            },
            shelter: Shelter::Burrow,
            senses: Senses {
                vision: 30.0,
                angle: 340.0,
                hearing: 45.0,
                smell: 20.0,
                night_vision: 0.55,
            },
            needs: NeedRates {
                hunger_per_h: rate_per_h,
                thirst_per_h: rate_per_h,
                fatigue_per_h: rate_per_h,
                fear_threshold: crate::agent::needs::NEED_MAX / 2.0,
            },
            routine: Routine::Diurnal,
            brain: Brain {
                threat: ThreatBranch::default(),
                choose: ChooseSpec {
                    noise: 0.0,
                    options: Vec::new(),
                },
            },
            activities: BTreeMap::new(),
        }
    }
}
