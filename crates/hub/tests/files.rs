//! Behaviour: files attached to what you say (uploaded first, kept by their hash) and the people
//! and things it mentions. Each test is a story; its name says the behaviour.

#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

use pico_hub::{Hub, Kept, Refused, SayError};
use pico_protocol::{Attachment, EntityKey, Item, Key, Say, Text};
use std::io::Read as _;

fn key(s: &str) -> EntityKey {
    s.parse().unwrap()
}

/// A hub kept in `dir`, knowing Ana.
fn hub_in(dir: &std::path::Path) -> Hub {
    let hub = Hub::open(&dir.join("hub.db")).unwrap();
    hub.claim(
        serde_json::from_value(serde_json::json!({"key": "person:ana", "type": "person", "name": "Ana"})).unwrap(),
    )
    .unwrap();
    hub
}

/// What's in the hub's `files/`, by name.
fn kept(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir.join("files"))
        .map(|d| d.map(|e| e.unwrap().file_name().into_string().unwrap()).collect())
        .unwrap_or_default();
    names.sort();
    names
}

fn bytes_of(kept: Kept) -> Vec<u8> {
    match kept {
        Kept::File(mut f, _) => {
            let mut b = vec![];
            f.read_to_end(&mut b).unwrap();
            b
        }
        Kept::Bytes(b) => b.to_vec(),
    }
}

fn said(text: &str, files: Vec<Attachment>, about: &[&str]) -> Say {
    Say { text: text.into(), files, about: about.iter().map(|k| key(k)).collect(), ..Say::default() }
}

#[test]
fn a_file_uploaded_twice_is_kept_once_by_its_hash_and_read_back_whole() {
    let dir = tempfile::tempdir().unwrap();
    let hub = hub_in(dir.path());
    let png = b"\x89PNG not really".as_slice();
    let first = hub.upload("shot.png", Some("image/png"), png).unwrap();
    assert_eq!((&*first.name, first.bytes, &*first.kind), ("shot.png", png.len() as u64, "image/png"));
    assert_eq!(first.hash.to_string(), format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(png)));
    let again = hub.upload("copy.png", None, png).unwrap();
    assert_eq!(again.hash, first.hash, "the same bytes are the same file");
    assert_eq!(&*again.kind, "application/octet-stream", "no type said: not known");
    assert_eq!(kept(dir.path()), [first.hash.to_string()], "one file, and nothing left half-written");
    assert_eq!(bytes_of(hub.file(&first.hash).unwrap().unwrap()), png);
    assert!(hub.file(&"0".repeat(64).parse().unwrap()).unwrap().is_none());
}

#[test]
fn a_file_past_the_limit_is_refused_and_nothing_of_it_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let hub = hub_in(dir.path()).with_max_file(10);
    hub.upload("ten.txt", Some("text/plain"), b"0123456789".as_slice()).unwrap();
    let r = hub.upload("eleven.txt", Some("text/plain"), b"0123456789A".as_slice());
    assert!(matches!(r, Err(Refused::TooBig { max: 10 })), "{r:?}");
    assert_eq!(r.unwrap_err().to_string(), "a file is at most 10 bytes");
    assert_eq!(kept(dir.path()).len(), 1, "only the one that fit");
    let memory = Hub::in_memory().unwrap().with_max_file(10);
    assert!(matches!(memory.upload("a", None, b"0123456789A".as_slice()), Err(Refused::TooBig { .. })));
}

#[test]
fn a_file_named_as_a_path_or_typed_as_no_media_type_is_refused() {
    let hub = Hub::in_memory().unwrap();
    for name in ["../hub.db", "a/b", "a\\b", "..", "", "a\nb", "pay\u{202E}gnp.exe"] {
        assert!(matches!(hub.upload(name, None, b"x".as_slice()), Err(Refused::Invalid(_))), "{name:?}");
    }
    let r = hub.upload("a.html", Some("text/html\r\nX-Evil: 1"), b"x".as_slice());
    assert!(matches!(r, Err(Refused::Invalid(_))), "{r:?}");
    let a = hub.upload("A.TXT", Some("Text/Plain; charset=utf-8"), b"x".as_slice()).unwrap();
    assert_eq!(&*a.kind, "text/plain", "kept as the hub writes it");
}

