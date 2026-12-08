use chrono::{TimeZone, Utc};
use pico_protocol::*;
use pico_store::*;

fn t0() -> Time {
    Utc.with_ymd_and_hms(2026, 12, 2, 9, 0, 0).unwrap()
}

fn user_message(text: &str) -> NewSignal {
    NewSignal {
        source: Source::Me,
        sender: "me".into(),
        kind: SignalKind::UserMessage { text: text.into() },
        priority: Priority::P1,
        task_id: None,
        situation_id: None,
        summary: text.into(),
    }
}

#[tokio::test]
async fn signals_are_logged_and_processed_once() {
    let store = Store::in_memory().await.unwrap();
    let s1 = store.insert_signal(&user_message("fix the flaky test"), t0()).await.unwrap();
    let s2 = store.insert_signal(&user_message("and the docs"), t0()).await.unwrap();
    assert_eq!((s1.id, s2.id), (SignalId(1), SignalId(2)));

    let pending = store.unprocessed_signals().await.unwrap();
    assert_eq!(pending.iter().map(|s| s.id.get()).collect::<Vec<_>>(), vec![1, 2]);

    store.mark_processed(SignalId(1), t0()).await.unwrap();
    let pending = store.unprocessed_signals().await.unwrap();
    assert_eq!(pending.iter().map(|s| s.id.get()).collect::<Vec<_>>(), vec![2]);
    assert_eq!(store.signal(SignalId(1)).await.unwrap().processed_at, Some(t0()));

    // Every signal also landed in the raw log, with its full body.
    let log = store.log_since(0).await.unwrap();
    let signals: Vec<_> = log.iter().filter(|e| e.kind == "signal").collect();
    assert_eq!(signals.len(), 2);
    assert_eq!(signals[0].body["id"], 1);
    assert_eq!(signals[0].body["kind"]["text"], "fix the flaky test");
}

#[tokio::test]
async fn tasks_round_trip_every_field() {
    let store = Store::in_memory().await.unwrap();
    let sit = store.insert_situation("Flaky ingest test", Priority::P2, t0()).await.unwrap();
    let mut task = store
        .insert_task(
            &NewTask {
                situation_id: sit.id,
                title: "Fix flaky test".into(),
                repo: "/code/ingest".into(),
                instructions: "Make it pass reliably".into(),
                backend: "scripted".into(),
                signal_id: Some(SignalId(7)),
                context: Some("work".into()),
            },
            t0(),
        )
        .await
        .unwrap();
    assert_eq!(task.status, TaskStatus::Starting);
    assert_eq!(task.context.as_deref(), Some("work"));

    task.status = TaskStatus::Done;
    task.native_session_id = Some("abc".into());
    task.summary = Some("Fixed by waiting for the port".into());
    task.proof = Some("https://github.com/acme/ingest/pull/7".into());
    task.unverified = false;
    task.nudged = true;
    task.silent_flagged = true;
    task.updated_at = t0() + chrono::Duration::minutes(5);
    store.update_task(&task).await.unwrap();
    assert_eq!(store.task(task.id).await.unwrap(), task);
    assert_eq!(store.tasks_with_status(&[TaskStatus::Done]).await.unwrap().len(), 1);
    assert!(store.tasks_with_status(&[TaskStatus::Running]).await.unwrap().is_empty());
}

