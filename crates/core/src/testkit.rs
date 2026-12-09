//! A harness for behavioral tests (feature `testkit`): a real [`Core`] on an in-memory store,
//! with a fake clock, a scripted lead model, scripted worker agents and a recording notifier.
//! Tests read like the scenario they check:
//!
//! ```
//! # tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
//! use pico_core::testkit::*;
//! use pico_agents::scripted::Script;
//! use pico_protocol::Report;
//!
//! let mut w = World::new().await;
//! w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Fixed", Some("cargo test: ok"))))));
//! w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Make it pass reliably")]);
//! w.say("fix the flaky ingest test").await;
//! assert_eq!(w.brief().await.done.len(), 1);
//! # });
//! ```
//!
//! Run tests on tokio's default current-thread runtime: worker events travel through spawned
//! tasks, and [`World::settle`] yields until they have all arrived and been handled.

use crate::clock::FakeClock;
use crate::config::Config;
use crate::lead::{Core, Services};
use crate::model::{ScriptedModel, ToolCall, tools};
use crate::notify::RecordingNotifier;
use crate::pool::WorkerPool;
use chrono::TimeZone;
use pico_agents::Backend;
use pico_agents::scripted::ScriptedBackend;
use pico_protocol::api::{Ack, AnswerResponse};
use pico_protocol::{Brief, Decision, DecisionId, MessageId, Report, Scope, Task, TaskId, Time};
use pico_store::Store;
use serde_json::{Value, json};
use std::sync::Arc;

pub struct World {
    pub core: Core,
    pub store: Store,
    pub clock: FakeClock,
    pub agents: ScriptedBackend,
    /// A second agent (another account or provider), named `spare`. Offered only when the
    /// config lists it: see [`with_spare_agent`].
    pub spare: ScriptedBackend,
    pub model: ScriptedModel,
    pub notes: RecordingNotifier,
    /// What `use_mac` did (nothing is opened in tests).
    pub mac: RecordingMac,
}

/// A Mac that only records what it was asked to do (`fail`: says no, with that).
#[derive(Clone, Default)]
pub struct RecordingMac {
    pub done: Arc<std::sync::Mutex<Vec<crate::mac::MacAct>>>,
    pub fail: Arc<std::sync::Mutex<Option<String>>>,
}

impl RecordingMac {
    pub fn acts(&self) -> Vec<crate::mac::MacAct> {
        self.done.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }
}

impl crate::mac::Mac for RecordingMac {
    fn run(&self, act: &crate::mac::MacAct) -> Result<(), String> {
        if let Some(why) = self.fail.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone() {
            return Err(why);
        }
        self.done.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(act.clone());
        Ok(())
    }
}

/// 2026-12-02 09:00 UTC, the start of every test world.
pub fn t0() -> Time {
    chrono::Utc.with_ymd_and_hms(2026, 12, 2, 9, 0, 0).single().expect("a valid date")
}

/// [`test_config`] with the `spare` agent offered too.
pub fn with_spare_agent() -> Config {
    let mut cfg = test_config();
    cfg.agents.push(crate::config::AgentConfig {
        name: "spare".into(),
        kind: "scripted".into(),
        home: None,
        model: None,
    });
    cfg
}

pub fn test_config() -> Config {
    let mut cfg = Config::default();
    cfg.worker.backend = "scripted".into();
    cfg.default_repo = Some("/code".into());
    cfg.code_dirs = Some(vec![]);
    cfg
}

/// A core wired to scripted agents and a scripted model (also used by the daemon's tests).
pub fn scripted_core(
    store: &Store,
    clock: Arc<dyn crate::Clock>,
    agents: &ScriptedBackend,
    model: &ScriptedModel,
    notes: &RecordingNotifier,
    cfg: Config,
) -> Core {
    scripted_core_with(store, clock, &[agents], model, notes, cfg)
}

/// [`scripted_core`] with several agents.
pub fn scripted_core_with(
    store: &Store,
    clock: Arc<dyn crate::Clock>,
    agents: &[&ScriptedBackend],
    model: &ScriptedModel,
    notes: &RecordingNotifier,
    cfg: Config,
) -> Core {
    let pool = WorkerPool::new(agents.iter().map(|a| Arc::new((*a).clone()) as Arc<dyn Backend>).collect());
    let services = Services {
        clock,
        model: Arc::new(model.clone()),
        notifier: Arc::new(notes.clone()),
        activity: crate::Activity::default(),
        developer: crate::developer::Developer::default(),
    };
    Core::new(store.clone(), pool, services, cfg)
}

