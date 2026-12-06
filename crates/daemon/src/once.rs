//! Messages a client may send again: something shared from the iPhone's share sheet is tried at
//! once, and kept on the phone to be sent later when the Mac doesn't answer. When the Mac got it
//! but the answer was lost, the second try must not be a second message. An `Idempotency-Key`
//! header makes a repeat get the first answer instead of doing the work again.
//!
//! Kept in memory, for a week: a restart forgets them. Keeping them in the store, for every route
//! the phone changes things with, is #9 (the phone's outbox).

use pico_protocol::api::Ack;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, MutexGuard};

/// The header a client names a request with: the same key, the same request.
pub const HEADER: &str = "idempotency-key";

/// How long a key is remembered.
const KEEP: Duration = Duration::from_secs(7 * 24 * 3600);

/// The most keys kept; the oldest go first.
const MAX: usize = 10_000;

/// The longest key taken (a UUID is 36).
pub const KEY_MAX: usize = 100;

/// What each key got, per caller (two phones can't collide, or see each other's).
#[derive(Default)]
pub struct Once {
    seen: Mutex<HashMap<(String, String), (Instant, Ack)>>,
}

impl Once {
    /// Hold `key` for `caller`: what it got the first time, if it came before. A repeat that
    /// comes while the first is still being done waits for it.
    pub async fn hold(&self, caller: &str, key: &str) -> Held<'_> {
        let mut seen = self.seen.lock().await;
        let now = Instant::now();
        seen.retain(|_, (at, _)| now.duration_since(*at) < KEEP);
        let id = (caller.to_string(), key.to_string());
        Held { seen, id }
    }
}

/// A key being looked at; nothing else gets past [`Once::hold`] until it's dropped.
pub struct Held<'a> {
    seen: MutexGuard<'a, HashMap<(String, String), (Instant, Ack)>>,
    id: (String, String),
}

impl Held<'_> {
    /// What the first request with this key got.
    pub fn first(&self) -> Option<Ack> {
        self.seen.get(&self.id).map(|(_, ack)| ack.clone())
    }

    /// Done: a repeat gets `ack`.
    pub fn done(mut self, ack: &Ack) {
        if self.seen.len() >= MAX
            && let Some(oldest) = self.seen.iter().min_by_key(|(_, (at, _))| *at).map(|(k, _)| k.clone())
        {
            self.seen.remove(&oldest);
        }
        let id = self.id.clone();
        self.seen.insert(id, (Instant::now(), ack.clone()));
    }
}

/// The key a request carries, if any: printable ASCII, up to [`KEY_MAX`] characters.
pub fn key_of(headers: &axum::http::HeaderMap) -> Result<Option<String>, String> {
    let Some(value) = headers.get(HEADER) else { return Ok(None) };
    let key = value.to_str().map_err(|_| "the idempotency key isn't plain text".to_string())?.trim();
    if key.is_empty() || key.len() > KEY_MAX || !key.chars().all(|c| c.is_ascii_graphic()) {
        return Err(format!("the idempotency key must be 1 to {KEY_MAX} printable characters"));
    }
    Ok(Some(key.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pico_protocol::SignalId;

    fn ack(id: i64) -> Ack {
        Ack { signal_id: SignalId(id), text: "Got it.".into() }
    }

    #[tokio::test]
    async fn a_key_gets_its_first_answer_and_only_for_its_caller() {
        let once = Once::default();
        let held = once.hold("p1", "k").await;
        assert!(held.first().is_none());
        held.done(&ack(7));
        assert_eq!(once.hold("p1", "k").await.first().map(|a| a.signal_id), Some(SignalId(7)));
        assert!(once.hold("p2", "k").await.first().is_none(), "another phone's key is its own");
        assert!(once.hold("p1", "other").await.first().is_none());
    }

    #[test]
    fn keys_are_short_and_plain() {
        let mut headers = axum::http::HeaderMap::new();
        assert_eq!(key_of(&headers), Ok(None));
        headers.insert(HEADER, "3F2504E0-4F89-11D3-9A0C-0305E82C3301".parse().unwrap());
        assert_eq!(key_of(&headers), Ok(Some("3F2504E0-4F89-11D3-9A0C-0305E82C3301".into())));
        headers.insert(HEADER, "a b".parse().unwrap());
        assert!(key_of(&headers).is_err());
        headers.insert(HEADER, "x".repeat(KEY_MAX + 1).parse().unwrap());
        assert!(key_of(&headers).is_err());
    }
}