#[tokio::test]
async fn decisions_answer_once_and_are_found_by_question() {
    let store = Store::in_memory().await.unwrap();
    let new = NewDecision {
        task_id: Some(TaskId(1)),
        situation_id: Some(SituationId(1)),
        kind: DecisionKind::WorkerQuestion,
        question: "Retry the flaky test, or skip it?".into(),
        context: Some("It failed twice today on CI, never locally.".into()),
        options: vec!["retry".into(), "skip".into()],
        choices: vec![Choice {
            option: "retry".into(),
            does: "Runs it again with logs on".into(),
            pros: vec!["finds the cause".into()],
            cons: vec!["10 more minutes".into()],
            one_way: false,
        }],
        recommendation: Some("retry".into()),
        recommendation_reason: None,
        scope: Scope::Once,
        priority: Priority::P1,
    };
    let d = store.insert_decision(&new, t0()).await.unwrap();
    assert_eq!(store.open_decisions().await.unwrap().len(), 1);
    assert_eq!((d.context.clone(), d.choices.clone()), (new.context.clone(), new.choices.clone()));

    let answer =
        DecisionAnswer { answer: "retry".into(), answered_by: AnsweredBy::Me, reason: None, scope: Scope::Standing };
    let answered = store.answer_decision(d.id, &answer, t0()).await.unwrap();
    assert_eq!(answered.answer.as_deref(), Some("retry"));
    assert_eq!(answered.scope, Scope::Standing);
    assert!(store.open_decisions().await.unwrap().is_empty());

    // Answering twice is refused: the decision log is append-only in spirit.
    assert!(
        matches!(store.answer_decision(d.id, &answer, t0()).await, Err(StoreError::AlreadyAnswered(id)) if id == d.id)
    );
    assert!(matches!(store.answer_decision(DecisionId(999), &answer, t0()).await, Err(StoreError::NotFound(_))));

    // Same question, different punctuation and case.
    let like = store.answered_decisions_like("retry the flaky test or skip it").await.unwrap();
    assert_eq!(like.len(), 1);
    assert!(store.answered_decisions_like("something else").await.unwrap().is_empty());

    let kinds: Vec<_> = store.log_since(0).await.unwrap().into_iter().map(|e| e.kind).collect();
    assert_eq!(kinds, vec!["decision_created", "decision_answered"]);
}

#[tokio::test]
async fn permission_decisions_keep_their_payload() {
    let store = Store::in_memory().await.unwrap();
    let kind = DecisionKind::Permission {
        request_id: "req-1".into(),
        tool: "Bash".into(),
        input: serde_json::json!({"command": "rm -rf build"}),
    };
    let d = store
        .insert_decision(
            &NewDecision {
                task_id: Some(TaskId(3)),
                situation_id: None,
                kind: kind.clone(),
                question: "Allow Bash: rm -rf build?".into(),
                context: None,
                options: vec!["allow".into(), "deny".into()],
                choices: vec![],
                recommendation: None,
                recommendation_reason: None,
                scope: Scope::Once,
                priority: Priority::P1,
            },
            t0(),
        )
        .await
        .unwrap();
    assert_eq!(store.decision(d.id).await.unwrap().kind, kind);
}

#[tokio::test]
async fn messages_page_by_id() {
    let store = Store::in_memory().await.unwrap();
    store.insert_message("On it.", Some(SignalId(1)), t0()).await.unwrap();
    store.insert_message("Started t1.", Some(SignalId(1)), t0()).await.unwrap();
    assert_eq!(store.messages_after(MessageId(0)).await.unwrap().len(), 2);
    let after_first = store.messages_after(MessageId(1)).await.unwrap();
    assert_eq!(after_first.len(), 1);
    assert_eq!(after_first[0].text, "Started t1.");
}

#[tokio::test]
async fn the_last_messages_come_oldest_first() {
    let store = Store::in_memory().await.unwrap();
    for text in ["one", "two", "three"] {
        store.insert_message(text, None, t0()).await.unwrap();
    }
    let last: Vec<_> = store.last_messages(2).await.unwrap().into_iter().map(|m| m.text).collect();
    assert_eq!(last, ["two", "three"]);
}

#[tokio::test]
async fn data_survives_reopening_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pico.db");
    let path = path.to_str().unwrap();
    {
        let store = Store::open(path).await.unwrap();
        store.insert_signal(&user_message("remember me"), t0()).await.unwrap();
        store.set_meta("hello", "world").await.unwrap();
    }
    let store = Store::open(path).await.unwrap();
    assert_eq!(store.unprocessed_signals().await.unwrap()[0].summary, "remember me");
    assert_eq!(store.meta("hello").await.unwrap().as_deref(), Some("world"));
    assert_eq!(store.meta("schema_version").await.unwrap(), Some(SCHEMA_VERSION.to_string()));
}

