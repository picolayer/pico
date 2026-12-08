use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Everything the lead's behavior depends on that isn't code. Loaded from `pico.toml` by the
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
    /// Something urgent that still waits on you (an active incident, a P0 decision) is
    /// notified again this often until it's handled (0: never again).
    pub remind_p0_minutes: u32,
    /// The same for P1: a person waiting on your reply, a decision blocking work.
    pub remind_p1_minutes: u32,
    /// Where workers run when you don't say.
    pub default_repo: Option<String>,
    /// Folders holding your projects (`~` allowed); the lead sees every git repo in them, two
    /// levels deep. Unset: the usual ones under your home folder (`~/Developer`, `~/code`, ...).
    pub code_dirs: Option<Vec<String>>,
    /// Your main work, by project name (`monorepo`, `polythings/frost`). Results from other
    /// projects rank a step lower, and the lead weighs them the same way. Unset: every project
    /// counts the same, and the lead goes by how recently each was worked on.
    pub main_projects: Vec<String>,
    /// Other agents workers can run on besides the default (`worker.backend`): another Claude
    /// account, Codex. Found on their own as well: every `~/.claude-*` folder you've logged in
    /// with (`CLAUDE_CONFIG_DIR=~/.claude-work claude`, then `/login`), and `codex` when installed.
    pub agents: Vec<AgentConfig>,
    /// Raw log entries older than this are deleted (0 keeps everything).
    pub log_retention_days: u32,
    pub slack: SlackConfig,
    pub phone: PhoneConfig,
}

/// The phones linked to this Mac (Settings → Phone).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PhoneConfig {
    pub notify: PhoneNotify,
}

/// When notifications go to the phone as well as the Mac.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhoneNotify {
    /// When you're away from the Mac (no input for two minutes); urgent ones always.
    #[default]
    Away,
    /// Every one.
    Always,
}

/// Slack (connect with `pico slack connect`). Your DMs, @mentions and threads you're in always
/// come to you; these add whole channels.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SlackConfig {
    /// Channels to bring every message from, by name (`#incidents`) or id.
    pub channels: Vec<String>,
}

/// A Claude Code login, from an account folder's `.claude.json`.
struct ClaudeAccount {
    id: String,
    /// A short name for it: its email's name.
    name: String,
}

fn claude_account(config: &std::path::Path) -> Option<ClaudeAccount> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(config).ok()?).ok()?;
    let account = v.get("oauthAccount")?;
    let id = account.get("accountUuid").and_then(Value::as_str)?.to_string();
    let email = account.get("emailAddress").and_then(Value::as_str).unwrap_or_default();
    let name: String = email
        .split('@')
        .next()
        .unwrap_or_default()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let name = if name.is_empty() { id.chars().take(8).collect() } else { name };
    Some(ClaudeAccount { id, name })
}

/// The Claude account signed in to folder `dir` (`None`: the usual one, `~/.claude.json`), by
/// its id.
pub fn claude_account_id(dir: Option<&std::path::Path>) -> Option<String> {
    let file = match dir {
        Some(d) => d.join(".claude.json"),
        None => std::env::home_dir()?.join(".claude.json"),
    };
    claude_account(&file).map(|a| a.id)
}

/// Who folder `dir` is signed in to Claude as (`None`: the usual one): the account's email name.
pub fn claude_account_name(dir: Option<&std::path::Path>) -> Option<String> {
    let file = match dir {
        Some(d) => d.join(".claude.json"),
        None => std::env::home_dir()?.join(".claude.json"),
    };
    claude_account(&file).map(|a| a.name)
}

/// An agent workers can run on: an account of an agent CLI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentConfig {
    /// What cards and tasks call it: `claude-work`, `codex`.
    pub name: String,
    /// Which CLI: `claude` or `codex`.
    pub kind: String,
    /// The account's folder (`~` allowed): `CLAUDE_CONFIG_DIR` for Claude Code, `CODEX_HOME` for
    /// Codex. Unset: the usual one.
    #[serde(default)]
    pub home: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
}

