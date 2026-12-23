#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

use crate::*;

fn req(seq: u64) -> Request {
    Request {
        key: Key::Message(seq),
        seq,
        text: "said".into(),
        at: 0,
        files: vec![],
        about: vec![],
        handling: None,
        waits: None,
    }
}

fn card(seq: u64, kind: CardKind, priority: Priority) -> Card {
    Card {
        key: Key::Card(seq),
        seq,
        at: 0,
        state: CardState::Up { new: true },
        content: CardContent {
            kind,
            priority,
            title: "t".into(),
            summary: None,
            blocks: vec![],
            options: vec![],
            suggested: None,
            why: None,
            about: vec![],
            from: vec![],
        },
        sources: vec![],
        fields: std::collections::BTreeMap::new(),
        task: None,
    }
}

fn patch(cursor: u64, key: Key, value: Option<Item>) -> Patch {
    Patch { cursor, key, value }
}

fn keys(v: &View) -> Vec<String> {
    v.cards.iter().map(|c| c.key.to_string()).collect()
}

#[test]
fn patches_keep_newest_first_and_skip_what_is_already_in() {
    let mut v = View::default();
    v.apply(&patch(1, Key::Message(1), Some(Item::Request(req(1)))));
    v.apply(&patch(2, Key::Message(2), Some(Item::Request(req(2)))));
    v.apply(&patch(2, Key::Message(2), None));
    assert_eq!(v.requests.iter().map(|r| r.key.clone()).collect::<Vec<_>>(), [Key::Message(2), Key::Message(1)]);
    v.apply(&patch(3, Key::Message(1), None));
    assert_eq!(v.requests.len(), 1);
    assert_eq!(v.cursor, 3);
}

#[test]
fn cards_show_urgent_first_then_choices_then_newest() {
    let mut v = View::default();
    let cards = [
        card(1, CardKind::Note, Priority::P2),
        card(2, CardKind::Choice, Priority::P2),
        card(3, CardKind::Note, Priority::P0),
        card(4, CardKind::Choice, Priority::P2),
        card(5, CardKind::Note, Priority::P3),
    ];
    for c in &cards {
        v.apply(&patch(c.seq, c.key.clone(), Some(Item::Card(c.clone()))));
    }
    assert_eq!(keys(&v), ["c3", "c4", "c2", "c1", "c5"]);
    v.apply(&patch(6, Key::Card(4), None));
    assert_eq!(keys(&v), ["c3", "c2", "c1", "c5"]);
}

#[test]
fn a_card_and_its_answer_read_back_as_written() {
    let mut c = card(7, CardKind::Choice, Priority::P1);
    c.content.options = vec![CardOption { id: "retry".into(), label: "Retry".into(), detail: None }];
    c.content.suggested = Some("retry".into());
    c.state = CardState::Held { answer: Answer::Chose { option: "retry".into() }, until: 5 };
    let json = serde_json::to_string(&Item::Card(c.clone())).unwrap();
    assert_eq!(serde_json::from_str::<Item>(&json).unwrap(), Item::Card(c));
}

#[test]
fn a_card_is_new_only_while_it_is_up_and_unopened_as_the_app_reads_it() {
    let mut c = card(7, CardKind::Note, Priority::P2);
    let up = serde_json::to_value(&c).unwrap();
    assert_eq!((&up["state"], &up["new"]), (&serde_json::json!("up"), &serde_json::json!(true)));
    assert!(c.is_new());
    c.state = CardState::Held { answer: Answer::Done, until: 5 };
    let held = serde_json::to_value(&c).unwrap();
    assert_eq!(held["state"], "held");
    assert!(held.get("new").is_none(), "an answered card has been seen");
    assert!(!c.is_new());
}

#[test]
fn a_snoozed_card_reads_back_as_written_with_or_without_a_time() {
    let mut c = card(7, CardKind::Note, Priority::P2);
    c.state = CardState::Later { until: Some(5) };
    let json = serde_json::to_value(&c).unwrap();
    assert_eq!((&json["state"], &json["until"]), (&serde_json::json!("later"), &serde_json::json!(5)));
    assert_eq!(serde_json::from_value::<Card>(json).unwrap(), c);
    c.state = CardState::Later { until: None };
    let json = serde_json::to_value(&c).unwrap();
    assert!(json.get("until").is_none(), "until you bring it back");
    assert_eq!(serde_json::from_value::<Card>(json).unwrap(), c);
    assert!(!c.is_new());
    assert_eq!(serde_json::from_str::<Snooze>("{}").unwrap(), Snooze { until: None });
}