fn question(text: &str) -> NewDecision {
    NewDecision {
        task_id: Some(TaskId(1)),
        situation_id: Some(SituationId(1)),
        kind: DecisionKind::WorkerQuestion,
        question: text.into(),
        context: None,
        options: vec!["a".into(), "b".into()],
        choices: vec![],
        recommendation: None,
        recommendation_reason: None,
        scope: Scope::Once,
        priority: Priority::P1,
    }
}

fn answered(answer: &str) -> DecisionAnswer {
    DecisionAnswer { answer: answer.into(), answered_by: AnsweredBy::Me, reason: None, scope: Scope::Once }
}

fn routes(decision_id: DecisionId) -> NewSignal {
    NewSignal {
        source: Source::Me,
        sender: "me".into(),
        kind: SignalKind::DecisionAnswered { decision_id, answer: "a".into() },
        priority: Priority::P1,
        task_id: Some(TaskId(1)),
        situation_id: Some(SituationId(1)),
        summary: format!("{decision_id}: a"),
    }
}

#[tokio::test]
async fn an_answer_and_the_signal_that_routes_it_are_written_together() {
    let store = Store::in_memory().await.unwrap();
    let d = store.insert_decision(&question("A or B?"), t0()).await.unwrap();
    let (answered_d, signal) = store.answer_with_signal(d.id, &answered("a"), &routes(d.id), t0()).await.unwrap();
    assert_eq!(answered_d.answer.as_deref(), Some("a"));
    assert_eq!(store.signal(signal.id).await.unwrap().task_id, Some(TaskId(1)));

    // A second answer fails as a whole: no orphan signal is left behind.
    let err = store.answer_with_signal(d.id, &answered("b"), &routes(d.id), t0()).await.unwrap_err();
    assert!(matches!(err, StoreError::AlreadyAnswered(_)));
    assert_eq!(store.unprocessed_signals().await.unwrap().len(), 1);
    assert_eq!(store.decision(d.id).await.unwrap().answer.as_deref(), Some("a"));
}

#[tokio::test]
async fn decisions_answered_without_asking_are_recorded_in_one_step() {
    let store = Store::in_memory().await.unwrap();
    let a = DecisionAnswer {
        answer: "a".into(),
        answered_by: AnsweredBy::Rule,
        reason: Some("read-only".into()),
        scope: Scope::Once,
    };
    let d = store.insert_answered_decision(&question("Allow Read?"), &a, t0()).await.unwrap();
    assert_eq!(d.answered_by, Some(AnsweredBy::Rule));
    assert!(store.open_decisions().await.unwrap().is_empty());
}

/// A caller that gives up mid-write (a dropped HTTP request, a timeout) must not leave the
/// connection inside a transaction or a write half-done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelled_callers_never_leave_a_write_half_done() {
    let store = Store::in_memory().await.unwrap();
    for i in 0..200 {
        // Poll the write once, then drop it.
        let _ = tokio::time::timeout(
            std::time::Duration::from_nanos(1),
            store.insert_signal(&user_message(&format!("m{i}")), t0()),
        )
        .await;
    }
    // Every write that started finished whole: each signal has exactly one raw-log entry.
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    let signals = store.unprocessed_signals().await.unwrap().len();
    let logged = store.log_since(0).await.unwrap().into_iter().filter(|e| e.kind == "signal").count();
    assert_eq!(signals, logged);
    // And the connection is usable, outside any transaction.
    store.insert_signal(&user_message("after"), t0()).await.unwrap();
    assert_eq!(store.unprocessed_signals().await.unwrap().len(), signals + 1);
}