impl AgentConfig {
    /// The account folder, with `~` expanded.
    pub fn home_dir(&self) -> Option<std::path::PathBuf> {
        let home = self.home.as_deref()?;
        Some(match (home.strip_prefix("~/"), std::env::home_dir()) {
            (Some(rest), Some(h)) => h.join(rest),
            _ => home.into(),
        })
    }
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
            remind_p0_minutes: 15,
            remind_p1_minutes: 60,
            default_repo: None,
            code_dirs: None,
            main_projects: vec![],
            agents: vec![],
            log_retention_days: 30,
            slack: SlackConfig::default(),
            phone: PhoneConfig::default(),
        }
    }
}

impl Config {
    /// Whether `project` (a name or a repo path) is side work: main projects are configured and
    /// it isn't one of them. Work that isn't in one project (a whole code folder) isn't side work.
    pub fn is_side_project(&self, project: &str) -> bool {
        let Some(name) = crate::projects::project_name(project) else { return false };
        !self.main_projects.is_empty()
            && !self.main_projects.iter().any(|m| m == project || crate::projects::repo_name(m) == name)
    }

    /// Every agent workers can run on, the default first.
    pub fn agents(&self) -> Vec<AgentConfig> {
        let default = AgentConfig {
            name: self.worker.backend.clone(),
            kind: self.worker.backend.clone(),
            home: None,
            model: self.worker.model.clone(),
        };
        let others: Vec<AgentConfig> = self.agents.iter().filter(|a| a.name != default.name).cloned().collect();
        std::iter::once(default).chain(others).collect()
    }

    pub fn agent(&self, name: &str) -> Option<AgentConfig> {
        self.agents().into_iter().find(|a| a.name == name)
    }

