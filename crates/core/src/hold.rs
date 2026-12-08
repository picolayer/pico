//! How long what you send or decide waits before it counts, so you can take it back (Settings →
//! Undo): a reply on Slack, an answer to a decision. Kept in the store.

use pico_protocol::{Hold, HoldKind};
use pico_store::Store;

const KEY: &str = "hold";

/// As you set it, or five seconds for everything.
pub async fn load(store: &Store) -> pico_store::Result<Hold> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `hold` from now on: at most [`Hold::MAX_SECS`], each kind once. Says what was kept.
pub async fn save(store: &Store, hold: &Hold) -> pico_store::Result<Hold> {
    let kinds = HoldKind::ALL.into_iter().filter(|k| hold.kinds.contains(k)).collect();
    let hold = Hold { secs: hold.secs.min(Hold::MAX_SECS), kinds };
    store.set_meta(KEY, &serde_json::to_string(&hold).unwrap_or_default()).await?;
    Ok(hold)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn five_seconds_for_everything_until_you_change_it() {
        let store = Store::in_memory().await.unwrap();
        let hold = load(&store).await.unwrap();
        assert_eq!(hold.of(HoldKind::Permission), Some(std::time::Duration::from_secs(5)));
        let kept = save(
            &store,
            &Hold { secs: 600, kinds: vec![HoldKind::SlackReply, HoldKind::LeadQuestion, HoldKind::SlackReply] },
        )
        .await
        .unwrap();
        assert_eq!(kept, Hold { secs: 60, kinds: vec![HoldKind::SlackReply, HoldKind::LeadQuestion] });
        assert_eq!(load(&store).await.unwrap(), kept);
        assert_eq!(kept.of(HoldKind::Permission), None, "not held: it counts at once");
        assert_eq!(Hold { secs: 0, ..kept }.of(HoldKind::SlackReply), None, "0: nothing is held");
    }
}
