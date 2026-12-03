//! Recording what you say and answer. Runs immediately, without the model, so the reply is
//! instant even while the lead is busy. The daemon calls these from its request handlers; the
//! lead picks the signals up on its next step.

use crate::triage::{is_stop_command, priority_of};
use monism_protocol::api::{Ack, AnswerResponse};
use monism_protocol::{
    AnsweredBy, CardId, Decision, DecisionId, DecisionKind, NewSignal, PermissionChoice, Scope, Signal, SignalKind,
    SituationId, Source, TaskId, Time, one_line,
};
use monism_store::{DecisionAnswer, Store, StoreError};

#[derive(Debug, thiserror::Error)]
pub enum IntakeError {
    #[error(transparent)]
    Store(StoreError),
    #[error("no decision {0}")]
    NotFound(DecisionId),
    #[error("no card {0}")]
    NoCard(CardId),
    #[error("{0} was already answered")]
    AlreadyAnswered(DecisionId),
    #[error("{0}")]
    InvalidAnswer(String),
    #[error("empty message")]
    Empty,
}

impl From<StoreError> for IntakeError {
    fn from(e: StoreError) -> Self {
        match e {
            StoreError::AlreadyAnswered(id) => IntakeError::AlreadyAnswered(id),
            other => IntakeError::Store(other),
        }
    }
}

fn user_signal(
    kind: SignalKind,
    task_id: Option<TaskId>,
    situation_id: Option<SituationId>,
    summary: String,
) -> NewSignal {
    NewSignal {
        source: Source::Me,
        sender: "me".into(),
        priority: priority_of(&kind),
        kind,
        task_id,
        situation_id,
        summary,
    }
}

/// Record a message from you. "stop" becomes the kill switch (P0).
pub async fn say(store: &Store, now: Time, text: &str) -> Result<(Signal, Ack), IntakeError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(IntakeError::Empty);
    }
    if is_stop_command(text) {
        return stop(store, now).await;
    }
    let kind = SignalKind::UserMessage { text: text.into() };
    // Anything as urgent or more that's already waiting gets handled first.
    let mut ahead: Vec<Signal> =
        store.unprocessed_signals().await?.into_iter().filter(|s| s.priority <= priority_of(&kind)).collect();
    ahead.sort_by_key(|s| (s.priority, s.id));
    let signal = store.insert_signal(&user_signal(kind, None, None, one_line(text, 120)), now).await?;
    let text = match ahead.first() {
        Some(urgent) => format!("Handling \"{}\" first; your message is queued.", one_line(&urgent.summary, 60)),
        None => "Got it.".to_string(),
    };
    Ok((signal.clone(), Ack { signal_id: signal.id, text }))
}

/// Record the kill switch. The caller stops the workers right away; the lead then closes their
/// tasks and cards.
pub async fn stop(store: &Store, now: Time) -> Result<(Signal, Ack), IntakeError> {
    let signal = store.insert_signal(&user_signal(SignalKind::Stop, None, None, "stop".into()), now).await?;
    Ok((signal.clone(), Ack { signal_id: signal.id, text: "Stopping all workers.".into() }))
}

/// Record that you tapped a card's next step `index`; the lead starts it on its next step.
/// Only steps with instructions start work (a step that's a link is opened by the client).
/// Acting on a card retires it, unless the lead asked to keep it up.
pub async fn act(store: &Store, now: Time, card_id: CardId, index: u32) -> Result<(Signal, Ack), IntakeError> {
    let card = store.card(card_id).await.map_err(|e| match e {
        StoreError::NotFound(_) => IntakeError::NoCard(card_id),
        other => other.into(),
    })?;
    let step = card
        .actions
        .get(index as usize)
        .ok_or_else(|| IntakeError::InvalidAnswer(format!("{card_id} has {} next steps", card.actions.len())))?;
    if step.continue_on.is_none() && step.instructions.as_deref().is_none_or(|i| i.trim().is_empty()) {
        return Err(IntakeError::InvalidAnswer(format!("{:?} is a link to open, not work to start", step.label)));
    }
    let kind = SignalKind::CardAction { card_id, index, label: step.label.clone() };
    let signal =
        store.insert_signal(&user_signal(kind, card.task_id, card.situation_id, step.label.clone()), now).await?;
    if !card.keep {
        store.dismiss_card(card_id, now).await?;
    }
    Ok((signal.clone(), Ack { signal_id: signal.id, text: "Got it.".into() }))
}

/// An answer as recorded: the option (or free text), and the reason to pass on with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub answer: String,
    /// Free text that came with (or became) the answer: for a permission, what to do instead.
    pub reason: Option<String>,
}

/// Interpret `input` against a decision's options: an option's text (any case), or its 1-based
/// number. Anything else is a free-form answer: a worker's or the lead's question takes it as the
/// answer; a permission request takes it as "no, and here's what to do instead". Only a silent
/// worker's card has fixed options.
pub fn resolve_answer(d: &Decision, input: &str) -> Result<Resolved, IntakeError> {
    let input = input.trim();
    let plain = |answer: String| Ok(Resolved { answer, reason: None });
    if let Ok(n) = input.parse::<usize>() {
        // A number is an option's number, and one that isn't is a typo, not an answer.
        return match d.options.get(n.wrapping_sub(1)) {
            Some(o) => plain(o.clone()),
            None => Err(IntakeError::InvalidAnswer(format!("there's no option {n}; pick 1-{}", d.options.len()))),
        };
    }
    if let Some(o) = d.options.iter().find(|o| o.eq_ignore_ascii_case(input)) {
        return plain(o.clone());
    }
    if input.is_empty() {
        return Err(IntakeError::InvalidAnswer("an empty answer".into()));
    }
    match &d.kind {
        DecisionKind::Permission { .. } => match input.to_lowercase().as_str() {
            "y" | "yes" | "ok" => plain(PermissionChoice::Allow.to_string()),
            "n" | "no" => plain(PermissionChoice::Deny.to_string()),
            _ => Ok(Resolved { answer: PermissionChoice::Deny.to_string(), reason: Some(input.to_string()) }),
        },
        DecisionKind::LeadQuestion | DecisionKind::WorkerQuestion => plain(input.to_string()),
        DecisionKind::SilentWorker => {
            Err(IntakeError::InvalidAnswer(format!("{input:?} is not one of: {}", d.options.join(", "))))
        }
    }
}

/// Record your answer to a decision card in the decision log, together with the signal that
/// routes it (one transaction); the lead routes it on its next step.
pub async fn answer(
    store: &Store,
    now: Time,
    decision_id: DecisionId,
    input: &str,
    scope: Option<Scope>,
    reason: Option<String>,
) -> Result<AnswerResponse, IntakeError> {
    let d = store.decision(decision_id).await.map_err(|e| match e {
        StoreError::NotFound(_) => IntakeError::NotFound(decision_id),
        other => other.into(),
    })?;
    if !d.is_open() {
        return Err(IntakeError::AlreadyAnswered(decision_id));
    }
    let Resolved { answer, reason: said } = resolve_answer(&d, input)?;
    let record = DecisionAnswer {
        answer: answer.clone(),
        answered_by: AnsweredBy::Me,
        reason: said.or(reason),
        scope: scope.unwrap_or(Scope::Once),
    };
    let kind = SignalKind::DecisionAnswered { decision_id, answer: answer.clone() };
    let signal = user_signal(kind, d.task_id, d.situation_id, format!("{decision_id}: {answer}"));
    let (_, signal) = store.answer_with_signal(decision_id, &record, &signal, now).await?;
    Ok(AnswerResponse { decision_id, answer, signal_id: signal.id })
}
