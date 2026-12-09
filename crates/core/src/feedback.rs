//! What you told Pico about its cards when you dismissed them ("not mine, Anass owns the
//! queue"), kept so the lead learns from it: every step sees the latest. And what you said about
//! a card without putting it away ([`CardFeedback`], developer mode): kept in full, with the card
//! as it was, to go over later and mark dealt with.

use pico_protocol::{CardFeedback, Time};
use pico_store::Store;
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

pub async fn load(store: &Store) -> pico_store::Result<Vec<Feedback>> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep what you said about card `about`.
pub async fn record(store: &Store, at: Time, about: &str, said: &str) -> pico_store::Result<()> {
    let mut all = load(store).await?;
    all.push(Feedback { at, about: about.to_string(), said: said.trim().to_string() });
    let drop = all.len().saturating_sub(KEEP);
    all.drain(..drop);
    store.set_meta(KEY, &serde_json::to_string(&all).unwrap_or_else(|_| "[]".into())).await
}

/// For a prompt: what the user said about cards they dismissed. None when nothing.
pub async fn for_prompt(store: &Store) -> pico_store::Result<Option<String>> {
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

const NOTES: &str = "card_feedback";
/// How many comments are kept (the newest); plenty to go over.
const KEEP_NOTES: usize = 2000;
/// How much of a card is kept with a comment.
const SNAPSHOT: usize = 8000;

/// Every comment on a card, oldest first.
pub async fn notes(store: &Store) -> pico_store::Result<Vec<CardFeedback>> {
    Ok(store.meta(NOTES).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

async fn save_notes(store: &Store, all: &[CardFeedback]) -> pico_store::Result<()> {
    store.set_meta(NOTES, &serde_json::to_string(all).unwrap_or_else(|_| "[]".into())).await
}

/// Keep what you said about `about` (`c5`, `d12`), titled `title`, with the card as it was.
pub async fn comment(
    store: &Store,
    at: Time,
    about: &str,
    title: &str,
    said: &str,
    snapshot: Option<String>,
) -> pico_store::Result<CardFeedback> {
    let mut all = notes(store).await?;
    let id = all.iter().map(|f| f.id).max().unwrap_or(0) + 1;
    let note = CardFeedback {
        id,
        at,
        about: about.to_string(),
        title: title.to_string(),
        said: said.trim().to_string(),
        snapshot: snapshot.map(|s| s.chars().take(SNAPSHOT).collect()),
        addressed_at: None,
        addressed: None,
    };
    all.push(note.clone());
    let drop = all.len().saturating_sub(KEEP_NOTES);
    all.drain(..drop);
    save_notes(store, &all).await?;
    Ok(note)
}

/// Comment `id` dealt with (saying how), or open again (`None`). None when there's no such one.
pub async fn address(store: &Store, at: Time, id: u32, how: Option<&str>) -> pico_store::Result<Option<CardFeedback>> {
    let mut all = notes(store).await?;
    let Some(f) = all.iter_mut().find(|f| f.id == id) else { return Ok(None) };
    let how = how.map(str::trim);
    f.addressed_at = how.map(|_| at);
    f.addressed = how.filter(|h| !h.is_empty()).map(str::to_string);
    let out = f.clone();
    save_notes(store, &all).await?;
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

    #[tokio::test]
    async fn comments_are_kept_with_the_card_and_marked_dealt_with() {
        let store = Store::in_memory().await.unwrap();
        let at: Time = "2026-12-09T09:00:00Z".parse().unwrap();
        let a = comment(&store, at, "c5", "Bump serde", " too noisy ", Some("{\"id\":5}".into())).await.unwrap();
        let b = comment(&store, at, "d2", "Merge?", "wrong repo", None).await.unwrap();
        assert_eq!((a.id, b.id, a.said.as_str()), (1, 2, "too noisy"));
        let done = address(&store, at, 1, Some("quieter cards")).await.unwrap().unwrap();
        assert_eq!((done.addressed.as_deref(), done.addressed_at), (Some("quieter cards"), Some(at)));
        let open = address(&store, at, 1, None).await.unwrap().unwrap();
        assert_eq!((open.addressed, open.addressed_at), (None, None));
        assert!(address(&store, at, 9, Some("x")).await.unwrap().is_none());
        let all = notes(&store).await.unwrap();
        assert_eq!(all.iter().map(|f| f.about.as_str()).collect::<Vec<_>>(), ["c5", "d2"]);
        assert_eq!(all[0].snapshot.as_deref(), Some("{\"id\":5}"));
    }
}
