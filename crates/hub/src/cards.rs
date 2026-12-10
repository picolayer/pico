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
                    new: true,
                    state: CardState::Up,
                    content: card.clone(),
                };
                self.open.insert(key.clone(), up);
                Some(key)
            }
            Kind::CardOpened { card } => {
                self.open.get_mut(card)?.new = false;
                Some(card.clone())
            }
            Kind::CardAnswered { card, answer, until } => {
                let c = self.open.get_mut(card)?;
                // Answering it is seeing it.
                c.new = false;
                c.state = CardState::Held { answer: answer.clone(), until: *until };
                Some(card.clone())
            }
            Kind::CardUnheld { card } => {
                self.open.get_mut(card)?.state = CardState::Up;
                Some(card.clone())
            }
            Kind::CardClosed { card, .. } => {
                self.open.remove(card)?;
                Some(card.clone())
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

    /// The held cards whose hold is over at `now`, with their answers, oldest hold first.
    pub fn due(&self, now: i64) -> Vec<(String, Answer)> {
        let mut due: Vec<_> = self
            .open
            .values()
            .filter_map(|c| match &c.state {
                CardState::Held { answer, until } if *until <= now => Some((*until, c.key.clone(), answer.clone())),
                _ => None,
            })
            .collect();
        due.sort_by_key(|(until, ..)| *until);
        due.into_iter().map(|(_, key, answer)| (key, answer)).collect()
    }

    /// When the next hold ends, if any card is held.
    pub fn next_hold(&self) -> Option<i64> {
        self.open
            .values()
            .filter_map(|c| match c.state {
                CardState::Held { until, .. } => Some(until),
                CardState::Up => None,
            })
            .min()
    }
}
