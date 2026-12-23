//! Pico as its stories use it: a hub on a folder of its own, its engine doing the work, and agents
//! that follow a script.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]
#![allow(dead_code, reason = "each test file uses its part")]

use pico_agents::scripted::{Call, Script, ScriptedBackend};
use pico_agents::{Backend, PermissionDecision};
use pico_hub::{Backends, Engine, Hub, Places};
use pico_protocol::{Agent, AgentId, AgentSettings, Answer, Card, Change, Handling, Request, Task, TaskState, View};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::broadcast::error::TryRecvError;
use tokio::sync::watch;
use tokio::task::JoinHandle;

/// Pico, with scripted agents: a hub on a folder of its own, and the engine doing its work.
pub struct Pico {
    dir: tempfile::TempDir,
    pub hub: Arc<Hub>,
    /// How far ahead of the real time Pico's clock is, in ms.
    ahead: Arc<AtomicI64>,
    /// Every change clients heard, taken into the view they had.
    copy: (View, tokio::sync::broadcast::Receiver<pico_protocol::Patch>),
    pub lead: ScriptedBackend,
    /// Claude Code, as it does the work.
    pub agent: ScriptedBackend,
    /// Codex, when there is one.
    pub codex: Option<ScriptedBackend>,
    engine: Option<(watch::Sender<bool>, JoinHandle<()>)>,
}

impl Pico {
    pub fn new() -> Pico {
        Pico::with(None)
    }

    pub fn with(codex: Option<ScriptedBackend>) -> Pico {
        let dir = tempfile::tempdir().unwrap();
        let ahead = Arc::default();
        let hub = open(dir.path(), &ahead);
        let copy = (hub.view(), hub.subscribe());
        let mut agent = ScriptedBackend::new();
        let lead = agent.lookers();
        let mut pico = Pico { dir, hub, ahead, copy, lead, agent, codex, engine: None };
        pico.start();
        pico
    }

    pub fn root(&self) -> PathBuf {
        self.dir.path().canonicalize().unwrap()
    }

    pub fn start(&mut self) {
        self.hub.act(true).unwrap();
        let places = Places {
            work: self.root().join("work"),
            data: self.root().join("data"),
            home: None,
            code: vec![self.root().join("code")],
        };
        let mut agents = Backends::from([(AgentId::Claude, Arc::new(self.agent.clone()) as Arc<dyn Backend>)]);
        if let Some(codex) = &self.codex {
            agents.insert(AgentId::Codex, Arc::new(codex.clone()));
        }
        let engine = Engine::new(Arc::clone(&self.hub), agents, places);
        let (stopping, stopped) = watch::channel(false);
        self.engine = Some((stopping, tokio::spawn(engine.run(stopped))));
    }

    /// The hub stops, and its engine with it.
    pub async fn stop(&mut self) {
        let (stopping, engine) = self.engine.take().unwrap();
        stopping.send_replace(true);
        tokio::time::timeout(Duration::from_secs(5), engine).await.expect("the engine stops").unwrap();
    }

    /// The hub is stopped and started again, on the same folder.
    pub async fn restart(&mut self) {
        self.stop().await;
        self.hub = open(self.dir.path(), &self.ahead);
        self.copy = (self.hub.view(), self.hub.subscribe());
        self.start();
    }

    /// Now, by Pico's clock.
    pub fn now(&self) -> i64 {
        real_now() + self.ahead.load(Ordering::Relaxed)
    }

    /// `by` goes by, and what waited on that time is settled.
    pub fn later(&self, by: Duration) {
        self.ahead.fetch_add(i64::try_from(by.as_millis()).unwrap(), Ordering::Relaxed);
        self.hub.settle().unwrap();
    }

    pub fn set_agents(&self, agents: AgentSettings) {
        self.hub.change(Change::Agents { agents }).unwrap();
    }

    pub fn account(&self, agent: AgentId) -> Agent {
        self.hub.view().agents.into_iter().find(|a| a.id == agent).unwrap()
    }