#[test]
fn a_card_says_what_is_wrong_with_it() {
    let mut c = card(1, CardKind::Choice, Priority::P2).content;
    assert_eq!(c.problem().as_deref(), Some("a choice needs options"));
    let option = |id: &str| CardOption { id: id.into(), label: id.into(), detail: None };
    c.options = vec![option("a"), option("a")];
    assert_eq!(c.problem().as_deref(), Some("two options are \"a\""));
    c.options[1].id = "b".into();
    c.suggested = Some("c".into());
    assert_eq!(c.problem().as_deref(), Some("the suggestion \"c\" isn't an option"));
    c.suggested = Some("b".into());
    assert_eq!(c.problem(), None);
}

#[test]
fn a_key_reads_back_as_written_and_only_as_written() {
    for (key, s) in [(Key::Card(34), "c34"), (Key::Message(12), "m12"), (Key::Card(0), "c0")] {
        assert_eq!(key.to_string(), s);
        assert_eq!(s.parse::<Key>().unwrap(), key);
        assert_eq!(serde_json::to_string(&key).unwrap(), format!("\"{s}\""));
        assert_eq!(serde_json::from_str::<Key>(&format!("\"{s}\"")).unwrap(), key);
    }
    for s in ["", "c", "m", "x3", "c-1", "c+1", "c007", "c 1", "C1", "c1x", "c99999999999999999999", "é1"] {
        assert_eq!(s.parse::<Key>(), Err(NotAKey(s.into())), "{s:?}");
    }
    assert!(serde_json::from_str::<Key>("\"nope\"").unwrap_err().to_string().contains("nope"));
    assert!(serde_json::from_str::<Key>("34").is_err(), "a key is a string");
}

#[test]
fn an_entity_key_reads_back_as_written_and_says_its_kind() {
    for (s, kind) in [
        ("person:U0123", EntityKind::Person),
        ("ref:github/acme/app#43", EntityKind::Ref),
        ("project:pico/desktop", EntityKind::Project),
        ("context:work", EntityKind::Context),
    ] {
        let key: Key = s.parse().unwrap();
        let Key::Entity(entity) = &key else { panic!("{s}") };
        assert_eq!(entity.kind(), kind);
        assert_eq!(key.to_string(), s);
        assert_eq!(serde_json::from_str::<Key>(&format!("\"{s}\"")).unwrap(), key);
    }
}

#[test]
fn a_card_and_a_patch_name_their_key_as_the_app_reads_it() {
    let c = card(34, CardKind::Note, Priority::P2);
    assert_eq!(serde_json::to_value(&c).unwrap()["key"], "c34");
    let p = patch(35, Key::Message(35), Some(Item::Request(req(35))));
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!((&json["key"], &json["value"]["key"]), (&serde_json::json!("m35"), &serde_json::json!("m35")));
    assert_eq!(serde_json::from_value::<Patch>(json).unwrap(), p);
}

#[test]
fn a_problem_reads_as_its_snake_case_code_and_an_unknown_code_still_reads() {
    let p = Problem { code: ProblemCode::NoSuchOption, message: "card c3 has no option \"x\"".into() };
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!(json, serde_json::json!({"code": "no_such_option", "message": "card c3 has no option \"x\""}));
    assert_eq!(serde_json::from_value::<Problem>(json).unwrap(), p);
    for (code, s) in [
        (ProblemCode::Blank, "blank"),
        (ProblemCode::NotFound, "not_found"),
        (ProblemCode::NotUp, "not_up"),
        (ProblemCode::NotHeld, "not_held"),
        (ProblemCode::NotLater, "not_later"),
        (ProblemCode::Past, "past"),
        (ProblemCode::Invalid, "invalid"),
        (ProblemCode::TooBig, "too_big"),
        (ProblemCode::Ahead, "ahead"),
        (ProblemCode::Store, "store"),
        (ProblemCode::Unauthorized, "unauthorized"),
        (ProblemCode::Internal, "internal"),
    ] {
        assert_eq!(serde_json::to_value(code).unwrap(), s);
    }
    let newer: Problem = serde_json::from_str(r#"{"code":"too_many","message":"slow down"}"#).unwrap();
    assert_eq!(newer.code, ProblemCode::Other);
    assert_eq!(
        serde_json::from_str::<Say>(r#"{"text":"hi"}"#).unwrap(),
        Say::from("hi"),
        "files and mentions are optional"
    );
}

#[test]
fn a_request_without_files_or_mentions_reads_and_writes_as_before() {
    let json = serde_json::to_value(req(3)).unwrap();
    assert_eq!(json, serde_json::json!({"key": "m3", "seq": 3, "text": "said", "at": 0}));
    assert_eq!(serde_json::from_value::<Request>(json).unwrap(), req(3));
}
