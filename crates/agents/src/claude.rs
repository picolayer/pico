//! Claude Code, driven headless over its stream-json protocol:
//!
//! `claude -p --input-format stream-json --output-format stream-json --verbose
//!         --permission-prompt-tool stdio [--json-schema …] [--resume …]`
//!
//! Prompts go in as `user` lines. Permission prompts come out as `control_request`
//! (`can_use_tool`) and are answered with `control_response`. A turn ends with a `result` line,
//! which carries `structured_output` when `--json-schema` is set.
//!
//! # Parsing: typed first, tolerant fallback
//!
//! Every line is parsed into the typed protocol model of [`claude_codes`], which tracks Claude
//! Code releases. Only a line that model can't read (a newer CLI changed or added a message) goes
//! to a tolerant reader that picks out the few fields Pico needs, and that fallback is reported
//! as [`Event::Drift`] with the agent's version. A CLI newer than the one `claude-codes` was tested
//! against is reported the same way when the session starts. `docs/claude-protocol.md` describes
//! what to do when drift shows up.

mod read;

pub use read::TESTED_VERSION;

use crate::link::{Link, NativeId};
use crate::process::{self, Process};
use crate::{Access, Account, AgentError, Backend, Events, Model, Session, StartOptions};
use async_trait::async_trait;
use claude_codes::ClaudeInput;
use read::{Reader, to_line, user_line};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tokio::process::Command;

/// Environment variables a parent Claude Code session sets for itself. A worker must not inherit
/// them, or it may think it is nested inside that session.
const PARENT_SESSION_VARS: &[&str] = &[
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_CHILD_NOTES_DIR",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
];

/// Its way of asking the person itself. Nobody is there to answer it: a session asks by ending its
/// turn with a question.
const ASK_USER: &str = "AskUserQuestion";
/// The tools of an agent that only looks ([`Access::Look`]).
const LOOK: &str = "Read,Glob,Grep";

/// The families of its models: each name stands for the newest of its own.
const MODELS: [(&str, &str); 4] = [("fable", "Fable"), ("opus", "Opus"), ("sonnet", "Sonnet"), ("haiku", "Haiku")];

fn efforts() -> Vec<String> {
    ["low", "medium", "high", "xhigh", "max"].map(String::from).to_vec()
}

#[derive(Debug, Clone)]
pub struct ClaudeBackend {
    /// What Pico calls it: `claude`, or the account's own name (`claude-work`).
    pub name: String,
    /// The account's Claude Code folder (`CLAUDE_CONFIG_DIR`): its login, settings and sessions.
    /// Unset: your usual one (`~/.claude`).
    pub config_dir: Option<PathBuf>,
    /// The `claude` executable (or a stand-in for tests).
    pub program: PathBuf,
    /// Passed to `--setting-sources` when set (e.g. `"project"` to ignore user settings).
    pub setting_sources: Option<String>,
    /// Any other arguments, appended last.
    pub extra_args: Vec<String>,
}

impl Default for ClaudeBackend {
    fn default() -> Self {
        ClaudeBackend {
            name: "claude".into(),
            config_dir: None,
            program: PathBuf::from("claude"),
            setting_sources: None,
            extra_args: vec![],
        }
    }
}

impl ClaudeBackend {
    /// The arguments `start` passes, in order.
    pub fn args(&self, opts: &StartOptions) -> Vec<String> {
        let mut a: Vec<String> = [
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--permission-prompt-tool",
            "stdio",
        ]
        .map(String::from)
        .to_vec();
        let look = opts.access == Access::Look;
        let mut flag = |name: &str, value: Option<String>| {
            if let Some(v) = value {
                a.extend([name.to_string(), v]);
            }
        };
        flag("--model", opts.model.clone());
        flag("--effort", opts.effort.clone());
        flag("--resume", opts.resume.clone());
        flag("--json-schema", opts.output_schema.as_ref().map(Value::to_string));
        flag("--append-system-prompt", opts.append_system_prompt.clone());
        flag("--system-prompt", opts.system_prompt.clone());
        flag("--allowedTools", list(opts.allowed_commands.iter().map(|c| format!("Bash({c}:*)"))));
        flag("--disallowedTools", list(never(opts)));
        flag("--setting-sources", self.setting_sources.clone().or_else(|| look.then(String::new)));
        flag("--tools", look.then(|| LOOK.into()));
        if look {
            a.extend(["--strict-mcp-config", "--disable-slash-commands"].map(String::from));
        }
        if opts.ephemeral {
            a.push("--no-session-persistence".into());
        }
        for dir in opts.add_dirs.iter().chain(&opts.read_dirs) {
            a.extend(["--add-dir".into(), dir.display().to_string()]);
        }
        a.extend(self.extra_args.iter().cloned());
        a
    }
}

/// What the agent may never do, as Claude Code's own rules: they hold even where the person's
/// settings allow it, and a search (`Grep`) keeps to them too.
fn never(opts: &StartOptions) -> impl Iterator<Item = String> {
    // One more `/` starts an absolute path in these rules.
    let rule = |tool: &str, path: &Path| format!("{tool}(/{})", path.display());
    let private = opts.private.iter().flat_map(move |p| [rule("Read", p), rule("Read", &p.join("**"))]);
    let untouched = opts.untouched.iter().map(move |p| rule("Edit", &p.join("**")));
    std::iter::once(ASK_USER.to_string()).chain(private).chain(untouched)
}

fn list(items: impl Iterator<Item = String>) -> Option<String> {
    let items: Vec<String> = items.collect();
    (!items.is_empty()).then(|| items.join(","))
}

