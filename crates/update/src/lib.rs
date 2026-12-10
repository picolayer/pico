//! Pico's updates. A release is announced by a manifest ([`Manifest`], `latest.json`) at a feed
//! URL: its version, its notes, and for each kind of Mac a zip of the app and the zip's minisign
//! signature. An update is taken only when the zip is signed with the key built into this app,
//! and the app inside is this app (same bundle id) at the version announced; then it replaces
//! the running app in place, and starts again on the next launch.
//!
//! The feed and the key are set with the first release (`docs/releasing.md`); until then
//! [`Source::published`] is `None` and there's nothing to check. `PICO_UPDATE_FEED` and
//! `PICO_UPDATE_KEY` point a build somewhere else, to try a release before it's out.
//!
//! Everything here blocks: call it off the UI thread.

use semver::Version;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where releases are announced: set with the first release.
const FEED: Option<&str> = None;
/// The public half of the key releases are signed with (minisign, base64): set with the first
/// release, and kept for good, since builds out there only trust this key.
const KEY: Option<&str> = None;

/// The release announcement at the feed URL.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: Version,
    /// What's new, in Markdown.
    #[serde(default)]
    pub notes: String,
    /// The build for each kind of Mac, by [`platform`].
    pub platforms: BTreeMap<String, Download>,
}

/// One build: where its zip is, and the zip's minisign signature (the `.minisig` file's text).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Download {
    pub url: String,
    pub signature: String,
}

/// This kind of machine, as the manifest names it: `macos-aarch64`, `macos-x86_64`.
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// A feed to check, and the key its releases must be signed with.
#[derive(Clone, Debug)]
pub struct Source {
    pub feed: String,
    pub key: String,
}

impl Source {
    /// Where this build looks for releases, if anywhere yet.
    pub fn published() -> Option<Source> {
        let feed = std::env::var("PICO_UPDATE_FEED").ok().or_else(|| FEED.map(str::to_owned))?;
        let key = std::env::var("PICO_UPDATE_KEY").ok().or_else(|| KEY.map(str::to_owned))?;
        Some(Source { feed, key })
    }
}

/// Why an update didn't happen.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the release feed didn't answer: {0}")]
    Feed(String),
    #[error("the release announcement can't be read: {0}")]
    Manifest(String),
    #[error("there's no build of {version} for this Mac ({platform})")]
    NoBuild { version: Version, platform: String },
    #[error("the download failed: {0}")]
    Download(String),
    #[error("the download isn't signed with Pico's key: {0}")]
    Signature(String),
    #[error("the download isn't the app announced: {0}")]
    Bundle(String),
    #[error("{0}")]
    Io(#[from] io::Error),
}

/// What the feed says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Check {
    UpToDate,
    Available(Release),
}

/// A newer release, with this Mac's build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub notes: String,
    download: Download,
}

/// A release downloaded, checked and unpacked, ready to replace the running app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub version: Version,
    bundle: PathBuf,
}

/// Checks the feed for this app and fetches what it announces.
pub struct Updater {
    source: Source,
    current: Version,
    bundle_id: String,
    /// Where downloads are kept until they're installed: emptied by each download.
    dir: PathBuf,
    agent: ureq::Agent,
}

impl Updater {
    /// Updates from `source` for the app `bundle_id` at version `current`, downloading into `dir`.
    pub fn new(source: Source, current: Version, bundle_id: impl Into<String>, dir: impl Into<PathBuf>) -> Updater {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(std::time::Duration::from_secs(10)))
            .build()
            .into();
        Updater { source, current, bundle_id: bundle_id.into(), dir: dir.into(), agent }
    }

    /// Whether the feed has a newer version than this one, with a build for this Mac.
    pub fn check(&self) -> Result<Check, Error> {
        let mut r = self.agent.get(&self.source.feed).call().map_err(|e| Error::Feed(e.to_string()))?;
        if !r.status().is_success() {
            return Err(Error::Feed(r.status().to_string()));
        }
        let text = r.body_mut().read_to_string().map_err(|e| Error::Feed(e.to_string()))?;
        let manifest: Manifest = serde_json::from_str(&text).map_err(|e| Error::Manifest(e.to_string()))?;
        if manifest.version <= self.current {
            return Ok(Check::UpToDate);
        }
        let platform = platform();
        let Some(download) = manifest.platforms.get(&platform).cloned() else {
            return Err(Error::NoBuild { version: manifest.version, platform });
        };
        Ok(Check::Available(Release { version: manifest.version, notes: manifest.notes, download }))
    }

    /// Download `release`, check its signature and that it holds this app at that version, and
    /// unpack it, ready to install.
    pub fn download(&self, release: &Release) -> Result<Staged, Error> {
        // Whatever an earlier download left goes; there's one update at a time.
        if self.dir.exists() {
            std::fs::remove_dir_all(&self.dir)?;
        }
        let unpacked = self.dir.join(release.version.to_string());
        std::fs::create_dir_all(&unpacked)?;
        let zip = self.dir.join("update.zip");
        let mut r = self.agent.get(&release.download.url).call().map_err(|e| Error::Download(e.to_string()))?;
        if !r.status().is_success() {
            return Err(Error::Download(r.status().to_string()));
        }
        io::copy(&mut r.body_mut().as_reader(), &mut std::fs::File::create(&zip)?)
            .map_err(|e| Error::Download(e.to_string()))?;

        verify(&std::fs::read(&zip)?, &release.download.signature, &self.source.key)?;
        run(Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&zip).arg(&unpacked))
            .map_err(|e| Error::Bundle(format!("can't unzip it: {e}")))?;
        std::fs::remove_file(&zip)?;

        let mut apps = std::fs::read_dir(&unpacked)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "app"));
        let (Some(bundle), None) = (apps.next(), apps.next()) else {
            return Err(Error::Bundle("it should hold one app".into()));
        };
        let id = info(&bundle, "CFBundleIdentifier")?;
        if id != self.bundle_id {
            return Err(Error::Bundle(format!("it's {id}, not {}", self.bundle_id)));
        }
        let version = info(&bundle, "CFBundleShortVersionString")?;
        if version != release.version.to_string() {
            return Err(Error::Bundle(format!("it's version {version}, not {}", release.version)));
        }
        Ok(Staged { version: release.version.clone(), bundle })
    }
}

