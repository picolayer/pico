//! Threads: everything about one thing in one place. What started it (you asking, a Slack
//! message, something Pico was due to do), the work it started, what Pico said, the cards and
//! decisions put to you and what became of them, in the order it happened.
//!
//! Made from what's stored, never by the model: whatever is linked is one thread. A task and
//! its situation, a message and the work or cards it started, a card and the work started from
//! it, a decision and the task that asked, a Slack message and the rest of its thread (or, in a
//! DM, the messages around it with no half-hour gap).

use pico_protocol::{
    Card, Decision, LeadMessage, Signal, SignalKind, Situation, Task, TaskStatus, Thread, ThreadEntry, ThreadFrom,
    ThreadState, ThreadSummary, Time,
};
use pico_store::Store;
use std::collections::{BTreeMap, HashMap};

/// How far back threads go: the last this many signals, cards, decisions and messages.
const RECENT: i64 = 3000;

/// Every recent thread, the one with the newest activity first.
pub async fn build(store: &Store) -> pico_store::Result<Vec<Thread>> {
    let parts = Parts::load(store).await?;
    Ok(parts.threads())
}

/// The thread `key` (`c5`, `d12`, `t9`, `m871`, `s4`) is in.
pub async fn find(store: &Store, key: &str) -> pico_store::Result<Option<Thread>> {
    let parts = Parts::load(store).await?;
    let mut sets = parts.link();
    let Some(root) = sets.has(key).then(|| sets.root(key)) else { return Ok(None) };
    Ok(parts.threads_with(&mut sets).into_iter().find(|(r, _)| *r == root).map(|(_, t)| t))
}

struct Parts {
    situations: Vec<Situation>,
    tasks: Vec<Task>,
    signals: Vec<Signal>,
    cards: Vec<(Card, Option<Time>)>,
    decisions: Vec<Decision>,
    messages: Vec<LeadMessage>,
    /// What became of each card and decision put away (`c5` → "Sent to Adil").
    outcomes: HashMap<String, String>,
    naming: crate::projects::Naming,
    known: Vec<String>,
}

impl Parts {
    async fn load(store: &Store) -> pico_store::Result<Self> {
        let outcomes = crate::history::build(store, 2000)
            .await?
            .into_iter()
            .map(|h| (h.key, h.outcome))
            .collect::<HashMap<_, _>>();
        Ok(Self {
            situations: store.situations().await?,
            tasks: store.tasks().await?,
            signals: store.recent_signals(RECENT).await?,
            cards: store.recent_cards(RECENT).await?,
            decisions: store.recent_decisions(RECENT).await?,
            messages: store.last_messages(u32::try_from(RECENT).unwrap_or(u32::MAX)).await?,
            outcomes,
            naming: crate::projects::Naming::load(store).await?,
            known: store.meta("project_names").await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default(),
        })
    }

    /// What's linked to what.
    fn link(&self) -> Sets {
        let mut s = Sets::default();
        for t in &self.tasks {
            s.join(&format!("t{}", t.id.get()), &format!("s{}", t.situation_id.get()));
            if let Some(g) = t.signal_id {
                s.join(&format!("t{}", t.id.get()), &format!("m{}", g.get()));
            }
        }
        // Each DM's last message so far, and when.
        let mut dm: HashMap<String, (String, Time)> = HashMap::new();
        for g in &self.signals {
            let me = format!("m{}", g.id.get());
            s.add(&me);
            if let Some(x) = g.situation_id {
                s.join(&me, &format!("s{}", x.get()));
            }
            if let Some(t) = g.task_id {
                s.join(&me, &format!("t{}", t.get()));
            }
            match &g.kind {
                SignalKind::SlackMessage { message } => match slack_key(message) {
                    Some(k) => s.join(&me, &k),
                    None => {
                        // A DM without a thread: one conversation while it goes on, no gap of
                        // half an hour or more.
                        if let Some((prev, at)) = dm.get(&message.channel)
                            && g.received_at - *at < chrono::Duration::minutes(30)
                        {
                            s.join(&me, prev);
                        }
                        dm.insert(message.channel.clone(), (me.clone(), g.received_at));
                    }
                },
                SignalKind::CardAction { card_id, .. } => s.join(&me, &format!("c{}", card_id.get())),
                SignalKind::DecisionAnswered { decision_id, .. } => s.join(&me, &format!("d{}", decision_id.get())),
                _ => {}
            }
        }
        for (c, _) in &self.cards {
            let me = format!("c{}", c.id.get());
            s.add(&me);
            if let Some(x) = c.situation_id {
                s.join(&me, &format!("s{}", x.get()));
            }
            if let Some(t) = c.task_id {
                s.join(&me, &format!("t{}", t.get()));
            }
            if let Some(g) = c.signal_id {
                s.join(&me, &format!("m{}", g.get()));
            }
            for m in &c.merged {
                s.join(&me, &format!("c{}", m.id.get()));
            }
        }
        for d in &self.decisions {
            let me = format!("d{}", d.id.get());
            s.add(&me);
            if let Some(x) = d.situation_id {
                s.join(&me, &format!("s{}", x.get()));
            }
            if let Some(t) = d.task_id {
                s.join(&me, &format!("t{}", t.get()));
            }
        }
        s
    }