impl ClaudeBackend {
    /// Its program, without what a Claude Code session above this one set for itself.
    fn command(&self, env: &[(String, String)]) -> Command {
        let mut command = Command::new(&self.program);
        for var in PARENT_SESSION_VARS {
            command.env_remove(var);
        }
        if let Some(dir) = &self.config_dir {
            command.env("CLAUDE_CONFIG_DIR", dir);
        }
        command.envs(env.iter().cloned());
        command
    }
}

#[async_trait]
impl Backend for ClaudeBackend {
    fn name(&self) -> &str {
        &self.name
    }

    async fn start(&self, opts: StartOptions) -> Result<(Box<dyn Session>, Events), AgentError> {
        let mut command = self.command(&opts.env);
        command.args(self.args(&opts)).current_dir(&opts.cwd);
        let native_id = Arc::new(Mutex::new(opts.resume.clone()));
        let (process, events) = Process::start(command, |stdin, events| {
            Reader::new(Link::new(Arc::clone(&native_id), events, stdin, TESTED_VERSION))
        })?;
        process.send(user_line(&opts.prompt)).await?;
        Ok((Box::new(ClaudeSession { process, native_id, next_request: AtomicU64::new(0) }), events))
    }

    /// `claude auth status --json`. Where the plan stands comes only with a run's own requests.
    async fn account(&self, env: &[(String, String)]) -> Result<Account, AgentError> {
        let mut command = self.command(env);
        command.args(["auth", "status", "--json"]);
        // It ends in an error when nobody is signed in, and says so all the same.
        let said = process::output(command).await?;
        let status: Value = serde_json::from_slice(&said.stdout)
            .map_err(|_| AgentError::Unavailable("Claude Code didn't say whether it's signed in".into()))?;
        let text = |key: &str| status.get(key).and_then(Value::as_str).map(str::to_string);
        Ok(Account {
            signed_in: status.get("loggedIn").and_then(Value::as_bool).unwrap_or(false),
            who: text("email"),
            plan: text("subscriptionType"),
            models: MODELS.map(|(id, name)| Model { id: id.into(), name: name.into(), efforts: efforts() }).to_vec(),
            ..Account::default()
        })
    }

    /// `claude auth login`, which draws on a terminal and does nothing without one.
    async fn sign_in(&self, env: &[(String, String)]) -> Result<(), AgentError> {
        let mut command = self.command(env);
        command.args(["auth", "login"]);
        process::in_terminal(&command).await
    }
}

struct ClaudeSession {
    process: Process,
    native_id: NativeId,
    next_request: AtomicU64,
}

#[async_trait]
impl Session for ClaudeSession {
    async fn prompt(&self, text: &str) -> Result<(), AgentError> {
        self.process.send(user_line(text)).await
    }

    async fn interrupt(&self) -> Result<(), AgentError> {
        let n = self.next_request.fetch_add(1, Ordering::Relaxed) + 1;
        self.process.send(to_line(&ClaudeInput::interrupt(format!("pico-interrupt-{n}")))).await
    }

    async fn stop(&self) {
        self.process.stop();
    }

    fn native_id(&self) -> Option<String> {
        self.native_id.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(opts: &StartOptions) -> Vec<String> {
        ClaudeBackend::default().args(opts)
    }

    fn after<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
        args.iter().position(|a| a == flag).map(|i| args[i + 1].as_str())
    }

    #[test]
    fn an_agent_that_only_looks_reads_and_searches_without_your_additions() {
        let mut opts = StartOptions::new("/", "hi");
        opts.system_prompt = Some("You dispatch work.".into());
        opts.access = Access::Look;
        opts.ephemeral = true;
        opts.read_dirs = vec!["/Users/ana".into(), "/opt/code".into()];
        let look = args(&opts);
        assert_eq!(after(&look, "--system-prompt"), Some("You dispatch work."));
        assert_eq!(after(&look, "--tools"), Some("Read,Glob,Grep"));
        assert_eq!(after(&look, "--setting-sources"), Some(""), "none of the person's settings");
        for flag in ["--no-session-persistence", "--strict-mcp-config", "--disable-slash-commands"] {
            assert!(look.iter().any(|a| a == flag), "{flag}");
        }
        let dirs: Vec<_> = look.windows(2).filter(|w| w[0] == "--add-dir").map(|w| w[1].as_str()).collect();
        assert_eq!(dirs, ["/Users/ana", "/opt/code"]);

        let work = args(&StartOptions::new("/", "hi"));
        for flag in ["--system-prompt", "--tools", "--setting-sources", "--no-session-persistence", "--allowedTools"] {
            assert!(!work.iter().any(|a| a == flag), "{flag} only when asked for");
        }
    }

    #[test]
    fn what_it_may_never_do_holds_whatever_the_settings_allow() {
        let mut opts = StartOptions::new("/", "hi");
        opts.private = vec!["/data/Application Support/Pico".into()];
        opts.untouched = vec!["/code/app".into()];
        opts.allowed_commands = vec!["git add".into(), "git commit".into()];
        let args = args(&opts);
        assert_eq!(
            after(&args, "--disallowedTools"),
            Some(
                "AskUserQuestion,Read(//data/Application Support/Pico),Read(//data/Application Support/Pico/**),\
                 Edit(//code/app/**)"
            )
        );
        assert_eq!(after(&args, "--allowedTools"), Some("Bash(git add:*),Bash(git commit:*)"));
    }

    #[test]
    fn the_model_and_effort_go_on_the_command_line() {
        let mut opts = StartOptions::new("/", "hi");
        opts.model = Some("sonnet".into());
        opts.effort = Some("xhigh".into());
        let set = args(&opts);
        assert_eq!((after(&set, "--model"), after(&set, "--effort")), (Some("sonnet"), Some("xhigh")));
        assert!(!args(&StartOptions::new("/", "hi")).iter().any(|a| a == "--effort"), "its own default unless set");
    }
}
