//! The hub: one per person, and the only writer. It keeps the event log (every fact, never
//! changed), builds what clients show from it, and serves them: the current view, and every
//! change to it as a patch on one live stream. See docs/model.md → Architecture.

mod accounts;
mod agents;
mod backends;
mod brief;
mod cards;
mod doing;
mod engine;
mod events;
mod files;
mod hub;
mod lead;
mod login;
mod model;
mod outcome;
mod permission;
mod pick;
mod projects;
mod report;
mod requests;
mod risk;
pub mod server;
mod spend;
mod store;
mod texts;
mod words;
mod work;
mod worktree;
mod world;

pub use backends::{Backends, OFF, Programs};
pub use engine::{Engine, Places};
pub use hub::{HOLD_MS, Hub, Refused, SayError};
pub use store::Kept;

use std::path::PathBuf;

/// Where the hub keeps its files unless told otherwise (Pico's folder: the app moves what was in
/// "pico-next" there): the log, its token, the port it's on.
pub fn default_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("Pico")
}