impl Staged {
    /// Put this version where `app` is, the app that's running, keeping the old one until the new
    /// one is in place (and putting it back if that fails). The running app carries on as it was
    /// until it's started again ([`relaunch`]).
    pub fn install(&self, app: &Path) -> Result<(), Error> {
        let (Some(parent), Some(name)) = (app.parent(), app.file_name()) else {
            return Err(Error::Bundle(format!("{} isn't an app's path", app.display())));
        };
        let name = name.to_string_lossy();
        let incoming = parent.join(format!(".{name}.incoming"));
        let outgoing = parent.join(format!(".{name}.outgoing"));
        for leftover in [&incoming, &outgoing] {
            if leftover.exists() {
                std::fs::remove_dir_all(leftover)?;
            }
        }
        // Moved when it's on the same disk; copied (keeping signatures and links) when it isn't.
        if std::fs::rename(&self.bundle, &incoming).is_err() {
            run(Command::new("/usr/bin/ditto").arg(&self.bundle).arg(&incoming))?;
        }
        std::fs::rename(app, &outgoing)?;
        if let Err(e) = std::fs::rename(&incoming, app) {
            let _ = std::fs::rename(&outgoing, app);
            return Err(e.into());
        }
        if let Err(e) = std::fs::remove_dir_all(&outgoing) {
            tracing::warn!("the old version stays at {}: {e}", outgoing.display());
        }
        Ok(())
    }
}

/// Check `data` against `signature` (a `.minisig` file's text) and `key` (minisign, base64).
pub fn verify(data: &[u8], signature: &str, key: &str) -> Result<(), Error> {
    let key = minisign_verify::PublicKey::from_base64(key).map_err(|e| Error::Signature(format!("the key: {e}")))?;
    let signature =
        minisign_verify::Signature::decode(signature).map_err(|e| Error::Signature(format!("the signature: {e}")))?;
    key.verify(data, &signature, false).map_err(|e| Error::Signature(e.to_string()))
}

/// The app bundle this process runs from, if it runs from one (not from a build folder).
pub fn running_app() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().find(|p| p.extension().is_some_and(|x| x == "app")).map(Path::to_path_buf)
}

/// Open `app` once this process has exited: call it, then quit.
pub fn relaunch(app: &Path) -> io::Result<()> {
    Command::new("/bin/sh")
        .args(["-c", r#"while kill -0 "$0" 2>/dev/null; do sleep 0.1; done; exec /usr/bin/open "$1""#])
        .arg(std::process::id().to_string())
        .arg(app)
        .spawn()
        .map(drop)
}

/// A key from `app`'s Info.plist.
pub fn info(app: &Path, key: &str) -> Result<String, Error> {
    let plist = app.join("Contents/Info.plist");
    let out = Command::new("/usr/bin/plutil").args(["-extract", key, "raw", "-o", "-"]).arg(&plist).output()?;
    if !out.status.success() {
        return Err(Error::Bundle(format!("its Info.plist has no {key}")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Run `cmd`, failing with what it wrote if it fails.
fn run(cmd: &mut Command) -> io::Result<()> {
    let out = cmd.output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_string()))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]
    use super::*;

    #[test]
    fn this_mac_is_named_as_the_manifest_names_it() {
        let p = platform();
        assert!(p == "macos-aarch64" || p == "macos-x86_64", "{p}");
    }

    #[test]
    fn the_manifest_reads_back_as_written() {
        let m = Manifest {
            version: "0.2.0-alpha.1".parse().unwrap(),
            notes: "Settings".into(),
            platforms: BTreeMap::from([(
                "macos-aarch64".into(),
                Download { url: "https://example.com/Pico.zip".into(), signature: "sig".into() },
            )]),
        };
        let text = serde_json::to_string(&m).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&text).unwrap(), m);
    }

    #[test]
    fn versions_order_as_semver_says_alphas_included() {
        let v = |s: &str| s.parse::<Version>().unwrap();
        assert!(v("0.1.0-alpha.2") > v("0.1.0-alpha.1"));
        assert!(v("0.1.0-alpha.10") > v("0.1.0-alpha.9"));
        assert!(v("0.1.0") > v("0.1.0-alpha.10"));
    }

    #[test]
    fn a_signature_that_doesnt_parse_is_refused() {
        let key = "RWQf6LRCGA9i59SLOFxz6NxvASXDJeRtuZykwQepbDEGt87ig1BNpWaE";
        assert!(matches!(verify(b"data", "not a signature", key), Err(Error::Signature(_))));
    }
}
