//! Work, as clients show it: what became of something you said, and the tasks it started.

use crate::{Key, Priority, Problem, Text, Waits};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// What Pico made of something you said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Handling {
    /// Not dealt with yet: the oldest waiting is the one being looked at.
    Waiting,
    /// Dealt with: what Pico said back, if anything (work it started names this request).
    Handled {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reply: Option<Text>,
    },
    /// It couldn't be: why. It can be tried again.
    Failed { why: Problem },
}

/// Something handed off, to get done (docs/model.md → Work).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// `t` and the sequence number of the event that started it (`t15`).
    pub key: Key,
    pub seq: u64,
    pub title: Arc<str>,
    /// When it was handed off, in ms since the epoch.
    pub at: i64,
    /// What you said that started it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<Key>,
    /// The project it's in, by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<Arc<str>>,
    #[serde(flatten)]
    pub state: TaskState,
    /// Since when it's been so, in ms since the epoch.
    pub since: i64,
    /// How soon it's needed, when it was said to be more or less so than most.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    /// Why its next run hasn't started, when an agent keeps it waiting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Waits>,
}

/// Where a task is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum TaskState {
    /// Its next run hasn't started yet.
    Queued,
    /// A run is on it. (One that wants your permission has a card up.)
    Working,
    /// It asked you something, on a card: your answer starts its next run.
    Asking,
    /// It can't go on; its card says why, and what could be done.
    Blocked,
    Done,
    /// A run went wrong; its card says how, and offers another try.
    Failed,
    /// You stopped it.
    Stopped,
}

impl TaskState {
    /// Nothing more happens to it by itself or by your answer to its question.
    pub fn is_over(self) -> bool {
        matches!(self, TaskState::Done | TaskState::Stopped)
    }
}

/// How many tasks a view holds whatever their state: the newest.
pub const TASK_LIMIT: usize = 200;

/// Keep of `tasks` (newest first) what a view shows: the newest [`TASK_LIMIT`], and any older one
/// not over yet.
pub fn newest_tasks(tasks: &mut Vec<Task>) {
    let mut at = 0;
    tasks.retain(|t| {
        at += 1;
        at <= TASK_LIMIT || !t.state.is_over()
    });
}
