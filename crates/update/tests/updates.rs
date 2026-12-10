//! End to end: releases packaged by `pico-release` as they will be for real, served over HTTP, and
//! an installed app updated from them; and the releases an app must refuse.

#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

use minisign::KeyPair;
use pico_update::{Check, Error, Source, Updater};
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

const ID: &str = "com.picolayer.pico-next";

/// A stand-in for the app: its Info.plist, and an executable that says its version.
fn app(dir: &Path, id: &str, version: &str) -> PathBuf {
    let app = dir.join("Pico Next.app");
    std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    std::fs::write(
        app.join("Contents/Info.plist"),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>{id}</string>
<key>CFBundleShortVersionString</key><string>{version}</string>
</dict></plist>"#
        ),
    )
    .unwrap();
    std::fs::write(app.join("Contents/MacOS/pico"), version).unwrap();
    app
}

/// Serve the files in `dir` over HTTP on this machine; the base URL.
fn serve(dir: &Path) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let dir = dir.to_path_buf();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut line = String::new();
            let _ = BufReader::new(&stream).read_line(&mut line);
            let path = line.split_whitespace().nth(1).unwrap_or("/").trim_start_matches('/').replace("%20", " ");
            let _ = match std::fs::read(dir.join(path)) {
                Ok(body) => {
                    write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
                        .and_then(|()| stream.write_all(&body))
                }
                Err(_) => write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
            };
        }
    });
    base
}

struct World {
    _root: tempfile::TempDir,
    installed: PathBuf,
    builds: PathBuf,
    served: PathBuf,
    cache: PathBuf,
    base: String,
}

/// Pico Next 0.1.0 installed, and an empty release server.
fn world() -> World {
    let root = tempfile::tempdir().unwrap();
    let r = root.path();
    let installed = app(&r.join("Applications"), ID, "0.1.0");
    let served = r.join("served");
    std::fs::create_dir_all(&served).unwrap();
    let base = serve(&served);
    World { installed, builds: r.join("builds"), served, cache: r.join("cache"), base, _root: root }
}

impl World {
    /// Release `version` of the app `id`, signed with `keys`.
    fn release(&self, id: &str, version: &str, keys: &KeyPair) {
        let build = app(&self.builds.join(version), id, version);
        pico_release::package(&build, &self.base, "What's new", &keys.sk, &self.served).unwrap();
    }

    fn updater(&self, current: &str, trusted: &KeyPair) -> Updater {
        let source = Source { feed: format!("{}/latest.json", self.base), key: trusted.pk.to_base64() };
        Updater::new(source, current.parse().unwrap(), ID, &self.cache)
    }

    fn installed_version(&self) -> String {
        std::fs::read_to_string(self.installed.join("Contents/MacOS/pico")).unwrap()
    }
}

fn keys() -> KeyPair {
    KeyPair::generate_unencrypted_keypair().unwrap()
}

#[test]
fn a_newer_signed_release_is_downloaded_checked_and_swapped_in_for_the_installed_app() {
    let w = world();
    let k = keys();
    w.release(ID, "0.2.0", &k);
    let updater = w.updater("0.1.0", &k);

    let Check::Available(release) = updater.check().unwrap() else { panic!("0.2.0 is newer") };
    assert_eq!((release.version.to_string().as_str(), release.notes.as_str()), ("0.2.0", "What's new"));
    let staged = updater.download(&release).unwrap();
    assert_eq!(w.installed_version(), "0.1.0", "nothing changes until it's installed");
    staged.install(&w.installed).unwrap();

    assert_eq!(w.installed_version(), "0.2.0");
    assert_eq!(pico_update::info(&w.installed, "CFBundleShortVersionString").unwrap(), "0.2.0");
    let leftovers: Vec<_> = std::fs::read_dir(w.installed.parent().unwrap()).unwrap().filter_map(Result::ok).collect();
    assert_eq!(leftovers.len(), 1, "only the app is left where it's installed");
}

#[test]
fn the_same_or_an_older_release_is_up_to_date() {
    let w = world();
    let k = keys();
    w.release(ID, "0.2.0", &k);
    assert_eq!(w.updater("0.2.0", &k).check().unwrap(), Check::UpToDate);
    assert_eq!(w.updater("0.3.0-alpha.1", &k).check().unwrap(), Check::UpToDate);
}

#[test]
fn a_release_signed_with_another_key_is_refused_and_the_app_stays() {
    let w = world();
    w.release(ID, "0.2.0", &keys());
    let updater = w.updater("0.1.0", &keys());
    let Check::Available(release) = updater.check().unwrap() else { panic!("announced") };
    assert!(matches!(updater.download(&release), Err(Error::Signature(_))));
    assert_eq!(w.installed_version(), "0.1.0");
}

#[test]
fn a_signed_zip_of_another_app_is_refused() {
    let w = world();
    let k = keys();
    w.release("com.example.other", "0.2.0", &k);
    let updater = w.updater("0.1.0", &k);
    let Check::Available(release) = updater.check().unwrap() else { panic!("announced") };
    let e = updater.download(&release).unwrap_err();
    assert!(matches!(e, Error::Bundle(_)), "{e}");
}

#[test]
fn an_old_signed_build_announced_as_newer_is_refused() {
    let w = world();
    let k = keys();
    w.release(ID, "0.2.0", &k);
    // Someone who controls the feed (not the key) offers 0.2.0 as 0.3.0.
    let latest = w.served.join("latest.json");
    let text = std::fs::read_to_string(&latest).unwrap().replace("\"0.2.0\"", "\"0.3.0\"");
    std::fs::write(&latest, text).unwrap();
    let updater = w.updater("0.1.0", &k);
    let Check::Available(release) = updater.check().unwrap() else { panic!("announced") };
    let e = updater.download(&release).unwrap_err();
    assert!(e.to_string().contains("version 0.2.0, not 0.3.0"), "{e}");
}

#[test]
fn a_release_without_a_build_for_this_mac_says_so() {
    let w = world();
    let k = keys();
    w.release(ID, "0.2.0", &k);
    let latest = w.served.join("latest.json");
    let text = std::fs::read_to_string(&latest).unwrap().replace(&pico_update::platform(), "windows-x86_64");
    std::fs::write(&latest, text).unwrap();
    assert!(matches!(w.updater("0.1.0", &k).check(), Err(Error::NoBuild { .. })));
}

#[test]
fn a_feed_that_isnt_there_says_so() {
    let w = world();
    assert!(matches!(w.updater("0.1.0", &keys()).check(), Err(Error::Feed(_))));
}
