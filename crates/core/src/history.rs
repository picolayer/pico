//! History: what you handled, and how. Cards put away (done, sent, not needed and why, gone on
//! their own when their PR merged, started as work) and decisions made, newest first. Not the
//! conversation (that's the chat) and not the work itself (that's the tasks).

use pico_protocol::{AnsweredBy, HistoryItem, SignalKind};
use pico_store::{LogQuery, Store};
use std::collections::HashMap;

/// The last `limit` things you handled.
pub async fn build(store: &Store, limit: i64) -> pico_store::Result<Vec<HistoryItem>> {
    let known: Vec<String> =
        store.meta("project_names").await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    let naming = crate::projects::Naming::load(store).await?;
    let name = |p: Option<String>| p.map(|p| naming.name(&p, &known));

    // What became of each card, from the log: why it went, or what you started from it.
    let q = LogQuery {
        kinds: ["card_resolved", "card_dismissed_why", "signal"].map(String::from).to_vec(),
        tail: Some(3000),
        ..LogQuery::default()
    };
    let mut why: HashMap<i64, String> = HashMap::new();
    for e in store.log(&q).await? {
        let card = e.body["card"].as_i64();
        match e.kind.as_str() {
            "card_resolved" => {
                if let (Some(c), Some(w)) = (card, e.body["why"].as_str()) {
                    why.insert(c, format!("Went on its own: {w}"));
                }
            }
            "card_dismissed_why" => {
                if let (Some(c), Some(w)) = (card, e.body["why"].as_str()) {
                    why.insert(c, format!("Not needed: {w}"));
                }
            }
            _ => {
                if let Ok(SignalKind::CardAction { card_id, label, .. }) =
                    serde_json::from_value::<SignalKind>(e.body["kind"].clone())
                {
                    why.entry(card_id.get()).or_insert(format!("Started “{label}”"));
                }
            }
        }
    }

    let mut items: Vec<HistoryItem> = store
        .closed_cards(limit)
        .await?
        .into_iter()
        .map(|(c, at)| {
            let sent = c.reply.as_ref().filter(|r| r.sent_at.is_some()).map(|r| format!("Sent to {}", r.to));
            HistoryItem {
                key: format!("c{}", c.id.get()),
                outcome: why.remove(&c.id.get()).or(sent).unwrap_or_else(|| "Done".into()),
                title: c.title,
                project: name(c.project),
                at,
            }
        })
        .collect();
    // A decision's project, as the brief gave it: named for it, else its task's repo.
    let mut repos: HashMap<i64, Option<String>> = HashMap::new();
    for d in store.recent_answers(limit).await? {
        let (Some(answer), Some(at)) = (d.answer.clone(), d.answered_at) else { continue };
        let outcome = match d.answered_by {
            // Allowed by your rules without asking: not something you handled.
            Some(AnsweredBy::Rule) => continue,
            Some(AnsweredBy::DecisionLog) => format!("Answered as before: “{answer}”"),
            _ => match answer.strip_suffix(" (settled outside Pico)") {
                Some(what) => format!("Settled outside pico: {what}"),
                None => format!("Chose “{answer}”"),
            },
        };
        let repo = match d.task_id {
            Some(t) => match repos.get(&t.get()) {
                Some(r) => r.clone(),
                None => {
                    let r = store.task(t).await.ok().map(|t| t.repo);
                    repos.insert(t.get(), r.clone());
                    r
                }
            },
            None => None,
        };
        let project = naming
            .decisions
            .get(&d.id.get())
            .cloned()
            .or_else(|| repo.as_deref().and_then(crate::projects::project_name));
        items.push(HistoryItem {
            key: format!("d{}", d.id.get()),
            title: d.question.lines().next().unwrap_or_default().to_string(),
            project: name(project),
            outcome,
            at,
        });
    }
    items.sort_by_key(|i| std::cmp::Reverse(i.at));
    items.truncate(usize::try_from(limit).unwrap_or(0));
    Ok(items)
}