#[test]
fn files_said_with_no_words_are_shown_and_sent_and_kept_across_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let hub = hub_in(dir.path());
    let shot = hub.upload("shot.png", Some("image/png"), b"pixels".as_slice()).unwrap();
    let notes = hub.upload("notes.md", Some("text/markdown"), b"# notes".as_slice()).unwrap();
    let mut changes = hub.subscribe();
    let r =
        hub.tell(said("  ", vec![shot.clone(), notes.clone(), shot.clone()], &["person:ana", "person:ana"])).unwrap();
    assert_eq!(r.text, Text::from(""));
    assert_eq!(r.files, [shot, notes], "a file named twice counts once");
    assert_eq!(r.about, [key("person:ana")]);
    let patch = changes.try_recv().unwrap();
    assert_eq!((patch.key, patch.value), (r.key.clone(), Some(Item::Request(r.clone()))));
    assert_eq!(hub.view().requests, std::slice::from_ref(&r));
    assert_eq!(hub.rebuilt().unwrap(), hub.view());
    drop(hub);
    assert_eq!(Hub::open(&dir.path().join("hub.db")).unwrap().view().requests, [r], "kept in the log");
}

#[test]
fn a_file_not_uploaded_or_not_as_long_as_said_is_refused() {
    let hub = Hub::in_memory().unwrap();
    let real = hub.upload("a.txt", None, b"hello".as_slice()).unwrap();
    let unknown = Attachment { hash: "0".repeat(64).parse().unwrap(), ..real.clone() };
    let r = hub.tell(said("look", vec![unknown.clone()], &[]));
    assert!(matches!(&r, Err(SayError::NoFile(h)) if *h == unknown.hash), "{r:?}");
    let wrong = Attachment { bytes: 4, ..real.clone() };
    let r = hub.tell(said("look", vec![wrong], &[]));
    assert!(matches!(&r, Err(SayError::Invalid(why)) if why.contains("is 5 bytes, not 4")), "{r:?}");
    let path = Attachment { name: "../a.txt".into(), ..real };
    assert!(matches!(hub.tell(said("look", vec![path], &[])), Err(SayError::Invalid(_))));
    assert!(hub.view().requests.is_empty(), "nothing said");
}

#[test]
fn a_mention_of_what_pico_knows_nothing_of_is_refused_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    let hub = hub_in(dir.path());
    let r = hub.tell(said("ask @bo", vec![], &["person:bo"]));
    assert!(matches!(&r, Err(SayError::Unknown(Key::Entity(k))) if *k == key("person:bo")), "{r:?}");
    assert_eq!(hub.tell(said("ask @ana", vec![], &["person:ana"])).unwrap().about, [key("person:ana")]);
}

#[test]
fn blank_with_no_files_says_nothing_and_too_many_files_or_mentions_are_refused() {
    let hub = Hub::in_memory().unwrap();
    assert!(matches!(hub.tell(said(" \n", vec![], &[])), Err(SayError::Blank)));
    let files =
        (0..=pico_protocol::MAX_FILES).map(|i| hub.upload("a.txt", None, i.to_string().as_bytes()).unwrap()).collect();
    let r = hub.tell(said("many", files, &[]));
    assert!(matches!(r, Err(SayError::Invalid(_))), "{r:?}");
    let mentions: Vec<String> = (0..=pico_protocol::MAX_MENTIONS).map(|i| format!("person:p{i}")).collect();
    let mentions: Vec<&str> = mentions.iter().map(String::as_str).collect();
    assert!(matches!(hub.tell(said("many", vec![], &mentions)), Err(SayError::Invalid(_))));
}

#[test]
fn a_file_named_twice_counts_once_toward_the_limit() {
    let hub = Hub::in_memory().unwrap();
    let a = hub.upload("a.txt", None, b"a".as_slice()).unwrap();
    let said = hub.tell(said("twice", vec![a; pico_protocol::MAX_FILES + 1], &[])).unwrap();
    assert_eq!(said.files.len(), 1);
}
