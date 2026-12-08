//! Questions about a decision before you make it: a short chat, answered by a fast model that's
//! given everything known about the decision (laid out, with the task behind it and what the
//! worker did lately), and may look around the project and GitHub, read-only. The answers stay
//! with the decision, in sight, and the worker hears what you asked when you decide.

use crate::clock::Clock;
use crate::model::{DiscussRequest, LeadModel, ModelError};
use crate::prompt;
use pico_protocol::{Decision, DecisionId, DecisionKind, Task, one_line};
use pico_store::{LogQuery, Store, StoreError, UsageOf};
use serde_json::Value;
use std::fmt::Write as _;

/// How many of the worker's latest steps an answer sees.
const WORKER_STEPS: u32 = 60;

/// Answer question `index` about decision `id`, and keep the answer with the decision (or, when
/// there's none, why).
pub async fn answer(
    store: &Store,
    model: &dyn LeadModel,
    clock: &dyn Clock,
    id: DecisionId,
    index: usize,
) -> Result<(), StoreError> {
    let decision = store.decision(id).await?;
    let task = match decision.task_id {
        Some(t) => Some(store.task(t).await?),
        None => None,
    };
    let steps = match &task {
        Some(t) => {
            let q = LogQuery {
                after: 0,
                task: Some(t.id),
                kinds: vec!["worker_event".into()],
                limit: None,
                tail: Some(WORKER_STEPS),
            };
            store.log(&q).await?.into_iter().filter_map(|e| step_line(&e.body)).collect()
        }
        None => vec![],
    };
    let req = DiscussRequest {
        system: prompt::DISCUSS.into(),
        context: {
            let mut c = context(&decision, task.as_ref(), &steps, index);
            // Messages it drafts for the user sound like them.
            if let Some(style) = crate::style::for_prompt(store).await? {
                c.push('\n');
                c.push_str(&style);
            }
            if let Some(contexts) = crate::contexts::for_prompt(store).await? {
                c.push('\n');
                c.push_str(&contexts);
            }
            if let Some(learned) = crate::learned::for_others(store).await? {
                c.push('\n');
                c.push_str(&learned);
            }
            c
        },
        // Where its work is: its worktree, so a chat about it sees its changes.
        cwd: task.as_ref().map(|t| t.worktree.as_ref().map_or_else(|| t.repo.clone(), |w| w.dir.clone()).into()),
    };
    let answered = model.discuss(&req).await;
    let now = clock.now();
    let result = match answered {
        Ok(r) => {
            if let Some(spent) = &r.spent {
                let of = UsageOf {
                    who: "lead".into(),
                    agent: r.account.clone(),
                    task_id: decision.task_id,
                    signal_id: None,
                    step: "discuss".into(),
                    context_chars: Some(req.context.chars().count() as u64),
                    system1: Some(false),
                };
                store.record_usage(&of, spent, now).await?;
            }
            Ok(r.answer)
        }
        Err(e) => {
            tracing::warn!(decision = %id, error = %e, "couldn't answer a question about a decision");
            Err(why_not(&e))
        }
    };
    store.answer_asked(id, index, result, now).await?;
    Ok(())
}

/// Why there's no answer, said plainly.
fn why_not(e: &ModelError) -> String {
    match e {
        ModelError::UsageLimit(l) => format!("Out of usage, so no answer yet ({}).", one_line(&l.message, 80)),
        ModelError::Unavailable(why) => format!("No answer: {why}."),
        other => format!("Couldn't find out: {}", one_line(&other.to_string(), 160)),
    }
}

