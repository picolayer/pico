//! The brief is a query over the store. It never calls the model, so it's instant and always
//! available (this is also the read-only "status helper": status questions skip the lead).

use monism_protocol::*;
use monism_store::Store;
use std::collections::HashMap;

pub async fn build(store: &Store) -> monism_store::Result<Brief> {
    let tasks = store.tasks().await?;
    let titles: HashMap<TaskId, &str> = tasks.iter().map(|t| (t.id, t.title.as_str())).collect();
    let needs_you = store
        .open_decisions()
        .await?
        .into_iter()
        .map(|d| NeedsYouItem {
            decision_id: d.id,
            task_id: d.task_id,
            task_title: d.task_id.and_then(|id| titles.get(&id)).map(|t| (*t).to_string()),
            kind: d.kind,
            priority: d.priority,
            question: d.question,
            options: d.options,
            recommendation: d.recommendation,
            recommendation_reason: d.recommendation_reason,
            created_at: d.created_at,
        })
        .collect();

    let mut in_progress = Vec::new();
    let mut done = Vec::new();
    let mut blocked = Vec::new();
    for t in &tasks {
        let summary = t.summary.clone();
        let line = |fallback: &str| format!("{}: {}", t.title, summary.clone().unwrap_or_else(|| fallback.to_string()));
        match t.status {
            TaskStatus::Starting => in_progress.push(task_line(t, format!("{}: starting", t.title))),
            TaskStatus::Running => in_progress.push(task_line(t, line("working"))),
            TaskStatus::AwaitingDecision => in_progress.push(task_line(
                t,
                match &t.summary {
                    Some(s) => format!("{}: {s} (waiting on you)", t.title),
                    None => format!("{}: waiting on you", t.title),
                },
            )),
            TaskStatus::Idle => in_progress.push(task_line(t, format!("{} (paused)", line("paused")))),
            TaskStatus::Done => {
                let mut l = task_line(t, line("done"));
                l.proof = t.proof.clone();
                l.unverified = t.unverified;
                done.push(l);
            }
            TaskStatus::Blocked | TaskStatus::Failed => {
                let mut l = task_line(t, line(if t.status == TaskStatus::Failed { "failed" } else { "blocked" }));
                l.blocker = t.blocker.clone();
                blocked.push(l);
            }
            TaskStatus::Stopped => {}
        }
    }
    let pending =
        store.unprocessed_signals().await?.into_iter().filter(|s| s.source == Source::Me).map(|s| s.id).collect();
    let cards = store.open_cards().await?;
    Ok(Brief { needs_you, cards, in_progress, done, blocked, pending })
}

fn task_line(t: &Task, line: String) -> TaskLine {
    TaskLine {
        task_id: t.id,
        situation_id: t.situation_id,
        title: t.title.clone(),
        status: t.status,
        summary: t.summary.clone(),
        repo: t.repo.clone(),
        last_activity_at: t.last_activity_at,
        signal_id: t.signal_id,
        line,
        proof: None,
        unverified: false,
        blocker: None,
    }
}
