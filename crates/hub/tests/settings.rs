//! Behaviour: how Pico works is yours to choose, in one place, the same on every device.

#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

use pico_hub::{Hub, Refused};
use pico_protocol::{
    AgentId, AgentSettings, Answer, CardContent, CardKind, CardState, Change, Hold, Item, Key, MAX_HOLD, MAX_KEEP,
    Patch, Priority, Role, RunsOn, Settings,
};

/// A hub in memory where it's always 1,000.
fn hub() -> Hub {
    Hub::in_memory().unwrap().with_clock(|| 1_000)
}

fn hold(answers: u32) -> Change {
    Change::Hold { hold: Hold { answers } }
}

/// Until when an answer to a new card is held.
fn held_until(hub: &Hub) -> i64 {
    let note = CardContent {
        kind: CardKind::Note,
        priority: Priority::P2,
        title: "Deployed".into(),
        summary: None,
        blocks: vec![],
        options: vec![],
        suggested: None,
        why: None,
        about: vec![],
        from: vec![],
    };
    let card = hub.put_up(note).unwrap();
    match hub.answer(&card.key, Answer::Done).unwrap().state {
        CardState::Held { until, .. } => until,
        state => panic!("{state:?}"),
    }
}

#[test]
fn an_answer_is_held_as_long_as_you_choose() {
    let hub = hub();
    assert_eq!(held_until(&hub), 6_000, "5 s until you choose");
    hub.change(hold(30)).unwrap();
    assert_eq!(held_until(&hub), 31_000);
    hub.change(hold(0)).unwrap();
    assert_eq!(held_until(&hub), 1_000, "it counts at once");
}

#[test]
fn a_change_reaches_every_device_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    let hub = Hub::open(&path).unwrap();
    let (mut phone, mut heard) = (hub.view(), hub.subscribe());
    let chosen = hub.change(hold(10)).unwrap();
    let patch: Patch = heard.try_recv().unwrap();
    assert_eq!((&patch.key, &patch.value), (&Key::Settings, &Some(Item::Settings(chosen.clone()))));
    phone.apply(&patch);
    assert_eq!(phone, hub.view());
    assert_eq!(hub.rebuilt().unwrap(), hub.view());
    assert_eq!(hub.since(0).unwrap(), [patch], "a device that was away catches up");
    drop(hub);
    assert_eq!(Hub::open(&path).unwrap().view().settings, chosen);
}

#[test]
fn choosing_what_is_already_so_changes_nothing() {
    let hub = hub();
    assert_eq!(hub.change(hold(5)).unwrap(), Settings::default());
    assert_eq!(hub.cursor(), 0, "nothing to tell anyone");
}

#[test]
fn a_hold_too_long_to_be_an_undo_is_refused() {
    let hub = hub();
    assert!(matches!(hub.change(hold(MAX_HOLD + 1)), Err(Refused::Invalid(_))));
    assert_eq!(hub.view().settings, Settings::default());
}

#[test]
fn which_agent_does_what_is_kept_as_chosen_and_what_makes_no_sense_is_refused() {
    let hub = hub();
    let on = RunsOn { model: Some("opus".into()), effort: None };
    let work = Role { agent: Some(AgentId::Codex), runs_on: [(AgentId::Claude, on)].into() };
    let chosen = AgentSettings { work, keep: 20, critical: Priority::P1, ..AgentSettings::default() };
    let settings = hub.change(Change::Agents { agents: chosen.clone() }).unwrap();
    assert_eq!((&settings.agents, settings.hold), (&chosen, Hold::default()), "and nothing else changed");
    let refused = [
        AgentSettings { keep: MAX_KEEP + 1, ..chosen.clone() },
        AgentSettings { only: [(AgentId::Claude, ["person:ana".parse().unwrap()].into())].into(), ..chosen.clone() },
    ];
    for agents in refused {
        assert!(matches!(hub.change(Change::Agents { agents }), Err(Refused::Invalid(_))));
    }
    assert_eq!(hub.view().settings.agents, chosen);
}
