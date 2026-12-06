//! Quick answers: a question about this computer or the world ("how much disk space do I have",
//! "why is my computer slow", "what's the weather") answered in seconds, beside the lead and never
//! behind its work. The lead handles one signal at a time and a step can take minutes; these
//! don't wait for it.
//!
//! A message that reads as a question ([`looks_quick`]) is stored held (marked processed as it's
//! stored, so the lead loop never picks it up; `intake::say_quick`), and a fast model answers it
//! with look-only tools: commands about this computer, and the web (see `claude_lead`). The answer
//! is a message replying to the signal, so the request over the prompt shows it. When it's work,
//! or about Pico's own cards, tasks, Slack or code, it's handed off: the signal is released to the
//! lead, which handles it as it would have. While one is being answered, its signal is in the
//! brief's `answering`.

use crate::clock::Clock;
use crate::model::{LeadModel, QuickRequest};
use crate::prompt;
use pico_protocol::{Signal, SignalId, Time};
use pico_store::{Store, StoreError, UsageOf};
use serde_json::json;
use std::sync::OnceLock;

/// The signals being answered quickly right now (store meta, a JSON list).
const ANSWERING: &str = "quick_answering";

/// Longest message that can be a quick question.
const MAX_LEN: usize = 200;

/// Words a question starts with.
const ASKING: [&str; 27] = [
    "what", "what's", "whats", "why", "how", "how's", "hows", "when", "when's", "where", "where's", "who", "who's",
    "which", "whose", "is", "are", "am", "do", "does", "did", "can", "could", "will", "would", "should", "has",
];

/// Words that make it the lead's: work to do, or Pico's own things (only the lead knows those).
const THE_LEADS: [&str; 29] = [
    "pico",
    "card",
    "cards",
    "task",
    "tasks",
    "decision",
    "decisions",
    "worker",
    "workers",
    "slack",
    "pr",
    "prs",
    "issue",
    "issues",
    "repo",
    "repos",
    "branch",
    "commit",
    "deploy",
    "deployed",
    "blocked",
    "blocking",
    "review",
    "merge",
    "merged",
    "remind",
    "draft",
    "ticket",
    "linear",
];

/// The same, said in a few words.
const THE_LEADS_SAID: [&str; 4] = ["pull request", "my plate", "needs me", "need me"];

/// Whether `text` reads as a quick question: one short line, asking (a "?" at the end, or a
/// question word first), and not about Pico's own things or links. A wrong guess costs a few
/// seconds: the quick answer hands it to the lead.
pub fn looks_quick(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() || text.len() > MAX_LEN || text.contains('\n') {
        return false;
    }
    let lower = format!(" {} ", text.to_lowercase());
    let first =
        lower.split_whitespace().next().unwrap_or_default().trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
    let asks = text.ends_with('?') || ASKING.contains(&first);
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let leads = words.iter().any(|w| THE_LEADS.contains(w) || is_item_id(w))
        || THE_LEADS_SAID.iter().any(|p| lower.contains(p))
        || lower.contains("http")
        || lower.contains('@');
    asks && !leads
}

/// `c12`, `d3`, `t58`, `#123`'s number: one of Pico's items, or a PR.
fn is_item_id(word: &str) -> bool {
    let mut chars = word.chars();
    matches!(chars.next(), Some('c' | 'd' | 't')) && word.len() > 1 && chars.all(|c| c.is_ascii_digit())
}

/// The request for `question`, asked at `now`.
pub fn request(question: &str, now: Time) -> QuickRequest {
    let local = now.with_timezone(&chrono::Local);
    let context = format!(
        "The user asks: {}\n\nNow: {} ({})\nTime zone: {}\nRegion: {} (answer in its units)",
        question.trim(),
        local.format("%A %-d %B %Y, %H:%M"),
        local.format("%:z"),
        time_zone(),
        region(),
    );
    QuickRequest { system: prompt::QUICK.to_string(), context }
}

/// This computer's time zone (`America/New_York`), from `/etc/localtime`.
fn time_zone() -> &'static str {
    static ZONE: OnceLock<String> = OnceLock::new();
    ZONE.get_or_init(|| {
        std::fs::read_link("/etc/localtime")
            .ok()
            .and_then(|p| p.to_str().and_then(|p| p.split("zoneinfo/").nth(1)).map(String::from))
            .unwrap_or_else(|| "unknown".into())
    })
}

/// Where the user is, for units: the locale (`en_US`).
fn region() -> &'static str {
    static REGION: OnceLock<String> = OnceLock::new();
    REGION.get_or_init(|| {
        let from_env = ["LC_ALL", "LC_MEASUREMENT", "LANG"]
            .iter()
            .filter_map(|v| std::env::var(v).ok())
            .map(|l| l.split('.').next().unwrap_or_default().to_string())
            .find(|l| !l.is_empty() && l != "C" && l != "POSIX");
        // A daemon started by launchd has no LANG: ask macOS.
        from_env
            .or_else(|| {
                let out = std::process::Command::new("defaults").args(["read", "-g", "AppleLocale"]).output().ok()?;
                let l = String::from_utf8_lossy(&out.stdout).trim().to_string();
                (!l.is_empty()).then_some(l)
            })
            .unwrap_or_else(|| "unknown".into())
    })
}

