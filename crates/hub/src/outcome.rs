//! The card a run leaves for you, made by code from its report (docs/model.md → You): work done,
//! with its proof and what could come next; a question, each option laid out; work that can't go
//! on, and what could be done about it. And the one a run going puts up when it wants to do
//! something only you can allow.

use crate::agents::Refusal;
use crate::events::{Asks, Does, RunEnd, Used, Wanted};
use crate::permission::Question;
use crate::report::{Choice, Reads, Report, Status};
use crate::words::{line, lines};
use crate::work::Job;
use crate::worktree::{Progress, Worktree};
use pico_protocol::check::{MAX_NAME, MAX_SHORT, MAX_SUMMARY, MAX_TITLE};
use pico_protocol::{
    Block, CardContent, CardKind, CardOption, Fact, Key, MAX_FACTS, MAX_OPTIONS, MAX_TEXT, Priority, Tone,
};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A run that's over, with what's known of it besides how it ended.
#[derive(Clone, Debug)]
pub struct Ended {
    pub end: RunEnd,
    /// Its last words, when they're worth reading: findings, an explanation.
    pub writeup: Option<String>,
    /// How far the work in its worktree has come.
    pub progress: Option<Progress>,
    /// What it used, as far as its agent said.
    pub used: Vec<Used>,
    /// Why its agent could do no more, when it was that.
    pub refused: Option<Refusal>,
}

impl From<RunEnd> for Ended {
    fn from(end: RunEnd) -> Ended {
        Ended { end, writeup: None, progress: None, used: vec![], refused: None }
    }
}

/// The options of a card as it's put together: what each says, and does.
#[derive(Default)]
struct Options {
    shown: Vec<CardOption>,
    does: BTreeMap<String, Does>,
}

impl Options {
    /// Add an option, unless it says nothing or there's no key left for it.
    fn add(&mut self, id: impl Into<String>, label: &str, detail: Option<&str>, does: Does) {
        let Some(label) = line(label, MAX_NAME) else { return };
        if self.shown.len() < MAX_OPTIONS {
            let id = id.into();
            let detail = detail.and_then(|d| lines(d, MAX_SHORT)).map(Into::into);
            self.does.insert(id.clone(), does);
            self.shown.push(CardOption { id, label: label.into(), detail });
        }
    }
}

/// The card for `job` now that a run on it ended, or none (stopped, or going on by itself).
pub fn card(job: &Job, ended: &Ended) -> Option<(CardContent, Asks)> {
    let mut options = Options::default();
    let mut blocks = vec![];
    let (kind, title, summary, suggested, why);
    match &ended.end {
        RunEnd::Stopped | RunEnd::Paused => return None,
        RunEnd::Reported { report } => match report.status {
            Status::Done => {
                (kind, title, summary) = (CardKind::Note, job.task.title.to_string(), Some(report.summary.clone()));
                (suggested, why) = (None, None);
                blocks.extend(ended.writeup.as_deref().and_then(paragraph));
                next_steps(&mut options, report);
            }
            Status::NeedsDecision => {
                kind = CardKind::Choice;
                title = report.question.clone().unwrap_or_else(|| report.summary.clone());
                summary = report.question.is_some().then(|| report.summary.clone());
                blocks.extend(report.context.as_deref().and_then(paragraph));
                choices(&mut options, report, &title);
                // Suggested only with a reason: the first is otherwise only the first.
                suggested = report.why.as_ref().and(options.shown.first()).map(|o| o.id.clone());
                why = report.why.clone();
                if options.shown.is_empty() {
                    let text = format!("You asked: {title}\nThe user leaves it to you: use your best judgment.");
                    options.add("carry_on", "Use your best judgment", None, Does::Tell { text: text.into() });
                }
                options.add("stop", "Stop this work", None, Does::Stop);
            }
            Status::Blocked | Status::InProgress => {
                (kind, title, summary) = (CardKind::Choice, job.task.title.to_string(), Some(report.summary.clone()));
                (suggested, why) = (None, None);
                blocks.extend(report.blocker.as_deref().and_then(paragraph));
                blocks.extend(ended.writeup.as_deref().and_then(paragraph));
                next_steps(&mut options, report);
                try_again(&mut options);
            }
        },
        RunEnd::Failed { why: problem } => {
            (kind, title, summary) = (CardKind::Choice, job.task.title.to_string(), Some("It went wrong".to_string()));
            (suggested, why) = (Some("again".to_string()), None);
            blocks.extend(paragraph(&problem.message));
            try_again(&mut options);
        }
        RunEnd::CutOff => {
            (kind, title) = (CardKind::Choice, job.task.title.to_string());
            summary = Some("It was cut off three times before it could finish".to_string());
            (suggested, why) = (None, None);
            try_again(&mut options);
        }
    }
    if let RunEnd::Reported { report } = &ended.end {
        blocks.extend(facts(report, job.worktree.as_ref().zip(ended.progress)));
        blocks.extend(links(report));
    }
    let card = CardContent {
        kind,
        priority: if kind == CardKind::Choice { Priority::P1 } else { Priority::P2 },
        title: line(&title, MAX_TITLE).unwrap_or_else(|| job.task.title.to_string()).into(),
        summary: summary.and_then(|s| line(&s, MAX_SUMMARY)).map(Into::into),
        blocks,
        options: options.shown,
        suggested,
        why: why.and_then(|w| line(&w, MAX_SHORT)).map(Into::into),
        about: job.project.iter().cloned().collect(),
        from: vec![Key::Message(job.request)],
    };
    Some((card, Asks { task: job.task.seq, permission: None, options: options.does }))
}

