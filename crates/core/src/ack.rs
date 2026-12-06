//! "I'm on it": you've seen something urgent and are dealing with it, so pico stops bringing it up
//! again (no more reminders, so no more ringing) while it stays open in the brief until it's done.
//! Pressed on the phone's lock screen, or on the alarm itself.

use pico_protocol::Time;
use pico_store::Store;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const KEY: &str = "acknowledged";

/// What you said you're on, by key (`c5`, `d12`), and when.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Acknowledged(pub BTreeMap<String, Time>);

impl Acknowledged {
    pub async fn load(store: &Store) -> pico_store::Result<Acknowledged> {
        Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    pub async fn save(&self, store: &Store) -> pico_store::Result<()> {
        store.set_meta(KEY, &serde_json::to_string(self).unwrap_or_else(|_| "{}".into())).await
    }

    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    /// Forget what's no longer open: it's handled, and the same key never comes back.
    pub fn keep_only(&mut self, open: impl Fn(&str) -> bool) -> bool {
        let before = self.0.len();
        self.0.retain(|k, _| open(k));
        self.0.len() != before
    }
}

/// You're on `key` (`c5`, `d12`): it isn't brought up again. Saying it twice is fine.
pub async fn acknowledge(store: &Store, now: Time, key: &str) -> pico_store::Result<()> {
    let mut acked = Acknowledged::load(store).await?;
    if acked.has(key) {
        return Ok(());
    }
    acked.0.insert(key.to_string(), now);
    acked.save(store).await?;
    store.append_log(now, "acknowledged", None, &serde_json::json!({ "key": key })).await?;
    Ok(())
}