impl World {
    pub async fn new() -> World {
        World::with_config(test_config()).await
    }

    pub async fn with_config(cfg: Config) -> World {
        let store = Store::in_memory().await.expect("store");
        // UTC, whatever Mac runs the tests (Settings → Time zone).
        crate::zone::save(&store, Some("UTC")).await.expect("zone");
        let clock = FakeClock::at(t0());
        let agents = ScriptedBackend::new();
        let spare = ScriptedBackend::named("spare");
        let model = ScriptedModel::new();
        let notes = RecordingNotifier::default();
        let mac = RecordingMac::default();
        let core = scripted_core_with(&store, Arc::new(clock.clone()), &[&agents, &spare], &model, &notes, cfg)
            .with_mac(Arc::new(mac.clone()));
        World { core, store, clock, agents, spare, model, notes, mac }
    }

    /// Say something to the lead and let everything that follows happen.
    pub async fn say(&mut self, text: &str) -> Ack {
        let ack = self.core.say(text).await.expect("say");
        self.settle().await;
        ack
    }

    /// A Slack message comes in (see [`slack_message`]) and is handled.
    pub async fn slack(&mut self, message: pico_protocol::SlackMessage) -> pico_protocol::Signal {
        let signal =
            crate::intake::slack(&self.store, crate::clock::Clock::now(&self.clock), message).await.expect("slack");
        self.settle().await;
        signal
    }

    /// Answer a decision card (by option text or number) and let it play out.
    pub async fn answer(&mut self, decision_id: impl Into<DecisionId>, answer: &str) -> AnswerResponse {
        self.answer_with(decision_id, answer, None).await
    }

    pub async fn answer_with(
        &mut self,
        decision_id: impl Into<DecisionId>,
        answer: &str,
        scope: Option<Scope>,
    ) -> AnswerResponse {
        let r = self.core.answer(decision_id.into(), answer, scope, None).await.expect("answer");
        self.settle().await;
        r
    }

    /// Run the lead until nothing is left to do, letting worker tasks deliver their events.
    pub async fn settle(&mut self) {
        loop {
            for _ in 0..16 {
                tokio::task::yield_now().await;
            }
            if self.core.run_until_idle().await.expect("lead loop") == 0 {
                return;
            }
        }
    }

    /// Let time pass, run the timers, and settle.
    pub async fn advance_minutes(&mut self, minutes: i64) {
        self.clock.advance_minutes(minutes);
        self.core.tick().await.expect("tick");
        self.settle().await;
    }

    /// Simulate the daemon restarting: worker processes die with it; the store and the agents'
    /// own session history survive. Runs recovery and settles.
    pub async fn restart(&mut self) -> Vec<TaskId> {
        let cfg = self.core.config().clone();
        let agents = [&self.agents, &self.spare];
        self.core =
            scripted_core_with(&self.store, Arc::new(self.clock.clone()), &agents, &self.model, &self.notes, cfg);
        let resumed = self.core.recover().await.expect("recover");
        self.settle().await;
        resumed
    }

    pub async fn brief(&self) -> Brief {
        self.core.brief().await.expect("brief")
    }

    pub async fn brief_text(&self) -> String {
        self.brief().await.to_string()
    }

    pub async fn task(&self, id: impl Into<TaskId>) -> Task {
        self.store.task(id.into()).await.expect("task")
    }

    pub async fn decision(&self, id: impl Into<DecisionId>) -> Decision {
        self.store.decision(id.into()).await.expect("decision")
    }

    pub async fn open_decisions(&self) -> Vec<Decision> {
        self.store.open_decisions().await.expect("decisions")
    }

    /// The only open decision; panics if there isn't exactly one.
    pub async fn the_card(&self) -> Decision {
        let mut open = self.open_decisions().await;
        assert_eq!(open.len(), 1, "expected exactly one open card, got {open:#?}");
        open.remove(0)
    }

    /// What the lead said to you, oldest first.
    pub async fn messages(&self) -> Vec<String> {
        self.store.messages_after(MessageId(0)).await.expect("messages").into_iter().map(|m| m.text).collect()
    }

