//! What you said, as the panel shows it: built from the log, one event at a time.

use crate::events::{Event, Kind};
use pico_protocol::{Request, VIEW_LIMIT};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Default)]
pub struct Requests {
    by_seq: BTreeMap<u64, Request>,
}

impl Requests {
    /// Take in one event; the key of the request it made, if it made one.
    pub fn apply(&mut self, e: &Event) -> Option<String> {
        let Kind::Said { text } = &e.kind else { return None };
        let r = said(e.seq, e.at, Arc::clone(text));
        let key = r.key.clone();
        self.by_seq.insert(r.seq, r);
        Some(key)
    }

    /// The request at `key` (`m12`).
    pub fn get(&self, key: &str) -> Option<&Request> {
        self.by_seq.get(&key.strip_prefix('m')?.parse().ok()?)
    }

    /// The newest [`VIEW_LIMIT`], newest first.
    pub fn newest(&self) -> Vec<Request> {
        self.by_seq.values().rev().take(VIEW_LIMIT).cloned().collect()
    }
}

/// The key of what you said as event `seq`.
pub fn key_of(seq: u64) -> String {
    format!("m{seq}")
}

/// The request for something you said, as event `seq`.
pub fn said(seq: u64, at: i64, text: Arc<str>) -> Request {
    Request { key: key_of(seq), seq, text, at }
}
