//! Codex, driven through `codex app-server`: JSON-RPC over stdin and stdout, a message a line.
//!
//! ```text
//! initialize → account/read → thread/start (or thread/resume) → turn/start → … → turn/completed
//! ```
//!
//! One process per session, as with Claude Code. What Codex does comes as notifications
//! (`item/started`, `item/completed`, `thread/tokenUsage/updated`, `account/rateLimits/updated`),
//! what it wants to be allowed as requests of its own, answered on the same connection. A
//! request's id is its method and a number, so an answer says by itself what it's to.
//!
//! What runs are allowed is in [`access`], what's read in [`read`], and the form reports take in
//! [`schema`]. `docs/codex-protocol.md` says which version this was written for, and what to do
//! when a newer one drifts from it. The other way to drive it, `codex exec`, can't ask for
//! anything and says nothing of the plan.

mod access;
mod read;
mod schema;

use crate::link::{Link, NativeId};
use crate::process::{Process, Reads, in_terminal};
use crate::{Account, AgentError, Backend, Events, Model, Session, StartOptions, TurnUsage};
use async_trait::async_trait;
use read::{Opening, Reader, windows};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::mpsc;

/// The Codex release whose protocol this was written for (see `docs/codex-protocol.md`).
pub const TESTED_VERSION: &str = "0.180.0";

/// Set by Codex for the commands it runs in its sandbox. A Codex started from inside one must not
/// inherit them, or it thinks it's sandboxed too.
const PARENT_SANDBOX_VARS: &[&str] = &["CODEX_SANDBOX", "CODEX_SANDBOX_NETWORK_DISABLED"];

/// Notifications not worth sending: every piece of a text, which its item has whole at the end.
const UNWANTED: &[&str] = &[
    "item/agentMessage/delta",
    "item/plan/delta",
    "item/commandExecution/outputDelta",
    "item/fileChange/outputDelta",
    "item/fileChange/patchUpdated",
    "item/reasoning/summaryTextDelta",
    "item/reasoning/summaryPartAdded",
    "item/reasoning/textDelta",
    "turn/diff/updated",
];

/// How long everything asked about an account may take.
const ANSWERS: Duration = Duration::from_secs(20);

#[derive(Debug, Clone)]
pub struct CodexBackend {
    /// What Pico calls it: `codex`, or the account's own name (`codex-work`).
    pub name: String,
    /// The `codex` executable (or a stand-in for tests).
    pub program: PathBuf,
    /// The account's Codex folder (`CODEX_HOME`): its login, settings and sessions. Unset: your
    /// usual one (`~/.codex`).
    pub home: Option<PathBuf>,
}

impl Default for CodexBackend {
    fn default() -> Self {
        CodexBackend { name: "codex".into(), program: PathBuf::from("codex"), home: None }
    }
}

impl CodexBackend {
    fn command(&self, env: &[(String, String)]) -> Command {
        let mut command = Command::new(&self.program);
        for var in PARENT_SANDBOX_VARS {
            command.env_remove(var);
        }
        if let Some(home) = &self.home {
            command.env("CODEX_HOME", home);
        }
        command.envs(env.iter().cloned());
        command
    }
}

fn request(method: &str, n: u64, params: &Value) -> String {
    json!({"id": format!("{method}#{n}"), "method": method, "params": params}).to_string()
}

fn initialize() -> String {
    let params = json!({
        "clientInfo": {"name": "pico", "title": "Pico", "version": env!("CARGO_PKG_VERSION")},
        // A profile of permissions by name (`thread/start`'s `permissions`) needs it.
        "capabilities": {"experimentalApi": true, "optOutNotificationMethods": UNWANTED},
    });
    request("initialize", 0, &params)
}

fn initialized() -> String {
    json!({"method": "initialized"}).to_string()
}

/// What the turns of a session have in common, for its handle and what reads it.
pub(crate) struct Turns {
    thread: NativeId,
    /// The turn under way.
    now: Mutex<Option<String>>,
    effort: Option<String>,
    /// The form every turn's last message takes.
    form: Option<Value>,
    next: AtomicU64,
}

impl Turns {
    fn number(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed)
    }

    fn thread(&self) -> Option<String> {
        self.thread.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn running(&self) -> bool {
        self.now.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    fn set_now(&self, turn: Option<&str>) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = turn.map(str::to_string);
    }

    fn start(&self, thread: &str, text: &str) -> String {
        let mut params = json!({"threadId": thread, "input": [{"type": "text", "text": text}]});
        if let Some(effort) = &self.effort {
            params["effort"] = json!(effort);
        }
        if let Some(form) = &self.form {
            params["outputSchema"] = form.clone();
        }
        request("turn/start", self.number(), &params)
    }
}

#[async_trait]
impl Backend for CodexBackend {
    fn name(&self) -> &str {
        &self.name
    }

