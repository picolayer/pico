//! What the hub and its clients say to each other: the view models clients draw, the changes
//! to them, and the intents clients send. Nothing here decides anything; the hub does.

use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Something you said to Pico, as the panel shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    /// Its key, `m` and the event's sequence number (`m12`): it opens it anywhere.
    pub key: String,
    /// The event's sequence number: what's said later has a larger one.
    pub seq: u64,
    /// Shared, so every copy of the view (and every frame that draws it) costs a count, not a
    /// copy of the text.
    pub text: Arc<str>,
    /// When you said it, in milliseconds since the Unix epoch.
    pub at: i64,
}

/// How many requests a view holds: the newest. Older ones stay in the log.
pub const VIEW_LIMIT: usize = 200;

/// Everything the panel shows, as of `cursor`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    /// The last event this view includes: a stream resumes after it.
    pub cursor: u64,
    /// What you said, newest first, at most [`VIEW_LIMIT`].
    pub requests: Vec<Request>,
}

/// One change to the view: the request at `key` is now `value` (`None`: it's gone). Applied in
/// order of `cursor`, a client's copy stays the same as the hub's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch {
    pub cursor: u64,
    pub key: String,
    pub value: Option<Request>,
}

/// Tell Pico something.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Say {
    pub text: String,
}

/// Milliseconds since the Unix epoch, now: the one clock everything is stamped with.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Whether the hub is up, and which build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub ok: bool,
    pub version: String,
}

impl View {
    /// Apply one change, keeping newest first. A patch at or before the cursor is already in.
    pub fn apply(&mut self, patch: &Patch) {
        if patch.cursor <= self.cursor {
            return;
        }
        self.cursor = patch.cursor;
        self.requests.retain(|r| r.key != patch.key);
        if let Some(r) = &patch.value {
            let at = self.requests.iter().position(|x| x.seq < r.seq).unwrap_or(self.requests.len());
            self.requests.insert(at, r.clone());
            self.requests.truncate(VIEW_LIMIT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(key: &str, seq: u64) -> Request {
        Request { key: key.into(), seq, text: key.into(), at: 0 }
    }

    #[test]
    fn patches_keep_newest_first_and_skip_what_is_already_in() {
        let mut v = View::default();
        v.apply(&Patch { cursor: 1, key: "m1".into(), value: Some(req("m1", 1)) });
        v.apply(&Patch { cursor: 2, key: "m2".into(), value: Some(req("m2", 2)) });
        v.apply(&Patch { cursor: 2, key: "m2".into(), value: None });
        assert_eq!(v.requests.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["m2", "m1"]);
        v.apply(&Patch { cursor: 3, key: "m1".into(), value: None });
        assert_eq!(v.requests.len(), 1);
        assert_eq!(v.cursor, 3);
    }
}
