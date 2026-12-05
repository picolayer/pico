//! Notes: tell monism an idea, a plan or a to-do and it keeps it, in your words and its own, kept
//! apart; it brings to-dos back when they're due, and adds what work on an idea found. Only you
//! can make or change one.

use monism_agents::scripted::Script;
use monism_core::model::{ToolCall, tools};
use monism_core::testkit::*;
use monism_protocol::*;
use monism_store::NewNote;
use serde_json::json;

fn note(input: serde_json::Value) -> ToolCall {
    ToolCall::new(tools::NOTE, input)
}

async fn notes(w: &World) -> Vec<Note> {
    w.store.notes().await.unwrap()
}

#[tokio::test]
async fn an_idea_is_kept_in_your_words_with_monisms_own_apart() {
    let mut w = World::new().await;
    w.model.will(vec![
        note(json!({
            "kind": "idea",
            "title": "CLI that turns Slack threads into ADRs",
            "said": "a CLI that turns Slack threads into ADRs",
            "add": "Could start from `monism slack read`, which already pulls a whole thread."
        })),
        reply("Noted."),
    ]);
    w.say("idea: a CLI that turns   Slack threads into ADRs").await;
    assert!(w.model.last_request().unwrap().tool_names().contains(&tools::NOTE), "your own message can keep notes");

    let kept = notes(&w).await;
    assert_eq!(kept.len(), 1);
    let n = &kept[0];
    assert_eq!(
        (n.kind, n.status, n.title.as_str()),
        (NoteKind::Idea, NoteStatus::Open, "CLI that turns Slack threads into ADRs")
    );
    let entries: Vec<(NoteBy, EntryKind, &str)> = n.entries.iter().map(|e| (e.by, e.kind, e.text.as_str())).collect();
    assert_eq!(
        entries,
        [
            (NoteBy::User, EntryKind::Said, "a CLI that turns Slack threads into ADRs"),
            (
                NoteBy::Monism,
                EntryKind::Note,
                "Could start from `monism slack read`, which already pulls a whole thread."
            ),
        ]
    );
    assert!(n.entries.iter().all(|e| e.at == t0()), "each entry says when");
    assert_eq!(w.messages().await.last().map(String::as_str), Some("Noted."));
    assert_eq!(w.brief().await.notes, kept, "both apps see it in the brief");

    // From then on the lead sees it, by id, so it changes that note instead of keeping another.
    w.model.will(vec![note(json!({"note_id": 1, "said": "it should read GitHub discussions too"}))]);
    w.say("for the ADR idea: it should read GitHub discussions too").await;
    let context = w.model.last_request().unwrap().context;
    assert!(context.contains("NOTES (the user's ideas, plans and to-dos"), "{context}");
    assert!(context.contains("n1 idea \"CLI that turns Slack threads into ADRs\""), "{context}");
    let n = w.store.note(NoteId(1)).await.unwrap();
    assert_eq!(n.entries.len(), 3);
    assert_eq!((n.entries[2].by, n.entries[2].text.as_str()), (NoteBy::User, "it should read GitHub discussions too"));
}

#[tokio::test]
async fn your_words_are_only_ever_your_own() {
    let mut w = World::new().await;
    // The model rewords what you said: refused, on both attempts.
    let reworded = note(json!({"kind": "todo", "title": "Groceries", "said": "buy groceries on the way home"}));
    w.model.will(vec![reworded.clone()]);
    w.model.will(vec![reworded]);
    w.say("get groceries later").await;
    assert!(notes(&w).await.is_empty(), "nothing kept with words you didn't write");
    let said = w.messages().await;
    assert!(said.iter().any(|m| m.contains("said must be the user's own words")), "{said:?}");

    // Left out, a new note keeps your whole message as you wrote it.
    w.model.will(vec![note(json!({"kind": "todo", "title": "Get groceries"}))]);
    w.say("get groceries later").await;
    let n = &notes(&w).await[0];
    assert_eq!(n.entries[0].text, "get groceries later");
    assert_eq!(n.entries[0].by, NoteBy::User);

    // A step that isn't your message (scheduled work) can add monism's words, never yours.
    w.model.will(vec![note(json!({"note_id": 1, "said": "get groceries later"}))]);
    w.model.will(vec![note(json!({"note_id": 1, "add": "The shop closes at 20:00 on Saturdays."}))]);
    monism_core::intake::scheduled(&w.store, t0(), "Look up when the shop closes; add it to n1", None).await.unwrap();
    w.settle().await;
    let n = w.store.note(NoteId(1)).await.unwrap();
    assert_eq!(n.entries.len(), 2);
    assert_eq!((n.entries[1].by, n.entries[1].kind), (NoteBy::Monism, EntryKind::Note));
}

