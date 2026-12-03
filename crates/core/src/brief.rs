//! The brief is a query over the store. It never calls the model, so it's instant and always
//! available (this is also the read-only "status helper": status questions skip the lead).

use monism_protocol::*;
use monism_store::Store;
use std::collections::HashMap;

pub async fn build(store: &Store) -> monism_store::Result<Brief> {
    let tasks = store.tasks().await?;
    // Your projects, for cards whose work ran in a whole code folder (see `projects::named_in`).
    let known: Vec<String> =
        store.meta("project_names").await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    let titles: HashMap<TaskId, &str> = tasks.iter().map(|t| (t.id, t.title.as_str())).collect();
    let repos: HashMap<TaskId, &str> = tasks.iter().map(|t| (t.id, t.repo.as_str())).collect();
    let needs_you = store
        .open_decisions()
        .await?
        .into_iter()
        .map(|d| NeedsYouItem {
            decision_id: d.id,
            task_id: d.task_id,
            task_title: d.task_id.and_then(|id| titles.get(&id)).map(|t| (*t).to_string()),
            project: d.task_id.and_then(|id| repos.get(&id)).and_then(|r| crate::projects::project_name(r)).or_else(
                || {
                    let title = d.task_id.and_then(|id| titles.get(&id)).copied().unwrap_or_default();
                    crate::projects::named_in(title, &d.question, &known)
                },
            ),
            refs: d
                .task_id
                .and_then(|id| Some((titles.get(&id)?, repos.get(&id)?)))
                .map(|(title, repo)| crate::refs::find(title, crate::refs::github_repo(repo).as_deref()))
                .unwrap_or_default(),
            kind: d.kind,
            priority: d.priority,
            question: d.question,
            context: d.context,
            options: d.options,
            choices: d.choices,
            recommendation: d.recommendation,
            recommendation_reason: d.recommendation_reason,
            asked: d.asked,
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
            TaskStatus::Queued => {
                in_progress.push(task_line(t, format!("{}: waiting for {}'s usage", t.title, t.backend)));
            }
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
    let mut cards = store.open_cards().await?;
    for c in &mut cards {
        let repo = c.task_id.and_then(|id| repos.get(&id)).copied();
        // Cards from before they named their project, or their PRs and issues: their task's.
        if c.project.is_none() && c.origin.is_none() {
            c.project = repo.and_then(crate::projects::project_name).or_else(|| {
                let rest = format!("{} {}", c.body.as_deref().unwrap_or_default(), c.links.join(" "));
                crate::projects::named_in(&c.title, &rest, &known)
            });
        }
        if c.refs.is_empty() && c.origin.is_none() {
            let github = repo.and_then(crate::refs::github_repo);
            c.refs = crate::refs::find(&format!("{} {}", c.links.join(" "), c.title), github.as_deref());
        }
        // Next steps that later work already did.
        for step in &mut c.actions {
            step.taken = tasks
                .iter()
                .find(|t| t.created_at > c.created_at && Some(t.id) != c.task_id && same_words(&t.title, &step.label))
                .map(|t| StepTaken { task_id: t.id, status: t.status, at: t.updated_at });
        }
    }
    let usage = store.usage_limits().await?;
    Ok(Brief { needs_you, cards, in_progress, done, blocked, pending, usage })
}

/// The same words, ignoring case and punctuation: "Back up monism" and "back up Monism.".
pub fn same_words(a: &str, b: &str) -> bool {
    let words = |s: &str| {
        s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
    };
    words(a) == words(b)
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