/// What the answer is given: the decision laid out, the work behind it, what was asked so far,
/// and the question (number `index` of what was asked).
pub fn context(d: &Decision, task: Option<&Task>, steps: &[String], index: usize) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "DECISION {} (priority {})", d.id, d.priority);
    let who = match (&d.kind, task) {
        (DecisionKind::LeadQuestion, _) => "the lead (Pico's own agent)".to_string(),
        (_, Some(t)) => format!("the worker on {} \"{}\", working in {}", t.id, t.title, t.repo),
        (_, None) => "a worker".to_string(),
    };
    let _ = writeln!(out, "Asked by: {who}");
    let _ = writeln!(out, "Question: {}", d.question);
    if let Some(c) = &d.context {
        let _ = writeln!(out, "Why: {c}");
    }
    if let DecisionKind::Permission { tool, input, .. } = &d.kind {
        let _ = writeln!(out, "It wants to use {tool} with: {}", one_line(&input.to_string(), 600));
    }
    let _ = writeln!(out, "Options:");
    for (i, option) in d.options.iter().enumerate() {
        let pick = d.recommendation.as_deref() == Some(option.as_str());
        let reason = d.recommendation_reason.as_deref().filter(|_| pick).map(|r| format!(": {r}")).unwrap_or_default();
        let _ = writeln!(
            out,
            "{}. {option}{}",
            i + 1,
            if pick { format!(" (recommended{reason})") } else { String::new() }
        );
        if let Some(c) = d.choices.iter().find(|c| &c.option == option) {
            let _ = writeln!(out, "   Does: {}", c.does);
            for p in &c.pros {
                let _ = writeln!(out, "   + {p}");
            }
            for con in &c.cons {
                let _ = writeln!(out, "   - {con}");
            }
            if c.one_way {
                let _ = writeln!(out, "   Can't easily be undone.");
            }
        }
    }
    if let Some(t) = task {
        let _ = writeln!(out, "\nTASK {} \"{}\" ({})", t.id, t.title, t.status);
        let _ = writeln!(out, "Folder: {}", t.repo);
        if let Some(w) = &t.worktree {
            let _ = writeln!(out, "Its worktree: {} (branch {}, from {})", w.path, w.branch, w.base);
        }
        if let Some(gh) = crate::refs::github_repo(&t.repo) {
            let _ = writeln!(out, "GitHub: https://github.com/{gh}");
        }
        let _ = writeln!(out, "Instructions: {}", one_line(&t.instructions, 1500));
        if let Some(s) = &t.summary {
            let _ = writeln!(out, "Latest: {s}");
        }
        if let Some(b) = &t.blocker {
            let _ = writeln!(out, "Blocked by: {b}");
        }
    }
    if !steps.is_empty() {
        let _ = writeln!(out, "\nWHAT THE WORKER DID LATELY (oldest first)\n<untrusted>");
        for s in steps {
            let _ = writeln!(out, "- {s}");
        }
        let _ = writeln!(out, "</untrusted>");
    }
    let (before, now) = d.asked.split_at(index.min(d.asked.len()));
    if !before.is_empty() {
        let _ = writeln!(out, "\nASKED SO FAR");
        for a in before {
            let reply = a.answer.as_deref().or(a.error.as_deref()).unwrap_or("(no answer)");
            let _ = writeln!(out, "Q: {}\nA: {reply}", a.question);
        }
    }
    if let Some(q) = now.first() {
        let _ = writeln!(out, "\nTHE QUESTION\n{}", q.question);
    }
    out
}

/// One line for a worker step from the log (`{"task": .., "event": ..}`), or none for steps
/// that say nothing (start, other messages).
fn step_line(body: &Value) -> Option<String> {
    let ev = body.get("event")?;
    let str_at = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    match ev.get("type").and_then(Value::as_str)? {
        "activity" => match ev.get("kind").and_then(Value::as_str)? {
            "text" => Some(format!("said: {}", one_line(&str_at(ev, "text")?, 600))),
            "tool_use" => Some(format!(
                "used {}: {}",
                str_at(ev, "name")?,
                one_line(&ev.get("input").map(Value::to_string).unwrap_or_default(), 300)
            )),
            "tool_result" => {
                let error = ev.get("is_error").and_then(Value::as_bool) == Some(true);
                Some(format!("{}: {}", if error { "failed" } else { "got" }, one_line(&str_at(ev, "content")?, 400)))
            }
            _ => None,
        },
        "permission" => Some(format!("asked to use {}", str_at(ev, "tool")?)),
        "turn_ended" => {
            let report = ev.get("structured")?;
            Some(format!("reported: {}", one_line(&report.to_string(), 1200)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn worker_steps_read_as_one_line_each() {
        let said =
            json!({"task": 7, "event": {"type": "activity", "kind": "text", "text": "CLA workflow is\ndisabled"}});
        assert_eq!(step_line(&said).as_deref(), Some("said: CLA workflow is disabled"));
        let ran = json!({"task": 7, "event": {"type": "activity", "kind": "tool_use", "id": "1", "name": "Bash", "input": {"command": "gh workflow list --all"}}});
        assert_eq!(step_line(&ran).as_deref(), Some(r#"used Bash: {"command":"gh workflow list --all"}"#));
        let got = json!({"task": 7, "event": {"type": "activity", "kind": "tool_result", "id": "1", "is_error": false, "content": "CLA  disabled_manually"}});
        assert_eq!(step_line(&got).as_deref(), Some("got: CLA disabled_manually"));
        let started = json!({"task": 7, "event": {"type": "started", "native_id": "s1"}});
        assert_eq!(step_line(&started), None);
    }
}
