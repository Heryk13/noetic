//! MOD-006 Extension traits (FR-606, IF-06): what a game writes in Rust for the nodes
//! a species file names but Noetic does not build in. A `Custom(name)` reaction runs
//! the `NoeticAction` registered under `name`; one nobody registered only waits its
//! time, as in the editor, which has no game code to run.
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use glam::Vec2;
use thiserror::Error;

use crate::agent::Agent;
use crate::world::WorldView;

// ==== Extensions =============================================================

/// IF-06 What a `Custom(name)` node of a reaction graph does, written by the game: how
/// long it lasts and where the body goes meanwhile. Noetic still decides when it
/// starts and what follows it, by the weights of the graph.
pub trait NoeticAction: Send + Sync + 'static {
    /// How many seconds the reaction lasts from its start.
    fn secs(&self, agent: &Agent, view: &dyn WorldView) -> f32;

    /// Where the body goes while the reaction lasts, asked once as it starts; `None`,
    /// the default, keeps it where it is.
    fn goal(&self, agent: &Agent, view: &dyn WorldView) -> Option<Vec2> {
        let _ = (agent, view);
        None
    }
}

/// API-RT-009 The extensions a game registered, by the name the species files use.
/// The editor keeps an empty one: custom nodes only wait their time there.
#[derive(Clone, Default)]
pub struct ExtRegistry {
    actions: BTreeMap<String, Arc<dyn NoeticAction>>,
}

impl ExtRegistry {
    /// API-RT-009 Registers `action` under `name`; a name taken already is refused
    /// and the first registration stays (ERR-14).
    pub fn register_action(
        &mut self,
        name: &str,
        action: impl NoeticAction,
    ) -> Result<(), ExtError> {
        if self.actions.contains_key(name) {
            return Err(ExtError::Duplicate(name.to_string()));
        }
        self.actions.insert(name.to_string(), Arc::new(action));
        Ok(())
    }

    /// The action registered under `name`.
    pub fn action(&self, name: &str) -> Option<&dyn NoeticAction> {
        self.actions.get(name).map(Arc::as_ref)
    }

    /// The names of the registered actions, in alphabetical order: what the editor
    /// may show as nodes (IF-06).
    pub fn action_names(&self) -> impl Iterator<Item = &str> {
        self.actions.keys().map(String::as_str)
    }
}

impl fmt::Debug for ExtRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExtRegistry")
            .field("actions", &self.actions.keys().collect::<Vec<_>>())
            .finish()
    }
}

// ==== Errors =================================================================

/// ERR-14 Why an extension was not registered.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExtError {
    #[error("an extension named {0} is registered already")]
    Duplicate(String),
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Clock;

    /// A reaction that lasts as many seconds as it says.
    struct Lasts(f32);

    impl NoeticAction for Lasts {
        fn secs(&self, _: &Agent, _: &dyn WorldView) -> f32 {
            self.0
        }
    }

    // ---- register_action ----------------------------------------------------

    /// UT-196 A name registers once: the second registration is refused and the first
    /// action stays.
    #[test]
    fn a_name_registers_once_and_the_first_stays() {
        let mut ext = ExtRegistry::default();
        assert_eq!(ext.register_action("dig", Lasts(2.0)), Ok(()));
        assert_eq!(
            ext.register_action("dig", Lasts(5.0)),
            Err(ExtError::Duplicate("dig".into()))
        );
        let view = Clock {
            hour: 12.0,
            secs_per_game_hour: 1.0,
        };
        let secs = ext.action("dig").map(|a| a.secs(&Agent::calm(), &view));
        assert_eq!(secs, Some(2.0));
        assert_eq!(ext.action_names().collect::<Vec<_>>(), ["dig"]);
    }
}
