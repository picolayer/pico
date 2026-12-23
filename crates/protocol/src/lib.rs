//! What the hub and its clients say to each other: the view models clients draw, the changes
//! to them, and the intents clients send. Nothing here decides anything; the hub does.

use serde::{Deserialize, Serialize};

mod agents;
mod card;
pub mod check;
mod entity;
mod file;
mod key;
mod message;
mod problem;
mod settings;
#[cfg(test)]
mod tests;
mod text;
mod view;
mod work;

pub use agents::{
    Agent, AgentId, AgentSettings, Amount, Attended, Attention, Login, MAX_KEEP, MAX_LOOK_MS, Model, Out, Role, RunsOn,
    Seen, Spending, Spent, Waits, WaitsFor, Window,
};
pub use card::*;
pub use entity::*;
pub use file::{Attachment, FileHash, MAX_FILE, MAX_FILE_NAME, MAX_FILES, MAX_MENTIONS, OCTET_STREAM, media_type};
pub use key::{EntityKey, EntityKind, Key, NotAKey};
pub use message::{Heard, Message, Request, Say};
pub use problem::{Problem, ProblemCode};
pub use settings::{Change, Hold, MAX_HOLD, Settings};
pub use text::{INLINE_TEXT, MAX_TEXT, NotAHash, PREVIEW, Text, TextHash};
pub use view::{Item, Patch, VIEW_LIMIT, View};
pub use work::{Handling, TASK_LIMIT, Task, TaskState, newest_tasks};

/// Which build of the hub is up (that it answers says it's up).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub version: String,
}

/// Where a running hub listens: what it writes to `hub.json` in its folder, for clients.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listening {
    pub port: u16,
}
