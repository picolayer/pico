//! Notify on change, not per signal: P1s close together go out as one; routine news only shows
//! in the brief.

use pico_agents::scripted::Script;
use pico_core::Clock as _;
use pico_core::testkit::*;
use pico_protocol::*;

#[tokio::test]
async fn cards_arriving_together_go_out_as_one_notification_after_the_window() {
    let mut w = World::new().await; // batch window: 2 min
    for q in ["Retry or skip?", "Squash or merge?"] {
        w.agents.push(Script::new().turn(|t| t.end(report(Report::needs_decision(q, &["one", "two"], Some("one"))))));
    }
    w.model.will(vec![start_worker("A", "/code/a", "do a"), start_worker("B", "/code/b", "do b")]);
    w.say("do a and b").await;
    assert!(w.notes.sent().is_empty(), "nothing before the window closes");

    w.advance_minutes(2).await;
    let sent = w.notes.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].title, "2 things need you");
    assert!(sent[0].body.contains("Retry or skip?") && sent[0].body.contains("Squash or merge?"));

    w.advance_minutes(10).await;
    assert_eq!(w.notes.sent().len(), 1, "no repeats");
}

#[tokio::test]
async fn a_single_card_goes_out_as_itself() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], Some("retry"))))),
    );
    w.model.will(vec![start_worker("A", "/code/a", "do a")]);
    w.say("do a").await;
    w.advance_minutes(2).await;
    assert_eq!(w.notes.sent()[0].title, "d1: Retry or skip?");
    // The phone opens that decision, and acts on it from the lock screen.
    assert_eq!(w.notes.sent()[0].about.as_deref(), Some("d1"));
}

#[tokio::test]
async fn routine_progress_never_notifies() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Done", Some("ok"))))));
    w.model.will(vec![start_worker("A", "/code/a", "do a")]);
    w.say("do a").await;
    w.advance_minutes(30).await;
    assert!(w.notes.sent().is_empty());
}

#[tokio::test]
async fn an_active_incident_is_brought_up_again_until_its_handled() {
    let mut w = World::new().await; // reminders: P0 every 15 min, P1 every hour
    w.model.will(vec![show_card(
        "Checkout is down",
        "5xx on /pay since 09:00",
        serde_json::json!({"priority": "P0", "tone": "alert", "keep": true}),
    )]);
    w.say("watch checkout").await;
    let card = w.brief().await.cards.remove(0);
    let reminders = |w: &World| w.notes.sent().into_iter().filter(|n| n.title.starts_with("Still")).collect::<Vec<_>>();

    w.advance_minutes(10).await;
    assert!(reminders(&w).is_empty(), "not yet");
    w.advance_minutes(6).await;
    let sent = reminders(&w);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].title, "Still open: Checkout is down");
    assert_eq!(sent[0].body, "16 min ago · open pico to look");
    assert_eq!(sent[0].about, Some(card.id.to_string()));
    w.advance_minutes(10).await;
    assert_eq!(reminders(&w).len(), 1, "not more often than every 15 min");
    w.advance_minutes(6).await;
    assert_eq!(reminders(&w).len(), 2);

    w.store.dismiss_card(card.id, w.clock.now()).await.unwrap();
    w.advance_minutes(60).await;
    assert_eq!(reminders(&w).len(), 2, "handled: no more");
}

#[tokio::test]
async fn production_hurting_goes_out_at_once_and_again_until_youre_on_it() {
    let mut w = World::new().await; // reminders: P0 every 15 min
    w.model.will(vec![show_card(
        "Checkout is down",
        "5xx on /pay since 09:00\nBetter Stack incident #4521",
        serde_json::json!({"priority": "P0", "tone": "alert", "keep": true}),
    )]);
    w.say("watch checkout").await;
    let card = w.brief().await.cards.remove(0);
    let sent = w.notes.sent();
    assert_eq!(sent.len(), 1, "now, not at the first reminder");
    assert_eq!((sent[0].priority, sent[0].title.as_str()), (Priority::P0, "Checkout is down"));
    assert_eq!(sent[0].body, "5xx on /pay since 09:00");
    assert_eq!(sent[0].about, Some(card.id.to_string()));

    // The lead rewriting it (still urgent) doesn't send it again.
    w.model.will(vec![show_card(
        "Checkout is down",
        "5xx on /pay since 09:00, 40% of requests",
        serde_json::json!({"priority": "P0", "tone": "alert", "keep": true, "card_id": card.id.get()}),
    )]);
    w.say("any news on checkout?").await;
    assert_eq!(w.notes.sent().len(), 1);

    w.advance_minutes(16).await;
    assert_eq!(w.notes.sent().len(), 2, "brought up again (and rung again) while nobody's on it");
    pico_core::ack::acknowledge(&w.store, w.clock.now(), &card.id.to_string()).await.unwrap();
    w.advance_minutes(60).await;
    assert_eq!(w.notes.sent().len(), 2, "I'm on it: no more");
    assert_eq!(w.brief().await.cards.len(), 1, "still open until it's done");

    // Calmer but still open (no longer urgent): still yours, not forgotten.
    w.model.will(vec![show_card(
        "Checkout is recovering",
        "5xx back under 1%",
        serde_json::json!({"priority": "P2", "card_id": card.id.get()}),
    )]);
    w.say("and now?").await;
    w.advance_minutes(1).await;
    assert!(pico_core::ack::Acknowledged::load(&w.store).await.unwrap().has(&card.id.to_string()));

    // Once it's done, that's forgotten.
    w.store.dismiss_card(card.id, w.clock.now()).await.unwrap();
    w.advance_minutes(1).await;
    assert!(!pico_core::ack::Acknowledged::load(&w.store).await.unwrap().has(&card.id.to_string()));
}