    fn threads(&self) -> Vec<Thread> {
        let mut sets = self.link();
        self.threads_with(&mut sets).into_iter().map(|(_, t)| t).collect()
    }

    /// Each thread with its root in `sets`, newest activity first.
    fn threads_with(&self, sets: &mut Sets) -> Vec<(String, Thread)> {
        // Each entry, under its thread's root.
        let mut by: BTreeMap<String, Vec<ThreadEntry>> = BTreeMap::new();
        let mut put = |sets: &mut Sets, node: &str, e: ThreadEntry| by.entry(sets.root(node)).or_default().push(e);

        for g in &self.signals {
            let node = format!("m{}", g.id.get());
            let at = g.received_at;
            match &g.kind {
                SignalKind::UserMessage { text } => {
                    put(sets, &node, ThreadEntry::You { key: node.clone(), at, text: text.clone() });
                }
                SignalKind::SlackMessage { message } => put(
                    sets,
                    &node,
                    ThreadEntry::Slack {
                        key: node.clone(),
                        at,
                        from: message.from.clone(),
                        place: message.place.clone(),
                        text: message.text.clone(),
                        url: message.url.clone(),
                    },
                ),
                SignalKind::Scheduled { what, .. } => put(sets, &node, ThreadEntry::Note { at, text: what.clone() }),
                SignalKind::Noticed { what } => put(sets, &node, ThreadEntry::Note { at, text: what.clone() }),
                SignalKind::Renewed { what } => {
                    put(sets, &node, ThreadEntry::Note { at, text: format!("Signed in again: {what}") });
                }
                _ => {}
            }
        }
        for m in &self.messages {
            // What Pico said while handling something in a thread; the rest is the chat's.
            let Some(g) = m.signal_id else { continue };
            let node = format!("m{}", g.get());
            if sets.has(&node) {
                put(sets, &node, ThreadEntry::Pico { at: m.created_at, text: m.text.clone() });
            }
        }
        for t in &self.tasks {
            let node = format!("t{}", t.id.get());
            put(
                sets,
                &node,
                ThreadEntry::Task {
                    at: t.created_at,
                    task_id: t.id,
                    title: t.title.clone(),
                    status: t.status,
                    summary: t.blocker.clone().or_else(|| t.summary.clone()),
                },
            );
        }
        for (c, gone) in &self.cards {
            let key = format!("c{}", c.id.get());
            let outcome = gone.map(|_| self.outcomes.get(&key).cloned().unwrap_or_else(|| "Done".into()));
            put(sets, &key.clone(), ThreadEntry::Card { key, at: c.created_at, title: c.title.clone(), outcome });
        }
        for d in &self.decisions {
            let key = format!("d{}", d.id.get());
            let outcome =
                d.answer.as_ref().map(|a| self.outcomes.get(&key).cloned().unwrap_or_else(|| format!("Chose “{a}”")));
            let title = d.question.lines().next().unwrap_or_default().to_string();
            put(sets, &key.clone(), ThreadEntry::Card { key, at: d.created_at, title, outcome });
        }

        let situations: HashMap<i64, &Situation> = self.situations.iter().map(|s| (s.id.get(), s)).collect();
        let tasks: HashMap<i64, &Task> = self.tasks.iter().map(|t| (t.id.get(), t)).collect();
        let cards: HashMap<i64, &Card> = self.cards.iter().map(|(c, _)| (c.id.get(), c)).collect();
        let decisions: HashMap<i64, &Decision> = self.decisions.iter().map(|d| (d.id.get(), d)).collect();

        let mut out: Vec<(String, Thread)> = by
            .into_iter()
            .filter_map(|(root, mut entries)| {
                entries.sort_by_key(at);
                let first = entries.first()?;
                // Only threads with something of yours or put to you: the rest is Pico's own work.
                if !entries.iter().any(|e| matches!(e, ThreadEntry::You { .. } | ThreadEntry::Card { .. })) {
                    return None;
                }
                let (from, with) = match first {
                    ThreadEntry::You { .. } => (ThreadFrom::You, None),
                    ThreadEntry::Slack { from, .. } => (ThreadFrom::Slack, Some(from.clone())),
                    _ => (ThreadFrom::Pico, None),
                };
                let key = match first {
                    ThreadEntry::You { key, .. } | ThreadEntry::Slack { key, .. } | ThreadEntry::Card { key, .. } => {
                        key.clone()
                    }
                    ThreadEntry::Task { task_id, .. } => format!("t{}", task_id.get()),
                    _ => entries.iter().find_map(entry_key).unwrap_or_else(|| root.clone()),
                };
                let ids = |p: char| {
                    let ids: Vec<i64> = entries
                        .iter()
                        .filter_map(entry_key)
                        .filter_map(|k| k.strip_prefix(p).and_then(|n| n.parse().ok()))
                        .collect();
                    ids
                };
                let task_ids: Vec<i64> = entries
                    .iter()
                    .filter_map(|e| match e {
                        ThreadEntry::Task { task_id, .. } => Some(task_id.get()),
                        _ => None,
                    })
                    .collect();
                // Its title: the situation's (the lead's name for it), else the first card's, else
                // what started it.
                let situation = task_ids.iter().filter_map(|t| tasks.get(t)).map(|t| t.situation_id.get()).min();
                let title = situation
                    .and_then(|s| situations.get(&s))
                    .map(|s| s.title.clone())
                    .or_else(|| {
                        entries.iter().find_map(|e| match e {
                            ThreadEntry::Card { title, .. } => Some(title.clone()),
                            _ => None,
                        })
                    })
                    .unwrap_or_else(|| line(&text_of(first)));
                let project = ids('c')
                    .iter()
                    .filter_map(|c| cards.get(c).and_then(|c| c.project.clone()))
                    .next()
                    .or_else(|| {
                        task_ids
                            .iter()
                            .filter_map(|t| tasks.get(t))
                            .find_map(|t| crate::projects::project_name(&t.repo))
                    })
                    .map(|p| self.naming.name(&p, &self.known));
                let open: Vec<String> = entries
                    .iter()
                    .filter_map(|e| match e {
                        ThreadEntry::Card { key, outcome: None, .. } => Some(key.clone()),
                        _ => None,
                    })
                    // A decision whose answer is on its way isn't waiting on you.
                    .filter(|k| {
                        k.strip_prefix('d')
                            .and_then(|n| n.parse::<i64>().ok())
                            .and_then(|d| decisions.get(&d))
                            .is_none_or(|d| d.held.is_none())
                    })
                    .collect();
                let working = task_ids
                    .iter()
                    .filter_map(|t| tasks.get(t))
                    .any(|t| matches!(t.status, TaskStatus::Starting | TaskStatus::Running | TaskStatus::Queued));
                let state = if !open.is_empty() {
                    ThreadState::NeedsYou
                } else if working {
                    ThreadState::Working
                } else {
                    ThreadState::Done
                };
                let last = entries.last()?;
                let latest = latest(last, &title);
                let summary = ThreadSummary {
                    key,
                    title,
                    project,
                    state,
                    from,
                    with,
                    latest,
                    started_at: at(first),
                    updated_at: entries.iter().map(at).max().unwrap_or_else(|| at(last)),
                    open,
                    tasks: task_ids.into_iter().map(pico_protocol::TaskId).collect(),
                };
                Some((root, Thread { summary, entries }))
            })
            .collect();
        out.sort_by_key(|(_, t)| std::cmp::Reverse(t.summary.updated_at));
        out
    }
}

