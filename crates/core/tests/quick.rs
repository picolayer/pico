//! Quick answers: a quick question is answered beside the lead (it never steps for it), and one
//! that turns out to be work goes to the lead as if it had been sent to it.

use pico_core::Clock as _;
use pico_core::quick::{self, Outcome};
use pico_core::testkit::*;

#[tokio::test]
async fn a_quick_question_is_answered_without_the_lead() {
    let mut w = World::new().await;
    let (signal, ack) =
        pico_core::intake::say_quick(&w.store, w.clock.now(), "how much disk space do I have?").await.unwrap();
    assert_eq!(ack.text, "Looking it up.");
    // Being answered: the brief says so, and the lead doesn't take it.
    assert_eq!(w.brief().await.answering, vec![signal.id]);
    assert!(w.brief().await.pending.is_empty());
    w.settle().await;
    assert!(w.model.requests().is_empty(), "the lead never thought about it");

    w.model.will_answer_quickly("112 GB free of 994 GB.");
    let done = quick::answer(&w.store, &w.model, &w.clock, &signal, "how much disk space do I have?").await.unwrap();
    assert_eq!(done, Outcome::Answered);
    let asked = w.model.quick_questions();
    assert!(asked[0].context.starts_with("The user asks: how much disk space do I have?"));

    // The answer replies to the question, and it's done.
    let messages = w.store.messages_after(pico_protocol::MessageId(0)).await.unwrap();
    let reply = messages.iter().find(|m| m.text == "112 GB free of 994 GB.").expect("the answer");
    assert_eq!(reply.signal_id, Some(signal.id));
    assert!(w.brief().await.answering.is_empty());
    w.settle().await;
    assert!(w.model.requests().is_empty());
    assert!(w.log_kinds().await.contains(&"quick_answer".to_string()));
}

#[tokio::test]
async fn work_or_no_answer_goes_to_the_lead() {
    let mut w = World::new().await;
    let (signal, _) = pico_core::intake::say_quick(&w.store, w.clock.now(), "why is the build slow?").await.unwrap();
    w.model.will_hand_off("it's about a project's build");
    w.model.will(vec![reply("Looking at the build.")]);
    let done = quick::answer(&w.store, &w.model, &w.clock, &signal, "why is the build slow?").await.unwrap();
    assert_eq!(done, Outcome::HandedOff("it's about a project's build".into()));
    w.settle().await;
    assert_eq!(w.model.requests().len(), 1, "the lead took it");
    assert!(w.messages().await.iter().any(|m| m == "Looking at the build."));

    // A failed quick answer (no Claude Code, an error) goes to the lead too.
    let (signal, _) = pico_core::intake::say_quick(&w.store, w.clock.now(), "what's the weather?").await.unwrap();
    w.model.will_fail_quickly("claude exited");
    w.model.will(vec![reply("Sunny.")]);
    let done = quick::answer(&w.store, &w.model, &w.clock, &signal, "what's the weather?").await.unwrap();
    assert!(matches!(done, Outcome::HandedOff(_)));
    w.settle().await;
    assert_eq!(w.model.requests().len(), 2);
}

#[tokio::test]
async fn a_restart_hands_unfinished_quick_answers_to_the_lead() {
    let mut w = World::new().await;
    let (signal, _) = pico_core::intake::say_quick(&w.store, w.clock.now(), "how hot is my Mac?").await.unwrap();
    assert_eq!(quick::release_unfinished(&w.store).await.unwrap(), 1);
    assert!(w.brief().await.answering.is_empty());
    assert_eq!(w.brief().await.pending, vec![signal.id]);
    w.model.will(vec![reply("Cool enough.")]);
    w.settle().await;
    assert_eq!(w.model.requests().len(), 1);
}
