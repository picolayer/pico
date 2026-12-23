//! Where usage and time went: what runs and the lead used, how long they worked, how long you read
//! and wrote, and how long work waited for you, for the last month. Kept by the hour as events
//! come, so a report only adds up what's there.
//!
//! Everything goes to a task, to something you said (the lead's own work on it), or to a card no
//! task left. What goes to a task's card is counted for the card too, never twice in the whole.

use crate::events::{Asks, Event, Kind, Used};
use crate::work::Work;
use pico_protocol::{Amount, Attention, CardContent, CardKind, EntityKey, EntityKind, Key, Spending, Spent};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const HOUR: i64 = 60 * 60 * 1000;
/// How far back a report can go, in days.
pub const MAX_DAYS: u32 = 30;
/// Hours kept: the days a report can go back, and the hour it starts in.
const KEPT: i64 = MAX_DAYS as i64 * 24 + 1;
/// The most of each kind a report lists.
const LISTED: usize = 50;

/// What something went to, named by its event's number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum To {
    Task(u64),
    Request(u64),
    Card(u64),
}

#[derive(Default)]
pub struct Spend {
    /// By the hour it was in, since the epoch.
    hours: BTreeMap<i64, HashMap<To, Amount>>,
    /// The cards of the last month, open or not.
    cards: HashMap<u64, OfCard>,
    /// Since when each task waits for you, and how many of its questions are open.
    waiting: HashMap<u64, (i64, usize)>,
    /// The runs going, by their task.
    going: HashMap<u64, Going>,
    /// What the run that just ended used, for the card it leaves.
    left: Option<(u64, Amount)>,
}

/// What a report says of a card, which is long gone from the inbox by then.
struct OfCard {
    title: Arc<str>,
    task: Option<u64>,
    project: Option<EntityKey>,
    /// It asks something its task waits for.
    asks: bool,
    /// Since when it's waited for your answer; none while it has one.
    since: Option<i64>,
    /// When it last came up in anything.
    at: i64,
}

#[derive(Clone, Copy)]
struct Going {
    at: i64,
    /// How long of it was spent waiting for you, in ms.
    waited: i64,
}

impl Spend {
    /// Take in one event (`work` as of it).
    pub fn apply(&mut self, e: &Event, work: &Work) {
        let left = self.left.take();
        match &e.kind {
            Kind::Said { wrote_ms: Some(ms), .. } => {
                self.spread(To::Request(e.seq), e.at - signed(*ms), e.at, |a, ms| a.wrote_ms += ms);
            }
            Kind::LeadRan { request, used, ms, .. } => {
                self.add(To::Request(*request), e.at, amount(used));
                self.spread(To::Request(*request), e.at - signed(*ms), e.at, |a, ms| a.agents_ms += ms);
            }
            Kind::RunStarted { task, .. } => {
                self.going.insert(*task, Going { at: e.at, waited: 0 });
            }
            Kind::RunEnded { run, used, .. } => {
                let Some(task) = work.job_of(*run).map(|j| j.task.seq) else { return };
                let mut left = amount(used);
                self.add(To::Task(task), e.at, left);
                if let Some(g) = self.going.remove(&task) {
                    self.spread(To::Task(task), g.at + g.waited, e.at, |a, ms| a.agents_ms += ms);
                    left.agents_ms = unsigned(e.at - g.at - g.waited);
                }
                self.left = Some((task, left));
            }
            Kind::CardUp { card, asks } => self.card_up(e, card, asks.as_ref(), left),
            Kind::CardAnswered { card, .. } | Kind::CardClosed { card, .. } | Kind::CardExpired { card } => {
                self.answered(*card, e.at);
            }
            Kind::CardUnheld { card } => self.asked(*card, e.at),
            Kind::Attended { on, how, ms } => {
                let spent = |a: &mut Amount, ms| match how {
                    Attention::Read => a.read_ms += ms,
                    Attention::Write => a.wrote_ms += ms,
                };
                let to = match on {
                    Key::Card(card) => To::Card(*card),
                    Key::Task(task) => To::Task(*task),
                    Key::Message(request) => To::Request(*request),
                    Key::Run(_) | Key::Agent(_) | Key::Entity(_) | Key::Settings => return,
                };
                self.spread(to, e.at - signed(*ms), e.at, spent);
                if let To::Card(card) = to
                    && let Some(task) = self.cards.get_mut(&card).and_then(|c| c.task)
                {
                    self.spread(To::Task(task), e.at - signed(*ms), e.at, spent);
                }
            }
            _ => {}
        }
    }

    /// Whether card `card` came up in the last month.
    pub fn knows(&self, card: u64) -> bool {
        self.cards.contains_key(&card)
    }