/// The card of a run that wants your permission: exactly what it would do, and a yes, a yes for
/// all of its kind, or a no. Return allows it, unless it shows signs of harm.
pub fn permission(job: &Job, run: u64, ask: &str, question: &Question) -> (CardContent, Asks) {
    let mut options = Options::default();
    options.add("allow", "Allow", None, Does::Allow);
    if let Some(kind) = &question.kind {
        options.add("allow_kind", &format!("Allow any {kind} for this work"), None, Does::AllowKind);
    }
    options.add("deny", "Don't allow", None, Does::Deny);
    let mut blocks: Vec<Block> = paragraph(&question.detail).into_iter().collect();
    if !question.harm.is_empty() {
        let value = question.harm.join(", ").into();
        blocks.push(Block::Facts { facts: vec![Fact { label: "It could".into(), value, tone: Tone::Bad }] });
    }
    let card = CardContent {
        kind: CardKind::Choice,
        priority: Priority::P1,
        title: line(&question.title, MAX_TITLE).unwrap_or_else(|| "Use a tool".into()).into(),
        summary: Some(Arc::clone(&job.task.title)),
        blocks,
        suggested: question.harm.is_empty().then(|| "allow".into()),
        options: options.shown,
        why: None,
        about: job.project.iter().cloned().collect(),
        from: vec![Key::Message(job.request)],
    };
    let wanted = Wanted { run, ask: ask.into(), kind: question.kind.clone() };
    (card, Asks { task: job.task.seq, permission: Some(wanted), options: options.does })
}

fn paragraph(text: &str) -> Option<Block> {
    // Well under the limit in bytes, whatever the characters.
    lines(text, MAX_TEXT / 4).map(|t| Block::Text { text: t.as_str().into() })
}

fn try_again(options: &mut Options) {
    let text = "The user asked to try again. Look at what's there first, and don't repeat what's done.";
    options.add("again", "Try again", None, Does::Tell { text: text.into() });
    options.add("stop", "Stop this work", None, Does::Stop);
}

fn next_steps(options: &mut Options, report: &Report) {
    for (i, n) in report.next.iter().enumerate().take(3) {
        let text = format!("The user asked for this next: {}\n\n{}", n.label, n.instructions);
        options.add(format!("next{}", i + 1), &n.label, Some(&n.result), Does::Tell { text: text.into() });
    }
}

fn choices(options: &mut Options, report: &Report, question: &str) {
    for (i, c) in report.options.iter().enumerate().take(MAX_OPTIONS - 1) {
        let text = format!("You asked: {question}\nThe user chose: {}\n({})", c.label, c.does);
        options.add(format!("choice{}", i + 1), &c.label, Some(&laid_out(c)), Does::Tell { text: text.into() });
    }
}

/// What an option does, then what speaks for and against it, a line each.
fn laid_out(c: &Choice) -> String {
    let mut out = vec![c.does.clone()];
    out.extend((!c.pros.is_empty()).then(|| format!("+ {}", c.pros.join(", "))));
    out.extend((!c.cons.is_empty()).then(|| format!("− {}", c.cons.join(", "))));
    out.extend(c.one_way.then(|| "Can't be undone".into()));
    out.join("\n")
}

/// What was found, what was checked, the proof and where the work is, a few to a block.
fn facts(report: &Report, at: Option<(&Worktree, Progress)>) -> Vec<Block> {
    let fact = |label: &str, value: &str, tone| {
        Some(Fact { label: line(label, MAX_NAME)?.into(), value: lines(value, MAX_SHORT)?.into(), tone })
    };
    let mut all: Vec<Fact> = vec![];
    all.extend(report.facts.iter().filter_map(|f| {
        let tone = match f.reads {
            Reads::Plain => Tone::Plain,
            Reads::Ok => Tone::Ok,
            Reads::Bad => Tone::Bad,
        };
        fact(&f.label, &f.value, tone)
    }));
    let tone = |ok: bool| if ok { Tone::Ok } else { Tone::Bad };
    all.extend(report.checks.iter().filter_map(|c| fact(&c.name, &c.result, tone(c.passed))));
    if report.status == Status::Done {
        match &report.proof {
            Some(p) => all.extend(fact("Proof", p, Tone::Plain)),
            None if report.checks.is_empty() => all.extend(fact("Proof", "none given", Tone::Bad)),
            None => {}
        }
    }
    if let Some((w, p)) = at.filter(|(_, p)| *p != Progress::default()) {
        let commits = if p.commits == 1 { "1 commit".into() } else { format!("{} commits", p.commits) };
        let loose = if p.uncommitted == 0 { String::new() } else { format!(", {} not committed", p.uncommitted) };
        all.extend(fact("Branch", &format!("{} ({commits}{loose})", w.branch), Tone::Plain));
    }
    all.chunks(MAX_FACTS).map(|c| Block::Facts { facts: c.to_vec() }).collect()
}

/// The pull requests and issues it's about, as links.
fn links(report: &Report) -> Option<Block> {
    let urls: Vec<&str> =
        report.refs.iter().map(String::as_str).filter(|u| pico_protocol::check::url("a link", u).is_ok()).collect();
    paragraph(&urls.join("\n"))
}
