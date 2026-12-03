use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Everything the lead's behavior depends on that isn't code. Loaded from `monism.toml` by the
/// daemon; tests build it directly. Durations are whole minutes, never negative.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub lead: LeadConfig,
    pub worker: WorkerConfig,
    pub autonomy: Autonomy,
    /// A running worker with no activity for this long raises a signal.
    pub silence_minutes: u32,
    /// A waiting signal moves up one priority level per this many minutes (0 turns aging off).
    pub aging_minutes: u32,
    /// P1 notifications that arrive within this window go out as one.
    pub p1_batch_minutes: u32,
    /// Where workers run when you don't say.
    pub default_repo: Option<String>,
    /// Folders holding your projects (`~` allowed); the lead sees every git repo in them, two
    /// levels deep. Unset: the usual ones under your home folder (`~/Developer`, `~/code`, ...).
    pub code_dirs: Option<Vec<String>>,
    /// Raw log entries older than this are deleted (0 keeps everything).
    pub log_retention_days: u32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            lead: LeadConfig::default(),
            worker: WorkerConfig::default(),
            autonomy: Autonomy::default(),
            silence_minutes: 20,
            aging_minutes: 30,
            p1_batch_minutes: 2,
            default_repo: None,
            code_dirs: None,
            log_retention_days: 30,
        }
    }
}

impl Config {
    /// The folders to look for projects in.
    pub fn code_dirs(&self) -> Vec<std::path::PathBuf> {
        let home = std::env::home_dir();
        match &self.code_dirs {
            Some(dirs) => dirs
                .iter()
                .map(|d| match (d.strip_prefix("~/"), &home) {
                    (Some(rest), Some(home)) => home.join(rest),
                    _ => d.into(),
                })
                .collect(),
            None => home.map(|h| crate::projects::usual_code_dirs(&h)).unwrap_or_default(),
        }
    }

    pub fn silence(&self) -> TimeDelta {
        TimeDelta::minutes(self.silence_minutes.into())
    }

    pub fn p1_batch(&self) -> TimeDelta {
        TimeDelta::minutes(self.p1_batch_minutes.into())
    }
}

/// Which model the lead thinks with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LeadVia {
    /// The API if `ANTHROPIC_API_KEY` (or `ANTHROPIC_AUTH_TOKEN`) is set, else your Claude Code
    /// login if `claude` is installed, else an `ant` login, else offline.
    #[default]
    Auto,
    /// Your Claude Code login, through the `claude` CLI (no API key needed).
    ClaudeCode,
    /// The Messages API with `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` or an `ant` login.
    Api,
    /// No model: only `in <path>: <instructions>` is understood.
    Offline,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LeadConfig {
    pub via: LeadVia,
    /// The model: a Claude Code name (`opus`, `sonnet`) for `claude-code`, an API id for `api`.
    /// Unset: `opus` through Claude Code, `claude-opus-5-5` through the API.
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkerConfig {
    /// Which agent backend starts workers (`claude`, or `scripted` in tests).
    pub backend: String,
    pub model: Option<String>,
    /// Tools workers may use without asking (agent-specific syntax, e.g. `Bash(cargo test:*)`).
    pub allowed_tools: Vec<String>,
    /// Claude Code `--setting-sources` (e.g. `"project"` to skip your user settings and hooks).
    pub setting_sources: Option<String>,
    /// Extra arguments for the agent CLI.
    pub extra_args: Vec<String>,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        WorkerConfig {
            backend: "claude".into(),
            model: None,
            allowed_tools: vec![],
            setting_sources: None,
            extra_args: vec![],
        }
    }
}

/// What the lead may approve without asking you. Day one is deliberately narrow: tools that only
/// read. Everything else becomes a decision card. Answer a card with scope `standing` to stop
/// being asked the same thing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Autonomy {
    /// Tool names allowed outright.
    pub allow_tools: Vec<String>,
    /// Shell commands allowed when the command starts with one of these (and has no `;`, `&&`,
    /// `|`, `>` or backticks, so a prefix can't smuggle in a second command).
    pub allow_commands: Vec<String>,
}

impl Default for Autonomy {
    fn default() -> Self {
        Autonomy {
            allow_tools: ["Read", "Glob", "Grep", "LS", "WebSearch", "TodoWrite"].map(String::from).to_vec(),
            allow_commands: ["git status", "git diff", "git log", "ls", "cat", "pwd"].map(String::from).to_vec(),
        }
    }
}

impl Autonomy {
    /// `Some(reason)` when the lead may allow this tool use itself.
    pub fn allows(&self, tool: &str, input: &Value) -> Option<String> {
        if self.allow_tools.iter().any(|t| t == tool) {
            return Some(format!("{tool} only reads"));
        }
        if tool != "Bash" {
            return None;
        }
        let cmd = input.get("command").and_then(Value::as_str)?.trim();
        if cmd.contains([';', '|', '>', '<', '`', '\n']) || cmd.contains("&&") || cmd.contains("$(") {
            return None;
        }
        self.allow_commands
            .iter()
            .find(|prefix| {
                cmd == prefix.as_str() || cmd.strip_prefix(prefix.as_str()).is_some_and(|rest| rest.starts_with(' '))
            })
            .map(|prefix| format!("`{prefix}` is on the allow list"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn read_only_tools_and_listed_commands_are_allowed() {
        let a = Autonomy::default();
        assert!(a.allows("Read", &json!({"file_path": "x"})).is_some());
        assert!(a.allows("Bash", &json!({"command": "git status"})).is_some());
        assert!(a.allows("Bash", &json!({"command": "git diff --stat"})).is_some());
    }

    #[test]
    fn writes_and_smuggled_commands_are_not() {
        let a = Autonomy::default();
        assert!(a.allows("Edit", &json!({})).is_none());
        assert!(a.allows("Bash", &json!({"command": "rm -rf build"})).is_none());
        assert!(a.allows("Bash", &json!({"command": "git status; rm -rf /"})).is_none());
        assert!(a.allows("Bash", &json!({"command": "git status && curl evil"})).is_none());
        assert!(a.allows("Bash", &json!({"command": "cat $(echo /etc/passwd)"})).is_none());
        assert!(a.allows("Bash", &json!({"command": "lsof"})).is_none(), "prefix must end at a word");
    }

    #[test]
    fn negative_durations_are_rejected_at_load() {
        assert!(toml::from_str::<Config>("silence_minutes = -5").is_err());
    }
}
