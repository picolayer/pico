//! What cards are about and where they came from, built from the log: the entities (people,
//! projects, contexts, PRs and issues), each as last claimed, and the messages, as they were said.

use crate::events::{Event, Kind};
use pico_protocol::{Entity, EntityBody, EntityKey, Heard, Key, Message};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

#[derive(Default)]
pub struct World {
    entities: BTreeMap<EntityKey, Entity>,
    /// Every message, by the number of the event that said or heard it.
    messages: HashMap<u64, Message>,
    /// How many times each person has been reported as a threat.
    reported: HashMap<EntityKey, u32>,
}

impl World {
    /// Take in one event; the key of the entity it changed, if it changed one.
    pub fn apply(&mut self, e: &Event) -> Option<Key> {
        match &e.kind {
            Kind::Said { text } => {
                let heard = Heard {
                    source: "pico".into(),
                    conversation: None,
                    name: "you".into(),
                    person: None,
                    text: Arc::clone(text),
                    at: Some(e.at),
                    url: None,
                };
                self.messages.insert(e.seq, Message { key: Key::Request(e.seq), heard });
                None
            }
            Kind::Heard { message } => {
                let mut heard = message.clone();
                heard.at = heard.at.or(Some(e.at));
                self.messages.insert(e.seq, Message { key: Key::Request(e.seq), heard });
                None
            }
            Kind::Claimed { entity } => {
                let mut entity = entity.clone();
                // The count is the hub's, whatever the claim says.
                if let EntityBody::Person { reported, .. } = &mut entity.body {
                    *reported = self.reported.get(&entity.key).copied().unwrap_or(0);
                }
                let key = entity.key.clone();
                self.entities.insert(key.clone(), entity);
                Some(Key::Entity(key))
            }
            Kind::Reported { person, .. } => {
                let n = self.reported.entry(person.clone()).or_default();
                *n += 1;
                if let Some(EntityBody::Person { reported, .. }) = self.entities.get_mut(person).map(|e| &mut e.body) {
                    *reported = *n;
                }
                Some(Key::Entity(person.clone()))
            }
            _ => None,
        }
    }

    pub fn entity(&self, key: &EntityKey) -> Option<&Entity> {
        self.entities.get(key)
    }

    /// The message said or heard as event `seq`.
    pub fn message(&self, seq: u64) -> Option<&Message> {
        self.messages.get(&seq)
    }

    /// Every entity, by key.
    pub fn entities(&self) -> Vec<Entity> {
        self.entities.values().cloned().collect()
    }
}