#[tokio::test]
async fn the_log_reads_by_task_kind_and_from_the_end() {
    let store = Store::in_memory().await.unwrap();
    let t = |n| Some(TaskId(n));
    for (kind, task) in [("worker_event", t(1)), ("worker_event", t(2)), ("lead_step", None), ("worker_event", t(1))] {
        store.append_log(t0(), kind, task, &serde_json::json!({"kind": kind})).await.unwrap();
    }
    let seqs = |es: Vec<api::LogEntry>| es.into_iter().map(|e| e.seq).collect::<Vec<_>>();

    let task1 = store.log(&LogQuery { task: t(1), ..Default::default() }).await.unwrap();
    assert_eq!(task1.iter().map(|e| e.task_id).collect::<Vec<_>>(), vec![t(1), t(1)]);
    assert_eq!(
        seqs(store.log(&LogQuery { kinds: vec!["lead_step".into()], ..Default::default() }).await.unwrap()),
        [3]
    );
    assert_eq!(seqs(store.log(&LogQuery { tail: Some(2), ..Default::default() }).await.unwrap()), [3, 4]);
    assert_eq!(seqs(store.log(&LogQuery { after: 1, limit: Some(2), ..Default::default() }).await.unwrap()), [2, 3]);
}

#[tokio::test]
async fn signals_and_cards_are_logged_against_their_task() {
    let store = Store::in_memory().await.unwrap();
    let mut s = user_message("worker report");
    s.task_id = Some(TaskId(7));
    store.insert_signal(&s, t0()).await.unwrap();
    let entries = store.log(&LogQuery { task: Some(TaskId(7)), ..Default::default() }).await.unwrap();
    assert_eq!(entries.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>(), ["signal"]);
}

#[tokio::test]
async fn old_log_entries_are_pruned() {
    let store = Store::in_memory().await.unwrap();
    let old = t0() - chrono::Duration::days(40);
    store.append_log(old, "worker_event", None, &serde_json::json!({})).await.unwrap();
    store.append_log(t0(), "worker_event", None, &serde_json::json!({})).await.unwrap();
    assert_eq!(store.prune_log(t0() - chrono::Duration::days(30)).await.unwrap(), 1);
    assert_eq!(store.log_since(0).await.unwrap().len(), 1);
}

/// A store written by the first release (schema 1, no `task_id` on the log) opens and is upgraded.
#[tokio::test]
async fn a_version_1_store_is_migrated() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pico.db");
    {
        let db = turso::Builder::new_local(path.to_str().unwrap()).build().await.unwrap();
        let c = db.connect().unwrap();
        c.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO meta VALUES ('schema_version', '1');
             CREATE TABLE raw_log (seq INTEGER PRIMARY KEY AUTOINCREMENT, at TEXT NOT NULL, kind TEXT NOT NULL, body TEXT NOT NULL);
             INSERT INTO raw_log (at, kind, body) VALUES ('2026-12-02T09:00:00.000Z', 'signal', '{}');",
        )
        .await
        .unwrap();
    }
    let store = Store::open(&path).await.unwrap();
    assert_eq!(store.meta("schema_version").await.unwrap(), Some(SCHEMA_VERSION.to_string()));
    let old = store.log_since(0).await.unwrap();
    assert_eq!((old.len(), old[0].task_id), (1, None));
    store.append_log(t0(), "worker_event", Some(TaskId(3)), &serde_json::json!({})).await.unwrap();
    assert_eq!(store.log(&LogQuery { task: Some(TaskId(3)), ..Default::default() }).await.unwrap().len(), 1);
    drop(store);
    // Opening again is a no-op.
    Store::open(&path).await.unwrap();
}

#[tokio::test]
async fn a_store_from_a_newer_pico_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pico.db");
    Store::open(&path).await.unwrap().set_meta("schema_version", "99").await.unwrap();
    assert!(matches!(Store::open(&path).await, Err(StoreError::SchemaVersion { .. })));
}