    /// Every prompt the worker for `task_id` received, including its first.
    pub async fn prompts_to(&self, task_id: impl Into<TaskId>) -> Vec<String> {
        let task = self.task(task_id).await;
        let native = task.native_session_id.expect("the task has a session");
        let agent = if task.backend == "spare" { &self.spare } else { &self.agents };
        agent.prompts_for(&native)
    }

    /// Raw-log entry kinds, in order.
    pub async fn log_kinds(&self) -> Vec<String> {
        self.store.log_since(0).await.expect("log").into_iter().map(|e| e.kind).collect()
    }
}

// ---------- building blocks for scripts ----------

/// A worker's turn-ending report as structured output.
pub fn report(r: Report) -> Value {
    serde_json::to_value(r).expect("reports serialize")
}

pub fn start_worker(title: &str, repo: &str, instructions: &str) -> ToolCall {
    ToolCall::new(tools::START_WORKER, json!({"title": title, "repo": repo, "instructions": instructions}))
}

pub fn reply(text: &str) -> ToolCall {
    ToolCall::new(tools::REPLY, json!({"text": text}))
}

pub fn ask_user(question: &str, options: &[&str], recommendation: Option<&str>) -> ToolCall {
    let mut input = json!({"question": question, "options": options});
    if let Some(r) = recommendation {
        input["recommendation"] = json!(r);
        input["reason"] = json!("seems right");
    }
    ToolCall::new(tools::ASK_USER, input)
}

pub fn message_worker(task_id: impl Into<TaskId>, text: &str) -> ToolCall {
    ToolCall::new(tools::MESSAGE_WORKER, json!({"task_id": task_id.into(), "text": text}))
}

pub fn recommend(decision_id: impl Into<DecisionId>, option: &str) -> ToolCall {
    ToolCall::new(
        tools::RECOMMEND,
        json!({"decision_id": decision_id.into(), "option": option, "reason": "lower risk"}),
    )
}

/// The lead puts up a card (`extra` merges into the input: tone, priority, card_id, links ...).
pub fn show_card(title: &str, body: &str, extra: Value) -> ToolCall {
    let mut input = json!({"title": title, "body": body});
    if let (Some(input), Value::Object(extra)) = (input.as_object_mut(), extra) {
        input.extend(extra);
    }
    ToolCall::new(tools::SHOW_CARD, input)
}

/// A Slack message from `from` in `place` ("DM" or "#channel").
pub fn slack_message(from: &str, place: &str, text: &str, why: pico_protocol::SlackWhy) -> pico_protocol::SlackMessage {
    pico_protocol::SlackMessage {
        team: "Acme".into(),
        channel: if place == "DM" { "D01".into() } else { "C01".into() },
        place: place.into(),
        from: from.into(),
        from_id: "U02".into(),
        text: text.into(),
        ts: "1764666000.000100".into(),
        thread_ts: None,
        why,
        group: None,
        url: Some("https://acme.slack.com/archives/C01/p1764666000000100".into()),
        earlier: vec![],
        files: vec![],
        people: vec![],
    }
}

/// The lead drafts a reply to the Slack message it's looking at (`extra` merges into the input).
pub fn draft_reply(title: &str, draft: &str, extra: Value) -> ToolCall {
    let mut input = json!({"title": title, "draft": draft});
    if let (Some(input), Value::Object(extra)) = (input.as_object_mut(), extra) {
        input.extend(extra);
    }
    ToolCall::new(tools::DRAFT_REPLY, input)
}

pub fn dismiss_card(card_id: i64) -> ToolCall {
    ToolCall::new(tools::DISMISS_CARD, json!({"card_id": card_id}))
}

pub fn use_mac(action: &str, target: &str) -> ToolCall {
    ToolCall::new(tools::USE_MAC, json!({"action": action, "target": target}))
}

pub fn merge_cards(into: i64, cards: &[i64], title: &str) -> ToolCall {
    ToolCall::new(tools::MERGE_CARDS, json!({"into": into, "cards": cards, "title": title}))
}

pub fn update_situation(situation_id: i64, understanding: &str) -> ToolCall {
    ToolCall::new(tools::UPDATE_SITUATION, json!({"situation_id": situation_id, "understanding": understanding}))
}
