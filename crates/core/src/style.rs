//! How you write, learned from your own Slack messages, so the messages monism drafts for you
//! sound like you: the lead's replies, the chat's drafts, and workers' (`monism slack style`).

use crate::model::{DiscussRequest, LeadModel};
use monism_protocol::{Time, WritingStyle};
use monism_store::Store;

const KEY: &str = "writing_style";
/// Fewer of your messages than this say too little about how you write.
pub const ENOUGH: usize = 15;
/// Learned again after this long.
pub const FRESH_DAYS: i64 = 7;

const SYSTEM: &str = "\
You're given messages one person wrote on Slack, newest first. Describe how they write, as \
instructions for someone drafting messages in their voice: length; greetings and sign-offs (or \
none); tone and formality; capitalisation and punctuation; emoji; how they ask for things and \
say thanks; words and phrases they often use; languages. 5-10 short bullet points, concrete, \
each with a short example in quotes taken from or modelled on theirs. Nothing about who they \
talk to or what about: no names, no private details. Only the bullet points.";

pub async fn load(store: &Store) -> monism_store::Result<Option<WritingStyle>> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()))
}

/// Whether it's time to learn it (again).
pub fn stale(style: Option<&WritingStyle>, now: Time) -> bool {
    style.is_none_or(|s| now - s.learned_at > chrono::Duration::days(FRESH_DAYS))
}

/// Learn how you write from `messages` (yours, newest first) and keep it.
pub async fn learn(
    store: &Store,
    model: &dyn LeadModel,
    now: Time,
    messages: &[String],
) -> Result<WritingStyle, String> {
    if messages.len() < ENOUGH {
        return Err(format!("only {} of your messages to learn from; it needs {ENOUGH}", messages.len()));
    }
    let sample: Vec<String> = messages.iter().take(150).map(|m| m.chars().take(600).collect::<String>()).collect();
    let req = DiscussRequest { system: SYSTEM.into(), context: sample.join("\n---\n"), cwd: None };
    let answer = model.discuss(&req).await.map_err(|e| e.to_string())?.answer;
    let style = WritingStyle {
        text: answer.trim().to_string(),
        messages: u32::try_from(sample.len()).unwrap_or(u32::MAX),
        learned_at: now,
    };
    store.set_meta(KEY, &serde_json::to_string(&style).unwrap_or_default()).await.map_err(|e| e.to_string())?;
    Ok(style)
}

/// For a prompt: how to write messages for the user, when it's been learned.
pub async fn for_prompt(store: &Store) -> monism_store::Result<Option<String>> {
    Ok(load(store)
        .await?
        .map(|s| format!("WRITING STYLE (how the user writes; messages you draft for them follow it)\n{}\n", s.text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ScriptedModel;

    #[tokio::test]
    async fn learns_how_you_write_and_keeps_it() {
        let store = Store::in_memory().await.unwrap();
        let now = chrono::Utc::now();
        let model = ScriptedModel::new();
        model.will_answer("- short, lowercase\n- no greetings: \"can you check x?\"");
        let few = vec!["ok".to_string(); 3];
        assert!(learn(&store, &model, now, &few).await.unwrap_err().contains("only 3"));
        let mine: Vec<String> = (0..20).map(|i| format!("can you check {i}?")).collect();
        let style = learn(&store, &model, now, &mine).await.unwrap();
        assert_eq!(style.messages, 20);
        assert_eq!(load(&store).await.unwrap(), Some(style.clone()));
        assert!(!stale(Some(&style), now));
        assert!(stale(Some(&style), now + chrono::Duration::days(8)));
        assert!(for_prompt(&store).await.unwrap().unwrap().contains("no greetings"));
    }
}
