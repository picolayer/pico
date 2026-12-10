//! What you said, as the panel shows it: built from the log, one event at a time.

use crate::log::{Event, Kind};
use pico_protocol::{Patch, Request, VIEW_LIMIT, View};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Requests {
    by_seq: BTreeMap<u64, Request>,
    cursor: u64,
}

impl Requests {
    /// Built from every event, oldest first.
    pub fn from_events<'a>(events: impl IntoIterator<Item = &'a Event>) -> Requests {
        let mut r = Requests::default();
        for e in events {
            r.apply(e);
        }
        r
    }

    /// Take in one event; the change it makes, if it makes one.
    pub fn apply(&mut self, e: &Event) -> Option<Patch> {
        self.cursor = self.cursor.max(e.seq);
        let patch = patch_for(e)?;
        if let Some(r) = &patch.value {
            self.by_seq.insert(e.seq, r.clone());
        }
        Some(patch)
    }

    /// The newest [`VIEW_LIMIT`], newest first.
    pub fn view(&self) -> View {
        View { cursor: self.cursor, requests: self.by_seq.values().rev().take(VIEW_LIMIT).cloned().collect() }
    }

    /// How many requests there are in all.
    pub fn len(&self) -> usize {
        self.by_seq.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_seq.is_empty()
    }
}

/// The change an event makes to the view, if any.
pub fn patch_for(e: &Event) -> Option<Patch> {
    match &e.kind {
        Kind::Said { text } => {
            let key = format!("m{}", e.seq);
            Some(Patch {
                cursor: e.seq,
                key: key.clone(),
                value: Some(Request { key, seq: e.seq, text: text.clone(), at: e.at }),
            })
        }
    }
}
