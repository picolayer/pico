//! Slack for monism: listens over Socket Mode on behalf of one user and yields the messages that
//! need them (DMs, mentions, replies in their threads, watched channels), and posts as them.
//!
//! Setup: the user creates a Slack app from [`manifest`], installs it to one workspace, and gives
//! us two tokens ([`Tokens`]): the user token (`xoxp-…`, the manifest's user scopes) and an
//! app-level token (`xapp-…`, scope `connections:write`) for Socket Mode. No public URL is needed:
//! [`watch`] opens a WebSocket from here (`apps.connections.open`), and the app subscribes to
//! message events *on behalf of the user*, so it sees every conversation the user is in.
//!
//! Protocol facts this crate relies on (checked against docs.slack.dev, Dec 2026):
//! - `apps.connections.open`: POST with the app token in `Authorization: Bearer`; answers
//!   `{"ok": true, "url": "wss://…"}`. The URL is used as given.
//! - Socket frames: `hello` (with `debug_info.approximate_connection_time`), envelopes
//!   (`events_api`, `interactive`, `slash_commands`) carrying `envelope_id`, `payload` and
//!   `accepts_response_payload`, acked by sending `{"envelope_id": "…"}`; `disconnect` with a
//!   `reason` (`warning` ~10 s before, `refresh_requested`, `link_disabled`). Connections are
//!   refreshed every few hours.
//! - An `events_api` payload is the usual `event_callback` (`team_id`, `event`, `event_id`,
//!   `authorizations`, …); a `message` event has `channel`, `channel_type` (`im`, `mpim`, `channel`,
//!   `group`), `user`, `text`, `ts`, and optionally `subtype`, `thread_ts`, `bot_id`.
//! - Web API answers are `{"ok": false, "error": "<code>"}` on failure (HTTP 200), and HTTP 429
//!   with `Retry-After` (seconds) when rate limited.
//!
//! Assumed (not stated in the docs; from Slack's own SDKs and observed payloads):
//! - Envelopes also carry `retry_attempt`/`retry_reason`; we don't need them since we dedupe by
//!   (channel, ts).
//! - User event subscriptions deliver the user's own messages too (we use them to learn the threads
//!   the user is in) and thread replies carry `parent_user_id`.
//! - A message with `bot_id` but no subtype (an app posting as its bot user) is a bot message.
//! - An app with only user scopes and no bot user is accepted by Slack (the manifest schema makes
//!   `bot_user` optional; Slack demands one only when there are bot scopes).
//! - The app is installed in its own workspace (not distributed), so the 2025 limits on
//!   `conversations.replies` for non-Marketplace distributed apps don't apply.

mod api;
mod clean;
mod rules;
mod socket;

use std::fmt;
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

pub use api::{Client, Found, Line, Link, Person, Read, link_mentions};
pub use socket::watch;

/// The two tokens of an installed app: the user token (`xoxp-…`) and the app-level token (`xapp-…`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub user: String,
    pub app: String,
}

impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tokens").field("user", &redact(&self.user)).field("app", &redact(&self.app)).finish()
    }
}

/// Keeps the token's kind (`xoxp-`, `xapp-`) and hides the rest.
fn redact(token: &str) -> String {
    let kind = token.split('-').next().filter(|k| k.len() < token.len()).unwrap_or("");
    format!("{kind}-…")
}

impl Tokens {
    /// Read from a JSON file ({"user": "...", "app": "..."}); Ok(None) if missing.
    pub fn load(path: &Path) -> std::io::Result<Option<Tokens>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        serde_json::from_str(&text).map(Some).map_err(|e| std::io::Error::new(ErrorKind::InvalidData, e))
    }

    /// Write it with 0600 permissions (create parent dirs).
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        write_private(path, &serde_json::to_vec_pretty(self)?)
    }
}

