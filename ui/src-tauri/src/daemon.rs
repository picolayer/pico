//! Pico's daemon, carried in the app (`Contents/MacOS/pico`, put there by
//! `scripts/bundle-daemon.sh`) and run by launchd as the app's own login item: the app registers
//! the agent in it (`Contents/Library/LaunchAgents/com.picolayer.pico.plist`) with
//! ServiceManagement's `SMAppService`, so System Settings → General → Login Items shows it as Pico,
//! with Pico's icon, and its switch there turns it off and on. It starts at login, comes back if it
//! stops, and keeps running when the app quits (it's what watches Slack and runs the work). Each
//! time the app starts it checks the agent is registered and running, and when the app is new (an
//! update, a reinstall, a build) registers it again, which restarts the daemon from it.
//!
//! The agent's plist is fixed (it's signed with the app), so the daemon sets itself up: your login
//! shell's `PATH`, and what it prints in `logs/` (`PICO_LAUNCHD`, `pico serve`). Watching it is as
//! ever: `logs/daemon.YYYY-MM-DD.log` (JSON lines), `pico log`, `logs/daemon.stderr.log` (what it
//! printed before it could log), and launchd's record (`launchctl print gui/$UID/com.picolayer.pico`).
//!
//! `PICO_DAEMON=external` leaves the daemon to you (`pico serve` in a terminal); so does a daemon
//! already running that launchd didn't start, and `PICO_URL` naming another machine's (the daemon
//! installed on its own there, from the release's `pico` archive).

// ServiceManagement's calls are `unsafe` in its bindings; they're plain calls to the system.
#![allow(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, UNIX_EPOCH};

pub const LABEL: &str = "com.picolayer.pico";

/// What the app did about the daemon, for Settings.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Daemon {
    /// launchd runs the app's own daemon.
    pub managed: bool,
    /// macOS asks you to allow it first (Login Items).
    pub needs_approval: bool,
    /// In a few words: what was done, or why not.
    pub status: String,
    /// The daemon in the app, when there is one.
    pub program: Option<String>,
    /// Where it logs.
    pub logs: String,
}

/// The daemon this app carries: only from an installed app (a build run from `target/` in
/// development has none, and leaves the daemon to you).
pub fn bundled() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if !dir.ends_with("Contents/MacOS") {
        return None;
    }
    let pico = dir.join("pico");
    pico.metadata().is_ok_and(|m| m.is_file() && m.len() > 0).then_some(pico)
}

fn logs() -> PathBuf {
    pico_home::home().join("logs")
}

fn domain() -> String {
    let uid = Command::new("/usr/bin/id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    format!("gui/{}", uid.unwrap_or_default())
}

fn launchctl(args: &[&str]) -> bool {
    Command::new("/bin/launchctl")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn loaded() -> bool {
    launchctl(&["print", &format!("{}/{LABEL}", domain())])
}

/// Something answers on the daemon's port.
fn answering() -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], pico_home::DEFAULT_PORT));
    std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok()
}

/// The build the daemon was last started from (see [`build_of`]).
fn started_build() -> PathBuf {
    pico_home::home().join("daemon.build")
}