/// The Slack thread a message is in: its thread, or a channel message on its own. None for a
/// DM without a thread, which goes with the messages around it.
fn slack_key(m: &pico_protocol::SlackMessage) -> Option<String> {
    match &m.thread_ts {
        Some(t) => Some(format!("slack:{}:{t}", m.channel)),
        None if m.place.ends_with("DM") => None,
        None => Some(format!("slack:{}:{}", m.channel, m.ts)),
    }
}

fn at(e: &ThreadEntry) -> Time {
    match e {
        ThreadEntry::You { at, .. }
        | ThreadEntry::Pico { at, .. }
        | ThreadEntry::Slack { at, .. }
        | ThreadEntry::Task { at, .. }
        | ThreadEntry::Card { at, .. }
        | ThreadEntry::Note { at, .. } => *at,
    }
}

fn entry_key(e: &ThreadEntry) -> Option<String> {
    match e {
        ThreadEntry::You { key, .. } | ThreadEntry::Slack { key, .. } | ThreadEntry::Card { key, .. } => {
            Some(key.clone())
        }
        ThreadEntry::Task { task_id, .. } => Some(format!("t{}", task_id.get())),
        _ => None,
    }
}

fn text_of(e: &ThreadEntry) -> String {
    match e {
        ThreadEntry::You { text, .. } | ThreadEntry::Pico { text, .. } | ThreadEntry::Note { text, .. } => text.clone(),
        ThreadEntry::Slack { from, text, .. } => format!("{from}: {text}"),
        ThreadEntry::Task { title, .. } | ThreadEntry::Card { title, .. } => title.clone(),
    }
}