/// How a quick question ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Answered,
    /// The lead has it now, and why.
    HandedOff(String),
}

/// Answer `question` (held signal `signal`): an answer becomes a message replying to it; anything
/// else releases it to the lead.
pub async fn answer(
    store: &Store,
    model: &dyn LeadModel,
    clock: &dyn Clock,
    signal: &Signal,
    question: &str,
) -> Result<Outcome, StoreError> {
    let req = request(question, clock.now());
    let asked = model.quick(&req).await;
    let now = clock.now();
    let outcome = match asked {
        Ok(r) => {
            if let Some(spent) = &r.spent {
                let of = UsageOf {
                    who: "lead".into(),
                    agent: r.account.clone(),
                    task_id: None,
                    signal_id: Some(signal.id),
                    step: "quick".into(),
                    context_chars: Some(req.context.chars().count() as u64),
                };
                store.record_usage(&of, spent, now).await?;
            }
            match (r.answer.map(|a| a.trim().to_string()).filter(|a| !a.is_empty()), r.handoff) {
                (Some(text), None) => {
                    store.insert_message(&text, Some(signal.id), now).await?;
                    let entry = json!({ "signal": signal.id, "model": r.model });
                    store.append_log(now, "quick_answer", None, &entry).await?;
                    Outcome::Answered
                }
                (_, why) => Outcome::HandedOff(why.unwrap_or_else(|| "it had no answer".into())),
            }
        }
        Err(e) => {
            tracing::info!(signal = %signal.id, error = %e, "no quick answer; the lead takes it");
            Outcome::HandedOff(e.to_string())
        }
    };
    if let Outcome::HandedOff(why) = &outcome {
        store.release_signal(signal.id).await?;
        store.append_log(now, "quick_handoff", None, &json!({ "signal": signal.id, "why": why })).await?;
    }
    finished(store, signal.id).await?;
    Ok(outcome)
}

/// One change to the list of signals being answered at a time.
fn list_lock() -> &'static tokio::sync::Mutex<()> {
    static LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

/// The signals being answered quickly right now.
pub async fn answering(store: &Store) -> Result<Vec<SignalId>, StoreError> {
    Ok(store.meta(ANSWERING).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

async fn change(store: &Store, f: impl FnOnce(&mut Vec<SignalId>)) -> Result<(), StoreError> {
    let _one = list_lock().lock().await;
    let mut ids = answering(store).await?;
    f(&mut ids);
    store.set_meta(ANSWERING, &serde_json::to_string(&ids).unwrap_or_else(|_| "[]".into())).await
}

/// `id` is being answered quickly.
pub async fn started(store: &Store, id: SignalId) -> Result<(), StoreError> {
    change(store, |ids| {
        if !ids.contains(&id) {
            ids.push(id);
        }
    })
    .await
}

async fn finished(store: &Store, id: SignalId) -> Result<(), StoreError> {
    change(store, |ids| ids.retain(|i| *i != id)).await
}

/// After a restart: the quick answers it cut short go to the lead. How many.
pub async fn release_unfinished(store: &Store) -> Result<usize, StoreError> {
    let ids = answering(store).await?;
    for id in &ids {
        store.release_signal(*id).await?;
    }
    if !ids.is_empty() {
        change(store, Vec::clear).await?;
    }
    Ok(ids.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_questions_are_asked_about_this_computer_or_the_world() {
        for q in [
            "what is the weather",
            "why is my computer slow",
            "how much disk space do I have",
            "How much free memory?",
            "what time is it in Tokyo",
            "is it going to rain today?",
            "weather tomorrow?",
            "what's the weather report for the weekend?",
        ] {
            assert!(looks_quick(q), "{q}");
        }
    }

    #[test]
    fn work_and_picos_own_things_go_to_the_lead() {
        for q in [
            "fix the flaky retry test",
            "why did t58 fail?",
            "what's blocking the deploy?",
            "what's on my plate?",
            "can you review PR 26630?",
            "what did Ken say in Slack?",
            "is https://example.com up?",
            "remind me at 5 to call mom",
            "reply to Hassan that I'm on it",
            "how much disk space do I have\nand also clean it up",
            &"why ".repeat(60),
        ] {
            assert!(!looks_quick(q), "{q}");
        }
    }

    #[test]
    fn the_request_says_when_and_where() {
        let now = Time::from_timestamp(1_800_000_000, 0).unwrap();
        let r = request("  what's the weather? ", now);
        assert!(r.context.starts_with("The user asks: what's the weather?\n"), "{}", r.context);
        assert!(r.context.contains("Time zone: ") && r.context.contains("Region: "));
        assert_eq!(r.system, prompt::QUICK);
    }
}