    /// Add the agents found on this machine that aren't configured: other Claude Code accounts
    /// (`~/.claude-*` folders, and the accounts Orca keeps in `~/Library/Application
    /// Support/orca/claude-profiles`; each folder has its own `.claude.json` once logged in), and
    /// Codex if `has_program("codex")`. An account that's the same as your usual login (or as one
    /// found already) is skipped.
    pub fn discover_agents(&mut self, home: &std::path::Path, has_program: impl Fn(&str) -> bool) {
        let mut seen: Vec<String> = claude_account(&home.join(".claude.json")).map(|a| a.id).into_iter().collect();
        for a in self.agents.iter().filter(|a| a.kind == "claude") {
            if let Some(acct) = a.home_dir().and_then(|d| claude_account(&d.join(".claude.json"))) {
                seen.push(acct.id);
            }
        }
        let mut folders: Vec<(std::path::PathBuf, Option<String>)> = vec![];
        let mut dotted: Vec<_> = std::fs::read_dir(home)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let account = name.strip_prefix(".claude-").filter(|a| !a.is_empty())?.to_string();
                Some((e.path(), Some(format!("claude-{account}"))))
            })
            .collect();
        dotted.sort();
        folders.extend(dotted);
        let orca = home.join("Library/Application Support/orca/claude-profiles");
        let mut profiles: Vec<_> =
            std::fs::read_dir(&orca).into_iter().flatten().flatten().map(|e| (e.path().join("home"), None)).collect();
        profiles.sort();
        folders.extend(profiles);

        let mut found = vec![];
        for (dir, name) in folders {
            let Some(acct) = claude_account(&dir.join(".claude.json")) else { continue };
            if seen.contains(&acct.id) {
                continue;
            }
            seen.push(acct.id.clone());
            // Named after the account (its email's name), unless its folder says.
            let name = name.unwrap_or_else(|| format!("claude-{}", acct.name));
            found.push(AgentConfig {
                name,
                kind: "claude".into(),
                home: Some(dir.display().to_string()),
                model: self.worker.model.clone(),
            });
        }
        if has_program("codex") && !self.agents().iter().any(|a| a.kind == "codex") {
            found.push(AgentConfig { name: "codex".into(), kind: "codex".into(), home: None, model: None });
        }
        for mut a in found {
            while self.agent(&a.name).is_some() {
                a.name.push('-');
                a.name.push('2');
            }
            self.agents.push(a);
        }
    }

    /// The folders of every Claude Code account, the usual one (`None`) first: the lead tries the
    /// next one when one is out of usage.
    pub fn claude_accounts(&self) -> Vec<(String, Option<std::path::PathBuf>)> {
        let mut out = vec![];
        for a in self.agents().into_iter().filter(|a| a.kind == "claude") {
            let home = a.home_dir();
            if home.is_some() || out.is_empty() {
                out.push((a.name, home));
            }
        }
        if out.first().is_none_or(|(_, home)| home.is_some()) {
            out.insert(0, ("claude".into(), None));
        }
        out
    }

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
    /// The model that answers your questions about a decision, through Claude Code: fast, so
    /// it feels like a chat. Unset: `sonnet`. (Through the API, the lead's model answers.)
    pub chat_model: Option<String>,
    /// How hard it thinks (`low`, `medium`, `high`, `xhigh`, `max`). Unset: Claude Code's own
    /// default, `medium` through the API.
    pub effort: Option<String>,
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
    /// Folders workers may read besides their project: where the files you attach are kept.
    /// Set by the daemon, not the config file.
    #[serde(skip)]
    pub read_dirs: Vec<std::path::PathBuf>,
    /// Where each task gets a folder of its own for what it makes (`<id>-<title>`), kept. Set by
    /// the daemon; unset (tests), workers get none.
    #[serde(skip)]
    pub work_dir: Option<std::path::PathBuf>,
    /// Where work in a git repo gets a worktree of its own (`<repo>/<id>-<title>`). Set by the
    /// daemon; unset (tests), workers run in the repo itself.
    #[serde(skip)]
    pub worktree_dir: Option<std::path::PathBuf>,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        WorkerConfig {
            backend: "claude".into(),
            model: None,
            allowed_tools: vec![],
            setting_sources: None,
            extra_args: vec![],
            read_dirs: vec![],
            work_dir: None,
            worktree_dir: None,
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
    fn other_claude_accounts_and_codex_are_found() {
        let home = tempfile::tempdir().unwrap();
        let login = |dir: &std::path::Path, id: &str, email: &str| {
            std::fs::create_dir_all(dir).unwrap();
            let v = serde_json::json!({"oauthAccount": {"accountUuid": id, "emailAddress": email}});
            std::fs::write(dir.join(".claude.json"), v.to_string()).unwrap();
        };
        // The usual login keeps its config next to ~/.claude.
        std::fs::write(
            home.path().join(".claude.json"),
            serde_json::json!({"oauthAccount": {"accountUuid": "a1", "emailAddress": "me@x.io"}}).to_string(),
        )
        .unwrap();
        login(&home.path().join(".claude-work"), "a2", "me@work.io");
        std::fs::create_dir(home.path().join(".claude-old")).unwrap(); // never logged in
        let orca = home.path().join("Library/Application Support/orca/claude-profiles");
        login(&orca.join("p1/home"), "a1", "me@x.io"); // the usual login again
        login(&orca.join("p2/home"), "a3", "Oleks.Litus@x.io");

        let mut cfg: Config =
            toml::from_str("[[agents]]\nname = \"codex\"\nkind = \"codex\"\nhome = \"~/.codex-work\"").unwrap();
        cfg.discover_agents(home.path(), |p| p == "codex");
        let agents = cfg.agents();
        let names: Vec<&str> = agents.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["claude", "codex", "claude-work", "claude-oleks-litus"]);
        assert_eq!(agents[2].home_dir(), Some(home.path().join(".claude-work")));
        assert_eq!(agents[3].home_dir(), Some(orca.join("p2/home")));
        assert!(agents[1].home_dir().unwrap().ends_with(".codex-work"));
        assert_eq!(
            cfg.claude_accounts(),
            [
                ("claude".to_string(), None),
                ("claude-work".to_string(), Some(home.path().join(".claude-work"))),
                ("claude-oleks-litus".to_string(), Some(orca.join("p2/home"))),
            ]
        );
    }

    #[test]
    fn negative_durations_are_rejected_at_load() {
        assert!(toml::from_str::<Config>("silence_minutes = -5").is_err());
    }
}
