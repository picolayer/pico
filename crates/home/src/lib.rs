//! Where monism keeps its files: `$MONISM_HOME`, or the platform data directory
//! (`~/Library/Application Support/monism` on macOS).
//!
//! - `monism.db`   the store (only the daemon opens it)
//! - `token`       the API token (mode 0600); the CLI reads it
//! - `devices.json` the phones linked to this Mac (their tokens hashed; mode 0600)
//! - `monism.toml` optional config, see `monism_core::Config`
//! - `logs/`       the daemon's log, `daemon.YYYY-MM-DD.log` (JSON lines, kept 14 days)
//!
//! Files you attach to messages live beside it, in `monism-attachments/` (see [`attachments`]).
//!
//! The daemon and the CLI use it as `monism_daemon::paths`; the desktop app uses it directly.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const DEFAULT_PORT: u16 = 7517;

pub fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("MONISM_HOME") {
        return PathBuf::from(h);
    }
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("monism")
}

pub fn db() -> PathBuf {
    home().join("monism.db")
}

pub fn config() -> PathBuf {
    home().join("monism.toml")
}

/// The phones linked to this Mac, their tokens hashed (Settings → Phone).
pub fn devices() -> PathBuf {
    home().join("devices.json")
}

/// Push keys for Apple's push service (`monism push key`), one per service: phones'
/// notifications are signed with them. Readable by you alone.
pub fn push_keys() -> PathBuf {
    home().join("push")
}

/// Slack's tokens (`monism slack connect`): only on this machine, readable by you alone.
pub fn slack_tokens() -> PathBuf {
    home().join("slack.json")
}

/// The Slack threads you're in, so replies in them come to you.
pub fn slack_threads() -> PathBuf {
    home().join("slack-threads.json")
}

/// Files you attach to messages, one folder each. Beside monism's own folder, not in it: the
/// lead never reads that one (it holds the token and Slack's tokens), and it has to read these.
/// Where tasks keep what they make for you (write-ups, reports, data): a folder each, kept, so
/// you (and monism) can come back to them. Not `/tmp`.
pub fn work() -> PathBuf {
    home().join("work")
}

pub fn attachments() -> PathBuf {
    let home = home();
    let name = home.file_name().map_or_else(|| "monism".into(), |n| n.to_string_lossy().into_owned());
    home.with_file_name(format!("{name}-attachments"))
}

/// The daemon's own log files (JSON lines, one file a day).
pub fn logs() -> PathBuf {
    home().join("logs")
}

/// The API token if there is one (`$MONISM_TOKEN`, or the token file), without creating it.
/// For clients that must not invent a token the daemon doesn't know (the desktop app).
pub fn existing_token() -> Option<String> {
    if let Ok(t) = std::env::var("MONISM_TOKEN") {
        return Some(t);
    }
    let t = std::fs::read_to_string(home().join("token")).ok()?;
    let t = t.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// The API token, created on first use. Created with mode 0600 in one step (never briefly
/// readable by others); if the daemon and the CLI race to create it, both end up with the winner's.
pub fn token() -> std::io::Result<String> {
    if let Ok(t) = std::env::var("MONISM_TOKEN") {
        return Ok(t);
    }
    let path = home().join("token");
    match std::fs::read_to_string(&path) {
        Ok(t) => return Ok(t.trim().to_string()),
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
        Err(_) => {}
    }
    std::fs::create_dir_all(home())?;
    let token = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    match options.open(&path) {
        Ok(mut f) => {
            f.write_all(token.as_bytes())?;
            Ok(token)
        }
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(std::fs::read_to_string(&path)?.trim().to_string()),
        Err(e) => Err(e),
    }
}

/// Base URL the CLI talks to: `$MONISM_URL`, or localhost on the default port.
pub fn url() -> String {
    std::env::var("MONISM_URL").unwrap_or_else(|_| format!("http://127.0.0.1:{DEFAULT_PORT}"))
}

/// Replace `path` with `bytes`: written to a sibling temp file (mode 0600) and renamed over, so a
/// reader never sees half a file and the contents are never readable by others.
pub fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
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