/// Set the daemon up (see the module's doc). Can take a few seconds: off the main thread.
pub fn ensure() -> Daemon {
    let logs = logs();
    let report = |managed, status: &str, program: Option<&Path>| Daemon {
        managed,
        needs_approval: false,
        status: status.into(),
        program: program.map(|p| p.display().to_string()),
        logs: logs.display().to_string(),
    };
    if std::env::var("PICO_DAEMON").is_ok_and(|v| v == "external") {
        return report(false, "Left to you (PICO_DAEMON=external)", None);
    }
    // A daemon on another machine (a Linux box, say): nothing to run here.
    if let Ok(url) = std::env::var("PICO_URL")
        && !(url.contains("://127.0.0.1") || url.contains("://localhost"))
    {
        return report(false, &format!("Using the daemon at {url} (PICO_URL)"), None);
    }
    let Some(pico) = bundled() else {
        return report(false, "Not an installed app: run the daemon yourself (pico serve)", None);
    };
    if !loaded() && answering() {
        return report(false, "A daemon you started is running: quit it, then reopen Pico to run its own", Some(&pico));
    }
    forget_own_agent();
    let build = build_of(&pico);
    let was = std::fs::read_to_string(started_build()).unwrap_or_default();
    let done = match login_item::status() {
        login_item::Status::Enabled if was == build && loaded() => report(true, "Running from this app", Some(&pico)),
        // The app is new (or launchd let the agent go): the daemon in it takes over, registered
        // again (unregistering stops the old one with SIGTERM: work in flight is kept for the
        // next). A restart isn't enough: launchd holds the agent to the app it was registered from,
        // and won't start another's (the kernel: "Constraint not matched").
        login_item::Status::Enabled => match renew() {
            Ok(()) => report(true, "Restarted from this app (new build)", Some(&pico)),
            Err(e) => report(false, &format!("macOS wouldn't run the new build: {e}"), Some(&pico)),
        },
        login_item::Status::RequiresApproval => Daemon {
            needs_approval: true,
            ..report(false, "Allow Pico in System Settings → General → Login Items", Some(&pico))
        },
        // Not found is also what macOS says of an agent it's never been asked to run: register.
        login_item::Status::NotRegistered | login_item::Status::NotFound => match login_item::register() {
            Ok(()) if login_item::status() == login_item::Status::RequiresApproval => Daemon {
                needs_approval: true,
                ..report(false, "Allow Pico in System Settings → General → Login Items", Some(&pico))
            },
            Ok(()) => report(true, "Started from this app", Some(&pico)),
            Err(e) => report(false, &format!("macOS wouldn't run it: {e}"), Some(&pico)),
        },
    };
    if done.managed {
        let _ = std::fs::write(started_build(), &build);
    }
    done
}