/// Replace `path` with `bytes`: written to a sibling temp file (mode 0600) and renamed over, so a
/// reader never sees half a file and the contents are never readable by others.
pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&tmp)?;
    // The temp file may be left over from a crash, with other permissions.
    #[cfg(unix)]
    std::fs::set_permissions(&tmp, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

/// Which messages to bring: DMs, mentions and the user's threads always; plus these channels.
#[derive(Debug, Clone, Default)]
pub struct Watch {
    /// Names ("#incidents" or "incidents") or ids ("C0123").
    pub channels: Vec<String>,
}

/// Why a message needs the user. When several apply, the first in this order wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// A DM or group DM to the user.
    Dm,
    /// It mentions the user (`<@U…>`).
    Mention,
    /// A reply in a thread the user started or wrote in.
    Thread,
    /// Posted in a watched channel.
    Channel,
    /// The user wrote it.
    Mine,
}

/// A Slack message that needs the user.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    /// Workspace name.
    pub team: String,
    /// Channel id.
    pub channel: String,
    /// "#incidents", "DM", or "group DM".
    pub place: String,
    /// Sender's display name (display_name, else real_name, else name); a bot's name for bots.
    pub from: String,
    /// User id (or bot id).
    pub from_id: String,
    /// Slack markup turned into plain text: `@Name`, `#channel`, `[label](url)`, unescaped.
    pub text: String,
    pub ts: String,
    pub thread_ts: Option<String>,
    pub why: Why,
    /// The message's permalink (chat.getPermalink); None if Slack wouldn't say.
    pub url: Option<String>,
    /// Up to 5 earlier messages of its thread, oldest first, "Name: text" (cleaned); empty if not
    /// in a thread.
    pub earlier: Vec<String>,
}

/// Who the user token belongs to (auth.test).
#[derive(Debug, Clone, PartialEq)]
pub struct Me {
    pub user_id: String,
    /// The user's handle.
    pub user_name: String,
    /// Workspace name.
    pub team: String,
    pub team_id: String,
    /// Workspace URL, e.g. "https://acme.slack.com/".
    pub url: String,
}

