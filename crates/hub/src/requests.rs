//! What you said, as the panel shows it: built from the log, one event at a time.

use crate::events::{Event, Kind};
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

    /// Take in one event.
    pub fn apply(&mut self, e: &Event) {
        self.cursor = self.cursor.max(e.seq);
        if let Some(r) = request_of(e) {
            self.by_seq.insert(r.seq, r);
        }
    }

    /// Take in a request made from the event just appended (saves rebuilding it).
    pub fn insert(&mut self, r: Request) {
        self.cursor = self.cursor.max(r.seq);
        self.by_seq.insert(r.seq, r);
    }

    /// The newest [`VIEW_LIMIT`], newest first.
    pub fn view(&self) -> View {
        View { cursor: self.cursor, requests: self.by_seq.values().rev().take(VIEW_LIMIT).cloned().collect() }
    }
}

/// The request an event makes, if it makes one.
pub fn request_of(e: &Event) -> Option<Request> {
    match &e.kind {
        Kind::Said { text } => Some(said(e.seq, e.at, std::sync::Arc::clone(text))),
    }
}

/// The request for something you said, as event `seq`.
pub fn said(seq: u64, at: i64, text: std::sync::Arc<str>) -> Request {
    Request { key: format!("m{seq}"), seq, text, at }
}

/// The change an event makes to the view, if any.
pub fn patch_for(e: &Event) -> Option<Patch> {
    request_of(e).map(|r| Patch { cursor: e.seq, key: r.key.clone(), value: Some(r) })
}