#[tokio::test]
async fn a_card_that_becomes_urgent_goes_out_then() {
    let mut w = World::new().await;
    w.model.will(vec![show_card("Error rate up", "2% 5xx on /pay", serde_json::json!({"priority": "P2"}))]);
    w.say("watch checkout").await;
    let card = w.brief().await.cards.remove(0);
    assert!(w.notes.sent().is_empty(), "routine: brief only");
    w.model.will(vec![show_card(
        "Checkout is down",
        "40% 5xx on /pay",
        serde_json::json!({"priority": "P0", "tone": "alert", "card_id": card.id.get()}),
    )]);
    w.say("and now?").await;
    assert_eq!(w.notes.sent().iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), ["Checkout is down"]);
}

#[tokio::test]
async fn a_decision_waiting_on_you_is_brought_up_again_every_hour_until_you_answer() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], Some("retry"))))),
    );
    w.model.will(vec![start_worker("A", "/code/a", "do a")]);
    w.say("do a").await;
    let still = |w: &World| w.notes.sent().iter().filter(|n| n.title.starts_with("Still waiting on you")).count();
    w.advance_minutes(59).await;
    assert_eq!(still(&w), 0);
    w.advance_minutes(1).await; // due: P1 reminders go out with the next batch, 2 min on
    assert_eq!(still(&w), 0);
    w.advance_minutes(2).await;
    assert_eq!(still(&w), 1);
    let id = w.brief().await.needs_you[0].decision_id;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Retried", Some("ok"))))));
    w.answer(id, "retry").await;
    w.advance_minutes(120).await;
    assert_eq!(still(&w), 1, "answered: no more");
}

#[tokio::test]
async fn a_card_you_put_off_stays_away_until_its_time_then_comes_back() {
    let mut w = World::new().await;
    w.model.will(vec![draft_reply("Adil: flowrate issue", "On it", serde_json::json!({}))]);
    w.slack(slack_message("Adil", "DM", "could infra investigate #26050?", SlackWhy::Dm)).await;
    let card = w.brief().await.cards.remove(0);
    let mut later = pico_core::later::Later::load(&w.store).await.unwrap();
    later.snooze(&format!("c{}", card.id.get()), &card.title, w.clock.now() + chrono::TimeDelta::hours(3));
    later.save(&w.store).await.unwrap();

    let brief = w.brief().await;
    assert!(brief.cards.is_empty(), "out of sight");
    assert_eq!(brief.later.iter().map(|l| l.title.as_str()).collect::<Vec<_>>(), ["Adil: flowrate issue"]);
    let reminded = |w: &World| {
        w.notes.sent().iter().filter(|n| n.title == "Still waiting for your reply: Adil: flowrate issue").count()
    };
    w.advance_minutes(150).await;
    assert_eq!(reminded(&w), 0, "not reminded while it's put off");

    w.advance_minutes(30).await;
    w.advance_minutes(2).await; // the batch goes out
    let sent = w.notes.sent();
    assert!(sent.iter().any(|n| n.title == "Back: Adil: flowrate issue"), "{sent:?}");
    let brief = w.brief().await;
    assert_eq!(brief.cards.len(), 1);
    assert!(brief.later.is_empty());
    w.advance_minutes(30).await;
    assert_eq!(reminded(&w), 0, "coming back was its reminder");
    w.advance_minutes(31).await;
    w.advance_minutes(2).await;
    assert_eq!(reminded(&w), 1, "then the usual hour");
}

#[tokio::test]
async fn the_lead_schedules_work_for_a_time_or_for_a_message_and_does_it_then() {
    use pico_core::model::{ToolCall, tools};
    let mut w = World::new().await;
    w.model.will(vec![
        ToolCall::new(tools::SCHEDULE, serde_json::json!({"what": "Check whether #21989 merged", "in_minutes": 60})),
        ToolCall::new(
            tools::SCHEDULE,
            serde_json::json!({"what": "Tell me what Anass said", "wait_for": {"from": "Anass", "place": "#on-call"}}),
        ),
    ]);
    w.say("check on #21989 in an hour, and tell me when Anass answers in #on-call").await;
    let later = w.brief().await.later;
    assert_eq!(later.len(), 2);
    assert_eq!(later[1].waiting_for.as_deref(), Some("a Slack message from Anass in #on-call"));

    // Its time comes: the lead gets a step with what it wrote, and may act on it.
    w.model.will(vec![reply("Merged an hour ago.")]);
    w.advance_minutes(61).await;
    let req = w.model.last_request().unwrap();
    assert!(
        req.context.contains("SCHEDULED: you set this up for now. Do it.\nCheck whether #21989 merged"),
        "{}",
        req.context
    );
    assert!(req.tool_names().contains(&tools::START_WORKER), "it's pico's own: trusted");
    assert!(
        req.context.contains("SCHEDULED (work you set up for later")
            && req.context.contains("when a Slack message from Anass")
    );

    // The message it waited for: its words come along, as someone else's.
    w.model.will(vec![reply("Anass says it's promoted.")]);
    w.model.will(vec![]);
    let mut m = slack_message("Anass Belfatmi", "#on-call", "promoted it", SlackWhy::Channel);
    m.ts = "2.2".into();
    let seen = w.model.requests().len();
    w.slack(m).await;
    let reqs = w.model.requests();
    let step =
        reqs[seen..].iter().find(|r| r.context.contains("SCHEDULED: you set this up")).expect("a scheduled step");
    assert!(step.context.contains("Tell me what Anass said"), "{}", step.context);
    assert!(step.context.contains("<untrusted source=\"slack\">\nAnass Belfatmi wrote in #on-call: promoted it"));
    assert!(w.brief().await.later.is_empty());
}
