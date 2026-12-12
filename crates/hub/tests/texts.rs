//! Behaviour: what the hub takes of the text it's sent. Names, titles, ids and links are one line
//! each, within their limits; long text (a message, what you say, a card's paragraph) is kept as a
//! file the view names, its start shown. Each test is a story; its name says the behaviour.

#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

use pico_hub::{Hub, Refused, SayError};
use pico_protocol::{
    Block, CardContent, CardKind, Entity, Heard, INLINE_TEXT, MAX_TEXT, PREVIEW, Text, TextHash, check,
};

fn entity(json: serde_json::Value) -> Entity {
    serde_json::from_value(json).unwrap()
}

fn heard(text: &str) -> Heard {
    Heard {
        source: "slack".into(),
        conversation: Some("#mobile".into()),
        name: "Sam Ortiz".into(),
        person: None,
        text: text.into(),
        at: Some(5),
        url: Some("https://acme.slack.com/archives/C1/p1".into()),
    }
}

fn note(text: &str) -> CardContent {
    serde_json::from_value(serde_json::json!({
        "kind": "note", "title": "The deploy stopped", "blocks": [{"type": "text", "text": text}],
    }))
    .unwrap()
}

fn invalid<T: std::fmt::Debug>(r: Result<T, Refused>) -> String {
    match r {
        Err(Refused::Invalid(why)) => why,
        other => panic!("not refused as invalid: {other:?}"),
    }
}

/// A text of `bytes` bytes, different for each `seed`.
fn long(seed: &str, bytes: usize) -> String {
    let mut t = format!("{seed}: ");
    while t.len() < bytes {
        t.push_str("the migration waited on a lock held by last night's backfill. ");
    }
    t.truncate(bytes);
    t
}

fn hash_of(text: &Text) -> TextHash {
    match text {
        Text::Kept { hash, .. } => hash.clone(),
        Text::Whole(t) => panic!("kept whole: {} bytes", t.len()),
    }
}

#[test]
fn names_titles_ids_and_links_past_their_limits_are_refused_and_at_them_taken() {
    let hub = Hub::in_memory().unwrap();
    let name = |n: usize| "a".repeat(n);
    let person = |n: &str| serde_json::json!({"key": "person:x", "type": "person", "name": n});
    hub.claim(entity(person(&name(check::MAX_NAME)))).unwrap();
    let why = invalid(hub.claim(entity(person(&name(check::MAX_NAME + 1)))));
    assert_eq!(why, "person:x's name is 1 to 200 characters");
    let pr = |t: &str| serde_json::json!({"key": "ref:x#1", "type": "ref", "kind": "pull", "title": t});
    hub.claim(entity(pr(&name(check::MAX_TITLE)))).unwrap();
    invalid(hub.claim(entity(pr(&name(check::MAX_TITLE + 1)))));
    let url = |n: usize| format!("https://e.com/{}", name(n - "https://e.com/".len()));
    let project = |u: &str| serde_json::json!({"key": "project:a", "type": "project", "name": "a", "url": u});
    hub.claim(entity(project(&url(check::MAX_URL)))).unwrap();
    invalid(hub.claim(entity(project(&url(check::MAX_URL + 1)))));

    let mut card = note("hi");
    card.title = name(check::MAX_TITLE + 1).into();
    assert_eq!(invalid(hub.put_up(card)), "a card's title is 1 to 300 characters");
    let mut choice = note("hi");
    choice.kind = CardKind::Choice;
    choice.options = vec![serde_json::from_value(serde_json::json!({"id": name(101), "label": "Retry"})).unwrap()];
    assert_eq!(invalid(hub.put_up(choice)), "an option's id is 1 to 100 characters");
    let mut message = heard("hi");
    message.name = name(check::MAX_NAME + 1).into();
    invalid(hub.hear(message));
    let mut message = heard("hi");
    message.source = name(check::MAX_ID + 1).into();
    invalid(hub.hear(message));
    assert_eq!(hub.rebuilt().unwrap(), hub.view(), "nothing refused was kept");
}

#[test]
fn a_control_or_direction_character_in_a_one_line_field_is_refused() {
    let hub = Hub::in_memory().unwrap();
    // "invoice", U+202E, "fdp.exe" reads as "invoiceexe.pdf".
    for bad in ["invoice\u{202E}fdp.exe", "Sam\u{2066}Ortiz", "Sam\nOrtiz", "Sam\u{0}", "Sam\u{1b}[31m"] {
        let why = invalid(hub.claim(entity(serde_json::json!({"key": "person:x", "type": "person", "name": bad}))));
        assert_eq!(why, "person:x's name holds a control or direction character", "{bad:?}");
        let mut message = heard("hi");
        message.name = bad.into();
        invalid(hub.hear(message));
        let mut card = note("hi");
        card.title = bad.into();
        invalid(hub.put_up(card));
        let ext = serde_json::json!({"key": "extension:ci", "type": "extension", "name": "CI", "fields": [{"id": "s", "label": bad}]});
        invalid(hub.claim(entity(ext)));
    }
    let mut message = heard("hi");
    message.url = Some("https://acme.slack.com/\u{202E}".into());
    invalid(hub.hear(message));
    // What was said is quoted, never read as a name: it keeps its lines, and whatever it held.
    let said = hub.hear(heard("line one\nline two \u{202E} as it was")).unwrap();
    assert_eq!(said.heard.text.preview(), "line one\nline two \u{202E} as it was");
}

