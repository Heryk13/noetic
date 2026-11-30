//! MOD-070 SCR-13-15 Whom a human knows and what it thinks of them (FR-902, FR-907,
//! FR-910): each other it has met with its trust and hostility, its opinion of the
//! player, and how shaken it is by what it did. Shown only for a social species.
use bevy::prelude::*;
use noetic::noetic_core::agent::Agent;
use noetic::noetic_core::model::{Need, Species};
use noetic::noetic_core::relations::{Act, Relation};

use super::{spawn_heading, spawn_text};
use crate::i18n::tr;
use crate::inspector::agent_name;

// ==== Key ====================================================================

/// What the card shows, to know when to build it again: each known other with its
/// trust and hostility in whole points, the player's, the distress and the acts.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct RelationsKey {
    known: Vec<(u32, i32, i32)>,
    player: (i32, i32),
    distress: i32,
    acts: Vec<(Act, u32)>,
}

impl RelationsKey {
    /// The key of `agent` of `species`; `None` for a species that is not social.
    pub(super) fn of(agent: &Agent, species: Option<&Species>) -> Option<Self> {
        species.and_then(|species| species.social.as_ref())?;
        let social = &agent.social;
        Some(RelationsKey {
            known: social
                .known
                .iter()
                .map(|(&id, relation)| {
                    let (trust, hostility) = points(relation);
                    (id, trust, hostility)
                })
                .collect(),
            player: points(&social.player),
            distress: whole(agent.needs[Need::Distress]),
            acts: social.acts.iter().map(|(&act, &n)| (act, n)).collect(),
        })
    }
}

// ==== Systems ================================================================

/// SCR-13-15 Spawns the relations card of `agent` under `root`, naming the others
/// after the animals of `world`; nothing for a species that is not social.
pub(super) fn spawn_relations(
    commands: &mut Commands,
    root: Entity,
    agent: &Agent,
    species: Option<&Species>,
    world: &[Agent],
) {
    let Some(key) = RelationsKey::of(agent, species) else {
        return;
    };
    spawn_heading(commands, root, "SCR-13-15.label");
    for line in relation_lines(&key, world) {
        spawn_text(commands, root, line);
    }
}

// ==== Helpers ================================================================

/// The lines the card shows of `key`: one per known other, by its name in `world`,
/// or that it knows nobody yet, then the player and the distress with the acts.
fn relation_lines(key: &RelationsKey, world: &[Agent]) -> Vec<String> {
    let opinion = |words: &str, name: &str, (trust, hostility): (i32, i32)| {
        tr(words)
            .replace("{name}", name)
            .replace("{trust}", &trust.to_string())
            .replace("{hostility}", &hostility.to_string())
    };
    let mut lines = Vec::new();
    for &(id, trust, hostility) in &key.known {
        let index = id as usize;
        let name = world
            .get(index)
            .map_or_else(|| id.to_string(), |other| agent_name(other, index));
        lines.push(opinion("SCR-13-15.known", &name, (trust, hostility)));
    }
    if key.known.is_empty() {
        lines.push(tr("SCR-13-15.nobody").to_string());
    }
    lines.push(opinion("SCR-13-15.player", "", key.player));
    let count = |act| {
        key.acts
            .iter()
            .find(|(a, _)| *a == act)
            .map_or(0, |(_, n)| *n)
    };
    lines.push(
        tr("SCR-13-15.distress")
            .replace("{distress}", &key.distress.to_string())
            .replace("{killed}", &count(Act::Killed).to_string())
            .replace("{hurt}", &count(Act::HurtFriend).to_string()),
    );
    lines
}

/// A relation's trust and hostility in whole points.
fn points(relation: &Relation) -> (i32, i32) {
    (whole(relation.trust), whole(relation.hostility))
}

/// A value of 0–100 in whole points.
fn whole(value: f32) -> i32 {
    // a value within 0–100, so the round fits an i32
    value.round() as i32
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use noetic::noetic_core::model::SocialSpec;

    use super::*;

    /// UT-232 The card lists every other the human knows with its opinion, the player
    /// and the distress, and shows nothing for a species that is not social.
    #[test]
    fn the_card_lists_the_circle_of_a_social_species_only() {
        let human = Species {
            social: Some(SocialSpec::default()),
            ..Species::default()
        };
        let mut agent = Agent::new("human", 1, Vec2::ZERO);
        agent.social.known.insert(
            1,
            Relation {
                trust: 40.4,
                hostility: 0.0,
            },
        );
        let world = vec![agent.clone(), Agent::new("human", 2, Vec2::ZERO)];
        let Some(key) = RelationsKey::of(&agent, Some(&human)) else {
            panic!("a human has relations");
        };
        let lines = relation_lines(&key, &world);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(lines[0].contains("40"), "{lines:?}");
        assert_eq!(RelationsKey::of(&agent, Some(&Species::default())), None);
    }
}
