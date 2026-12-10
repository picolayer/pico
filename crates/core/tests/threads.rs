//! Threads: everything about one thing together, in the order it happened, so a card shows what
//! came before it (what you asked, the work, the cards before it and how you answered them).

use pico_agents::scripted::Script;
use pico_core::testkit::*;
use pico_protocol::*;
use serde_json::json;

fn kinds(t: &Thread) -> Vec<&'static str> {
    t.entries
        .iter()
        .map(|e| match e {
            ThreadEntry::You { .. } => "you",
            ThreadEntry::Pico { .. } => "pico",
            ThreadEntry::Slack { .. } => "slack",
            ThreadEntry::Task { .. } => "task",
            ThreadEntry::Card { .. } => "card",
            ThreadEntry::Note { .. } => "note",
        })
        .collect()
}

#[tokio::test]
async fn what_you_asked_its_work_and_its_card_are_one_thread_and_any_of_them_finds_it() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new().turn(|t| {
            t.end(report(Report::done("Bumped serde to 1.0.229", Some("https://github.com/acme/app/pull/43"))))
        }),
    );
    w.model.will(vec![start_worker("Bump serde", "/code/app", "Bump it")]);
    w.say("bump serde").await;
    w.model.will(vec![reply("4")]);
    w.say("2 + 2").await;

    let all = pico_core::threads::build(&w.store).await.unwrap();
    assert_eq!(all.len(), 2, "the question on its own is another thread");
    let card = w.brief().await.cards[0].id;
    let t = pico_core::threads::find(&w.store, &format!("c{}", card.get())).await.unwrap().unwrap();
    assert_eq!(kinds(&t)[..2], ["you", "task"]);
    assert!(kinds(&t).contains(&"card"));
    assert_eq!(t.summary.title, "Bump serde", "named as the lead named the work");
    assert_eq!((t.summary.state, t.summary.from), (ThreadState::NeedsYou, ThreadFrom::You));
    assert_eq!(t.summary.open, [format!("c{}", card.get())]);
    assert_eq!(t.summary.tasks, [TaskId(1)]);
    assert_eq!(pico_core::threads::find(&w.store, "t1").await.unwrap().unwrap().summary.key, t.summary.key);
    assert!(pico_core::threads::find(&w.store, "c999").await.unwrap().is_none());

    // Put away, the card says what became of it, and the thread is done.
    w.store.dismiss_card(card, t0()).await.unwrap();
    let t = pico_core::threads::find(&w.store, &t.summary.key).await.unwrap().unwrap();
    assert_eq!(t.summary.state, ThreadState::Done);
    assert!(t.entries.iter().any(|e| matches!(e, ThreadEntry::Card { outcome: Some(_), .. })));
}

#[tokio::test]
async fn work_started_from_a_card_carries_on_its_thread() {
    let mut w = World::new().await;
    let mut found = Report::done("Found the cause", Some("log line 12"));
    found.next = vec![NextStep {
        label: "Fix it".into(),
        detail: None,
        instructions: Some("Fix the slow query".into()),
        url: None,
        after: None,
        continue_on: None,
        project: None,
        run: None,
        taken: None,
    }];
    w.agents.push(Script::new().turn(move |t| t.end(report(found))));
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Fixed it", Some("PR #9"))))));
    w.model.will(vec![start_worker("Find the cause", "/code/app", "Look")]);
    w.say("why is it slow").await;
    let card = w.brief().await.cards[0].id;
    pico_core::intake::act(&w.store, t0(), card, 0).await.unwrap();
    w.settle().await;

    let all = pico_core::threads::build(&w.store).await.unwrap();
    assert_eq!(all.len(), 1, "{:?}", all.iter().map(|t| &t.summary.title).collect::<Vec<_>>());
    assert_eq!(all[0].summary.tasks.len(), 2);
}

#[tokio::test]
async fn a_dm_is_one_conversation_until_it_goes_quiet_for_half_an_hour() {
    let mut w = World::new().await;
    for (i, text) in
        ["can you look at the deploy?", "it's failing on staging", "different thing: lunch?"].iter().enumerate()
    {
        if i == 2 {
            w.advance_minutes(90).await;
        } else if i == 1 {
            w.advance_minutes(5).await;
        }
        w.model.will(vec![show_card(&format!("Nadir: {text}"), text, json!({}))]);
        w.slack(slack_message("Nadir", "DM", text, SlackWhy::Dm)).await;
    }
    let all = pico_core::threads::build(&w.store).await.unwrap();
    let mut sizes: Vec<(String, usize)> = all
        .iter()
        .map(|t| (t.summary.title.clone(), t.entries.iter().filter(|e| matches!(e, ThreadEntry::Slack { .. })).count()))
        .collect();
    sizes.sort();
    assert_eq!(
        sizes,
        [("Nadir: can you look at the deploy?".to_string(), 2), ("Nadir: different thing: lunch?".to_string(), 1)]
    );
    let t = all.iter().find(|t| t.summary.title.contains("deploy")).unwrap();
    assert_eq!((t.summary.from, t.summary.with.as_deref()), (ThreadFrom::Slack, Some("Nadir")));
}
