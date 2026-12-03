//! Recording what you say and answer. Runs immediately, without the model, so the reply is
//! instant even while the lead is busy. The daemon calls these from its request handlers; the
//! lead picks the signals up on its next step.

use crate::triage::{is_stop_command, priority_of};
use monism_protocol::api::{Ack, AnswerResponse};
use monism_protocol::{
    AnsweredBy, Decision, DecisionId, DecisionKind, NewSignal, PermissionChoice, Scope, Signal, SignalKind,
    SituationId, Source, TaskId, Time, one_line,
};
use monism_store::{DecisionAnswer, Store, StoreError};

#[derive(Debug, thiserror::Error)]
pub enum IntakeError {
    #[error(transparent)]
    Store(StoreError),
    #[error("no decision {0}")]
    NotFound(DecisionId),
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

/// Interpret `input` against a decision's options: an option's text (any case), or its 1-based
/// number. Permission cards also accept yes/no. Lead questions accept free text.
pub fn resolve_answer(d: &Decision, input: &str) -> Result<String, IntakeError> {
    let input = input.trim();
    if let Ok(n) = input.parse::<usize>()
        && (1..=d.options.len()).contains(&n)
    {
        return Ok(d.options[n - 1].clone());
    }
    if let Some(o) = d.options.iter().find(|o| o.eq_ignore_ascii_case(input)) {
        return Ok(o.clone());
    }
    match &d.kind {
        DecisionKind::Permission { .. } => match input.to_lowercase().as_str() {
            "y" | "yes" | "ok" => Ok(PermissionChoice::Allow.to_string()),
            "n" | "no" => Ok(PermissionChoice::Deny.to_string()),
            _ => Err(IntakeError::InvalidAnswer(format!("answer allow or deny, not {input:?}"))),
        },
        DecisionKind::LeadQuestion if !input.is_empty() => Ok(input.to_string()),
        _ => Err(IntakeError::InvalidAnswer(format!("{input:?} is not one of: {}", d.options.join(", ")))),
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
    let answer = resolve_answer(&d, input)?;
    let record = DecisionAnswer {
        answer: answer.clone(),
        answered_by: AnsweredBy::Me,
        reason,
        scope: scope.unwrap_or(Scope::Once),
    };
    let kind = SignalKind::DecisionAnswered { decision_id, answer: answer.clone() };
    let signal = user_signal(kind, d.task_id, d.situation_id, format!("{decision_id}: {answer}"));
    let (_, signal) = store.answer_with_signal(decision_id, &record, &signal, now).await?;
    Ok(AnswerResponse { decision_id, answer, signal_id: signal.id })
}
