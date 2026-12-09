//! How long what you send or decide waits before it counts, so you can take it back (Settings →
//! Undo): a reply on Slack, an answer to a decision. Kept in the store.

use pico_protocol::{Hold, HoldKind};
use pico_store::Store;

const KEY: &str = "hold";

/// As you set it, or five seconds for everything.
pub async fn load(store: &Store) -> pico_store::Result<Hold> {
    let Some(hold) = store.meta(KEY).await?.and_then(|j| serde_json::from_str::<Hold>(&j).ok()) else {
        return Ok(Hold::default());
    };
    if store.meta(PROMPT).await?.is_some() {
        return Ok(hold);
    }
    // Kept before the prompt could wait: if everything waited then, the prompt does too (once).
    let before = &HoldKind::ALL[..HoldKind::ALL.len() - 1];
    let mut hold = hold;
    if before.iter().all(|k| hold.kinds.contains(k)) && !hold.kinds.contains(&HoldKind::Prompt) {
        hold.kinds.push(HoldKind::Prompt);
    }
    save(store, &hold).await
}

/// Set once the prompt's wait is part of what you set.
const PROMPT: &str = "hold_prompt";

/// Keep `hold` from now on: at most [`Hold::MAX_SECS`], each kind once. Says what was kept.
pub async fn save(store: &Store, hold: &Hold) -> pico_store::Result<Hold> {
    let kinds = HoldKind::ALL.into_iter().filter(|k| hold.kinds.contains(k)).collect();
    let hold = Hold { secs: hold.secs.min(Hold::MAX_SECS), kinds };
    store.set_meta(KEY, &serde_json::to_string(&hold).unwrap_or_default()).await?;
    store.set_meta(PROMPT, "1").await?;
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

    #[tokio::test]
    async fn the_prompt_waits_too_when_everything_did_but_only_once() {
        let store = Store::in_memory().await.unwrap();
        let old = Hold { secs: 7, kinds: HoldKind::ALL[..5].to_vec() };
        store.set_meta(KEY, &serde_json::to_string(&old).unwrap()).await.unwrap();
        assert_eq!(load(&store).await.unwrap().of(HoldKind::Prompt), Some(std::time::Duration::from_secs(7)));
        // Turned off since: it stays off.
        save(&store, &old).await.unwrap();
        assert_eq!(load(&store).await.unwrap().of(HoldKind::Prompt), None);
    }
}
