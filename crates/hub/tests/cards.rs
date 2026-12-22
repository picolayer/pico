//! Behaviour: cards, the only things that ask for your attention. Each test is a story; its name
//! says the behaviour.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_hub::{Hub, Refused};
use pico_protocol::{Answer, Block, CardContent, CardKind, CardOption, CardState, Item, Key, Priority, View};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

/// A hub whose clock you move, holding answers for 5 s.
fn hub() -> (Hub, Arc<AtomicI64>) {
    let t = Arc::new(AtomicI64::new(1_000_000));
    let clock = Arc::clone(&t);
    (Hub::in_memory().unwrap().with_clock(move || clock.load(Ordering::SeqCst)).with_hold(5_000), t)
}

fn later(t: &AtomicI64, ms: i64) {
    t.fetch_add(ms, Ordering::SeqCst);
}

fn choice(title: &str, priority: Priority) -> CardContent {
    CardContent {
        kind: CardKind::Choice,
        priority,
        title: title.into(),
        summary: Some("nothing was applied".into()),
        blocks: vec![Block::Text { text: "The migration waited on a lock.".into() }],
        options: vec![
            CardOption { id: "retry".into(), label: "Retry".into(), detail: None },
            CardOption { id: "rollback".into(), label: "Roll back".into(), detail: None },
        ],
        suggested: Some("retry".into()),
        why: Some("nothing was applied".into()),
        about: vec![],
        from: vec![],
    }
}

fn note(title: &str, priority: Priority) -> CardContent {
    CardContent { kind: CardKind::Note, options: vec![], suggested: None, why: None, ..choice(title, priority) }
}

fn titles(view: &View) -> Vec<String> {
    view.cards.iter().map(|c| c.content.title.to_string()).collect()
}

fn chose(option: &str) -> Answer {
    Answer::Chose { option: option.into() }
}

#[test]
fn a_card_put_up_shows_in_the_inbox_new_with_what_it_says() {
    let (hub, _) = hub();
    let card = hub.put_up(choice("The deploy stopped", Priority::P1)).unwrap();
    assert_eq!(card.key.clone(), Key::Card(card.seq));
    assert_eq!(serde_json::to_value(&card).unwrap()["key"], format!("c{}", card.seq));
    assert_eq!(card.state, CardState::Up { new: true });
    assert_eq!(hub.view().cards, vec![card]);
}

#[test]
fn the_most_urgent_comes_first_then_choices_then_the_newest() {
    let (hub, _) = hub();
    hub.put_up(note("CI is green", Priority::P2)).unwrap();
    hub.put_up(choice("Pick a name", Priority::P2)).unwrap();
    hub.put_up(note("Prod is down", Priority::P0)).unwrap();
    hub.put_up(choice("Merge it?", Priority::P2)).unwrap();
    hub.put_up(note("Usage this week", Priority::P3)).unwrap();
    assert_eq!(titles(&hub.view()), ["Prod is down", "Merge it?", "Pick a name", "CI is green", "Usage this week"]);
}

#[test]
fn a_card_that_makes_no_sense_never_goes_up() {
    let (hub, _) = hub();
    let mut c = choice("Pick", Priority::P2);
    c.suggested = Some("nope".into());
    assert!(matches!(hub.put_up(c), Err(Refused::Invalid(_))));
    let mut c = choice("Pick", Priority::P2);
    c.options.clear();
    assert!(matches!(hub.put_up(c), Err(Refused::Invalid(_))));
    assert!(matches!(hub.put_up(note("  ", Priority::P2)), Err(Refused::Invalid(_))));
    assert!(hub.view().cards.is_empty());
}

#[test]
fn opened_once_a_card_is_no_longer_new_anywhere() {
    let (hub, _) = hub();
    let card = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    let mut rx = hub.subscribe();
    assert!(!hub.open_card(&card.key).unwrap().is_new());
    assert!(!hub.view().cards[0].is_new());
    assert!(rx.try_recv().is_ok(), "every client hears it");
    hub.open_card(&card.key).unwrap();
    assert!(rx.try_recv().is_err(), "opening it again changes nothing, so nothing is said");
}

