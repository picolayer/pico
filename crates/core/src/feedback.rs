//! What you told monism about its cards when you dismissed them ("not mine, Anass owns the
//! queue"), kept so the lead learns from it: every step sees the latest.

use monism_protocol::Time;
use monism_store::Store;
use serde::{Deserialize, Serialize};

const KEY: &str = "feedback";
/// How many are kept (the newest).
const KEEP: usize = 40;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feedback {
    pub at: Time,
    /// The card it was about.
    pub about: String,
    pub said: String,
}

pub async fn load(store: &Store) -> monism_store::Result<Vec<Feedback>> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep what you said about card `about`.
pub async fn record(store: &Store, at: Time, about: &str, said: &str) -> monism_store::Result<()> {
    let mut all = load(store).await?;
    all.push(Feedback { at, about: about.to_string(), said: said.trim().to_string() });
    let drop = all.len().saturating_sub(KEEP);
    all.drain(..drop);
    store.set_meta(KEY, &serde_json::to_string(&all).unwrap_or_else(|_| "[]".into())).await
}

/// For a prompt: what the user said about cards they dismissed. None when nothing.
pub async fn for_prompt(store: &Store) -> monism_store::Result<Option<String>> {
    let all = load(store).await?;
    if all.is_empty() {
        return Ok(None);
    }
    let mut out = String::from(
        "WHAT THE USER SAID WHEN DISMISSING CARDS (learn from it: what they don't want, whose it is, how \
         to do better)\n",
    );
    for f in all.iter().rev().take(20) {
        out.push_str(&format!("\"{}\": {}\n", f.about, f.said));
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_newest_are_kept_and_told_to_the_lead() {
        let store = Store::in_memory().await.unwrap();
        assert_eq!(for_prompt(&store).await.unwrap(), None);
        let at: Time = "2026-12-03T09:00:00Z".parse().unwrap();
        for n in 0..45 {
            record(&store, at, &format!("card {n}"), " not mine ").await.unwrap();
        }
        let all = load(&store).await.unwrap();
        assert_eq!((all.len(), all[0].about.as_str(), all[0].said.as_str()), (40, "card 5", "not mine"));
        let prompt = for_prompt(&store).await.unwrap().unwrap();
        assert!(prompt.contains("\"card 44\": not mine") && !prompt.contains("\"card 24\""), "{prompt}");
    }
}
