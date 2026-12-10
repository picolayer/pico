//! The hub: one per person, and the only writer. It keeps the event log (every fact, never
//! changed), builds what clients show from it, and serves them: the current view, and every
//! change to it as a patch on one live stream. See docs/model.md → Architecture.

pub mod cards;
pub mod events;
mod hub;
pub mod model;
pub mod requests;
pub mod server;

pub use hub::{CardError, HOLD_MS, Hub, SayError};

use std::path::PathBuf;

/// Where the hub keeps its files unless told otherwise: the log, its token, the port it's on.
pub fn default_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("pico-next")
}
