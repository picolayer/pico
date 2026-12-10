//! The hub: one per person, and the only writer. It keeps the event log (every fact, never
//! changed), builds what clients show from it, and serves them: the current view, and every
//! change to it as a patch on one live stream. See docs/model.md → Architecture.

mod hub;
pub mod log;
pub mod requests;
pub mod server;

pub use hub::{Hub, SayError};

use std::path::PathBuf;

/// Where the hub keeps its files unless told otherwise: the log, its token, the port it's on.
pub fn default_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("pico-next")
}

/// Milliseconds since the Unix epoch, now.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