#[tokio::test]
async fn a_reply_says_what_of_yours_it_answers() {
    let store = Store::in_memory().await.unwrap();
    let mine = store.insert_signal(&user_message("what is the status of lenstica?"), t0()).await.unwrap();
    let mut from_worker = user_message("worker report");
    from_worker.source = Source::Worker;
    let theirs = store.insert_signal(&from_worker, t0()).await.unwrap();

    let reply = store.insert_message("Nothing running for lenstica.", Some(mine.id), t0()).await.unwrap();
    assert_eq!(reply.reply_to.as_deref(), Some("what is the status of lenstica?"));
    store.insert_message("t1 is done.", Some(theirs.id), t0()).await.unwrap();
    store.insert_message("Started.", None, t0()).await.unwrap();

    let replies: Vec<_> = store.messages_after(MessageId(0)).await.unwrap().into_iter().map(|m| m.reply_to).collect();
    assert_eq!(replies, [Some("what is the status of lenstica?".to_string()), None, None]);
    assert_eq!(store.last_messages(1).await.unwrap()[0].reply_to, None);
    assert_eq!(store.last_messages(3).await.unwrap()[0].reply_to.as_deref(), Some("what is the status of lenstica?"));
}

fn card(key: Option<&str>, title: &str, priority: Priority) -> NewCard {
    NewCard {
        key: key.map(str::to_string),
        title: title.into(),
        body: None,
        tone: CardTone::Done,
        task_id: Some(TaskId(3)),
        situation_id: None,
        priority,
        links: vec!["https://github.com/acme/app/pull/43".into()],
        checks: vec![Check {
            name: "cargo test".into(),
            status: CheckStatus::Pass,
            summary: Some("228 passed".into()),
            detail: Some("test result: ok. 228 passed".into()),
            url: None,
            fix: None,
        }],
        facts: vec![Fact { label: "tests".into(), value: "228 passed".into(), tone: Some(FactTone::Ok) }],
        actions: vec![NextStep {
            label: "Pull latest main".into(),
            detail: None,
            instructions: Some("git pull".into()),
            url: None,
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        }],
        visual: Some(Visual::Tree {
            rows: vec![TreeRow { depth: 0, label: "~/Developer".into(), note: None, tone: None }],
        }),
        signal_id: Some(SignalId(4)),
        keep: false,
        project: Some("app".into()),
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![],
        by: CardBy::Rule,
    }
}

#[tokio::test]
async fn cards_show_most_urgent_then_newest_and_go_when_dismissed() {
    let store = Store::in_memory().await.unwrap();
    let a = store.show_card(&card(None, "older P2", Priority::P2), t0()).await.unwrap();
    store.show_card(&card(None, "newer P2", Priority::P2), t0() + chrono::Duration::minutes(1)).await.unwrap();
    store.show_card(&card(None, "P1", Priority::P1), t0()).await.unwrap();
    let titles = |cs: Vec<Card>| cs.into_iter().map(|c| c.title).collect::<Vec<_>>();
    assert_eq!(titles(store.open_cards().await.unwrap()), ["P1", "newer P2", "older P2"]);
    let stored = store.card(a.id).await.unwrap();
    assert_eq!(stored.links, ["https://github.com/acme/app/pull/43"]);
    assert_eq!((stored.facts[0].value.as_str(), stored.actions[0].label.as_str()), ("228 passed", "Pull latest main"));
    assert_eq!(stored.checks[0].detail.as_deref(), Some("test result: ok. 228 passed"));
    assert!(matches!(stored.visual, Some(Visual::Tree { .. })));
    assert_eq!(stored.signal_id, Some(SignalId(4)));

    store.dismiss_card(a.id, t0()).await.unwrap();
    store.dismiss_card(a.id, t0()).await.unwrap(); // twice is fine
    assert_eq!(titles(store.open_cards().await.unwrap()), ["P1", "newer P2"]);
    assert!(matches!(store.dismiss_card(CardId(99), t0()).await, Err(StoreError::NotFound(_))));
    let kinds: Vec<_> = store.log_since(0).await.unwrap().into_iter().map(|e| e.kind).collect();
    assert!(kinds.contains(&"card_shown".into()) && kinds.contains(&"card_dismissed".into()), "{kinds:?}");
}