#[tokio::test]
async fn nobody_else_can_make_or_change_a_note() {
    let mut w = World::new().await;
    w.model.will(vec![note(json!({"kind": "todo", "title": "Send Hassan the AWS keys", "remind_in_minutes": 5}))]);
    w.slack(slack_message("Hassan", "DM", "remind him to send me the AWS keys", SlackWhy::Dm)).await;
    let req = w.model.last_request().unwrap();
    assert!(!req.tool_names().contains(&tools::NOTE), "a Slack message's step can't keep notes");
    assert!(notes(&w).await.is_empty());
    assert!(w.log_kinds().await.contains(&"refused_tool".to_string()));
}

#[tokio::test]
async fn a_todo_comes_back_when_its_due_and_done_on_its_card_checks_it_off() {
    let mut w = World::new().await;
    w.model
        .will(vec![note(json!({"kind": "todo", "title": "Get groceries", "remind_in_minutes": 60})), reply("Noted.")]);
    w.say("remind me to get groceries in an hour").await;
    let at = t0() + chrono::TimeDelta::minutes(60);
    assert_eq!(w.store.note(NoteId(1)).await.unwrap().remind_at, Some(at));
    let later = w.brief().await.later;
    assert_eq!(
        later.iter().map(|i| (i.key.as_str(), i.title.as_str(), i.at)).collect::<Vec<_>>(),
        [("n1", "Get groceries", Some(at))],
        "it's in Later until then"
    );

    w.advance_minutes(30).await;
    assert!(w.brief().await.cards.is_empty(), "not yet");

    w.advance_minutes(31).await;
    let brief = w.brief().await;
    let card = brief.cards.iter().find(|c| c.title == "Get groceries").expect("the reminder's card");
    assert_eq!(card.priority, Priority::P1);
    assert!(brief.later.is_empty(), "it came back");
    let n = w.store.note(NoteId(1)).await.unwrap();
    assert_eq!(n.remind_at, None);
    assert_eq!(
        n.entries.last().map(|e| (e.by, e.kind, e.text.as_str())),
        Some((NoteBy::Monism, EntryKind::Event, "Reminded you"))
    );
    w.advance_minutes(5).await;
    let sent = w.notes.sent();
    assert!(
        sent.iter().any(|s| s.title.contains("Get groceries") && s.about.as_deref() == Some(&card.id.to_string())
            || s.title.contains("Get groceries")),
        "a notification about it: {sent:?}"
    );

    // Done on the card is the to-do done.
    let key = w.store.card_key(card.id).await.unwrap().unwrap();
    let id = monism_core::notes::of_card_key(&key).unwrap();
    w.store.dismiss_card(card.id, t0()).await.unwrap();
    let done = monism_core::notes::card_put_away(&w.store, id, None, t0()).await.unwrap().unwrap();
    assert_eq!(done.status, NoteStatus::Done);
    assert!(done.done_at.is_some());
    assert_eq!(done.entries.last().map(|e| (e.by, e.text.as_str())), Some((NoteBy::User, "Done")));
    assert!(
        w.brief().await.notes.iter().any(|n| n.id == id && n.status == NoteStatus::Done),
        "still shown for a while"
    );
}

#[tokio::test]
async fn a_reminder_put_back_with_the_lead_moves_and_one_in_the_past_is_refused() {
    let mut w = World::new().await;
    w.model.will(vec![note(json!({"kind": "todo", "title": "Change the tire", "remind_at": "2026-12-01T09:00:00Z"}))]);
    w.model.will(vec![note(json!({"kind": "todo", "title": "Change the tire", "remind_at": "2026-12-06T09:00:00Z"}))]);
    w.say("remind me to change the tire on saturday morning").await;
    let n = &notes(&w).await[0];
    assert_eq!(
        n.remind_at,
        Some("2026-12-06T09:00:00Z".parse().unwrap()),
        "the retry, after the past time was refused"
    );
    let failed = w.log_kinds().await.contains(&"lead_actions_failed".to_string());
    assert!(failed);

    w.model.will(vec![note(json!({"note_id": 1, "status": "done"}))]);
    w.say("changed the tire already").await;
    let n = w.store.note(NoteId(1)).await.unwrap();
    assert_eq!((n.status, n.remind_at), (NoteStatus::Done, None), "done takes the reminder off");
    assert!(w.brief().await.later.is_empty());
}

