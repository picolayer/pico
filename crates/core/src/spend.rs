//! Where the tokens and the time went (`GET /v1/spend`): per project, PR or issue, task and card,
//! so you can judge later what was worth it. Also how much went on steps that only picked or
//! sorted, which a fast classifier (a System-1 model, like Jev) could take over.
//!
//! What a step is for:
//! - a step with a task is that task's, and its project is the task's repo's;
//! - a lead step without one is the work it started from the same message (shared evenly between
//!   those tasks), or, when it started none, the project of the cards it put up;
//! - a card counts its task's steps and the steps for the message it answers;
//! - a PR or issue counts the steps behind the cards that are about it, each step once.
//!
//! Your time is what the apps saw: reading a card while it's in front of you and writing to Pico
//! (`POST /v1/attention`). How long work waited on you is from each decision's asking to its
//! answer (or now).

use crate::model::tools;
use crate::projects::project_name;
use pico_protocol::{
    CardId, RefKind, RefProvider, SignalId, Spend, SpendItem, SpendKind, SpendReport, SpendWhy, TaskId, Time, WorkRef,
};
use pico_store::{SpendData, SpendSignal, Store, WorkerTool};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Tools that only pick or sort: what a classifier does.
const PICKING: [&str; 9] = [
    tools::DISMISS_CARD,
    tools::MERGE_CARDS,
    tools::RECOMMEND,
    tools::CLOSE_DECISION,
    tools::FLAG_RISK,
    tools::MOVE_TO_PROJECT,
    tools::SET_SPACE,
    tools::CAMERA_MODE,
    tools::CANCEL_SCHEDULED,
];

/// Whether a lead step that made these tool calls only picked or sorted (or found nothing to
/// do), so a System-1 model could have made it. Writing anything (a reply, a card, a worker's
/// instructions, a summary) needs the big one.
pub fn system1<'a>(calls: impl IntoIterator<Item = &'a str>) -> bool {
    calls.into_iter().all(|c| PICKING.contains(&c))
}

/// Where the tokens and the time went since `since`; `top` of each kind, the costliest first.
pub async fn report(store: &Store, since: Time, now: Time, top: usize) -> pico_store::Result<SpendReport> {
    // One name per project, as the brief has it: one you renamed or merged (`monism` → `pico`)
    // counts as the one it's called now.
    let known: Vec<String> =
        store.meta("project_names").await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    let naming = crate::projects::Naming::load(store).await?;
    let d = store.spend_data(since).await?;
    let mut r = add_up(&d, since, now, top, &|p| naming.name(p, &known));
    let ids: Vec<TaskId> = r.tasks.iter().filter_map(|t| t.task_id).collect();
    let tools = store.worker_tools(since, &ids).await?;
    for t in &mut r.tasks {
        if let Some(id) = t.task_id {
            let turns = d.steps.iter().filter(|s| s.who == "worker" && s.task_id == Some(id)).count() as u64;
            t.why = Some(why(turns, tools.iter().filter(|w| w.task_id == id)));
        }
    }
    Ok(r)
}

/// The name a step goes under when nothing says what it was for.
const NO_PROJECT: &str = "(no project)";

/// Adds `share` of a step to a `Spend`.
#[derive(Default, Clone, Copy)]
struct Part {
    tokens: f64,
    cost: f64,
    steps: f64,
    agent_ms: f64,
    user_ms: f64,
    waited_ms: f64,
    s1_tokens: f64,
    s1_cost: f64,
}

impl Part {
    fn scaled(self, k: f64) -> Part {
        Part {
            tokens: self.tokens * k,
            cost: self.cost * k,
            steps: self.steps * k,
            agent_ms: self.agent_ms * k,
            user_ms: self.user_ms * k,
            waited_ms: self.waited_ms * k,
            s1_tokens: self.s1_tokens * k,
            s1_cost: self.s1_cost * k,
        }
    }

    fn add(&mut self, o: Part) {
        self.tokens += o.tokens;
        self.cost += o.cost;
        self.steps += o.steps;
        self.agent_ms += o.agent_ms;
        self.user_ms += o.user_ms;
        self.waited_ms += o.waited_ms;
        self.s1_tokens += o.s1_tokens;
        self.s1_cost += o.s1_cost;
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "rounded, never negative")]
    fn spend(self) -> Spend {
        let n = |v: f64| v.round().max(0.0) as u64;
        Spend {
            tokens: n(self.tokens),
            cost_usd: self.cost,
            steps: n(self.steps),
            agent_ms: n(self.agent_ms),
            user_ms: n(self.user_ms),
            waited_ms: n(self.waited_ms),
            system1_tokens: n(self.s1_tokens),
            system1_cost_usd: self.s1_cost,
        }
    }
}