#[tokio::test]
async fn a_keyed_card_is_one_card() {
    let store = Store::in_memory().await.unwrap();
    let first = store.ensure_card(&card(Some("task:3:done"), "Bump serde: done", Priority::P2), t0()).await.unwrap();
    assert!(first.is_some());
    // A rule seeing the same state again doesn't add another, or bring back one you dismissed.
    assert_eq!(store.ensure_card(&card(Some("task:3:done"), "again", Priority::P2), t0()).await.unwrap(), None);
    store.dismiss_card_key("task:3:done", t0()).await.unwrap();
    assert_eq!(store.ensure_card(&card(Some("task:3:done"), "again", Priority::P2), t0()).await.unwrap(), None);
    assert!(store.open_cards().await.unwrap().is_empty());
    // Showing it (not just ensuring) updates it and brings it back.
    let shown =
        store.show_card(&card(Some("task:3:done"), "Bump serde: done again", Priority::P1), t0()).await.unwrap();
    assert_eq!(shown.id, first.unwrap().id);
    assert_eq!(store.open_cards().await.unwrap()[0].title, "Bump serde: done again");
    assert_eq!(store.dismiss_card_key("nope", t0()).await.unwrap(), None);
}

#[tokio::test]
async fn the_lead_can_rewrite_its_card() {
    let store = Store::in_memory().await.unwrap();
    let mut c = card(None, "Lenstica: looking", Priority::P2);
    c.by = CardBy::Lead;
    let shown = store.show_card(&c, t0()).await.unwrap();
    store.dismiss_card(shown.id, t0()).await.unwrap();
    c.title = "Lenstica: 3 open PRs, CI red on main".into();
    c.tone = CardTone::Alert;
    let updated = store.update_card(shown.id, &c, t0()).await.unwrap();
    assert_eq!((updated.id, updated.tone, updated.by), (shown.id, CardTone::Alert, CardBy::Lead));
    assert_eq!(store.open_cards().await.unwrap().len(), 1, "rewriting shows it again");
}

/// A reply you sent waits a few seconds before it goes (Undo stops it): while it waits, the lead
/// rewriting its card leaves the reply alone; once out, it's a sent reply and nothing more.
#[tokio::test]
async fn a_reply_on_its_way_is_kept_until_it_goes() {
    let store = Store::in_memory().await.unwrap();
    let draft = ReplyDraft {
        via: "slack".into(),
        to: "Anna".into(),
        place: "#eng".into(),
        said: "deploy?".into(),
        draft: "Yes.".into(),
        url: None,
        channel: "C01".into(),
        thread_ts: None,
        sent_at: None,
        about: None,
        edited: None,
        sends_at: None,
        failed: None,
    };
    let mut c = card(None, "Anna: deploy?", Priority::P1);
    c.reply = Some(draft.clone());
    let shown = store.show_card(&c, t0()).await.unwrap();

    let going = ReplyDraft {
        edited: Some("Yes, at 2.".into()),
        sends_at: Some(t0() + chrono::Duration::seconds(5)),
        ..draft.clone()
    };
    let waiting = store.set_reply(shown.id, &going, "reply_sending", t0()).await.unwrap();
    assert_eq!(waiting.reply.as_ref(), Some(&going));
    assert!(!going.unsent(), "on its way: not yours to send");
    assert_eq!(waiting.title, "Anna: deploy?", "nothing else about the card changes");

    // The lead rewrites the card meanwhile: the reply on its way stays as it is.
    c.title = "Anna: deploy? (CI green)".into();
    c.reply = Some(ReplyDraft { draft: "Redrafted".into(), ..draft.clone() });
    let rewritten = store.update_card(shown.id, &c, t0()).await.unwrap();
    assert_eq!(rewritten.title, "Anna: deploy? (CI green)");
    assert_eq!(rewritten.reply.as_ref(), Some(&going));

    // Out: sent as what you sent, and no longer on its way.
    let sent = store.reply_sent(shown.id, "Yes, at 2.", t0()).await.unwrap();
    let reply = sent.reply.unwrap();
    assert_eq!((reply.draft.as_str(), reply.sent_at), ("Yes, at 2.", Some(t0())));
    assert_eq!((reply.edited, reply.sends_at, reply.failed), (None, None, None));
    let kinds: Vec<_> = store.log_since(0).await.unwrap().into_iter().map(|e| e.kind).collect();
    assert!(kinds.contains(&"reply_sending".into()) && kinds.contains(&"reply_sent".into()), "{kinds:?}");
}