    fn card_up(&mut self, e: &Event, card: &CardContent, asks: Option<&Asks>, left: Option<(u64, Amount)>) {
        let task = asks.map(|a| a.task);
        let of = OfCard {
            title: Arc::clone(&card.title),
            task,
            project: card.about.iter().find(|k| k.kind() == EntityKind::Project).cloned(),
            asks: task.is_some() && card.kind == CardKind::Choice,
            since: None,
            at: e.at,
        };
        self.cards.insert(e.seq, of);
        if let Some((_, left)) = left.filter(|(from, _)| Some(*from) == task) {
            self.add(To::Card(e.seq), e.at, left);
        }
        self.asked(e.seq, e.at);
    }

    /// Card `card` waits for your answer from `at` on, if it asks something.
    fn asked(&mut self, card: u64, at: i64) {
        let Some(c) = self.cards.get_mut(&card).filter(|c| c.asks) else { return };
        let Some(task) = c.task.filter(|_| c.since.is_none()) else { return };
        (c.since, c.at) = (Some(at), at);
        self.waiting.entry(task).or_insert((at, 0)).1 += 1;
    }

    /// It doesn't any more: answered, or no longer the question.
    fn answered(&mut self, card: u64, at: i64) {
        let Some(c) = self.cards.get_mut(&card) else { return };
        c.at = at;
        let (Some(since), Some(task)) = (c.since.take(), c.task) else { return };
        self.spread(To::Card(card), since, at, |a, ms| a.waited_ms += ms);
        // The task's wait is over with the last of its questions: two at once are waited for once.
        let Some((since, open)) = self.waiting.get_mut(&task) else { return };
        *open -= 1;
        if *open == 0 {
            let since = *since;
            self.waiting.remove(&task);
            self.spread(To::Task(task), since, at, |a, ms| a.waited_ms += ms);
            if let Some(g) = self.going.get_mut(&task) {
                g.waited += at - since.max(g.at);
            }
        }
    }

    fn add(&mut self, to: To, at: i64, amount: Amount) {
        let hour = at.div_euclid(HOUR);
        if self.hours.last_key_value().is_none_or(|(last, _)| *last < hour) {
            self.forget_before(hour - KEPT);
        }
        *self.hours.entry(hour).or_default().entry(to).or_default() += amount;
    }

    /// Add the time from `from` to `to_time` to each hour it was in, by `field`.
    fn spread(&mut self, to: To, from: i64, until: i64, field: impl Fn(&mut Amount, u64)) {
        for (at, ms) in by_hour(from.max(until - KEPT * HOUR), until) {
            let mut a = Amount::default();
            field(&mut a, ms);
            self.add(to, at, a);
        }
    }

    fn forget_before(&mut self, hour: i64) {
        self.hours = self.hours.split_off(&hour);
        self.cards.retain(|_, c| c.since.is_some() || c.at.div_euclid(HOUR) >= hour);
    }

    /// Where it went over the `days` before `now`, what's still going and waiting included.
    /// `name_of` a project.
    pub fn report(
        &self,
        days: u32,
        now: i64,
        work: &Work,
        name_of: impl Fn(&EntityKey) -> Option<Arc<str>>,
    ) -> Spending {
        let since = now - i64::from(days.clamp(1, MAX_DAYS)) * 24 * HOUR;
        let mut to: HashMap<To, Amount> = HashMap::new();
        for (what, amount) in self.hours.range(since.div_euclid(HOUR)..).flat_map(|(_, h)| h) {
            *to.entry(*what).or_default() += *amount;
        }
        let lasted = |from: i64| unsigned(now - from.max(since));
        for (task, g) in &self.going {
            let waits = self.waiting.get(task).map_or(0, |(from, _)| now - from.max(&g.at));
            to.entry(To::Task(*task)).or_default().agents_ms += lasted(g.at + g.waited).saturating_sub(unsigned(waits));
        }
        for (task, (from, _)) in &self.waiting {
            to.entry(To::Task(*task)).or_default().waited_ms += lasted(*from);
        }
        for (card, from) in self.cards.iter().filter_map(|(card, c)| Some((card, c.since?))) {
            to.entry(To::Card(*card)).or_default().waited_ms += lasted(from);
        }

        // What the lead did with something you said is shared by the work it started for it.
        let mut started: HashMap<u64, Vec<u64>> = HashMap::new();
        for job in work.newest().filter(|j| to.contains_key(&To::Request(j.request))) {
            started.entry(job.request).or_default().push(job.task.seq);
        }
        // The whole, in parts that don't overlap: whose each is, a task's and a project's.
        let mut parts: Vec<(Option<u64>, Option<&EntityKey>, Amount)> = vec![];
        let mut cards = vec![];
        let project_of = |task: u64| work.job(task).and_then(|j| j.project.as_ref());
        for (what, amount) in &to {
            match *what {
                To::Task(task) => parts.push((Some(task), project_of(task), *amount)),
                To::Request(request) => match started.get(&request) {
                    Some(tasks) => {
                        let shares = tasks.iter().zip(shares(*amount, tasks.len() as u64));
                        parts.extend(shares.map(|(task, share)| (Some(*task), project_of(*task), share)));
                    }
                    None => parts.push((None, None, *amount)),
                },
                To::Card(card) => {
                    let of = self.cards.get(&card);
                    if of.is_none_or(|c| c.task.is_none()) {
                        parts.push((None, of.and_then(|c| c.project.as_ref()), *amount));
                    }
                    let name = of.map(|c| Arc::clone(&c.title));
                    cards.push(Spent { key: Some(Key::Card(card)), name, amount: *amount });
                }
            }
        }
        let mut all = Amount::default();
        let mut projects: HashMap<Option<&EntityKey>, Amount> = HashMap::new();
        let mut tasks: HashMap<Option<u64>, Amount> = HashMap::new();
        for (task, project, amount) in parts {
            all += amount;
            *tasks.entry(task).or_default() += amount;
            *projects.entry(project).or_default() += amount;
        }
        let title = |task: u64| work.job(task).map(|j| Arc::clone(&j.task.title));
        let tasks = tasks.into_iter().map(|(task, amount)| Spent {
            key: task.map(Key::Task),
            name: task.and_then(title),
            amount,
        });
        let projects = projects.into_iter().map(|(project, amount)| Spent {
            key: project.cloned().map(Key::Entity),
            name: project.and_then(&name_of),
            amount,
        });
        Spending { since, all, projects: most(projects.collect()), tasks: most(tasks.collect()), cards: most(cards) }
    }
}

