//! The lead: intake, triage, the priority queue, deterministic handling of worker reports and
//! answers, the lead model for what needs interpretation, the brief and notifications.
//!
//! See `docs/design.md` for the why; the `testkit` feature's `testkit::World` for how behavior
//! is tested.

pub mod access;
pub mod activity;
pub mod adversaries;
pub mod agents;
pub mod brief;
pub mod camera;
pub mod cards;
pub mod claude_lead;
pub mod clock;
pub mod config;
pub mod contexts;
pub mod developer;
pub mod discuss;
pub mod feedback;
pub mod history;
pub mod hold;
pub mod intake;
pub mod later;
pub mod lead;
pub mod learned;
pub mod looks;
pub mod mac;
pub mod model;
pub mod models;
pub mod notify;
pub mod people;
pub mod pool;
pub mod projects;
pub mod promise;
pub mod prompt;
pub mod quick;
pub mod threads;

pub mod refs;
pub mod reserve;
pub mod risk;
pub mod spend;
pub mod style;
#[cfg(feature = "testkit")]
pub mod testkit;
pub mod transcript;
pub mod triage;
pub mod usage;
pub mod worktree;
pub mod zone;

pub use activity::Activity;
pub use claude_lead::ClaudeCodeLead;
pub use clock::{Clock, SystemClock};
pub use config::Config;
pub use lead::{Core, CoreError, Services};
pub use model::{AnthropicModel, LeadModel, OfflineModel};
pub use notify::Notifier;
pub use pool::{WorkerEvents, WorkerPool};

#[cfg(feature = "testkit")]
pub use {clock::FakeClock, model::ScriptedModel, notify::RecordingNotifier};