/// A store from before tasks knew what started them (schema 2) keeps its tasks.
#[tokio::test]
async fn a_version_2_store_is_migrated_and_keeps_its_tasks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pico.db");
    {
        let db = turso::Builder::new_local(path.to_str().unwrap()).build().await.unwrap();
        let c = db.connect().unwrap();
        c.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO meta VALUES ('schema_version', '2');
             CREATE TABLE tasks (id INTEGER PRIMARY KEY AUTOINCREMENT, situation_id INTEGER NOT NULL,
               title TEXT NOT NULL, repo TEXT NOT NULL, instructions TEXT NOT NULL, backend TEXT NOT NULL,
               status TEXT NOT NULL, native_session_id TEXT, summary TEXT, blocker TEXT, proof TEXT,
               unverified INTEGER NOT NULL, nudged INTEGER NOT NULL, silent_flagged INTEGER NOT NULL,
               last_activity_at TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
             INSERT INTO tasks (situation_id, title, repo, instructions, backend, status, unverified, nudged,
               silent_flagged, last_activity_at, created_at, updated_at)
             VALUES (1, 'Lenstica status report', '/code/lenstica', 'Report', 'claude', 'running', 0, 0, 0,
               '2026-12-02T09:00:00.000Z', '2026-12-02T09:00:00.000Z', '2026-12-02T09:00:00.000Z');",
        )
        .await
        .unwrap();
    }
    let store = Store::open(&path).await.unwrap();
    assert_eq!(store.meta("schema_version").await.unwrap(), Some(SCHEMA_VERSION.to_string()));
    let task = store.task(TaskId(1)).await.unwrap();
    assert_eq!((task.title.as_str(), task.signal_id), ("Lenstica status report", None));
}

#[tokio::test]
async fn what_you_ask_about_a_decision_is_kept_with_its_answer() {
    let store = Store::in_memory().await.unwrap();
    let d = store.insert_decision(&question("Turn the CLA bot back on?"), t0()).await.unwrap();
    let (asked, i) = store.ask_about(d.id, "  what is CLA? ", t0()).await.unwrap();
    assert_eq!(i, 0);
    assert_eq!(asked.asked[0].question, "what is CLA?");
    assert_eq!(asked.asked[0].answer, None);
    let (_, j) = store.ask_about(d.id, "does it cost anything?", t0()).await.unwrap();
    assert_eq!(j, 1);

    store.answer_asked(d.id, 0, Ok("The bot that asks outside contributors to sign.".into()), t0()).await.unwrap();
    store.answer_asked(d.id, 1, Err("Claude is out of usage".into()), t0()).await.unwrap();
    let d = store.decision(d.id).await.unwrap();
    assert_eq!(d.asked[0].answer.as_deref(), Some("The bot that asks outside contributors to sign."));
    assert!(d.asked[0].answered_at.is_some());
    assert_eq!((d.asked[1].answer.as_deref(), d.asked[1].error.as_deref()), (None, Some("Claude is out of usage")));

    // Once it's decided, there's nothing left to ask about.
    let answer = DecisionAnswer { answer: "a".into(), answered_by: AnsweredBy::Me, reason: None, scope: Scope::Once };
    store.answer_decision(d.id, &answer, t0()).await.unwrap();
    assert!(matches!(store.ask_about(d.id, "and now?", t0()).await, Err(StoreError::AlreadyAnswered(_))));
}