#[test]
fn a_long_message_is_kept_as_a_file_the_view_names_its_start_shown() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Hub::open(&dir.path().join("hub.db")).unwrap();
    let short = hub.hear(heard(&long("short", INLINE_TEXT))).unwrap();
    assert!(matches!(short.heard.text, Text::Whole(_)), "up to 4 KB stays in the log");
    let whole = long("é and more", 200_000);
    let message = hub.hear(heard(&whole)).unwrap();
    let Text::Kept { preview, bytes, .. } = &message.heard.text else { panic!("kept whole") };
    assert_eq!((preview.chars().count(), *bytes), (PREVIEW, whole.len()));
    assert!(whole.starts_with(&**preview));
    let hash = hash_of(&message.heard.text);
    assert_eq!(std::fs::read_to_string(dir.path().join("texts").join(format!("{hash}.txt"))).unwrap(), whole);
    assert_eq!(hub.text(&hash).unwrap().as_deref(), Some(&*whole));
    assert_eq!(hub.text(&"0".repeat(64).parse().unwrap()).unwrap(), None);
    // The same text again is the same file.
    let again = hub.hear(heard(&whole)).unwrap();
    assert_eq!(hash_of(&again.heard.text), hash);
    assert_eq!(std::fs::read_dir(dir.path().join("texts")).unwrap().count(), 1);
    // A card from it carries its preview, not the text.
    let mut card = note("hi");
    card.from = vec![message.key.clone()];
    let card = hub.put_up(card).unwrap();
    assert_eq!(card.sources[0].heard.text, message.heard.text);
    assert!(serde_json::to_string(&hub.view()).unwrap().len() < 20_000, "the view stays small");
    assert_eq!(hub.rebuilt().unwrap(), hub.view(), "the log alone builds the same view");
    drop(hub);
    let hub = Hub::open(&dir.path().join("hub.db")).unwrap();
    assert_eq!(hub.view().cards[0].sources[0].heard.text, message.heard.text, "after a restart too");
    assert_eq!(hub.text(&hash).unwrap().as_deref(), Some(&*whole));
}

#[test]
fn what_you_say_and_a_card_s_paragraphs_are_kept_the_same_way() {
    let hub = Hub::in_memory().unwrap();
    let said = long("said", 10_000);
    let request = hub.say(&said).unwrap();
    assert_eq!(hub.text(&hash_of(&request.text)).unwrap().as_deref(), Some(&*said));
    assert_eq!(hub.view().requests[0], request);
    let paragraph = long("paragraph", 50_000);
    let card = hub.put_up(note(&paragraph)).unwrap();
    let Block::Text { text } = &card.content.blocks[0] else { panic!() };
    assert_eq!(hub.text(&hash_of(text)).unwrap().as_deref(), Some(&*paragraph));
    // What you said, as a card's source.
    let mut from = note("hi");
    from.from = vec![request.key.clone()];
    assert_eq!(hub.put_up(from).unwrap().sources[0].heard.text, request.text);
    assert_eq!(hub.rebuilt().unwrap(), hub.view(), "the log alone builds the same view");
}

#[test]
fn a_text_over_1_mb_or_sent_as_a_preview_is_refused() {
    let hub = Hub::in_memory().unwrap();
    let huge = long("huge", MAX_TEXT + 1);
    assert_eq!(invalid(hub.hear(heard(&huge))), "a message's text is more than 1 MB");
    assert!(matches!(hub.say(&huge), Err(SayError::Invalid(_))));
    invalid(hub.put_up(note(&huge)));
    hub.hear(heard(&long("most", MAX_TEXT))).unwrap();
    // Only the hub keeps texts: a client sends them whole.
    let mut preview = heard("hi");
    preview.text = Text::kept("hi", "ab".repeat(32).parse().unwrap());
    assert_eq!(invalid(hub.hear(preview)), "a message's text is sent whole, not as a preview");
}

#[test]
fn a_log_written_before_long_texts_were_kept_still_loads_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    drop(Hub::open(&path).unwrap());
    let old = rusqlite::Connection::open(&path).unwrap();
    let long = long("old", 15_000);
    for (kind, body) in [
        ("said", serde_json::json!({"type": "said", "text": "check the deploy"})),
        ("heard", serde_json::json!({"type": "heard", "message": {"source": "slack", "name": "Sam", "text": long}})),
        (
            "card_up",
            serde_json::json!({"type": "card_up", "card": {"kind": "note", "title": "t",
                "blocks": [{"type": "text", "text": "a paragraph"}], "from": ["m1", "m2"]}}),
        ),
    ] {
        old.execute(
            "INSERT INTO events (id, at, actor, kind, body) VALUES (?1, 5, 'pico', ?2, ?3)",
            rusqlite::params![format!("old-{kind}"), kind, body.to_string()],
        )
        .unwrap();
    }
    drop(old);
    let hub = Hub::open(&path).unwrap();
    let view = hub.view();
    assert_eq!(view.requests[0].text, Text::from("check the deploy"));
    let card = &view.cards[0];
    assert_eq!(card.sources[1].heard.text, Text::from(long.as_str()), "kept whole, as it was");
    assert!(matches!(&card.content.blocks[0], Block::Text { text } if text.preview() == "a paragraph"));
    assert_eq!(hub.rebuilt().unwrap(), view);
}
