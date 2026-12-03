use chrono::{TimeZone, Utc};
use monism_protocol::*;
use monism_store::*;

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
            },
            t0(),
        )
        .await
        .unwrap();
    assert_eq!(task.status, TaskStatus::Starting);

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
        options: vec!["retry".into(), "skip".into()],
        recommendation: Some("retry".into()),
        recommendation_reason: None,
        scope: Scope::Once,
        priority: Priority::P1,
    };
    let d = store.insert_decision(&new, t0()).await.unwrap();
    assert_eq!(store.open_decisions().await.unwrap().len(), 1);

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
                options: vec!["allow".into(), "deny".into()],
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
    let path = dir.path().join("monism.db");
    let path = path.to_str().unwrap();
    {
        let store = Store::open(path).await.unwrap();
        store.insert_signal(&user_message("remember me"), t0()).await.unwrap();
        store.set_meta("hello", "world").await.unwrap();
    }
    let store = Store::open(path).await.unwrap();
    assert_eq!(store.unprocessed_signals().await.unwrap()[0].summary, "remember me");
    assert_eq!(store.meta("hello").await.unwrap().as_deref(), Some("world"));
    assert_eq!(store.meta("schema_version").await.unwrap().as_deref(), Some("1"));
}

fn question(text: &str) -> NewDecision {
    NewDecision {
        task_id: Some(TaskId(1)),
        situation_id: Some(SituationId(1)),
        kind: DecisionKind::WorkerQuestion,
        question: text.into(),
        options: vec!["a".into(), "b".into()],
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
