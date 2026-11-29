//! How an animal lives with others of its kind (MOD-016): the members of a herd keep
//! near their leader. The leader is worked out from the view by every member, never
//! stored, so none writes another (API-COR-012). Alarms join with their code (M5).
use glam::Vec2;

use crate::agent::{Agent, AgentState};
use crate::model::{GroupKind, Species};
use crate::world::{Neighbour, WorldView};

// ==== Config =================================================================

/// How far an animal counts the others of its species as its herd, in metres.
const HERD_RADIUS_M: f32 = 40.0;
/// How far from its leader a member keeps: its slot is on a ring this wide.
const SLOT_M: f32 = 4.0;
/// How far a member may stray from its slot before it heads back, in metres.
const STRAY_M: f32 = 8.0;
/// The golden angle, π(3 − √5): the slots of one id after another never line up,
/// however many members the herd has.
const SLOT_TURN_RAD: f32 = 2.399_963;

// ==== Systems ================================================================

/// API-COR-012 Keeps a member of a herd with a leader near it (FR-505): once the
/// member strays farther than `STRAY_M` from its slot by the leader, its goal becomes
/// that slot. The leader is the animal of its species with the lowest id within
/// `HERD_RADIUS_M`, so when one leaves the next takes over; a leader, a fleeing
/// animal and a species that does not follow a leader go their own way.
pub fn follow_group(agent: &mut Agent, species: &Species, view: &dyn WorldView) {
    if species.group != (GroupKind::Group { leader: true })
        || matches!(agent.state, AgentState::Reacting { .. })
    {
        return;
    }
    let Some(leader) = leader_of(agent, view) else {
        return;
    };
    let slot = leader.pos + slot_offset(agent.id);
    if agent.pos.distance(slot) > STRAY_M {
        agent.goal = Some(slot);
    }
}

// ==== Helpers ================================================================

/// The leader `agent` follows: the animal of its species with the lowest id within
/// `HERD_RADIUS_M`, itself included; `None` when that is the animal itself.
fn leader_of<'a>(agent: &Agent, view: &'a dyn WorldView) -> Option<&'a Neighbour> {
    view.neighbours(agent.pos, HERD_RADIUS_M)
        .into_iter()
        .filter(|n| n.species == agent.species)
        .min_by_key(|n| n.id)
        .filter(|n| n.id != agent.id)
}

/// Where the member with `id` keeps from its leader: `SLOT_M` away, each id turned
/// `SLOT_TURN_RAD` past the one before.
fn slot_offset(id: u32) -> Vec2 {
    // exact up to 2^24 ids, and past that only the angle rounds, never the distance
    Vec2::from_angle(id as f32 * SLOT_TURN_RAD) * SLOT_M
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Clock, Env, Wind};

    const TOLERANCE: f32 = 1e-4;

    /// A herd species: a group that follows its leader.
    fn herd_species() -> Species {
        let mut species = Species::diurnal(0.0);
        species.group = GroupKind::Group { leader: true };
        species
    }

    /// A world at noon whose animals stand as `neighbours`.
    fn world_of(neighbours: Vec<Neighbour>) -> Env {
        Env {
            clock: Clock {
                hour: 12.0,
                secs_per_game_hour: 60.0,
            },
            features: Vec::new(),
            stimuli: Vec::new(),
            wind: Wind::default(),
            neighbours,
        }
    }

    /// Animal `id` of the `test` species at `pos`, calm and choosing.
    fn member(id: u32, pos: Vec2) -> Agent {
        let mut agent = Agent::calm();
        agent.id = id;
        agent.pos = pos;
        agent
    }

    // ---- follow_group -------------------------------------------------------

    /// UT-153 A member that strays past `STRAY_M` from its slot heads for it, and one
    /// within it keeps its own goal.
    #[test]
    fn a_straying_member_heads_back_to_its_slot() {
        let leader = member(0, Vec2::ZERO);
        let far = member(1, Vec2::X * (HERD_RADIUS_M / 2.0));
        let world = world_of(vec![Neighbour::of(&leader), Neighbour::of(&far)]);
        let mut agent = far.clone();
        follow_group(&mut agent, &herd_species(), &world);
        let slot = leader.pos + slot_offset(1);
        assert!(
            agent
                .goal
                .is_some_and(|goal| (goal - slot).length() <= TOLERANCE)
        );
        let mut near = member(1, slot + Vec2::Y * (STRAY_M / 2.0));
        follow_group(&mut near, &herd_species(), &world);
        assert_eq!(near.goal, None);
    }

    /// UT-154 The lowest id of the species within `HERD_RADIUS_M` leads, another
    /// species and an animal beyond the radius do not, and the lowest id goes its own
    /// way.
    #[test]
    fn the_lowest_id_of_the_herd_leads() {
        let far_away = Vec2::X * (HERD_RADIUS_M * 2.0);
        let mut stranger = member(0, Vec2::Y);
        stranger.species = "other".to_string();
        let world = world_of(vec![
            Neighbour::of(&stranger),
            Neighbour::of(&member(1, far_away)),
            Neighbour::of(&member(2, Vec2::X)),
            Neighbour::of(&member(3, Vec2::ZERO)),
        ]);
        let mut follower = member(4, Vec2::Y * (HERD_RADIUS_M / 2.0));
        follow_group(&mut follower, &herd_species(), &world);
        let slot = Vec2::X + slot_offset(4);
        assert!(
            follower
                .goal
                .is_some_and(|goal| (goal - slot).length() <= TOLERANCE)
        );
        let mut lead = member(2, Vec2::X * (HERD_RADIUS_M / 2.0));
        follow_group(&mut lead, &herd_species(), &world);
        assert_eq!(lead.goal, None);
    }

    /// UT-155 A solitary species, a herd with no leader and a fleeing member never
    /// follow.
    #[test]
    fn only_a_calm_herd_with_a_leader_follows() {
        let world = world_of(vec![Neighbour::of(&member(0, Vec2::ZERO))]);
        let stray = Vec2::X * (HERD_RADIUS_M / 2.0);
        let mut no_leader = herd_species();
        no_leader.group = GroupKind::Group { leader: false };
        for species in [Species::diurnal(0.0), no_leader] {
            let mut agent = member(1, stray);
            follow_group(&mut agent, &species, &world);
            assert_eq!(agent.goal, None, "{:?}", species.group);
        }
        let mut fleeing = member(1, stray);
        fleeing.state = AgentState::Reacting {
            node: "flee".to_string(),
            t_left: 1.0,
        };
        follow_group(&mut fleeing, &herd_species(), &world);
        assert_eq!(fleeing.goal, None);
    }

    // ---- slot_offset --------------------------------------------------------

    /// UT-156 Every slot is `SLOT_M` from the leader, and no two of the first members
    /// share one.
    #[test]
    fn every_member_has_a_slot_of_its_own() {
        let slots: Vec<Vec2> = (0..12).map(slot_offset).collect();
        for (i, slot) in slots.iter().enumerate() {
            assert!((slot.length() - SLOT_M).abs() <= TOLERANCE);
            for other in slots.iter().skip(i + 1) {
                assert!(slot.distance(*other) > SLOT_M / 4.0);
            }
        }
    }
}
