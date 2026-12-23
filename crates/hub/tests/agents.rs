//! Behaviour: which agent does the work, and what becomes of it when one is out of usage or signed
//! out. The hub and its engine as they are, with agents that follow a script.

#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

mod pico;

use pico::{Pico, done, reply};
use pico_agents::Account;
use pico_agents::scripted::{Call, Script, ScriptedBackend, Turn};
use pico_protocol::{
    AgentId, AgentSettings, Attended, Attention, Handling, Login, Priority, Role, RunsOn, Spent, TaskState, Waits,
    WaitsFor,
};
use serde_json::json;
use std::time::Duration;

use AgentId::{Claude, Codex};

const HOUR: Duration = Duration::from_secs(3600);

/// In an hour, in seconds since the epoch, as agents say it.
fn in_an_hour(pico: &Pico) -> u64 {
    u64::try_from(pico.now() / 1000).unwrap() + 3600
}

/// The 5 hours, `used` of them, starting over at `resets_at`.
fn five_hours(used: u8, resets_at: u64) -> pico_agents::Window {
    pico_agents::Window { minutes: 300, used, resets_at: Some(resets_at) }
}

fn waits(agent: AgentId, on: WaitsFor) -> Option<Waits> {
    Some(Waits { agent, on })
}

/// Does the work, and says so.
fn does(t: Turn) -> Turn {
    t.end(done("Done"))
}

fn codex() -> ScriptedBackend {
    ScriptedBackend::named("codex")
}