/// `spent` with the most first: what cost most, then what used most, then what took most of your
/// time.
fn most(mut spent: Vec<Spent>) -> Vec<Spent> {
    spent.retain(|s| s.amount != Amount::default());
    spent.sort_by_cached_key(|s| {
        let a = &s.amount;
        let yours = a.read_ms + a.wrote_ms + a.waited_ms;
        std::cmp::Reverse((a.cost, a.tokens(), yours, a.agents_ms, s.key.as_ref().map(ToString::to_string)))
    });
    spent.truncate(LISTED);
    spent
}

/// `amount` in `n` parts as even as can be, which add up to it.
fn shares(amount: Amount, n: u64) -> impl Iterator<Item = Amount> {
    (0..n).map(move |i| {
        let of = |whole: u64| whole / n + u64::from(i < whole % n);
        Amount {
            input: of(amount.input),
            output: of(amount.output),
            cached: of(amount.cached),
            cost: of(amount.cost),
            uncosted: amount.uncosted,
            agents_ms: of(amount.agents_ms),
            read_ms: of(amount.read_ms),
            wrote_ms: of(amount.wrote_ms),
            waited_ms: of(amount.waited_ms),
        }
    })
}

fn amount(used: &[Used]) -> Amount {
    let mut a = Amount::default();
    for u in used {
        a.input += u.input + u.cache_write;
        a.output += u.output;
        a.cached += u.cache_read;
        a.cost += u.cost.unwrap_or(0);
        a.uncosted |= u.cost.is_none();
    }
    a
}

/// The time from `from` to `until`, cut where the hour turns: when each part is, and how long.
fn by_hour(from: i64, until: i64) -> impl Iterator<Item = (i64, u64)> {
    let mut at = from;
    std::iter::from_fn(move || {
        if at >= until {
            return None;
        }
        let part = at;
        at = ((at.div_euclid(HOUR) + 1) * HOUR).min(until);
        Some((part, unsigned(at - part)))
    })
}

fn signed(ms: u64) -> i64 {
    i64::try_from(ms).unwrap_or(i64::MAX)
}

