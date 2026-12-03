//! Where monism keeps its files: `$MONISM_HOME`, or the platform data directory
//! (`~/Library/Application Support/monism` on macOS).
//!
//! - `monism.db`   the store (only the daemon opens it)
//! - `token`       the API token (mode 0600); the CLI reads it
//! - `monism.toml` optional config, see `monism_core::Config`
//! - `logs/`       the daemon's log, `daemon.YYYY-MM-DD.log` (JSON lines, kept 14 days)
//!
//! The daemon and the CLI use it as `monism_daemon::paths`; the desktop app uses it directly.

use std::io::{ErrorKind, Write};
use std::path::PathBuf;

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
