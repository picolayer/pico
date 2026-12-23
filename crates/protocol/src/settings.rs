//! What you choose about how Pico works, the same on every device. How one device looks and
//! behaves (its theme, its hotkey) is that device's own to keep.
//!
//! What a change kept earlier doesn't say, as it was made before there was a choice, is as it is
//! until you choose.

use crate::AgentSettings;
use serde::{Deserialize, Serialize};

/// Everything you've chosen, or what Pico does until you do.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hold: Hold,
    pub agents: AgentSettings,
}

/// How long what you do waits before it counts, so that you can take it back: in seconds, 0 for
/// not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hold {
    /// An answer to a card.
    pub answers: u32,
}

impl Default for Hold {
    fn default() -> Hold {
        Hold { answers: 5 }
    }
}

/// The longest anything is held, in seconds: past it, what you decided would seem not to work.
pub const MAX_HOLD: u32 = 60;

/// One change to the settings: a part of them, whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "set", rename_all = "snake_case")]
pub enum Change {
    Hold { hold: Hold },
    Agents { agents: AgentSettings },
}

impl Change {
    /// What's wrong with it, if anything is.
    pub fn problem(&self) -> Option<String> {
        match self {
            Change::Hold { hold } => {
                (hold.answers > MAX_HOLD).then(|| format!("an answer is held at most {MAX_HOLD} seconds"))
            }
            Change::Agents { agents } => agents.problem(),
        }
    }
}

impl Settings {
    pub fn apply(&mut self, change: &Change) {
        match change {
            Change::Hold { hold } => self.hold = *hold,
            Change::Agents { agents } => self.agents.clone_from(agents),
        }
    }
}
