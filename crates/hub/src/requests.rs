//! What you said, as the panel shows it, with what Pico made of it: built from the log, one event
//! at a time.

use crate::events::{Event, Kind};
use pico_protocol::{Handling, Key, Request, VIEW_LIMIT};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Requests {
    by_seq: BTreeMap<u64, Request>,
    /// Those Pico hasn't dealt with yet.
    waiting: BTreeSet<u64>,
    /// Pico acts on what you say (else it only keeps it).
    acting: bool,
}

impl Requests {
    /// Take in one event; the key of the request it made or changed, if any.
    pub fn apply(&mut self, e: &Event) -> Option<Key> {
        let (request, handling) = match &e.kind {
            Kind::Said { text, files, about, .. } => {
                let key = Key::Message(e.seq);
                let handling = self.acting.then_some(Handling::Waiting);
                let (text, files, about) = (text.clone(), files.clone(), about.clone());
                let request = Request { key, seq: e.seq, text, at: e.at, files, about, handling: None, waits: None };
                self.by_seq.insert(e.seq, request);
                (e.seq, handling)
            }
            Kind::Handled { request, reply } => (*request, Some(Handling::Handled { reply: reply.clone() })),
            Kind::NotHandled { request, why } => (*request, Some(Handling::Failed { why: why.clone() })),
            Kind::Retried { request } => (*request, Some(Handling::Waiting)),
            Kind::Acting { on } => {
                self.acting = *on;
                return None;
            }
            Kind::Waiting { what: Key::Message(request), on } => {
                let r = self.by_seq.get_mut(request)?;
                r.waits = *on;
                return Some(r.key.clone());
            }
            _ => return None,
        };
        let r = self.by_seq.get_mut(&request)?;
        if handling == Some(Handling::Waiting) {
            self.waiting.insert(request);
        } else {
            self.waiting.remove(&request);
            r.waits = None;
        }
        r.handling = handling;
        Some(r.key.clone())
    }

    /// The request said as event `seq`.
    pub fn get(&self, seq: u64) -> Option<&Request> {
        self.by_seq.get(&seq)
    }

    /// The one waiting longest to be dealt with.
    pub fn next_waiting(&self) -> Option<&Request> {
        self.waiting.first().and_then(|seq| self.by_seq.get(seq))
    }

    /// Every one waiting, oldest first.
    pub fn waiting(&self) -> impl Iterator<Item = u64> {
        self.waiting.iter().copied()
    }

    pub fn acting(&self) -> bool {
        self.acting
    }

    /// The newest [`VIEW_LIMIT`], newest first.
    pub fn newest(&self) -> Vec<Request> {
        self.by_seq.values().rev().take(VIEW_LIMIT).cloned().collect()
    }
}
