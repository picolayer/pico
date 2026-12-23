//! Why the hub didn't do what it was asked.

use serde::{Deserialize, Serialize};

/// Why the hub didn't do what it was asked: a code clients can say in their own words, and the
/// hub's own sentence, in English, for what has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub code: ProblemCode,
    pub message: String,
}

/// What kind of problem, as clients tell them apart (`not_found`, `not_up`, …).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProblemCode {
    /// Nothing to say: the text was blank.
    Blank,
    /// No such card in the inbox, entity or message (or no such key at all).
    NotFound,
    /// The card isn't up: it's answered or snoozed.
    NotUp,
    /// The card has no answer to take back.
    NotHeld,
    /// The card isn't snoozed.
    NotLater,
    /// The time asked for has passed.
    Past,
    /// The answer names an option the card doesn't offer.
    NoSuchOption,
    /// The file is larger than the hub takes ([`MAX_FILE`]).
    TooBig,
    /// The task is over: there's nothing to stop.
    Over,
    /// Nothing went wrong with what you said, so there's nothing to try again.
    NotFailed,
    /// There's no agent to act on what you say: Claude Code isn't installed, or couldn't start.
    NoAgent,
    /// The agent's account isn't signed in.
    SignedOut,
    /// The agent's account is out of usage for now.
    OutOfUsage,
    /// The agent ran, and it went wrong.
    AgentFailed,
    /// What was sent isn't what the call takes.
    Invalid,
    /// A stream resumed from past the end of the log: load the view again.
    Ahead,
    /// The hub couldn't keep it.
    Store,
    /// No token, or the wrong one.
    Unauthorized,
    /// Something went wrong in the hub itself.
    Internal,
    /// A code this build doesn't know, from a newer hub: its message still says what's wrong.
    #[serde(other)]
    Other,
}