#[test]
fn an_answer_is_held_so_you_can_take_it_back_then_it_counts_and_the_card_goes() {
    let (hub, t) = hub();
    let card = hub.put_up(choice("The deploy stopped", Priority::P0)).unwrap();
    let held = hub.answer(&card.key, chose("retry")).unwrap();
    assert_eq!(held.state, CardState::Held { answer: chose("retry"), until: 1_005_000 });
    assert_eq!(hub.view().cards, vec![held], "still in the inbox while it's held");

    later(&t, 4_999);
    assert_eq!(hub.settle().unwrap(), 0, "not before the hold is over");
    later(&t, 1);
    assert_eq!(hub.settle().unwrap(), 1);
    assert!(hub.view().cards.is_empty(), "it counted, and the card is gone");
    assert!(matches!(hub.undo(&card.key), Err(Refused::NotFound(_))), "too late to take it back");
}

#[test]
fn taken_back_in_time_the_card_is_up_again_and_can_be_answered_anew() {
    let (hub, t) = hub();
    let card = hub.put_up(choice("The deploy stopped", Priority::P0)).unwrap();
    hub.answer(&card.key, chose("rollback")).unwrap();
    later(&t, 2_000);
    assert_eq!(hub.undo(&card.key).unwrap().state, CardState::Up { new: false }, "answering it was seeing it");
    later(&t, 10_000);
    assert_eq!(hub.settle().unwrap(), 0, "nothing counts once taken back");
    assert_eq!(hub.view().cards.len(), 1);
    hub.answer(&card.key, chose("retry")).unwrap();
    later(&t, 5_000);
    assert_eq!(hub.settle().unwrap(), 1);
    assert!(hub.view().cards.is_empty());
}

#[test]
fn a_card_answers_once_and_only_with_what_it_offers() {
    let (hub, _) = hub();
    let card = hub.put_up(choice("The deploy stopped", Priority::P0)).unwrap();
    assert!(matches!(hub.answer(&card.key, chose("panic")), Err(Refused::NoSuchOption { .. })));
    hub.answer(&card.key, chose("retry")).unwrap();
    assert!(matches!(hub.answer(&card.key, chose("rollback")), Err(Refused::NotUp(_))));
    assert!(matches!(hub.answer(&Key::Card(999), Answer::Done), Err(Refused::NotFound(_))));
    let up = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    assert!(matches!(hub.undo(&up.key), Err(Refused::NotHeld(_))), "nothing to take back");
}

#[test]
fn done_puts_a_note_away_after_the_same_hold() {
    let (hub, t) = hub();
    let card = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    hub.answer(&card.key, Answer::Done).unwrap();
    later(&t, 5_000);
    hub.settle().unwrap();
    assert!(hub.view().cards.is_empty());
}

#[test]
fn held_answers_count_in_the_order_they_were_given() {
    let (hub, t) = hub();
    let a = hub.put_up(note("first", Priority::P2)).unwrap();
    let b = hub.put_up(note("second", Priority::P2)).unwrap();
    hub.answer(&b.key, Answer::Done).unwrap();
    later(&t, 1_000);
    hub.answer(&a.key, Answer::Done).unwrap();
    let mut rx = hub.subscribe();
    later(&t, 10_000);
    assert_eq!(hub.settle().unwrap(), 2);
    let closed: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok()).map(|p| p.key).collect();
    assert_eq!(closed, [b.key, a.key]);
}

#[test]
fn the_next_hold_to_end_is_known_so_it_closes_on_time() {
    let (hub, t) = hub();
    let holds = hub.due();
    assert_eq!(*holds.borrow(), None);
    let card = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    hub.answer(&card.key, Answer::Done).unwrap();
    assert_eq!(*holds.borrow(), Some(1_005_000));
    later(&t, 5_000);
    hub.settle().unwrap();
    assert_eq!(*holds.borrow(), None);
}

#[test]
fn after_a_restart_cards_are_where_they_were_and_a_hold_that_ended_meanwhile_counts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    let t = Arc::new(AtomicI64::new(1_000_000));
    let open = |t: &Arc<AtomicI64>| {
        let clock = Arc::clone(t);
        Hub::open(&path).unwrap().with_clock(move || clock.load(Ordering::SeqCst)).with_hold(5_000)
    };
    let (up, held) = {
        let hub = open(&t);
        let up = hub.put_up(note("CI is green", Priority::P2)).unwrap();
        let held = hub.put_up(choice("The deploy stopped", Priority::P0)).unwrap();
        hub.open_card(&up.key).unwrap();
        hub.answer(&held.key, chose("retry")).unwrap();
        (up, held)
    };
    later(&t, 60_000);
    let hub = open(&t);
    let view = hub.view();
    assert_eq!(view.cards.len(), 2);
    assert!(!view.cards.iter().find(|c| c.key == up.key).unwrap().is_new());
    assert_eq!(*hub.due().borrow(), Some(1_005_000), "the hold that ended while it was stopped is due");
    hub.settle().unwrap();
    assert_eq!(titles(&hub.view()), ["CI is green"]);
    assert!(hub.view().cards.iter().all(|c| c.key.clone() != held.key.clone()));
}

