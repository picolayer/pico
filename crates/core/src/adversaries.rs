//! Sources you treat as adversarial: a person or a channel in Slack. Others' words are always
//! untrusted (the lead only ever drafts for them); these are hostile, so their messages never
//! reach the lead or any tool at all: each goes straight to quarantine, as plain text, with nothing
//! drafted and nothing done.

use monism_protocol::{Adversary, AdversaryKind, SlackMessage, Time};
use monism_store::Store;

const KEY: &str = "adversaries";

pub async fn load(store: &Store) -> monism_store::Result<Vec<Adversary>> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `list` (each once; blank ids dropped; a new one dated `now`).
pub async fn save(store: &Store, now: Time, list: &[Adversary]) -> monism_store::Result<Vec<Adversary>> {
    let old = load(store).await?;
    let mut kept: Vec<Adversary> = vec![];
    for a in list {
        let id = a.id.trim();
        if id.is_empty() || kept.iter().any(|k| k.kind == a.kind && k.id == id) {
            continue;
        }
        let since = old.iter().find(|o| o.kind == a.kind && o.id == id).map_or(now, |o| o.since);
        kept.push(Adversary { kind: a.kind, id: id.to_string(), name: a.name.trim().to_string(), since });
    }
    store.set_meta(KEY, &serde_json::to_string(&kept).unwrap_or_else(|_| "[]".into())).await?;
    Ok(kept)
}

/// The adversarial source `m` came from (its sender, or its channel), if it did.
pub fn of<'a>(list: &'a [Adversary], m: &SlackMessage) -> Option<&'a Adversary> {
    list.iter().find(|a| match a.kind {
        AdversaryKind::SlackUser => a.id == m.from_id,
        AdversaryKind::SlackChannel => a.id == m.channel,
    })
}