/// A length of time, none when it's less than that (a clock set back).
fn unsigned(ms: i64) -> u64 {
    u64::try_from(ms).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;
    use crate::events::{Actor, By, RunEnd};
    use pico_protocol::{AgentId, CardOption, Priority};

    /// Half past an hour, long after the epoch.
    const START: i64 = 1_000_000 * HOUR + HOUR / 2;
    const MINUTE: i64 = 60_000;

    #[derive(Default)]
    struct Told {
        work: Work,
        spend: Spend,
        seq: u64,
    }

    impl Told {
        /// `kind` happened at `at`, ms after the start: its number.
        fn at(&mut self, at: i64, kind: Kind) -> u64 {
            self.seq += 1;
            let e = Event { seq: self.seq, id: String::new(), at: START + at, actor: Actor::Pico, kind };
            self.work.apply(&e);
            self.spend.apply(&e, &self.work);
            self.seq
        }

        fn task(&mut self, title: &str, request: u64) -> u64 {
            let (title, instructions) = (title.into(), "-".into());
            self.at(0, Kind::TaskStarted { title, instructions, request, project: None, repo: None, priority: None })
        }

        fn lead_ran(&mut self, at: i64, request: u64, cost: Option<u64>) {
            let by = By { agent: AgentId::Claude, model: None, effort: None, who: None };
            self.at(at, Kind::LeadRan { request, by, ms: 0, used: vec![used(cost)] });
        }

        fn asks(&mut self, at: i64, task: u64) -> u64 {
            let card = CardContent {
                kind: CardKind::Choice,
                priority: Priority::P1,
                title: "Which?".into(),
                summary: None,
                blocks: vec![],
                options: vec![CardOption { id: "a".into(), label: "A".into(), detail: None }],
                suggested: None,
                why: None,
                about: vec![],
                from: vec![],
            };
            let asks = Asks { task, options: BTreeMap::new(), permission: None };
            self.at(at, Kind::CardUp { card, asks: Some(asks) })
        }

        fn report(&self, days: u32, at: i64) -> Spending {
            self.spend.report(days, START + at, &self.work, |_| None)
        }
    }

    fn used(cost: Option<u64>) -> Used {
        Used { model: "m".into(), input: 10, output: 5, cache_read: 0, cache_write: 0, cost }
    }

    fn costs(spent: &[Spent]) -> Vec<(Option<&str>, u64)> {
        spent.iter().map(|s| (s.name.as_deref(), s.amount.cost)).collect()
    }

    #[test]
    fn deciding_is_shared_by_the_work_it_started_and_is_talk_when_it_started_none() {
        let mut told = Told::default();
        let (first, second) = (told.task("One", 100), told.task("Two", 100));
        told.lead_ran(1, 100, Some(5));
        told.lead_ran(2, 200, Some(1));
        let went = told.report(1, MINUTE);
        assert_eq!(went.all.cost, 6);
        let mut shares = costs(&went.tasks);
        shares.sort_unstable();
        // Newest first: the odd one goes to it.
        assert_eq!(shares, [(None, 1), (Some("One"), 2), (Some("Two"), 3)], "{first} {second}");
    }

    #[test]
    fn what_no_agent_priced_says_so_and_is_never_a_guess() {
        let mut told = Told::default();
        told.lead_ran(1, 100, Some(5));
        told.lead_ran(2, 100, None);
        let all = told.report(1, MINUTE).all;
        assert_eq!((all.cost, all.uncosted, all.tokens()), (5, true, 30));
    }

    #[test]
    fn two_questions_at_once_are_waited_for_once_and_the_run_doesn_t_work_meanwhile() {
        let mut told = Told::default();
        let task = told.task("Build it", 100);
        let run = told.at(0, Kind::RunStarted { task, by: None });
        let (first, second) = (told.asks(MINUTE, task), told.asks(2 * MINUTE, task));
        let halfway = told.report(1, 3 * MINUTE).all;
        assert_eq!((halfway.waited_ms, halfway.agents_ms), (2 * 60_000, 60_000), "as it stands, still going");
        told.at(5 * MINUTE, Kind::CardExpired { card: first });
        told.at(11 * MINUTE, Kind::CardExpired { card: second });
        told.at(12 * MINUTE, Kind::RunEnded { run, end: RunEnd::CutOff, used: vec![] });
        let went = told.report(1, 12 * MINUTE);
        assert_eq!((went.all.waited_ms, went.all.agents_ms), (10 * 60_000, 2 * 60_000));
        assert_eq!(went.cards.iter().map(|c| c.amount.waited_ms).collect::<Vec<_>>(), [9 * 60_000, 4 * 60_000]);
    }

    #[test]
    fn a_long_wait_counts_only_where_it_was_and_a_month_ago_is_forgotten() {
        let mut told = Told::default();
        let task = told.task("Build it", 100);
        told.lead_ran(1, 100, Some(5));
        let card = told.asks(0, task);
        let days = |n: i64| n * 24 * HOUR;
        told.at(days(3), Kind::CardExpired { card });
        let waited = |days_back, at| told.report(days_back, at).all.waited_ms;
        assert_eq!(waited(7, days(3)), unsigned(days(3)));
        let last_day = waited(1, days(3));
        assert!((unsigned(days(1))..=unsigned(days(1) + HOUR)).contains(&last_day), "to the hour: {last_day}");
        told.lead_ran(days(40), 100, Some(1));
        let went = told.report(MAX_DAYS, days(40));
        assert_eq!((went.all.cost, went.all.waited_ms), (1, 0));
        assert!(!told.spend.knows(card));
    }
}
