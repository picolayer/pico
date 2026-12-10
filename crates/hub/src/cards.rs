//! The cards in the inbox: built from the log, one event at a time. A card is up until you
//! answer it, held while the answer can be taken back, then closed and gone from the inbox (its
//! outcome stays in the log).

use crate::events::{Event, Kind};
use pico_protocol::{Answer, Card, CardState, card_order};
use std::collections::HashMap;

#[derive(Default)]
pub struct Cards {
    /// Every card not closed yet, by key.
    open: HashMap<String, Card>,
}

/// The key of the card put up by event `seq`.
pub fn key_of(seq: u64) -> String {
    format!("c{seq}")
}

impl Cards {
    /// Take in one event; the key of the card it changed, if it changed one.
    pub fn apply(&mut self, e: &Event) -> Option<String> {
        match &e.kind {
            Kind::Said { .. } => None,
            Kind::CardUp { card } => {
                let key = key_of(e.seq);
                let up = Card {
                    key: key.clone(),
                    seq: e.seq,
                    at: e.at,
                    state: CardState::Up { new: true },
                    content: card.clone(),
                };
                self.open.insert(key.clone(), up);
                Some(key)
            }
            Kind::CardOpened { key } => {
                if let CardState::Up { new } = &mut self.open.get_mut(key)?.state {
                    *new = false;
                }
                Some(key.clone())
            }
            Kind::CardAnswered { key, answer, until } => {
                self.open.get_mut(key)?.state = CardState::Held { answer: answer.clone(), until: *until };
                Some(key.clone())
            }
            Kind::CardUnheld { key } => {
                // Answering it was seeing it.
                self.open.get_mut(key)?.state = CardState::Up { new: false };
                Some(key.clone())
            }
            Kind::CardClosed { key, .. } => {
                self.open.remove(key)?;
                Some(key.clone())
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&Card> {
        self.open.get(key)
    }

    /// Every card in the inbox, in the order it shows them.
    pub fn all(&self) -> Vec<Card> {
        let mut all: Vec<Card> = self.open.values().cloned().collect();
        all.sort_by(card_order);
        all
    }

    /// The held card whose hold ended first, if one is over at `now`, with its answer.
    pub fn next_due(&self, now: i64) -> Option<(String, Answer)> {
        self.open
            .values()
            .filter_map(|c| match &c.state {
                CardState::Held { answer, until } if *until <= now => Some((*until, c.seq, &c.key, answer)),
                _ => None,
            })
            .min_by_key(|&(until, seq, ..)| (until, seq))
            .map(|(.., key, answer)| (key.clone(), answer.clone()))
    }

    /// When the next hold ends, if any card is held.
    pub fn next_hold(&self) -> Option<i64> {
        self.open
            .values()
            .filter_map(|c| match c.state {
                CardState::Held { until, .. } => Some(until),
                CardState::Up { .. } => None,
            })
            .min()
    }
}