/// The models and efforts it was started with.
fn started_on(agent: &ScriptedBackend) -> Vec<(Option<String>, Option<String>)> {
    let on = |c| if let Call::Start { model, effort, .. } = c { Some((model, effort)) } else { None };
    agent.calls().into_iter().filter_map(on).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn what_you_say_while_out_of_usage_waits_and_is_dealt_with_when_it_s_back() {
    let pico = Pico::new();
    let back = in_an_hour(&pico);
    pico.lead.push(Script::new().turn(|t| t.out_of_usage(Some(back))));
    pico.lead_says(json!({"reply": "Hello."}));
    pico.hub.say("hello").unwrap();
    let view = pico.until("waiting", |v| v.requests[0].waits.is_some()).await;
    assert_eq!(
        (&view.requests[0].handling, view.requests[0].waits),
        (&Some(Handling::Waiting), waits(Claude, WaitsFor::Usage))
    );
    let out = pico.account(Claude).out.expect("out of usage");
    assert_eq!((out.until, out.known, out.back), (i64::try_from(back).unwrap() * 1000, true, false));
    pico.later(HOUR / 2);
    assert!(pico.account(Claude).out.is_some());
    pico.later(HOUR);
    assert_eq!(reply(&pico.handled().await), Some("Hello."));
    assert_eq!((pico.account(Claude).out, pico.hub.view().requests[0].waits), (None, None));
}

#[tokio::test(flavor = "multi_thread")]
async fn work_that_runs_out_of_usage_waits_with_no_card_and_goes_on_from_where_it_was() {
    let pico = Pico::new();
    pico.lead_starts("Build it", None);
    pico.agent.push(Script::new().turn(|t| t.text("Half way").out_of_usage(None)));
    pico.agent.push(Script::new().turn(does));
    pico.hub.say("build it").unwrap();
    let view = pico.until("waiting", |v| v.tasks.first().is_some_and(|t| t.waits.is_some())).await;
    assert_eq!((view.tasks[0].state, view.tasks[0].waits), (TaskState::Queued, waits(Claude, WaitsFor::Usage)));
    assert!(view.cards.is_empty());
    let out = pico.account(Claude).out.unwrap();
    assert!(!out.known, "it didn't say when it's back: it's tried again in a while");
    pico.later(Duration::from_secs(16 * 60));
    pico.task_is(TaskState::Done).await;
    assert!(pico.runs()[1].1.contains("left no report"), "{}", pico.runs()[1].1);
}

#[tokio::test(flavor = "multi_thread")]
async fn with_going_on_by_itself_off_it_waits_for_your_word() {
    let pico = Pico::new();
    pico.hub.set_agents(AgentSettings { resume: false, ..AgentSettings::default() }).unwrap();
    let back = in_an_hour(&pico);
    pico.lead_starts("Build it", None);
    pico.agent.push(Script::new().turn(|t| t.out_of_usage(Some(back))));
    pico.agent.push(Script::new().turn(does));
    pico.hub.say("build it").unwrap();
    pico.until("waiting", |v| v.tasks.first().is_some_and(|t| t.waits.is_some())).await;
    pico.later(HOUR * 2);
    assert!(pico.account(Claude).out.unwrap().back);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(pico.runs().len(), 1);
    pico.hub.resume(Claude).unwrap();
    pico.task_is(TaskState::Done).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn when_it_s_back_one_goes_first_and_the_rest_once_that_went_well() {
    let pico = Pico::new();
    let work = |n: usize| json!({"title": format!("Part {n}"), "instructions": "Do it."});
    pico.lead_says(json!({"reply": "On it.", "start": [work(1), work(2), work(3)]}));
    for _ in 0..3 {
        pico.agent.push(Script::new().turn(|t| t.out_of_usage(None)));
    }
    pico.hub.say("build it all").unwrap();
    pico.until("all waiting", |v| v.tasks.len() == 3 && v.tasks.iter().all(|t| t.waits.is_some())).await;
    // Still out, once more at least (each that hadn't started when it was found out has yet to be
    // told): every time, only one finds out.
    pico.agent.push(Script::new().turn(|t| t.out_of_usage(None)));
    (0..3).for_each(|_| pico.agent.push(Script::new().turn(does)));
    while pico.agent.unused_scripts() > 3 {
        let left = pico.agent.unused_scripts();
        pico.later(Duration::from_secs(16 * 60));
        pico.until("out again", |v| pico.agent.unused_scripts() < left && v.tasks.iter().all(|t| t.waits.is_some()))
            .await;
        assert_eq!(pico.agent.unused_scripts(), left - 1);
    }
    pico.later(Duration::from_secs(16 * 60));
    pico.until("all done", |v| v.tasks.iter().all(|t| t.state == TaskState::Done)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn another_agent_takes_what_would_wait_when_you_let_it() {
    let codex = codex();
    let pico = Pico::with(Some(codex.clone()));
    let runs_on = [(Codex, RunsOn { model: Some("gpt-5.5-codex".into()), effort: Some("high".into()) })];
    let work = Role { agent: Some(Claude), runs_on: runs_on.into() };
    pico.hub.set_agents(AgentSettings { stand_in: true, work, ..AgentSettings::default() }).unwrap();
    pico.lead_starts("Build it", None);
    pico.agent.push(Script::new().turn(|t| t.out_of_usage(None)));
    codex.push(Script::new().turn(does));
    pico.hub.say("build it").unwrap();
    pico.task_is(TaskState::Done).await;
    assert_eq!(started_on(&codex), [(Some("gpt-5.5-codex".into()), Some("high".into()))]);
    assert_eq!(started_on(&pico.agent), [(None, None)], "its own default");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_last_of_a_window_is_kept_for_what_can_t_wait_and_what_you_say_goes_now() {
    let pico = Pico::new();
    pico.hub.set_agents(AgentSettings { keep: 20, ..AgentSettings::default() }).unwrap();
    let back = in_an_hour(&pico);
    let work = |title: &str, priority: Option<&str>| json!({"title": title, "instructions": "-", "priority": priority});
    let low = five_hours(85, back);
    pico.lead.push(Script::new().turn(|t| {
        t.windows(&[low]).end(json!({"reply": "On it.",
            "start": [work("One", None), work("Two", None), work("Now", Some("p0"))]}))
    }));
    (0..3).for_each(|_| pico.agent.push(Script::new().turn(does)));
    pico.hub.say("do these").unwrap();
    let states = |v: &pico_protocol::View| v.tasks.iter().map(|t| (t.title.to_string(), t.state)).collect::<Vec<_>>();
    let view = pico.until("the urgent one done", |v| v.tasks.first().is_some_and(|t| t.state == TaskState::Done)).await;
    let (queued, done) = (TaskState::Queued, TaskState::Done);
    assert_eq!(states(&view), [("Now".into(), done), ("Two".into(), queued), ("One".into(), queued)]);
    assert_eq!(view.tasks[0].priority, Some(Priority::P0));
    let view = pico.until("the rest waiting", |v| v.tasks[1..].iter().all(|t| t.waits.is_some())).await;
    assert_eq!(view.tasks[1].waits, waits(Claude, WaitsFor::Critical));
    pico.hub.run_now(&view.tasks[1].key).unwrap();
    pico.until("run now", |v| v.tasks[1].state == TaskState::Done).await;
    assert_eq!(pico.hub.view().tasks[2].state, TaskState::Queued);
    // The window starts over: nothing is kept any more.
    pico.later(HOUR);
    pico.until("the last", |v| v.tasks[2].state == TaskState::Done).await;
    assert!(pico.hub.run_now(&view.tasks[1].key).is_err(), "it's over");
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_out_work_waits_until_you_sign_in_again_in_the_agent_s_own_way() {
    let mut pico = Pico::new();
    pico.agent.set_account(Account { signed_in: true, who: Some("ana@example.com".into()), ..Account::default() });
    pico.restart().await;
    pico.until("seen", |v| v.agents.first().is_some_and(|a| a.seen.who.is_some())).await;
    pico.lead_starts("Build it", None);
    pico.agent.push(Script::new().turn(|t| t.signed_out()));
    pico.agent.push(Script::new().turn(does));
    pico.hub.say("build it").unwrap();
    let view = pico.until("waiting", |v| v.tasks.first().is_some_and(|t| t.waits.is_some())).await;
    assert_eq!(view.tasks[0].waits, waits(Claude, WaitsFor::SignIn));
    let seen = &view.agents[0].seen;
    assert_eq!((seen.login, seen.who.as_deref()), (Login::SignedOut, Some("ana@example.com")));
    assert!(pico.hub.sign_in(Claude).unwrap().signing_in);
    pico.task_is(TaskState::Done).await;
    assert!(pico.agent.calls().contains(&Call::SignIn));
    let account = pico.until("signed in", |v| !v.agents[0].signing_in).await.agents.remove(0);
    assert_eq!((account.seen.login, account.problem), (Login::SignedIn, None));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_kept_to_some_projects_does_only_their_work() {
    let codex = codex();
    let pico = Pico::with(Some(codex.clone()));
    pico.repo("shop");
    let settings =
        AgentSettings { only: [(Claude, ["project:shop".parse().unwrap()].into())].into(), ..AgentSettings::default() };
    pico.hub.set_agents(settings).unwrap();
    pico.lead_starts("Fix the total", Some("shop"));
    pico.agent.push(Script::new().turn(does));
    pico.hub.say("fix the total in shop").unwrap();
    pico.task_is(TaskState::Done).await;
    pico.lead_starts("Compare the plans", None);
    codex.push(Script::new().turn(does));
    pico.hub.say("compare the plans").unwrap();
    pico.until("both done", |v| v.tasks.len() == 2 && v.tasks[0].state == TaskState::Done).await;
    assert_eq!((started_on(&pico.agent).len(), started_on(&codex).len()), (1, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_can_say_what_agents_there_are_and_what_each_runs_on_by_itself() {
    let pico = Pico::new();
    let view =
        pico.until("asked", |v| v.agents.len() == 2 && v.agents.iter().all(|a| a.seen.login != Login::Unknown)).await;
    let logins: Vec<_> = view.agents.iter().map(|a| (a.id, a.seen.login)).collect();
    assert_eq!(logins, [(Claude, Login::SignedIn), (Codex, Login::Missing)]);
    pico.lead_says(json!({"reply": "Hello."}));
    pico.hub.say("hello").unwrap();
    let view = pico.until("learned", |v| v.agents[0].seen.model.is_some()).await;
    assert_eq!(view.agents[0].seen.model.as_deref(), Some("scripted"));
}

#[tokio::test(flavor = "multi_thread")]
async fn where_it_went_adds_up_by_project_task_and_card_and_is_the_same_after_a_restart() {
    let mut pico = Pico::new();
    pico.repo("shop");
    pico.lead_starts("Fix the total", Some("shop"));
    pico.agent.push(Script::new().turn(|t| t.permission("Bash", json!({"command": "cargo test"})).end(done("Fixed"))));
    let said = pico.hub.say("fix the total in shop").unwrap();
    let asks = pico.card().await;
    pico.later(HOUR / 60);
    pico.choose(&asks, "Allow");
    let task = pico.task_is(TaskState::Done).await;
    let result = pico.card().await;
    pico.lead_says(json!({"reply": "Nothing."}));
    pico.hub.say("what's going on?").unwrap();
    pico.handled().await;
    let look = |on: &pico_protocol::Key, how, ms| pico.hub.attend(Attended { on: on.clone(), how, ms }).unwrap();
    look(&result.key, Attention::Read, 3_000);
    look(&said.key, Attention::Write, 2_000);
    assert!(pico.hub.attend(Attended { on: "c999".parse().unwrap(), how: Attention::Read, ms: 1 }).is_err());

    let went = pico.hub.spending(1);
    // Each scripted turn is 1000 tokens in (800 cached), 100 out, 1 cent: two of the lead's, one run.
    assert_eq!((went.all.tokens(), went.all.cost, went.all.uncosted), (3_300, 30_000, false));
    let of = |spent: &[Spent]| -> Vec<(Option<String>, u64, u64, u64)> {
        let one =
            |s: &Spent| (s.key.as_ref().map(ToString::to_string), s.amount.cost, s.amount.read_ms, s.amount.wrote_ms);
        spent.iter().map(one).collect()
    };
    let talking = (None, 10_000, 0, 0);
    assert_eq!(of(&went.tasks), [(Some(task.key.to_string()), 20_000, 3_000, 2_000), talking.clone()]);
    assert_eq!(of(&went.projects), [(Some("project:shop".into()), 20_000, 3_000, 2_000), talking]);
    assert_eq!(went.projects[0].name.as_deref(), Some("shop"));
    let cards: Vec<_> =
        went.cards.iter().map(|s| (s.name.as_deref().unwrap(), s.amount.cost, s.amount.read_ms)).collect();
    assert_eq!(cards, [("Fix the total", 10_000, 3_000), ("Run cargo test", 0, 0)], "the run's use is its result's");
    let waited = went.tasks[0].amount.waited_ms;
    assert!((60_000..70_000).contains(&waited), "{waited}");
    assert_eq!(went.cards[1].amount.waited_ms, waited);
    assert!(went.tasks[0].amount.agents_ms < 10_000, "waiting for you isn't work: {:?}", went.tasks[0]);

    pico.restart().await;
    let after = pico.hub.spending(1);
    assert_eq!((after.all, after.tasks, after.cards), (went.all, went.tasks, went.cards));
    pico.later(HOUR * 26);
    assert_eq!(pico.hub.spending(1).all, pico_protocol::Amount::default());
    assert_eq!(pico.hub.spending(7).all.cost, 30_000);
}

#[tokio::test(flavor = "multi_thread")]
async fn work_you_stop_still_counts_and_a_wait_goes_on_while_it_does() {
    let pico = Pico::new();
    pico.lead_starts("Pick a name", None);
    let ask = json!({"status": "needs_decision", "summary": "-", "handover": "-", "question": "Which?"});
    pico.agent.push(Script::new().turn(|t| t.end(ask)));
    pico.hub.say("pick a name").unwrap();
    let task = pico.task_is(TaskState::Asking).await;
    pico.card().await;
    pico.later(HOUR * 3);
    let waited = |days| pico.hub.spending(days).all.waited_ms / 1000 / 60;
    assert_eq!(waited(1), 180);
    pico.later(HOUR * 48);
    assert_eq!((waited(1), waited(7)), (24 * 60, 51 * 60), "only what's in the range");
    pico.hub.stop_task(&task.key).unwrap();
    assert_eq!(waited(7), 51 * 60);
}
