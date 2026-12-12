//! What you said, as the panel shows it: built from the log, one event at a time.

use crate::events::{Event, Kind};
use pico_protocol::{Attachment, EntityKey, Key, Request, Text, VIEW_LIMIT};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Requests {
    by_seq: BTreeMap<u64, Request>,
}

impl Requests {
    /// Take in one event; the key of the request it made, if it made one.
    pub fn apply(&mut self, e: &Event) -> Option<Key> {
        let Kind::Said { text, files, about } = &e.kind else { return None };
        let r = said(e.seq, e.at, text.clone(), files.clone(), about.clone());
        let key = r.key.clone();
        self.by_seq.insert(r.seq, r);
        Some(key)
    }

    /// The request said as event `seq`.
    pub fn get(&self, seq: u64) -> Option<&Request> {
        self.by_seq.get(&seq)
    }

    /// The newest [`VIEW_LIMIT`], newest first.
    pub fn newest(&self) -> Vec<Request> {
        self.by_seq.values().rev().take(VIEW_LIMIT).cloned().collect()
    }
}

/// The request for something you said, as event `seq`.
pub fn said(seq: u64, at: i64, text: Text, files: Vec<Attachment>, about: Vec<EntityKey>) -> Request {
    Request { key: Key::Message(seq), seq, text, at, files, about }
}