/// What something was for: its tasks (each with its share), the cards behind it, and, when it
/// has no task, a project to put it under.
struct Owners {
    tasks: Vec<TaskId>,
    cards: Vec<CardId>,
    project: Option<String>,
}

#[expect(clippy::cast_precision_loss, reason = "token counts and ms, added up for a report")]
fn add_up(d: &SpendData, since: Time, now: Time, top: usize, name: &dyn Fn(&str) -> String) -> SpendReport {
    let tasks: HashMap<TaskId, &pico_store::SpendTask> = d.tasks.iter().map(|t| (t.id, t)).collect();
    let cards: HashMap<CardId, &pico_store::SpendCard> = d.cards.iter().map(|c| (c.id, c)).collect();
    let mut started: HashMap<SignalId, Vec<TaskId>> = HashMap::new();
    for t in &d.tasks {
        if let Some(s) = t.signal_id {
            started.entry(s).or_default().push(t.id);
        }
    }
    let mut task_cards: HashMap<TaskId, Vec<CardId>> = HashMap::new();
    let mut signal_cards: HashMap<SignalId, Vec<CardId>> = HashMap::new();
    for c in &d.cards {
        if let Some(t) = c.task_id {
            task_cards.entry(t).or_default().push(c.id);
        }
        if let Some(s) = c.signal_id {
            signal_cards.entry(s).or_default().push(c.id);
        }
    }
    let decisions: HashMap<_, _> = d.decisions.iter().map(|x| (x.id, x)).collect();

    let owners = |task: Option<TaskId>, signal: Option<SignalId>| -> Owners {
        let ts: Vec<TaskId> = match (task, signal) {
            (Some(t), _) => vec![t],
            (None, Some(s)) => started.get(&s).cloned().unwrap_or_default(),
            (None, None) => vec![],
        };
        let mut cs: Vec<CardId> = ts.iter().flat_map(|t| task_cards.get(t).into_iter().flatten().copied()).collect();
        cs.extend(signal.and_then(|s| signal_cards.get(&s)).into_iter().flatten().copied());
        cs.sort_unstable();
        cs.dedup();
        let project = if ts.is_empty() {
            cs.iter().find_map(|c| cards.get(c).and_then(|c| c.project.as_deref().map(name)))
        } else {
            None
        };
        Owners { tasks: ts, cards: cs, project }
    };
    let project_of =
        |t: &TaskId| tasks.get(t).and_then(|t| project_name(&t.repo)).map_or_else(|| NO_PROJECT.into(), |p| name(&p));

    let mut total = Part::default();
    let mut by_project: BTreeMap<String, Part> = BTreeMap::new();
    let mut by_task: HashMap<TaskId, Part> = HashMap::new();
    let mut by_card: HashMap<CardId, Part> = HashMap::new();
    let mut by_ref: HashMap<String, (WorkRef, Part)> = HashMap::new();
    let mut unowned: HashMap<String, (String, Part)> = HashMap::new();
    let signals: HashMap<SignalId, &SpendSignal> = d.signals.iter().map(|s| (s.id, s)).collect();

    let mut charge = |o: &Owners, p: Part, direct_card: Option<CardId>, source: (String, String)| {
        total.add(p);
        if o.tasks.is_empty() {
            if o.project.is_none() {
                unowned.entry(source.0).or_insert_with(|| (source.1, Part::default())).1.add(p);
            }
            by_project.entry(o.project.clone().unwrap_or_else(|| NO_PROJECT.into())).or_default().add(p);
        } else {
            let share = p.scaled(1.0 / o.tasks.len() as f64);
            for t in &o.tasks {
                let project = project_of(t);
                if project == NO_PROJECT {
                    // Work in a whole code folder (`~/Developer`) or your home folder: by folder.
                    let repo = tasks.get(t).map(|t| t.repo.as_str()).unwrap_or_default();
                    let home = std::env::home_dir().map(|h| h.display().to_string()).unwrap_or_default();
                    let at = match repo.strip_prefix(home.trim_end_matches('/')) {
                        Some(rest) if !home.is_empty() => format!("~{rest}"),
                        _ => repo.to_string(),
                    };
                    let title = format!("Work in {}", if at.is_empty() { "no folder" } else { &at });
                    unowned.entry(format!("folder:{at}")).or_insert_with(|| (title, Part::default())).1.add(share);
                }
                by_project.entry(project).or_default().add(share);
                by_task.entry(*t).or_default().add(share);
            }
        }
        // A card or a PR counts the whole step: they overlap, unlike projects and tasks.
        let shown: Vec<CardId> = match direct_card {
            Some(c) => vec![c],
            None => o.cards.clone(),
        };
        let mut refs_seen = HashSet::new();
        for c in &shown {
            by_card.entry(*c).or_default().add(p);
            for r in cards.get(c).map(|c| c.refs.as_slice()).unwrap_or_default() {
                let key = ref_key(r);
                if refs_seen.insert(key.clone()) {
                    by_ref.entry(key).or_insert_with(|| (r.clone(), Part::default())).1.add(p);
                }
            }
        }
    };

    for s in &d.steps {
        let o = owners(s.task_id, s.signal_id);
        let tokens = s.tokens as f64;
        let part = Part {
            tokens,
            cost: s.cost_usd,
            steps: 1.0,
            agent_ms: s.duration_ms as f64,
            s1_tokens: if s.system1 { tokens } else { 0.0 },
            s1_cost: if s.system1 { s.cost_usd } else { 0.0 },
            ..Part::default()
        };
        charge(&o, part, None, source(&s.step, s.signal_id.and_then(|x| signals.get(&x).copied())));
    }
    for a in &d.attention {
        let card = a.card_id.and_then(|c| cards.get(&c));
        let task = a
            .task_id
            .or(card.and_then(|c| c.task_id))
            .or(a.decision_id.and_then(|x| decisions.get(&x)).and_then(|x| x.task_id));
        let signal = a.signal_id.or(card.and_then(|c| c.signal_id));
        let mut o = owners(task, signal);
        if o.tasks.is_empty() && o.project.is_none() {
            o.project = card.and_then(|c| c.project.as_deref().map(name));
        }
        let part = Part { user_ms: a.ms as f64, ..Part::default() };
        let you = ("you".to_string(), "Your time on cards with no project".to_string());
        charge(&o, part, a.card_id.filter(|c| cards.contains_key(c)), you);
    }
    for x in &d.decisions {
        let end = x.answered_at.unwrap_or(now);
        let start = x.created_at.max(since);
        if end <= start {
            continue;
        }
        let ms = (end - start).num_milliseconds() as f64;
        let o = owners(x.task_id, None);
        let waiting = ("decisions".to_string(), "Decisions with no project".to_string());
        charge(&o, Part { waited_ms: ms, ..Part::default() }, None, waiting);
    }

    let rank = |mut items: Vec<SpendItem>| {
        items.sort_by(|a, b| {
            b.spend
                .cost_usd
                .total_cmp(&a.spend.cost_usd)
                .then(b.spend.tokens.cmp(&a.spend.tokens))
                .then((b.spend.user_ms + b.spend.waited_ms).cmp(&(a.spend.user_ms + a.spend.waited_ms)))
        });
        items.truncate(top);
        items
    };
    let projects = by_project
        .into_iter()
        .map(|(name, p)| SpendItem {
            kind: SpendKind::Project,
            id: name.clone(),
            title: name,
            url: None,
            task_id: None,
            card_id: None,
            spend: p.spend(),
            why: None,
        })
        .collect();
    let task_items = by_task
        .into_iter()
        .map(|(id, p)| SpendItem {
            kind: SpendKind::Task,
            id: id.to_string(),
            title: tasks.get(&id).map(|t| t.title.clone()).unwrap_or_default(),
            url: None,
            task_id: Some(id),
            card_id: None,
            spend: p.spend(),
            why: None,
        })
        .collect();
    let card_items = by_card
        .into_iter()
        .map(|(id, p)| {
            let c = cards.get(&id);
            SpendItem {
                kind: SpendKind::Card,
                id: id.to_string(),
                title: c.map(|c| c.title.clone()).unwrap_or_default(),
                url: None,
                task_id: c.and_then(|c| c.task_id),
                card_id: Some(id),
                spend: p.spend(),
                why: None,
            }
        })
        .collect();
    let ref_items = by_ref
        .into_iter()
        .map(|(key, (r, p))| SpendItem {
            kind: if r.kind == RefKind::Pr { SpendKind::Pr } else { SpendKind::Issue },
            id: key,
            title: r.id,
            url: r.url,
            task_id: None,
            card_id: None,
            spend: p.spend(),
            why: None,
        })
        .collect();
    let unowned_items = unowned
        .into_iter()
        .map(|(id, (title, p))| SpendItem {
            kind: SpendKind::Source,
            id,
            title,
            url: None,
            task_id: None,
            card_id: None,
            spend: p.spend(),
            why: None,
        })
        .collect();
    SpendReport {
        since,
        total: total.spend(),
        projects: rank(projects),
        refs: rank(ref_items),
        tasks: rank(task_items),
        cards: rank(card_items),
        unowned: rank(unowned_items),
    }
}

