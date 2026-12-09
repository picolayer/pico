//! The brief is a query over the store. It never calls the model, so it's instant and always
//! available (this is also the read-only "status helper": status questions skip the lead).

use pico_protocol::*;
use pico_store::Store;
use std::collections::HashMap;

pub async fn build(store: &Store) -> pico_store::Result<Brief> {
    let tasks = store.tasks().await?;
    // Your projects, for cards whose work ran in a whole code folder (see `projects::named_in`).
    let known: Vec<String> =
        store.meta("project_names").await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    // One name per project, as you've taught it.
    let naming = crate::projects::Naming::load(store).await?;
    let name = |p: Option<String>| p.map(|p| naming.name(&p, &known));
    // What each project is part of (`Amplified` for `monorepo`).
    let spaces = crate::projects::Spaces::load(store, &naming).await?;
    // Where work came from outside Pico (a Slack message, and its workspace), by the signal
    // that started it.
    let started: HashMap<TaskId, SignalId> = tasks.iter().filter_map(|t| Some((t.id, t.signal_id?))).collect();
    let mut sources: HashMap<SignalId, Option<(CardSource, String)>> = HashMap::new();
    // What you put off stays out of sight until it comes back.
    let later = crate::later::Later::load(store).await?;
    let mut cards = store.open_cards().await?;
    cards.retain(|c| !later.hides(&format!("c{}", c.id.get())));
    let mut ids: Vec<SignalId> = started.values().copied().collect();
    ids.extend(cards.iter().filter_map(|c| c.signal_id));
    for id in ids {
        if let std::collections::hash_map::Entry::Vacant(e) = sources.entry(id) {
            e.insert(source_of(store, id).await);
        }
    }
    let source = |signal: Option<SignalId>, task: Option<TaskId>| {
        signal
            .and_then(|s| sources.get(&s).cloned().flatten())
            .or_else(|| task.and_then(|t| started.get(&t)).and_then(|s| sources.get(s).cloned().flatten()))
    };
    let titles: HashMap<TaskId, &str> = tasks.iter().map(|t| (t.id, t.title.as_str())).collect();
    let repos: HashMap<TaskId, &str> = tasks.iter().map(|t| (t.id, t.repo.as_str())).collect();
    let open = store.open_decisions().await?;
    // The same work asking the same thing twice shows once: the newest.
    let asked_again = |d: &Decision| {
        open.iter().any(|o| {
            o.id.get() > d.id.get()
                && o.task_id.is_some()
                && o.task_id == d.task_id
                && same_words(&o.question, &d.question)
        })
    };
    let needs_you = open
        .iter()
        .filter(|d| !asked_again(d))
        .cloned()
        .collect::<Vec<_>>()
        .into_iter()
        .filter(|d| !later.hides(&format!("d{}", d.id.get())))
        .map(|d| {
            let project = name(naming.decisions.get(&d.id.get()).cloned().or_else(|| {
                d.task_id.and_then(|id| repos.get(&id)).and_then(|r| crate::projects::project_name(r)).or_else(|| {
                    let title = d.task_id.and_then(|id| titles.get(&id)).copied().unwrap_or_default();
                    crate::projects::named_in(title, &d.question, &known)
                })
            }));
            let from = source(None, d.task_id);
            (d, project, from)
        })
        .map(|(d, project, from)| NeedsYouItem {
            decision_id: d.id,
            task_id: d.task_id,
            task_title: d.task_id.and_then(|id| titles.get(&id)).map(|t| (*t).to_string()),
            space: spaces.of(project.as_deref(), from.as_ref().map(|(_, team)| team.as_str())),
            project,
            source: from.map(|(s, _)| s),
            // What it's about: named in the task's title, the question, why, or the options.
            refs: {
                let github = d.task_id.and_then(|id| repos.get(&id)).and_then(|r| crate::refs::github_repo(r));
                let title = d.task_id.and_then(|id| titles.get(&id)).copied().unwrap_or_default();
                let choices: Vec<&str> = d.choices.iter().map(|c| c.does.as_str()).collect();
                let text = format!(
                    "{title} {} {} {}",
                    d.question,
                    d.context.as_deref().unwrap_or_default(),
                    choices.join(" ")
                );
                crate::refs::find(&text, github.as_deref())
            },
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
            held: d.held,
        })
        .collect();

    let slack_url = store.meta(crate::projects::SLACK_URL).await?.filter(|u| u.starts_with("https://"));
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
    let answering = crate::quick::answering(store).await?;
    for c in &mut cards {
        let repo = c.task_id.and_then(|id| repos.get(&id)).copied();
        // Slack is where a card came from, never its project (cards from before this said so).
        if c.project.as_deref().is_some_and(|p| crate::projects::is_source(p, &known)) {
            c.project = None;
        }
        // Cards from before they named their project, or their PRs and issues: their task's, or
        // the one their words name (a link to one of your repos).
        if c.project.is_none() && c.origin.is_none() {
            c.project = repo.and_then(crate::projects::project_name).or_else(|| {
                let said = c.reply.as_ref().map(|r| r.said.as_str()).unwrap_or_default();
                let rest = format!("{} {} {said}", c.body.as_deref().unwrap_or_default(), c.links.join(" "));
                crate::projects::named_in(&c.title, &rest, &known)
            });
        }
        c.project = name(c.project.take());
        let from = source(c.signal_id, c.task_id);
        let team = from.as_ref().map(|(_, team)| team.clone());
        c.source = match &c.reply {
            Some(r) if r.via == "slack" => Some(CardSource {
                via: SourceVia::Slack,
                // The message it answers; a new message: the conversation it goes to.
                url: r.url.clone().or_else(|| {
                    slack_url.as_deref().map(|u| format!("{}/archives/{}", u.trim_end_matches('/'), r.channel))
                }),
                place: r.place.clone(),
                from: Some(r.to.clone()),
                // Who wrote what it answers, when it came from their message.
                from_id: from.as_ref().and_then(|(s, _)| s.from_id.clone()).filter(|_| r.url.is_some()),
                channel: Some(r.channel.clone()),
                people: from.as_ref().map(|(s, _)| s.people.clone()).unwrap_or_default(),
            }),
            _ => from.map(|(s, _)| s),
        };
        c.space = match (&c.project, &team) {
            // A message you're sending in Slack, not from a message: the workspace's space.
            (None, None) if c.source.is_some() => spaces.slack(),
            _ => spaces.of(c.project.as_deref(), team.as_deref()),
        };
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
    // Each PR and issue as GitHub last said: its kind (a bare number may be a PR) and state.
    let known = crate::refs::known(store).await?;
    let mut needs_you: Vec<NeedsYouItem> = needs_you;
    for d in &mut needs_you {
        crate::refs::as_known(&mut d.refs, &known);
    }
    for c in &mut cards {
        crate::refs::as_known(&mut c.refs, &known);
    }
    let usage = store.usage_limits().await?;
    // A reply you sent that hasn't gone out yet isn't waiting on you: it's its own list, for Undo.
    let (sending, cards): (Vec<Card>, Vec<Card>) =
        cards.into_iter().partition(|c| c.reply.as_ref().is_some_and(|r| r.sends_at.is_some()));
    // So is a decision you answered whose answer is held: it's on its way, for Undo.
    let (held, needs_you): (Vec<NeedsYouItem>, Vec<NeedsYouItem>) =
        needs_you.into_iter().partition(|d| d.held.is_some());
    let up: Vec<String> = needs_you
        .iter()
        .map(|d| format!("d{}", d.decision_id.get()))
        .chain(cards.iter().map(|c| format!("c{}", c.id.get())))
        .collect();
    let seen = opened(store).await?;
    let opened = up.into_iter().filter(|k| seen.contains(k)).collect();
    Ok(Brief {
        needs_you,
        cards,
        sending,
        held,
        in_progress,
        done,
        blocked,
        pending,
        answering,
        usage,
        later: later.items(),
        opened,
        sources_down: sources_down(store).await?,
    })
}

/// Where the sources Pico can't reach are kept (the daemon says, as they come and go).
const SOURCES_DOWN: &str = "sources_down";

/// The sources Pico can't reach now.
pub async fn sources_down(store: &Store) -> pico_store::Result<Vec<SourceDown>> {
    Ok(store.meta(SOURCES_DOWN).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Say `source` can't be reached (`Some(problem)`), or can again (`None`). False when that's
/// what was said already.
pub async fn set_source_down(store: &Store, source: &str, problem: Option<String>) -> pico_store::Result<bool> {
    let mut all = sources_down(store).await?;
    let before = all.clone();
    all.retain(|u| u.source != source);
    if let Some(problem) = problem {
        all.push(SourceDown { source: source.into(), problem });
    }
    if all == before {
        return Ok(false);
    }
    store.set_meta(SOURCES_DOWN, &serde_json::to_string(&all).unwrap_or_else(|_| "[]".into())).await?;
    Ok(true)
}

/// Where the keys of what you've opened are kept.
const OPENED: &str = "opened";
/// How many are kept (the newest); what's gone from the brief long since drops off.
const OPENED_MAX: usize = 2000;

/// The cards and decisions you've opened, on any device (`c5`, `d12`).
pub async fn opened(store: &Store) -> pico_store::Result<Vec<String>> {
    Ok(store.meta(OPENED).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// You opened `key` (`c5`, `d12`) on some device: it's not new anywhere now. False when it was
/// already known.
pub async fn mark_opened(store: &Store, key: &str) -> pico_store::Result<bool> {
    let mut keys = opened(store).await?;
    if keys.iter().any(|k| k == key) {
        return Ok(false);
    }
    keys.push(key.to_string());
    let over = keys.len().saturating_sub(OPENED_MAX);
    keys.drain(..over);
    store.set_meta(OPENED, &serde_json::to_string(&keys).unwrap_or_else(|_| "[]".into())).await?;
    Ok(true)
}

/// Where signal `id` came from, when that's outside pico: a Slack message, and its workspace.
async fn source_of(store: &Store, id: SignalId) -> Option<(CardSource, String)> {
    match store.signal(id).await.ok()?.kind {
        SignalKind::SlackMessage { message: m } => {
            let source = CardSource {
                via: SourceVia::Slack,
                url: m.url,
                place: m.place,
                from: Some(m.from),
                from_id: Some(m.from_id).filter(|id| id.starts_with('U') || id.starts_with('W')),
                channel: Some(m.channel),
                people: m.people,
            };
            Some((source, m.team))
        }
        _ => None,
    }
}

/// The same words, ignoring case and punctuation: "Back up Pico" and "back up Pico.".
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
        started_at: Some(t.created_at),
        branch: t.worktree.as_ref().map(|w| w.branch.clone()),
    }
}

#[cfg(test)]
mod sources_tests {
    use super::*;

    #[tokio::test]
    async fn a_source_down_is_said_once_and_cleared() {
        let store = Store::in_memory().await.unwrap();
        assert!(set_source_down(&store, "Slack", Some("Slack rejected the app token".into())).await.unwrap());
        assert!(
            !set_source_down(&store, "Slack", Some("Slack rejected the app token".into())).await.unwrap(),
            "said already"
        );
        assert_eq!(
            sources_down(&store).await.unwrap(),
            vec![SourceDown { source: "Slack".into(), problem: "Slack rejected the app token".into() }]
        );
        assert!(set_source_down(&store, "Slack", None).await.unwrap());
        assert!(sources_down(&store).await.unwrap().is_empty());
    }
}
