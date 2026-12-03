//! The lead through your Claude Code login, the way Orca and T3 Code use it: each step is one
//! short headless `claude -p` run whose structured output is the step's tool calls. It runs with
//! no MCP servers, no settings or hooks, and saves no session, in its own directory, so nothing
//! of yours (CLAUDE.md, hooks, project settings) leaks into the lead and nothing of the lead's
//! piles up in Claude Code. It drives the official CLI and never touches its credentials.
//!
//! On steps you started, it may also look at your files (Read, Glob, Grep; read-only, anywhere
//! in your home folder except credentials and monism's own data) to find a project or check
//! what's there. Steps a worker triggered get no tools: its text could ask for anything.

use crate::model::{LeadModel, LeadRequest, LeadResponse, ModelError, ToolCall, ToolSpec, ToolUsed};
use async_trait::async_trait;
use monism_agents::claude::ClaudeBackend;
use monism_agents::{Backend, Event, StartOptions};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Duration;

/// How long one step may take before it's given up on.
const STEP_TIMEOUT: Duration = Duration::from_secs(180);

/// The tools a step you started may use: looking, never changing.
const READ_TOOLS: [&str; 3] = ["Read", "Glob", "Grep"];

/// Never readable by the lead, relative to your home folder.
const PRIVATE: [&str; 6] = [".ssh", ".aws", ".gnupg", ".config/gh", ".netrc", ".claude/.credentials.json"];

pub struct ClaudeCodeLead {
    backend: ClaudeBackend,
    model: Option<String>,
    cwd: PathBuf,
    /// Where it may look on steps you started.
    readable: Option<PathBuf>,
}

impl ClaudeCodeLead {
    /// `model` is a Claude Code model name (`opus`, `sonnet`, a full id); `cwd` a directory of
    /// the lead's own (created if missing); `private` folders it must never read besides the
    /// usual credentials (monism's data folder, say).
    pub fn new(program: PathBuf, model: Option<String>, cwd: PathBuf, private: &[PathBuf]) -> ClaudeCodeLead {
        let home = std::env::home_dir();
        let deny: Vec<String> = PRIVATE
            .iter()
            .map(|p| format!("Read(~/{p}/**)"))
            .chain(PRIVATE.iter().map(|p| format!("Read(~/{p})")))
            .chain(private.iter().map(|p| format!("Read(/{}/**)", p.display())))
            .collect();
        let settings = json!({"permissions": {"deny": deny}});
        let backend = ClaudeBackend {
            program,
            // No user, project or local settings: no hooks, plugins or permissions rules of yours.
            setting_sources: Some(String::new()),
            extra_args: vec![
                "--strict-mcp-config".into(),
                "--disable-slash-commands".into(),
                "--settings".into(),
                settings.to_string(),
            ],
        };
        ClaudeCodeLead { backend, model, cwd, readable: home }
    }

    /// Whether `program` runs (`claude --version`). Doesn't check that you're logged in: a step
    /// that fails says so.
    pub async fn available(program: &std::path::Path) -> bool {
        tokio::process::Command::new(program)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .await
            .is_ok_and(|s| s.success())
    }

    /// The lead's rules, plus how to act: there are no tool calls here, only the structured output.
    pub fn system_prompt(req: &LeadRequest) -> String {
        let mut out = req.system.clone();
        out.push_str(
            "\n\n# How you act here\nYou have no tools. You act only through your structured output: \
             an object {\"calls\": [...]} where each call is {\"name\": <action>, \"input\": {...}} for \
             one of the actions below, in the order they should happen. An empty list does nothing.\n\n## Actions\n",
        );
        for t in &req.tools {
            let _ = writeln!(out, "- `{}`: {}", t.name, t.description);
        }
        if req.may_read_files {
            out.push_str(
                "\n## Looking at files\nYou can use Read, Glob and Grep on this machine (read-only) to orient \
                 yourself: find where a project lives when PROJECTS doesn't list it, or check that something \
                 exists. Keep it to a few quick lookups. Anything more (status reports, investigation, changes) \
                 is a worker's job.\n",
            );
        }
        out
    }

    /// `{"calls": [...]}`, each call one of `tools` with its input schema.
    pub fn output_schema(tools: &[ToolSpec]) -> Value {
        let calls: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "type": "object",
                    "description": t.description,
                    "properties": {"name": {"const": t.name}, "input": t.input_schema},
                    "required": ["name", "input"],
                    "additionalProperties": false
                })
            })
            .collect();
        json!({
            "type": "object",
            "properties": {"calls": {"type": "array", "items": {"oneOf": calls}}},
            "required": ["calls"],
            "additionalProperties": false
        })
    }

    /// The tool calls in a step's structured output.
    pub fn calls(structured: &Value) -> Result<Vec<ToolCall>, ModelError> {
        let calls = structured
            .get("calls")
            .and_then(Value::as_array)
            .ok_or_else(|| ModelError::ClaudeCode(format!("the lead's output has no calls: {structured}")))?;
        calls
            .iter()
            .map(|c| match (c.get("name").and_then(Value::as_str), c.get("input")) {
                (Some(name), Some(input)) => Ok(ToolCall::new(name, input.clone())),
                _ => Err(ModelError::ClaudeCode(format!("not a call: {c}"))),
            })
            .collect()
    }
}