/// What started a step that has no project, by its step's name (see `prompt::Context::name`)
/// and its signal: `("slack:#eng", "Slack #eng")`.
fn source(step: &str, signal: Option<&SpendSignal>) -> (String, String) {
    let (id, title) = match step {
        "slack" => match signal.and_then(|s| s.place.as_deref()) {
            Some(place) => return (format!("slack:{place}"), format!("Slack {place}")),
            None => ("slack", "Slack"),
        },
        "message" => ("message", "Your messages"),
        "answer" => ("answer", "Your answers to decisions"),
        "recommend" => ("recommend", "Recommending answers to decisions"),
        "scheduled" => ("scheduled", "Scheduled checks"),
        "noticed" => ("noticed", "Noticed outside (PRs, issues)"),
        "renewed" => ("renewed", "Sign-ins renewed"),
        "quick" => ("quick", "Quick answers"),
        "discuss" => ("discuss", "Questions about decisions"),
        "turn" => ("turn", "Workers whose task is gone"),
        other => return (other.to_string(), other.to_string()),
    };
    (id.to_string(), title.to_string())
}

/// Why a task cost what it did: its `turns` and what its workers did (`tools`, in order).
pub fn why<'a>(turns: u64, tools: impl IntoIterator<Item = &'a WorkerTool>) -> SpendWhy {
    let mut w = SpendWhy { turns, ..SpendWhy::default() };
    let mut read: HashSet<&str> = HashSet::new();
    let mut ran: HashSet<&str> = HashSet::new();
    for t in tools {
        let Some(name) = t.name.as_deref() else {
            w.errors += u64::from(t.failed);
            continue;
        };
        w.tool_calls += 1;
        let target = t.target.as_deref().map(str::trim).unwrap_or_default();
        match name {
            "Agent" | "Task" | "spawn_agent" => w.subagents += 1,
            "Grep" | "Glob" | "LS" => w.searches += 1,
            "WebSearch" | "WebFetch" | "web_search" | "web_fetch" => w.web += 1,
            "Read" | "NotebookRead" | "read_file" => {
                w.reads += 1;
                if !target.is_empty() && !read.insert(target) {
                    w.rereads += 1;
                }
            }
            "Edit" | "MultiEdit" | "Write" | "NotebookEdit" | "apply_patch" => w.edits += 1,
            "Bash" | "shell" | "exec_command" => {
                let first = target.split_whitespace().next().unwrap_or_default();
                if matches!(first, "rg" | "grep" | "find" | "fd" | "ag") {
                    w.searches += 1;
                }
                if !target.is_empty() && !ran.insert(target) {
                    w.reruns += 1;
                }
            }
            _ => {}
        }
    }
    let mut signs = vec![];
    if w.subagents > 0 {
        signs.push(format!("started {} {}", w.subagents, if w.subagents == 1 { "subagent" } else { "subagents" }));
    }
    if w.searches + w.web >= 40 || w.web >= 10 {
        signs.push(format!("looked widely: {} searches, {} on the web", w.searches, w.web));
    }
    if w.rereads >= 10 {
        signs.push(format!("read files it had already read {} times", w.rereads));
    }
    if w.reruns >= 5 {
        signs.push(format!("ran the same commands again {} times", w.reruns));
    }
    if w.errors >= 10 {
        signs.push(format!("{} tool calls failed", w.errors));
    }
    if w.turns >= 6 {
        signs.push(format!("sent back {} times", w.turns - 1));
    }
    if w.tool_calls >= 300 {
        signs.push(format!("{} tool calls", w.tool_calls));
    }
    w.signs = signs;
    w
}

