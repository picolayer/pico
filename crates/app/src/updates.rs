//! Updates in the app: looking for a new version (when asked, and every few hours while
//! `[updates] automatic` is on), downloading it in the background, and restarting into it. Where
//! that stands is the [`Updates`] global, which Settings and the menus show.

use crate::config::Config;
use crate::time;
use gpui_kit::{App, AppContext as _, Global, SharedString};
use pico_update::{Check, Source, Staged, Updater};
use semver::Version;
use std::path::PathBuf;
use std::time::Duration;

/// The app's bundle id; an update must carry the same.
pub const BUNDLE_ID: &str = "com.picolayer.pico-next";

/// How long after starting the first automatic check waits, and then between checks.
const FIRST_CHECK: Duration = Duration::from_secs(30);
const EVERY: Duration = Duration::from_secs(6 * 3600);

/// This build's version.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Where updates stand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    NotChecked,
    /// This build doesn't know where releases are yet: they start with the first one.
    NotPublished,
    Checking,
    /// Up to date, as of then (ms since the epoch).
    UpToDate(i64),
    Downloading(Version),
    /// Downloaded and checked: a restart installs it.
    Ready(Version),
    /// Being put in place of this app, which then starts again.
    Installing(Version),
    /// Out, but this copy runs from a build folder, not an app it could replace.
    Out(Version),
    Failed(SharedString),
}

impl Status {
    /// Checking or downloading: wait for it.
    pub fn busy(&self) -> bool {
        matches!(self, Status::Checking | Status::Downloading(_) | Status::Installing(_))
    }

    /// Where it stands, as a sentence.
    pub fn label(&self, now: i64) -> String {
        match self {
            Status::NotChecked => "Not checked yet.".into(),
            Status::NotPublished => "Updates start with the first release.".into(),
            Status::Checking => "Checking…".into(),
            Status::UpToDate(at) => match time::ago(*at, now).as_str() {
                "now" => "Up to date.".into(),
                ago => format!("Up to date, as of {ago} ago."),
            },
            Status::Downloading(v) => format!("Downloading {v}…"),
            Status::Ready(v) => format!("{v} is ready: restart to update."),
            Status::Installing(v) => format!("Installing {v}…"),
            Status::Out(v) => format!("{v} is out; this build runs from a folder and can't install it."),
            Status::Failed(e) => format!("Couldn't update: {e}"),
        }
    }
}

/// Where updates stand, and the update downloaded, if one is.
#[derive(Default)]
pub struct Updates {
    pub status: Status,
    staged: Option<Staged>,
}

impl Global for Updates {}

/// Look for a new version now and, if there is one, download it, ready for a restart. Does
/// nothing while a check is under way or an update is ready.
pub fn check(cx: &mut App) {
    let status = &cx.default_global::<Updates>().status;
    if status.busy() || matches!(status, Status::Ready(_)) {
        return;
    }
    let Some(source) = Source::published() else {
        set(Status::NotPublished, None, cx);
        return;
    };
    let Ok(current) = Version::parse(version()) else {
        set(Status::Failed("this build's version isn't SemVer".into()), None, cx);
        return;
    };
    set(Status::Checking, None, cx);
    let updater = Updater::new(source, current, BUNDLE_ID, download_dir());
    cx.spawn(async move |cx| {
        let (updater, checked) = cx
            .background_spawn(async move {
                let checked = updater.check();
                (updater, checked)
            })
            .await;
        let release = match checked {
            Ok(Check::UpToDate) => return cx.update(|cx| set(Status::UpToDate(pico_protocol::now_ms()), None, cx)),
            Err(e) => return cx.update(|cx| set(Status::Failed(e.to_string().into()), None, cx)),
            Ok(Check::Available(release)) if pico_update::running_app().is_none() => {
                return cx.update(|cx| set(Status::Out(release.version), None, cx));
            }
            Ok(Check::Available(release)) => release,
        };
        cx.update(|cx| set(Status::Downloading(release.version.clone()), None, cx));
        let downloaded = cx.background_spawn(async move { updater.download(&release) }).await;
        cx.update(|cx| match downloaded {
            Ok(staged) => set(Status::Ready(staged.version.clone()), Some(staged), cx),
            Err(e) => set(Status::Failed(e.to_string().into()), None, cx),
        });
    })
    .detach();
}

/// Install the downloaded update in place of this app and start it again.
pub fn restart(cx: &mut App) {
    let Some(staged) = cx.try_global::<Updates>().and_then(|u| u.staged.clone()) else { return };
    let Some(app) = pico_update::running_app() else { return };
    let version = staged.version.clone();
    set(Status::Installing(version.clone()), None, cx);
    cx.spawn(async move |cx| {
        let installed = cx
            .background_spawn(async move {
                staged.install(&app)?;
                pico_update::relaunch(&app)?;
                Ok::<_, pico_update::Error>(())
            })
            .await;
        cx.update(|cx| match installed {
            Ok(()) => cx.quit(),
            Err(e) => set(Status::Failed(format!("{version} didn't install: {e}").into()), None, cx),
        });
    })
    .detach();
}

/// Check soon after starting, then every few hours, while `[updates] automatic` is on.
pub fn start(cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut wait = FIRST_CHECK;
        loop {
            cx.background_executor().timer(wait).await;
            wait = EVERY;
            cx.update(|cx| {
                if cx.try_global::<Config>().is_none_or(|c| c.updates.automatic) {
                    check(cx);
                }
            });
        }
    })
    .detach();
}

fn set(status: Status, staged: Option<Staged>, cx: &mut App) {
    cx.set_global(Updates { status, staged });
    cx.refresh_windows();
}

/// Where a download waits until it's installed.
fn download_dir() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("pico-next").join("updates")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_status_says_where_updates_stand() {
        let now = 10_000_000_000;
        let v: Version = "0.2.0".parse().unwrap_or_else(|_| Version::new(0, 2, 0));
        assert_eq!(Status::NotPublished.label(now), "Updates start with the first release.");
        assert_eq!(Status::UpToDate(now - 1_000).label(now), "Up to date.");
        assert_eq!(Status::UpToDate(now - 2 * 3_600_000).label(now), "Up to date, as of 2h ago.");
        assert_eq!(Status::Ready(v.clone()).label(now), "0.2.0 is ready: restart to update.");
        assert!(Status::Downloading(v).busy() && Status::Checking.busy());
        assert!(!Status::Failed("no network".into()).busy());
    }
}