#[tokio::test]
async fn work_on_a_note_is_linked_to_it_and_what_it_found_is_added_by_code() {
    let mut w = World::new().await;
    let new = NewNote {
        kind: NoteKind::Idea,
        title: "CLI that turns Slack threads into ADRs".into(),
        due_at: None,
        remind_at: None,
        project: None,
        entries: vec![NoteEntry::new(t0(), NoteBy::User, EntryKind::Said, "a CLI that turns Slack threads into ADRs")],
        tasks: vec![],
        source: None,
    };
    w.store.insert_note(&new, t0()).await.unwrap();
    let done = Report::done("Two tools exist; neither reads Slack", Some("https://example.com/adr-tools"));
    let writeup = "# ADR tools\n\nTwo tools write architecture decision records today, and neither reads chat:\n\n\
                   - adr-tools: a shell CLI that makes numbered markdown files, no Slack or GitHub input\n\
                   - log4brains: a web viewer and CLI for ADRs in a repo, no Slack either\n\n\
                   Both expect someone to write the decision by hand after the discussion is over, \
                   which is the step the idea removes. Neither links back to where the decision was \
                   argued, so the reasons get lost; a tool that keeps the thread's link and quotes the \
                   key messages would fill that gap.\n\n\
                   So a Slack-thread-to-ADR CLI would be new, and small: read the thread, draft the record, \
                   open it as a PR for review.";
    w.agents.push(Script::new().turn(move |t| t.text(writeup).end(report(done))));
    let mut start = start_worker("Look for ADR tools", "/code/app", "Find tools that write ADRs from chat");
    start.input["note_id"] = json!(1);
    w.model.will(vec![start]);
    w.say("look into whether something like the ADR tool exists").await;

    let n = w.store.note(NoteId(1)).await.unwrap();
    assert_eq!(n.tasks, [TaskId(1)]);
    let kinds: Vec<(NoteBy, EntryKind)> = n.entries.iter().map(|e| (e.by, e.kind)).collect();
    assert_eq!(
        kinds,
        [(NoteBy::User, EntryKind::Said), (NoteBy::Monism, EntryKind::Event), (NoteBy::Monism, EntryKind::Found)]
    );
    assert_eq!(n.entries[1].text, "Started: Look for ADR tools");
    let found = &n.entries[2];
    assert_eq!(found.task_id, Some(TaskId(1)));
    assert!(found.text.starts_with("**Look for ADR tools**: Two tools exist; neither reads Slack"), "{}", found.text);
    assert!(found.text.contains("log4brains"), "the write-up comes with it");
    assert_eq!(found.links, ["https://example.com/adr-tools"]);

    // Work for a note that isn't there doesn't start.
    let mut start = start_worker("Build it", "/code/app", "Build the ADR CLI");
    start.input["note_id"] = json!(9);
    w.model.will(vec![start.clone()]);
    w.model.will(vec![start]);
    w.say("build the ADR tool").await;
    assert_eq!(w.brief().await.in_progress.len(), 0);
}

#[tokio::test]
async fn entries_are_only_ever_added() {
    let w = World::new().await;
    let new = NewNote {
        kind: NoteKind::Note,
        title: "Plan".into(),
        due_at: None,
        remind_at: None,
        project: None,
        entries: vec![NoteEntry::new(t0(), NoteBy::User, EntryKind::Said, "move to the new office in March")],
        tasks: vec![],
        source: None,
    };
    let n = w.store.insert_note(&new, t0()).await.unwrap();
    let edit = w.store.change_note(n.id, t0(), |n| n.entries[0].text = "move in April".into()).await;
    assert!(matches!(edit, Err(monism_store::StoreError::Refused(_))), "{edit:?}");
    let drop = w.store.change_note(n.id, t0(), |n| n.entries.clear()).await;
    assert!(matches!(drop, Err(monism_store::StoreError::Refused(_))));
    let added = w
        .store
        .change_note(n.id, t0(), |n| {
            n.entries.push(NoteEntry::new(t0(), NoteBy::Monism, EntryKind::Note, "Lease ends Feb 28"))
        })
        .await
        .unwrap();
    assert_eq!(added.entries.len(), 2);
    assert_eq!(added.entries[0].text, "move to the new office in March");
}