/// Pico before 0.1.0-alpha.12 wrote its agent into `~/Library/LaunchAgents` itself, which Login
/// Items shows as a bare program: it goes, for the app's own.
fn forget_own_agent() {
    let Some(home) = std::env::var_os("HOME") else { return };
    let old = PathBuf::from(home).join(format!("Library/LaunchAgents/{LABEL}.plist"));
    if old.exists() {
        launchctl(&["bootout", &format!("{}/{LABEL}", domain())]);
        let _ = std::fs::remove_file(old);
        // launchd lets the label go once the old daemon has stopped.
        for _ in 0..40 {
            if !loaded() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
}

/// Register the agent again, for a new build: unregistering stops the old daemon, and launchd
/// takes the new app's signature when it's registered.
fn renew() -> Result<(), String> {
    // Not registered any more is fine: it's registered below.
    let _ = login_item::unregister();
    for _ in 0..40 {
        if !loaded() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    login_item::register()
}

/// Stop and start it again (Settings → Developer).
pub fn restart() -> bool {
    launchctl(&["kickstart", "-k", &format!("{}/{LABEL}", domain())])
}

/// System Settings → General → Login Items, to allow it.
pub fn open_login_items() {
    login_item::open_settings();
}

/// Which build `pico` is: its size and time, so a new one (an update, a reinstall) restarts the
/// daemon.
fn build_of(pico: &Path) -> String {
    let meta = pico.metadata().ok();
    let size = meta.as_ref().map_or(0, std::fs::Metadata::len);
    let at =
        meta.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    format!("{size}-{at}")
}

/// The agent in the app, through `SMAppService`.
#[cfg(target_os = "macos")]
mod login_item {
    use objc2_foundation::NSString;
    use objc2_service_management::{SMAppService, SMAppServiceStatus};

    #[derive(Debug, PartialEq, Eq)]
    pub enum Status {
        NotRegistered,
        Enabled,
        RequiresApproval,
        NotFound,
    }

    fn service() -> objc2::rc::Retained<SMAppService> {
        let plist = NSString::from_str(&format!("{}.plist", super::LABEL));
        unsafe { SMAppService::agentServiceWithPlistName(&plist) }
    }

    pub fn status() -> Status {
        match unsafe { service().status() } {
            SMAppServiceStatus::Enabled => Status::Enabled,
            SMAppServiceStatus::RequiresApproval => Status::RequiresApproval,
            SMAppServiceStatus::NotFound => Status::NotFound,
            _ => Status::NotRegistered,
        }
    }

    pub fn register() -> Result<(), String> {
        unsafe { service().registerAndReturnError() }.map_err(|e| e.localizedDescription().to_string())
    }

    pub fn unregister() -> Result<(), String> {
        unsafe { service().unregisterAndReturnError() }.map_err(|e| e.localizedDescription().to_string())
    }

    pub fn open_settings() {
        unsafe { SMAppService::openSystemSettingsLoginItems() }
    }
}

/// Elsewhere (Linux) there are no login items: an app run there has no daemon in it
/// ([`bundled`] is a Mac app's), so none of this is reached; it only has to build.
#[cfg(not(target_os = "macos"))]
mod login_item {
    // Only matched on: macOS's says which.
    #[allow(dead_code)]
    #[derive(Debug, PartialEq, Eq)]
    pub enum Status {
        NotRegistered,
        Enabled,
        RequiresApproval,
        NotFound,
    }

    pub fn status() -> Status {
        Status::NotRegistered
    }

    pub fn register() -> Result<(), String> {
        Err("login items are macOS's".into())
    }

    pub fn unregister() -> Result<(), String> {
        Err("login items are macOS's".into())
    }

    pub fn open_settings() {}
}

/// `pico` on the command line: a link in `~/.local/bin` to the app's. Says how it went, and
/// whether `pico` now runs it (macOS has an editor called pico in `/usr/bin`).
pub fn install_cli() -> Result<String, String> {
    let pico = bundled().ok_or("Only an installed Pico has the command to link")?;
    let bin = PathBuf::from(std::env::var_os("HOME").ok_or("no HOME")?).join(".local/bin");
    std::fs::create_dir_all(&bin).map_err(|e| format!("Couldn't make {}: {e}", bin.display()))?;
    let link = bin.join("pico");
    if link.symlink_metadata().is_ok() {
        std::fs::remove_file(&link).map_err(|e| format!("Couldn't replace {}: {e}", link.display()))?;
    }
    std::os::unix::fs::symlink(&pico, &link).map_err(|e| format!("Couldn't link {}: {e}", link.display()))?;
    let path = pico_home::login_env().into_iter().find(|(k, _)| *k == "PATH").map(|(_, v)| v).unwrap_or_default();
    let first = std::env::split_paths(&path).find(|d| d.join("pico").exists());
    Ok(match first {
        Some(d) if d == bin => format!("Linked {}: pico runs Pico's", link.display()),
        Some(d) => {
            format!(
                "Linked {}, but {} comes first in your PATH: put ~/.local/bin before it",
                link.display(),
                d.display()
            )
        }
        None => format!("Linked {}: add ~/.local/bin to your PATH", link.display()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_s_agent_runs_its_daemon_and_keeps_it_running() {
        let plist = include_str!("../launchd/com.picolayer.pico.plist");
        assert!(plist.contains(&format!("<string>{LABEL}</string>")));
        assert!(plist.contains("<key>BundleProgram</key>\n    <string>Contents/MacOS/pico</string>"));
        assert!(plist.contains("<string>serve</string>"));
        assert!(plist.contains("<key>PICO_LAUNCHD</key>\n        <string>1</string>"), "the daemon sets itself up");
        assert!(plist.contains("<key>KeepAlive</key>\n    <true/>"));
        let conf = include_str!("../tauri.conf.json");
        assert!(
            conf.contains(r#""Library/LaunchAgents/com.picolayer.pico.plist": "launchd/com.picolayer.pico.plist""#)
        );
    }

    #[test]
    fn a_build_run_from_target_has_no_daemon_to_manage() {
        assert!(bundled().is_none(), "tests run from target/, not an app");
    }
}
