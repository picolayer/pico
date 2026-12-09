//! Notifications outside the brief. P0 goes out at once; P1s that arrive close together go out
//! as one; P2 and P3 only ever show in the brief.

use chrono::TimeDelta;
use pico_protocol::{Notification, Priority, Time};

pub trait Notifier: Send + Sync {
    fn send(&self, n: &Notification);
}

#[cfg(feature = "testkit")]
pub use recording::RecordingNotifier;

#[cfg(feature = "testkit")]
mod recording {
    use super::Notifier;
    use pico_protocol::Notification;
    use std::sync::{Arc, Mutex, PoisonError};

    /// Keeps what was sent, for tests.
    #[derive(Clone, Default)]
    pub struct RecordingNotifier(Arc<Mutex<Vec<Notification>>>);

    impl RecordingNotifier {
        pub fn sent(&self) -> Vec<Notification> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
        }
    }

    impl Notifier for RecordingNotifier {
        fn send(&self, n: &Notification) {
            self.0.lock().unwrap_or_else(PoisonError::into_inner).push(n.clone());
        }
    }
}

/// Holds P1 notifications for `window` after the first one, then releases them as one.
pub struct Batcher {
    window: TimeDelta,
    buffer: Vec<Notification>,
    first_at: Option<Time>,
}

impl Batcher {
    pub fn new(window: TimeDelta) -> Batcher {
        Batcher { window, buffer: vec![], first_at: None }
    }

    pub fn push(&mut self, n: Notification, now: Time) {
        // The same title twice in one window is one change, not two.
        if self.buffer.iter().any(|b| b.title == n.title) {
            return;
        }
        self.first_at.get_or_insert(now);
        self.buffer.push(n);
    }

    /// The combined notification, once the window since the first one has passed.
    pub fn due(&mut self, now: Time) -> Option<Notification> {
        let first = self.first_at?;
        if now - first < self.window {
            return None;
        }
        self.first_at = None;
        let mut items = std::mem::take(&mut self.buffer);
        match items.len() {
            0 => None,
            1 => items.pop(),
            n => Some(Notification {
                priority: Priority::P1,
                title: format!("{n} things need you"),
                body: items.iter().map(|i| i.title.as_str()).collect::<Vec<_>>().join("\n"),
                // Opens the first; the next follows it there.
                about: items.iter().find_map(|i| i.about.clone()),
                suggest: None,
                batched: true,
            }),
        }
    }
}