    async fn start(&self, opts: StartOptions) -> Result<(Box<dyn Session>, Events), AgentError> {
        let mut command = self.command(&opts.env);
        command.arg("app-server").current_dir(&opts.cwd);
        let turns = Arc::new(Turns {
            thread: Arc::new(Mutex::new(opts.resume.clone())),
            now: Mutex::default(),
            effort: opts.effort.clone(),
            form: opts.output_schema.as_ref().map(schema::strict),
            next: AtomicU64::new(1),
        });
        let opening = Opening { thread: access::thread(&opts), prompt: opts.prompt };
        let reading = Arc::clone(&turns);
        let (process, events) = Process::start(command, |stdin, events| {
            let link = Link::new(Arc::clone(&reading.thread), events, stdin, TESTED_VERSION);
            Reader::new(link, reading, opening, opts.cwd, opts.access)
        })?;
        process.send(initialize()).await?;
        Ok((Box::new(CodexSession { process, turns }), events))
    }

    async fn account(&self, env: &[(String, String)]) -> Result<Account, AgentError> {
        let mut command = self.command(env);
        command.arg("app-server");
        let (answers, mut answered) = mpsc::channel(8);
        let (process, _events) = Process::start(command, |_, _| Answers(answers))?;
        process.send(initialize()).await?;
        let asked = async {
            answered.recv().await.ok_or(AgentError::Closed)?;
            process.send(initialized()).await?;
            let questions = ["account/read", "account/rateLimits/read", "config/read", "model/list"];
            for question in questions {
                process.send(request(question, 1, &json!({}))).await?;
            }
            let mut said = BTreeMap::new();
            while said.len() < questions.len() {
                let (method, answer) = answered.recv().await.ok_or(AgentError::Closed)?;
                said.insert(method, answer);
            }
            Ok(account(&said))
        };
        let quiet = || AgentError::Unavailable("Codex didn't say who's signed in".into());
        tokio::time::timeout(ANSWERS, asked).await.map_err(|_| quiet())?
    }

    /// `codex login`: its own page in the browser.
    async fn sign_in(&self, env: &[(String, String)]) -> Result<(), AgentError> {
        let mut command = self.command(env);
        command.arg("login");
        in_terminal(&command).await
    }
}

/// Passes on each answer's method and result (none: it refused).
struct Answers(mpsc::Sender<(String, Option<Value>)>);

impl Reads for Answers {
    async fn line(&mut self, line: &str) -> Result<(), AgentError> {
        let Ok(mut message) = serde_json::from_str::<Value>(line) else { return Ok(()) };
        match read::answered(&message) {
            Some(method) => {
                let result = message.get_mut("result").map(Value::take);
                self.0.send((method, result)).await.map_err(|_| AgentError::Closed)
            }
            None => Ok(()),
        }
    }

    fn unfinished(&mut self) -> Option<TurnUsage> {
        None
    }
}

/// The account the answers to `account/read` and the rest describe.
fn account(said: &BTreeMap<String, Option<Value>>) -> Account {
    let at = |method: &str, pointer: &str| said.get(method)?.as_ref()?.pointer(pointer).filter(|v| !v.is_null());
    let text = |method: &str, pointer: &str| at(method, pointer).and_then(Value::as_str).map(str::to_string);
    let models: Vec<&Value> = at("model/list", "/data").and_then(Value::as_array).into_iter().flatten().collect();
    // Unless its settings name one, Codex runs on the model it says is the default.
    let default = models.iter().find(|m| m["isDefault"] == true);
    let of_default = |key: &str| default.and_then(|m| m[key].as_str()).map(str::to_string);
    let model = text("config/read", "/config/model");
    let effort = text("config/read", "/config/model_reasoning_effort")
        .or_else(|| of_default("defaultReasoningEffort").filter(|_| model.is_none()));
    Account {
        signed_in: said.get("account/read").and_then(Option::as_ref).is_some_and(read::signed_in),
        who: text("account/read", "/account/email"),
        plan: text("account/read", "/account/planType"),
        windows: at("account/rateLimits/read", "/rateLimits").map(windows).unwrap_or_default(),
        model: model.or_else(|| of_default("model")),
        effort,
        models: models.iter().filter(|m| m["hidden"] != true).filter_map(|m| choice(m)).collect(),
    }
}

/// A model of `model/list`, as something to choose.
fn choice(model: &Value) -> Option<Model> {
    let id = model["model"].as_str()?.to_string();
    let efforts = model["supportedReasoningEfforts"].as_array().into_iter().flatten();
    Some(Model {
        name: model["displayName"].as_str().unwrap_or(&id).to_string(),
        efforts: efforts.filter_map(|e| e["reasoningEffort"].as_str().map(str::to_string)).collect(),
        id,
    })
}

struct CodexSession {
    process: Process,
    turns: Arc<Turns>,
}

#[async_trait]
impl Session for CodexSession {
    async fn prompt(&self, text: &str) -> Result<(), AgentError> {
        let thread = self.turns.thread().ok_or_else(|| AgentError::Unavailable("Codex hasn't started yet".into()))?;
        self.process.send(self.turns.start(&thread, text)).await
    }

    async fn interrupt(&self) -> Result<(), AgentError> {
        let now = self.turns.now.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (Some(thread), Some(turn)) = (self.turns.thread(), now) else { return Ok(()) };
        let params = json!({"threadId": thread, "turnId": turn});
        self.process.send(request("turn/interrupt", self.turns.number(), &params)).await
    }

    async fn stop(&self) {
        self.process.stop();
    }

    fn native_id(&self) -> Option<String> {
        self.turns.thread()
    }
}