#[test]
fn built_again_from_the_log_the_cards_are_the_same() {
    let (hub, t) = hub();
    let a = hub.put_up(choice("The deploy stopped", Priority::P0)).unwrap();
    let b = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    let c = hub.put_up(note("Usage", Priority::P3)).unwrap();
    hub.say("and the docs").unwrap();
    hub.open_card(&b.key).unwrap();
    hub.answer(&a.key, chose("retry")).unwrap();
    hub.answer(&c.key, Answer::Done).unwrap();
    hub.undo(&c.key).unwrap();
    assert_eq!(hub.rebuilt().unwrap(), hub.view());
    later(&t, 5_000);
    hub.settle().unwrap();
    assert_eq!(hub.rebuilt().unwrap(), hub.view());
}

#[test]
fn a_client_that_was_away_catches_up_on_cards_too() {
    let (hub, t) = hub();
    let a = hub.put_up(choice("The deploy stopped", Priority::P0)).unwrap();
    let b = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    let mut copy = hub.view();
    let c = hub.put_up(note("Usage", Priority::P3)).unwrap();
    hub.open_card(&c.key).unwrap();
    hub.answer(&a.key, chose("retry")).unwrap();
    hub.answer(&b.key, Answer::Done).unwrap();
    later(&t, 5_000);
    hub.settle().unwrap();
    hub.say("and the docs").unwrap();
    for p in hub.since(copy.cursor).unwrap() {
        copy.apply(&p);
    }
    assert_eq!(copy, hub.view());
    assert_eq!(titles(&copy), ["Usage"]);
}

#[test]
fn a_client_catching_up_from_any_cursor_gets_each_last_change_even_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    let t = Arc::new(AtomicI64::new(1_000_000));
    let clock = Arc::clone(&t);
    let hub = Hub::open(&path).unwrap().with_clock(move || clock.load(Ordering::SeqCst)).with_hold(5_000);
    let mut rx = hub.subscribe();
    let a = hub.put_up(choice("The deploy stopped", Priority::P0)).unwrap();
    let b = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    hub.say("check the deploy").unwrap();
    let c = hub.put_up(note("Usage", Priority::P3)).unwrap();
    hub.open_card(&c.key).unwrap();
    hub.answer(&a.key, chose("retry")).unwrap();
    hub.answer(&b.key, Answer::Done).unwrap();
    hub.undo(&b.key).unwrap();
    hub.snooze(&c.key, Some(1_003_000)).unwrap();
    hub.say("and the docs").unwrap();
    later(&t, 5_000);
    hub.settle().unwrap();
    hub.snooze(&b.key, None).unwrap();
    hub.unsnooze(&b.key).unwrap();
    // Every change as it came, and the view as a client following them saw it after each.
    let mut heard = vec![];
    let mut views = vec![(0, View::default())];
    let mut copy = View::default();
    while let Ok(p) = rx.try_recv() {
        copy.apply(&p);
        views.push((p.cursor, copy.clone()));
        heard.push(p);
    }
    assert_eq!(copy, hub.view());
    // What a client away since `cursor` should get: each item's last change after it.
    let missed = |cursor: u64| {
        let mut last: Vec<pico_protocol::Patch> = vec![];
        for p in heard.iter().filter(|p| p.cursor > cursor) {
            last.retain(|l| l.key != p.key);
            last.push(p.clone());
        }
        last
    };
    let reopened = Hub::open(&path).unwrap();
    for (cursor, view) in &views {
        for hub in [&hub, &reopened] {
            let patches = hub.since(*cursor).unwrap();
            assert_eq!(patches, missed(*cursor), "since {cursor}");
            let mut caught_up = view.clone();
            for p in &patches {
                caught_up.apply(p);
            }
            assert_eq!(caught_up, hub.view(), "caught up from {cursor}");
        }
    }
    assert_eq!(reopened.since(hub.cursor()).unwrap(), vec![]);
}