    /// A git repository of yours, `name`, with one commit.
    pub fn repo(&self, name: &str) -> PathBuf {
        let repo = self.root().join("code").join(name);
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::write(repo.join("main.rs"), "fn main() {}\n").unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["config", "user.email", "test@example.com"]);
        git(&repo, &["config", "user.name", "Test"]);
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "first"]);
        repo
    }

    /// The lead's next answer is `step`.
    pub fn lead_says(&self, step: Value) {
        self.lead.push(Script::new().turn(|t| t.end(step)));
    }

    /// The lead's next answer starts one piece of work.
    pub fn lead_starts(&self, title: &str, project: Option<&str>) {
        self.lead_says(
            json!({"reply": "On it.", "start": [{"title": title, "instructions": "Do it well.", "project": project}]}),
        );
    }

    pub async fn until(&self, what: &str, done: impl Fn(&View) -> bool) -> View {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let view = self.hub.view();
            if done(&view) {
                return view;
            }
            assert!(Instant::now() < deadline, "not {what}: {view:#?}\nasked: {:#?}", self.agent.calls());
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    pub async fn task_is(&self, state: TaskState) -> Task {
        self.until(&format!("{state:?}"), |v| v.tasks.first().is_some_and(|t| t.state == state)).await.tasks.remove(0)
    }

    pub async fn card(&self) -> Card {
        self.until("a card up", |v| !v.cards.is_empty()).await.cards.remove(0)
    }

    pub async fn handled(&self) -> Request {
        let done = |v: &View| !matches!(v.requests[0].handling, None | Some(Handling::Waiting));
        self.until("dealt with", done).await.requests.remove(0)
    }

    /// Answer `card`, and let the time to take it back pass.
    pub fn answer(&self, card: &Card, answer: Answer) {
        self.hub.answer(&card.key, answer).unwrap();
        self.hub.settle().unwrap();
    }

    pub fn choose(&self, card: &Card, label: &str) {
        let option = card.content.options.iter().find(|o| &*o.label == label).unwrap_or_else(|| panic!("{card:#?}"));
        self.answer(card, Answer::Chose { option: option.id.clone() });
    }

    /// Every run started: its folder, and what it was told.
    pub fn runs(&self) -> Vec<(PathBuf, String)> {
        let start = |c| match c {
            Call::Start { cwd, prompt, resume, .. } => {
                assert_eq!(resume, None, "no run carries on another's session");
                Some((PathBuf::from(cwd), prompt))
            }
            _ => None,
        };
        self.agent.calls().into_iter().filter_map(start).collect()
    }

    pub fn decisions(&self) -> Vec<PermissionDecision> {
        let decided = |c| match c {
            Call::Permission { decision, .. } => Some(decision),
            _ => None,
        };
        self.agent.calls().into_iter().filter_map(decided).collect()
    }
}

/// Whatever happened, the log alone builds what's shown, and so does every change clients heard.
impl Drop for Pico {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        let (copy, heard) = &mut self.copy;
        let view = self.hub.view();
        while copy.cursor < view.cursor {
            match heard.try_recv() {
                Ok(p) => copy.apply(&p),
                // One too slow for them all asks for what it missed, as clients do.
                Err(TryRecvError::Lagged(_)) => {
                    self.hub.since(copy.cursor).unwrap().iter().for_each(|p| copy.apply(p));
                }
                Err(_) => break,
            }
        }
        assert_eq!(self.hub.rebuilt().unwrap(), view);
        assert_eq!((&copy.requests, &copy.tasks, &copy.cards), (&view.requests, &view.tasks, &view.cards));
        assert_eq!((&copy.agents, &copy.settings), (&view.agents, &view.settings));
    }
}

fn real_now() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    i64::try_from(since.as_millis()).unwrap()
}

fn open(dir: &Path, ahead: &Arc<AtomicI64>) -> Arc<Hub> {
    let data = dir.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let ahead = Arc::clone(ahead);
    let hub = Hub::open(&data.join("hub.db")).unwrap().with_hold(0);
    Arc::new(hub.with_clock(move || real_now() + ahead.load(Ordering::Relaxed)))
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub fn reply(r: &Request) -> Option<&str> {
    match &r.handling {
        Some(Handling::Handled { reply }) => reply.as_ref().map(|t| t.preview()),
        other => panic!("{other:?}"),
    }
}

pub fn done(summary: &str) -> Value {
    json!({"status": "done", "summary": summary, "handover": "Nothing is left.", "proof": "cargo test: 12 passed"})
}