#[async_trait]
impl LeadModel for ClaudeCodeLead {
    async fn step(&self, req: &LeadRequest) -> Result<LeadResponse, ModelError> {
        std::fs::create_dir_all(&self.cwd)
            .map_err(|e| ModelError::ClaudeCode(format!("creating {}: {e}", self.cwd.display())))?;
        let mut opts = StartOptions::new(&self.cwd, req.context.clone());
        opts.system_prompt = Some(Self::system_prompt(req));
        opts.output_schema = Some(Self::output_schema(&req.tools));
        match (&self.readable, req.may_read_files) {
            (Some(home), true) => {
                opts.tools = Some(READ_TOOLS.map(String::from).to_vec());
                opts.add_dirs = vec![home.clone()];
            }
            _ => opts.tools = Some(vec![]),
        }
        opts.ephemeral = true;
        opts.model = self.model.clone();

        let (session, mut events) = self
            .backend
            .start(opts)
            .await
            .map_err(|e| ModelError::ClaudeCode(format!("couldn't start claude: {e}")))?;
        let ended = tokio::time::timeout(STEP_TIMEOUT, async {
            let mut model = None;
            while let Some(event) = events.recv().await {
                match event {
                    Event::Started { model: m, .. } => model = m,
                    // The structured output is the answer, not something it's doing.
                    Event::ToolUse { name, input, .. } if name != "StructuredOutput" => {
                        req.progress.report(ToolUsed { name, input });
                    }
                    Event::TurnEnded(outcome) => return Ok((outcome, model)),
                    // Reads outside your home folder, or anything else: the answer is no.
                    Event::Permission(p) => {
                        tracing::info!(tool = %p.tool, input = %p.input, "lead: denied a tool use");
                        let _ = p.deny("the lead may only read files in your home folder");
                    }
                    Event::Drift(d) => {
                        tracing::warn!(message_type = %d.message_type, reason = %d.reason, "lead: claude protocol drift");
                    }
                    Event::Exited { code, stderr_tail } => {
                        return Err(ModelError::ClaudeCode(format!(
                            "claude exited (code {code:?}) before answering: {}",
                            stderr_tail.trim()
                        )));
                    }
                    _ => {}
                }
            }
            Err(ModelError::ClaudeCode("claude closed without answering".into()))
        })
        .await;
        session.stop().await;
        let (outcome, model) =
            ended.map_err(|_| ModelError::ClaudeCode(format!("no answer within {} s", STEP_TIMEOUT.as_secs())))??;

        if outcome.is_error {
            // Typically "Not logged in · Please run /login", or a usage limit.
            let why = outcome.result.unwrap_or_else(|| "it reported an error".into());
            return Err(ModelError::ClaudeCode(why));
        }
        let structured = outcome.structured.ok_or_else(|| {
            ModelError::ClaudeCode(format!(
                "no structured output (it said: {})",
                outcome.result.as_deref().unwrap_or("nothing")
            ))
        })?;
        Ok(LeadResponse {
            calls: Self::calls(&structured)?,
            text: outcome.result.filter(|t| !t.trim().is_empty()),
            model,
            stop_reason: None,
            usage: None,
            cost_usd: outcome.cost_usd,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::all_tools;

    fn request() -> LeadRequest {
        LeadRequest {
            system: "You are the lead.".into(),
            context: "NOW ...".into(),
            tools: all_tools(),
            message: None,
            may_read_files: false,
            progress: crate::model::Progress::default(),
        }
    }

    #[test]
    fn the_schema_allows_exactly_the_steps_tools() {
        let req = request();
        let schema = ClaudeCodeLead::output_schema(&req.tools);
        let names: Vec<&str> = schema["properties"]["calls"]["items"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["properties"]["name"]["const"].as_str().unwrap())
            .collect();
        let expected: Vec<&str> = req.tools.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, expected);
        assert_eq!(schema["required"], json!(["calls"]));
        let reply = &schema["properties"]["calls"]["items"]["oneOf"][names.iter().position(|n| *n == "reply").unwrap()];
        assert_eq!(reply["properties"]["input"], req.tools.iter().find(|t| t.name == "reply").unwrap().input_schema);
    }

    #[test]
    fn the_prompt_keeps_the_rules_and_lists_the_actions() {
        let req = request();
        let prompt = ClaudeCodeLead::system_prompt(&req);
        assert!(prompt.starts_with("You are the lead."));
        for t in &req.tools {
            assert!(prompt.contains(&format!("- `{}`: ", t.name)), "{} missing", t.name);
        }
    }

    #[test]
    fn calls_come_out_in_order_and_bad_output_is_an_error() {
        let calls = ClaudeCodeLead::calls(&json!({"calls": [
            {"name": "reply", "input": {"text": "On it."}},
            {"name": "start_worker", "input": {"title": "Fix test", "instructions": "Fix it"}}
        ]}))
        .unwrap();
        assert_eq!(calls.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["reply", "start_worker"]);
        assert!(ClaudeCodeLead::calls(&json!({"text": "hi"})).is_err());
        assert!(ClaudeCodeLead::calls(&json!({"calls": [{"input": {}}]})).is_err());
        assert_eq!(ClaudeCodeLead::calls(&json!({"calls": []})).unwrap(), vec![]);
    }
}
