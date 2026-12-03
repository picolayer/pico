//! What the lead is doing right now (thinking, reading a file, handing off a task), for live
//! clients to show instead of a generic "thinking". Cheap to clone; every clone is the same state.

use monism_protocol::{ActivityKind, LeadActivity, SignalId, Time};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::watch;

/// How many past activities are kept (for tests and debugging).
const HISTORY: usize = 64;

#[derive(Clone)]
pub struct Activity {
    now: watch::Sender<Option<LeadActivity>>,
    history: Arc<Mutex<VecDeque<Option<LeadActivity>>>>,
}

impl Default for Activity {
    fn default() -> Self {
        Activity { now: watch::Sender::new(None), history: Arc::default() }
    }
}

impl Activity {
    pub fn set(&self, signal_id: SignalId, kind: ActivityKind, detail: Option<String>, since: Time) {
        self.replace(Some(LeadActivity { signal_id, kind, detail: detail.map(shorten_home), since }));
    }

    /// The lead is idle.
    pub fn clear(&self) {
        self.replace(None);
    }

    fn replace(&self, next: Option<LeadActivity>) {
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        history.push_back(next.clone());
        if history.len() > HISTORY {
            history.pop_front();
        }
        self.now.send_replace(next);
    }

    pub fn current(&self) -> Option<LeadActivity> {
        self.now.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<Option<LeadActivity>> {
        self.now.subscribe()
    }

    /// Recent activities, oldest first (`None` for idle).
    pub fn history(&self) -> Vec<Option<LeadActivity>> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner).iter().cloned().collect()
    }
}

/// `/Users/me/Developer/x` → `~/Developer/x`, so details read short.
fn shorten_home(text: String) -> String {
    match std::env::home_dir().map(|h| h.display().to_string()) {
        Some(home) if !home.is_empty() && text.contains(&home) => text.replace(&home, "~"),
        _ => text,
    }
}