/// `picolayer/pico#518`, `ENG-123`: one PR or issue, however a card wrote it.
fn ref_key(r: &WorkRef) -> String {
    match (r.provider, &r.repo) {
        (RefProvider::Github, Some(repo)) => format!("{repo}#{}", r.id.trim_start_matches('#')),
        _ => r.id.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;
    use pico_protocol::{Attention, AttentionKind, DecisionId};
    use pico_store::{SpendCard, SpendDecision, SpendTask, SpentStep};

    fn at(min: i64) -> Time {
        chrono::Utc.with_ymd_and_hms(2026, 12, 8, 9, 0, 0).unwrap() + chrono::TimeDelta::minutes(min)
    }

    fn step(task: Option<i64>, signal: Option<i64>, tokens: u64, cost: f64, system1: bool) -> SpentStep {
        SpentStep {
            at: at(0),
            who: if task.is_some() { "worker" } else { "lead" }.into(),
            task_id: task.map(TaskId),
            signal_id: signal.map(SignalId),
            step: "turn".into(),
            tokens,
            cost_usd: cost,
            duration_ms: 60_000,
            system1,
        }
    }

    fn task(id: i64, repo: &str, signal: Option<i64>) -> SpendTask {
        SpendTask { id: TaskId(id), title: format!("task {id}"), repo: repo.into(), signal_id: signal.map(SignalId) }
    }

    fn pr(n: u32) -> WorkRef {
        WorkRef {
            kind: RefKind::Pr,
            provider: RefProvider::Github,
            id: format!("#{n}"),
            repo: Some("picolayer/pico".into()),
            url: Some(format!("https://github.com/picolayer/pico/pull/{n}")),
            state: None,
        }
    }

    #[test]
    fn only_steps_that_pick_or_sort_are_system_1() {
        assert!(system1([]), "nothing to do");
        assert!(system1([tools::DISMISS_CARD, tools::MERGE_CARDS]));
        assert!(system1([tools::RECOMMEND]));
        assert!(!system1([tools::DISMISS_CARD, tools::REPLY]), "a reply is written");
        assert!(!system1([tools::START_WORKER]));
        assert!(!system1([tools::SHOW_CARD]));
    }

    #[test]
    fn steps_go_to_their_task_project_card_and_pr() {
        let d = SpendData {
            steps: vec![
                // Planning the message (signal 1), which started tasks 1 and 2.
                step(None, Some(1), 1000, 1.0, false),
                step(Some(1), Some(1), 4000, 4.0, false),
                step(Some(2), Some(1), 2000, 2.0, false),
                // A Slack message nobody needed to see: dismissed.
                SpentStep { step: "slack".into(), ..step(None, Some(2), 300, 0.3, true) },
            ],
            attention: vec![Attention {
                kind: AttentionKind::Read,
                ms: 90_000,
                card_id: Some(CardId(10)),
                task_id: None,
                signal_id: None,
                decision_id: None,
                device: Some("mac".into()),
            }],
            // Task 1 ran in the project's old name, merged into pico since.
            tasks: vec![
                task(1, "/Users/me/Developer/monism", Some(1)),
                task(2, "/Users/me/Developer/lenstica", Some(1)),
            ],
            cards: vec![SpendCard {
                id: CardId(10),
                title: "PR ready".into(),
                task_id: Some(TaskId(1)),
                signal_id: None,
                project: Some("pico".into()),
                refs: vec![pr(518)],
            }],
            decisions: vec![SpendDecision {
                id: DecisionId(5),
                task_id: Some(TaskId(2)),
                created_at: at(10),
                answered_at: Some(at(40)),
            }],
            signals: vec![SpendSignal { id: SignalId(2), kind: "slack_message".into(), place: Some("#random".into()) }],
        };
        let r = add_up(&d, at(-60), at(120), 10, &|p| if p == "monism" { "pico".into() } else { p.to_string() });
        assert_eq!(r.total.tokens, 7300);
        assert_eq!(r.total.steps, 4);
        assert_eq!(r.total.system1_tokens, 300);
        assert_eq!(r.total.user_ms, 90_000);
        assert_eq!(r.total.waited_ms, 30 * 60_000);
        assert_eq!(r.total.agent_ms, 4 * 60_000);

        let p = |name: &str| r.projects.iter().find(|i| i.id == name).unwrap().spend;
        // pico: its task's 4000, half the planning (500); its card's 90 s of your reading.
        assert_eq!(p("pico").tokens, 4500);
        assert_eq!(p("pico").user_ms, 90_000);
        assert_eq!(p("lenstica").tokens, 2500);
        assert_eq!(p("lenstica").waited_ms, 30 * 60_000);
        assert_eq!(p(NO_PROJECT).system1_tokens, 300);
        let sum: u64 = r.projects.iter().map(|i| i.spend.tokens).sum();
        assert_eq!(sum, r.total.tokens, "projects add up to the total");
        assert_eq!(r.projects[0].id, "pico", "the costliest first");

        let card = r.cards.iter().find(|i| i.card_id == Some(CardId(10))).unwrap();
        assert_eq!(card.spend.tokens, 5000, "its task's turns, and all of the planning that started it");
        assert_eq!(card.spend.user_ms, 90_000);
        let pr = &r.refs[0];
        assert_eq!((pr.kind, pr.id.as_str()), (SpendKind::Pr, "picolayer/pico#518"));
        assert_eq!(pr.spend.tokens, 5000);
        assert_eq!(r.tasks.iter().find(|i| i.task_id == Some(TaskId(1))).unwrap().spend.tokens, 4500);

        // What had no project, by what started it.
        let u = r.unowned.iter().find(|u| u.id == "slack:#random").unwrap();
        assert_eq!((u.kind, u.id.as_str(), u.title.as_str()), (SpendKind::Source, "slack:#random", "Slack #random"));
        assert_eq!((u.spend.tokens, u.spend.system1_tokens), (300, 300));
        let sum: u64 = r.unowned.iter().map(|i| i.spend.tokens).sum();
        assert_eq!(sum, p(NO_PROJECT).tokens, "what had no project, all of it");
    }

    #[test]
    fn work_in_a_whole_code_folder_has_no_project_and_says_where_it_ran() {
        let d = SpendData {
            steps: vec![step(Some(1), None, 9000, 9.0, false)],
            tasks: vec![task(1, "/Users/me/Developer", None)],
            ..SpendData::default()
        };
        let r = add_up(&d, at(-60), at(0), 10, &|p| p.to_string());
        assert_eq!(r.projects[0].id, NO_PROJECT);
        let u = &r.unowned[0];
        assert!(u.title.starts_with("Work in ") && u.title.ends_with("/Users/me/Developer"), "{}", u.title);
        assert_eq!(u.spend.tokens, 9000);
    }

    #[test]
    fn why_a_task_cost_what_it_did() {
        let call = |name: &str, target: &str| WorkerTool {
            task_id: TaskId(1),
            name: Some(name.into()),
            target: Some(target.into()),
            failed: false,
        };
        let mut tools = vec![call("Agent", "look around"), call("Agent", "look elsewhere")];
        for i in 0..12 {
            tools.push(call("Read", "src/lib.rs"));
            tools.push(call("Read", &format!("src/{i}.rs")));
            tools.push(call("Bash", "cargo test"));
        }
        tools.push(call("Bash", "rg spend"));
        tools.push(call("WebFetch", "https://example.com"));
        tools.push(WorkerTool { task_id: TaskId(1), name: None, target: None, failed: true });
        let w = why(7, &tools);
        assert_eq!((w.subagents, w.reads, w.rereads, w.reruns, w.searches, w.web, w.errors), (2, 24, 11, 11, 1, 1, 1));
        assert_eq!(w.tool_calls, 40);
        assert_eq!(
            w.signs,
            [
                "started 2 subagents",
                "read files it had already read 11 times",
                "ran the same commands again 11 times",
                "sent back 6 times"
            ]
        );
        assert!(why(1, &[]).signs.is_empty(), "nothing unusual");
    }

    #[test]
    fn waiting_counts_from_the_start_of_the_period_until_now_when_unanswered() {
        let d = SpendData {
            decisions: vec![SpendDecision {
                id: DecisionId(1),
                task_id: None,
                created_at: at(-120),
                answered_at: None,
            }],
            ..SpendData::default()
        };
        let r = add_up(&d, at(-60), at(0), 10, &|p| p.to_string());
        assert_eq!(r.total.waited_ms, 60 * 60_000);
    }
}