#[test]
fn a_copy_kept_from_live_changes_matches_the_hub() {
    let (hub, t) = hub();
    let mut copy = hub.view();
    let mut rx = hub.subscribe();
    let mut keys = vec![];
    for i in 0..30 {
        let p = [Priority::P0, Priority::P1, Priority::P2, Priority::P3][i % 4];
        let card = if i.is_multiple_of(3) { choice(&format!("choice {i}"), p) } else { note(&format!("note {i}"), p) };
        keys.push(hub.put_up(card).unwrap().key);
    }
    for k in keys.iter().step_by(4) {
        hub.answer(k, Answer::Done).unwrap();
    }
    hub.undo(&keys[4]).unwrap();
    later(&t, 5_000);
    hub.settle().unwrap();
    while let Ok(p) = rx.try_recv() {
        if let Some(Item::Card(c)) = &p.value {
            assert_eq!(c.key.clone(), p.key.clone());
        }
        copy.apply(&p);
    }
    assert_eq!(copy, hub.view());
}

#[test]
fn a_snoozed_card_is_later_until_its_time_then_up_again_and_new() {
    let (hub, t) = hub();
    let card = hub.put_up(choice("The deploy stopped", Priority::P1)).unwrap();
    hub.open_card(&card.key).unwrap();
    let snoozed = hub.snooze(&card.key, Some(1_060_000)).unwrap();
    assert_eq!(snoozed.state, CardState::Later { until: Some(1_060_000) });
    assert_eq!(*hub.due().borrow(), Some(1_060_000), "its time is known, so it comes back on time");
    assert!(hub.answer(&card.key, chose("retry")).is_err(), "a snoozed card waits");
    later(&t, 59_999);
    hub.settle().unwrap();
    assert!(matches!(hub.view().cards[0].state, CardState::Later { .. }));
    later(&t, 1);
    assert_eq!(hub.settle().unwrap(), 1);
    assert_eq!(hub.view().cards[0].state, CardState::Up { new: true }, "back as if it had just come");
    assert_eq!(*hub.due().borrow(), None);
}

#[test]
fn snoozed_with_no_time_a_card_waits_until_you_bring_it_back() {
    let (hub, t) = hub();
    let card = hub.put_up(note("Usage this week", Priority::P3)).unwrap();
    assert!(hub.unsnooze(&card.key).is_err_and(|e| matches!(e, Refused::NotLater(_))));
    hub.snooze(&card.key, None).unwrap();
    assert_eq!(*hub.due().borrow(), None);
    later(&t, 365 * 24 * 3_600_000);
    assert_eq!(hub.settle().unwrap(), 0);
    let back = hub.unsnooze(&card.key).unwrap();
    assert_eq!(back.state, CardState::Up { new: false }, "bringing it back was seeing it");
}

#[test]
fn a_snooze_can_move_but_never_into_the_past_and_an_answered_card_cant_snooze() {
    let (hub, t) = hub();
    let card = hub.put_up(note("CI is green", Priority::P2)).unwrap();
    assert!(matches!(hub.snooze(&card.key, Some(1_000_000)), Err(Refused::Past)));
    hub.snooze(&card.key, Some(1_100_000)).unwrap();
    hub.snooze(&card.key, Some(1_010_000)).unwrap();
    assert_eq!(*hub.due().borrow(), Some(1_010_000), "moved sooner");
    later(&t, 10_000);
    hub.settle().unwrap();
    hub.answer(&card.key, Answer::Done).unwrap();
    assert!(matches!(hub.snooze(&card.key, None), Err(Refused::NotUp(_))));
    assert!(matches!(hub.snooze(&Key::Card(999), None), Err(Refused::NotFound(_))));
}

#[test]
fn after_a_restart_a_card_whose_snooze_ended_meanwhile_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    let t = Arc::new(AtomicI64::new(1_000_000));
    let open = |t: &Arc<AtomicI64>| {
        let clock = Arc::clone(t);
        Hub::open(&path).unwrap().with_clock(move || clock.load(Ordering::SeqCst))
    };
    let (soon, someday) = {
        let hub = open(&t);
        let soon = hub.put_up(note("CI is green", Priority::P2)).unwrap();
        let someday = hub.put_up(note("Usage this week", Priority::P3)).unwrap();
        hub.snooze(&soon.key, Some(1_060_000)).unwrap();
        hub.snooze(&someday.key, None).unwrap();
        (soon, someday)
    };
    later(&t, 3_600_000);
    let hub = open(&t);
    assert_eq!(*hub.due().borrow(), Some(1_060_000));
    hub.settle().unwrap();
    let state = |key: Key| hub.view().cards.into_iter().find(|c| c.key.clone() == key).unwrap().state;
    assert_eq!(state(soon.key), CardState::Up { new: true });
    assert_eq!(state(someday.key), CardState::Later { until: None });
    assert_eq!(hub.rebuilt().unwrap(), hub.view());
}