/// Connection state of [`watch`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Status {
    pub connected: bool,
    pub me: Option<Me>,
    pub last_event: Option<SystemTime>,
    /// The last connection error, plain words; cleared once connected again.
    pub error: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Slack answered `ok: false`; this is its error code (e.g. `invalid_auth`, `channel_not_found`).
    #[error("Slack said {0}")]
    Slack(String),
    /// HTTP 429 with a wait longer than we retry for.
    #[error("rate limited by Slack (retry after {}s)", .0.as_secs())]
    RateLimited(Duration),
    #[error("HTTP: {0}")]
    Http(#[from] reqwest::Error),
    /// The Socket Mode WebSocket failed or Slack spoke out of turn.
    #[error("socket: {0}")]
    Socket(String),
    /// Slack's answer wasn't what we expected.
    #[error("unexpected answer from Slack: {0}")]
    Decode(#[from] serde_json::Error),
}

impl From<tokio_tungstenite::tungstenite::Error> for Error {
    fn from(e: tokio_tungstenite::tungstenite::Error) -> Self {
        Error::Socket(e.to_string())
    }
}

impl Error {
    /// Slack's error code, when Slack answered `ok: false`.
    pub fn code(&self) -> Option<&str> {
        match self {
            Error::Slack(code) => Some(code),
            _ => None,
        }
    }

    /// The error in plain words, for a person.
    pub fn plain(&self) -> String {
        match self {
            Error::Slack(code) => match code.as_str() {
                "invalid_auth"
                | "not_authed"
                | "token_revoked"
                | "token_expired"
                | "account_inactive"
                | "not_allowed_token_type" => format!("Slack rejected the token ({code})"),
                "missing_scope" => "the token lacks a scope the app needs (missing_scope)".into(),
                "ratelimited" => "Slack is rate limiting us (ratelimited)".into(),
                _ => format!("Slack said {code}"),
            },
            Error::RateLimited(wait) => format!("Slack is rate limiting us; try again in {}s", wait.as_secs()),
            Error::Http(e) if e.is_timeout() => "Slack didn't answer in time".into(),
            Error::Http(e) if e.is_connect() => "couldn't reach Slack (offline?)".into(),
            Error::Http(e) => format!("talking to Slack failed: {e}"),
            Error::Socket(e) => format!("the Slack connection failed: {e}"),
            Error::Decode(_) => "Slack answered something unexpected".into(),
        }
    }
}

/// The app manifest to create the Slack app from (JSON value). `name` is the app's name.
///
/// User scopes only (no bot user): the app reads and writes as the user who installs it.
/// Events come over Socket Mode, so there is no request URL.
pub fn manifest(name: &str) -> serde_json::Value {
    // Slack caps the display name at 35 characters.
    let name: String = name.trim().chars().take(35).collect();
    serde_json::json!({
        "display_information": {
            "name": name,
            "description": "Brings the Slack messages that need you to monism, and replies as you.",
        },
        "oauth_config": {
            "scopes": {
                "user": [
                    "channels:history",
                    "groups:history",
                    "im:history",
                    "mpim:history",
                    "channels:read",
                    "groups:read",
                    "im:read",
                    "mpim:read",
                    "users:read",
                    "chat:write",
                    "im:write",
                    "mpim:write",
                    "search:read",
                ],
            },
        },
        "settings": {
            "event_subscriptions": {
                "user_events": ["message.channels", "message.groups", "message.im", "message.mpim"],
            },
            "org_deploy_enabled": false,
            "socket_mode_enabled": true,
            "token_rotation_enabled": false,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_round_trip_with_private_permissions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/slack.json");
        assert_eq!(Tokens::load(&path).unwrap(), None);
        let tokens = Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
        tokens.save(&path).unwrap();
        assert_eq!(Tokens::load(&path).unwrap(), Some(tokens));
        #[cfg(unix)]
        let mode = || {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(mode(), 0o600);
            // Overwriting a file someone loosened leaves it private again.
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        let again = Tokens { user: "xoxp-2".into(), app: "xapp-2".into() };
        again.save(&path).unwrap();
        assert_eq!(Tokens::load(&path).unwrap(), Some(again));
        #[cfg(unix)]
        assert_eq!(mode(), 0o600);
    }

    #[test]
    fn tokens_bad_json_is_invalid_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("slack.json");
        std::fs::write(&path, "{\"user\": 1}").unwrap();
        assert_eq!(Tokens::load(&path).unwrap_err().kind(), ErrorKind::InvalidData);
    }

    #[test]
    fn tokens_debug_hides_secrets() {
        let tokens = Tokens { user: "xoxp-123-secret".into(), app: "xapp-1-secret".into() };
        let shown = format!("{tokens:?}");
        assert!(!shown.contains("secret"), "{shown}");
        assert!(shown.contains("xoxp-…") && shown.contains("xapp-…"), "{shown}");
    }

    #[test]
    fn manifest_has_user_scopes_user_events_and_socket_mode() {
        let m = manifest("monism");
        assert_eq!(m["display_information"]["name"], "monism");
        let scopes: Vec<&str> =
            m["oauth_config"]["scopes"]["user"].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
        for scope in ["channels:history", "im:history", "mpim:history", "groups:history", "users:read", "chat:write"] {
            assert!(scopes.contains(&scope), "{scope}");
        }
        assert!(m["oauth_config"]["scopes"].get("bot").is_none());
        assert!(m.get("features").is_none(), "no bot user");
        assert_eq!(m["settings"]["socket_mode_enabled"], true);
        assert_eq!(m["settings"]["token_rotation_enabled"], false);
        assert_eq!(m["settings"]["event_subscriptions"]["user_events"].as_array().unwrap().len(), 4);
        assert!(m["settings"]["event_subscriptions"].get("request_url").is_none());
        assert_eq!(manifest(&"x".repeat(50))["display_information"]["name"].as_str().unwrap().len(), 35);
    }

    #[test]
    fn errors_in_plain_words() {
        assert_eq!(Error::Slack("invalid_auth".into()).plain(), "Slack rejected the token (invalid_auth)");
        assert_eq!(Error::Slack("channel_not_found".into()).code(), Some("channel_not_found"));
        assert_eq!(Error::Socket("closed".into()).code(), None);
    }
}