/// What happened last, in a line; without the thread's title (`title`) again when it's about
/// what the thread is named for.
fn latest(e: &ThreadEntry, title: &str) -> String {
    let about = |what: &str, said: String| if what == title { said } else { format!("{what}: {said}") };
    line(&match e {
        ThreadEntry::You { text, .. } => format!("You: {text}"),
        ThreadEntry::Pico { text, .. } => format!("Pico: {text}"),
        ThreadEntry::Task { title: what, status, summary, .. } => {
            about(what, summary.clone().unwrap_or_else(|| status.as_str().replace('_', " ")))
        }
        ThreadEntry::Card { title: what, outcome: Some(o), .. } => about(what, o.clone()),
        ThreadEntry::Card { title: what, outcome: None, .. } if what == title => "Up for you".into(),
        ThreadEntry::Card { title: what, outcome: None, .. } => format!("Up for you: {what}"),
        other => text_of(other),
    })
}

/// The first line, at most 120 characters.
fn line(s: &str) -> String {
    let first = s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default();
    match first.char_indices().nth(120) {
        Some((i, _)) => format!("{}…", first[..i].trim_end()),
        None => first.to_string(),
    }
}

/// Disjoint sets of item keys: whatever's linked ends up with one root.
#[derive(Default)]
struct Sets {
    parent: HashMap<String, String>,
}

impl Sets {
    fn add(&mut self, k: &str) {
        self.parent.entry(k.to_string()).or_insert_with(|| k.to_string());
    }

    fn has(&self, k: &str) -> bool {
        self.parent.contains_key(k)
    }

    fn root(&mut self, k: &str) -> String {
        self.add(k);
        let mut r = k.to_string();
        while let Some(p) = self.parent.get(&r).filter(|p| **p != r) {
            r = p.clone();
        }
        // Shorten the path for next time.
        let mut c = k.to_string();
        while c != r {
            let next = self.parent.insert(c, r.clone()).unwrap_or_else(|| r.clone());
            c = next;
        }
        r
    }

    fn join(&mut self, a: &str, b: &str) {
        let (ra, rb) = (self.root(a), self.root(b));
        if ra != rb {
            // The smaller key roots it, so roots don't depend on the order things were linked.
            let (keep, other) = if ra < rb { (ra, rb) } else { (rb, ra) };
            self.parent.insert(other, keep);
        }
    }
}
