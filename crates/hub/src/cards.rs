//! The cards in the inbox: built from the log, one event at a time. A card is up until you
//! answer it, held while the answer can be taken back, then closed and gone from the inbox (its
//! outcome stays in the log). Snoozed, it's later: out of sight until its time, then up again.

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

/// What's due for a card whose time has come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Due {
    /// Its hold is over: it closes with this answer.
    Close(String, Answer),
    /// Its snooze is over: it's up again.
    Wake(String),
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
            // Answering it, or bringing it back yourself, was seeing it.
            Kind::CardUnheld { key } | Kind::CardUnsnoozed { key } => {
                self.open.get_mut(key)?.state = CardState::Up { new: false };
                Some(key.clone())
            }
            Kind::CardClosed { key, .. } => {
                self.open.remove(key)?;
                Some(key.clone())
            }
            Kind::CardSnoozed { key, until } => {
                self.open.get_mut(key)?.state = CardState::Later { until: *until };
                Some(key.clone())
            }
            // Back as if it had just come: you haven't seen it since.
            Kind::CardWoke { key } => {
                self.open.get_mut(key)?.state = CardState::Up { new: true };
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

    /// The card whose time came first, if one's has come by `now`: a hold over, or a snooze.
    pub fn next_due(&self, now: i64) -> Option<Due> {
        self.open
            .values()
            .filter_map(|c| match &c.state {
                CardState::Held { answer, until } if *until <= now => {
                    Some((*until, c.seq, Due::Close(c.key.clone(), answer.clone())))
                }
                CardState::Later { until: Some(until) } if *until <= now => {
                    Some((*until, c.seq, Due::Wake(c.key.clone())))
                }
                _ => None,
            })
            .min_by_key(|&(until, seq, _)| (until, seq))
            .map(|(.., due)| due)
    }

    /// When the next card's time comes (a hold ending, a snooze over), if any's will.
    pub fn next_time(&self) -> Option<i64> {
        self.open
            .values()
            .filter_map(|c| match c.state {
                CardState::Held { until, .. } | CardState::Later { until: Some(until) } => Some(until),
                CardState::Up { .. } | CardState::Later { until: None } => None,
            })
            .min()
    }
}
