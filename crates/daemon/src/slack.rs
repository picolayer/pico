//! Slack, live: once connected (Settings, or `monism slack connect`), watch Slack over Socket
//! Mode and turn each message that may need you into a signal for the lead (untrusted: it may
//! draft a reply and show you a card, never act on what the message asks). Replies go out only
//! when you send them. Reconnects on its own, and picks up new tokens or channels at once.

use crate::{AppState, ReplySender};
use monism_core::intake;
use monism_protocol::api::SlackStatus;
use monism_protocol::{ReplyDraft, SlackMessage, SlackWhy};
use monism_slack::{Client, Tokens, Watch};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::{mpsc, watch};

/// How often to look for tokens changed outside the daemon (the CLI).
const RECHECK: Duration = Duration::from_secs(30);

/// Where Slack's tokens and the threads you're in are kept.
#[derive(Debug, Clone)]
pub struct SlackFiles {
    pub tokens: PathBuf,
    pub threads: PathBuf,
}

/// The store key for the channels you watch (set from Settings).
const CHANNELS: &str = "slack_channels";

/// Sends approved replies as you, through the Slack Web API.
struct SlackReplies(Client);

/// What sends replies you approved, through `client`.
pub fn replies(client: Client) -> Arc<dyn ReplySender> {
    Arc::new(SlackReplies(client))
}

#[async_trait::async_trait]
impl ReplySender for SlackReplies {
    async fn send(&self, reply: &ReplyDraft, text: &str) -> Result<(), String> {
        // `@Anass Belfatmi` as written becomes a mention that notifies them.
        let text = match self.0.people("").await {
            Ok(people) => monism_slack::link_mentions(text, &people),
            Err(e) => {
                tracing::warn!(error = %e.plain(), "slack: couldn't list people; @names go out as text");
                text.to_string()
            }
        };
        self.0.post(&reply.channel, reply.thread_ts.as_deref(), &text).await.map(drop).map_err(|e| e.plain())
    }
}

/// The channels you watch: what you set in Settings, else `[slack] channels` in the config.
pub async fn channels(state: &AppState) -> Vec<String> {
    let set = state.store.meta(CHANNELS).await.ok().flatten().and_then(|v| serde_json::from_str(&v).ok());
    set.unwrap_or_else(|| state.slack_default_channels.get().cloned().unwrap_or_default())
}

/// Watch which channels; then reconnect.
pub async fn set_channels(state: &AppState, channels: &[String]) -> Result<(), monism_store::StoreError> {
    let clean: Vec<String> =
        channels.iter().map(|c| c.trim().to_string()).filter(|c| !c.is_empty() && c != "#").collect();
    state.store.set_meta(CHANNELS, &serde_json::to_string(&clean).unwrap_or_default()).await?;
    state.slack_reload.notify_one();
    Ok(())
}

/// Check the tokens with Slack, keep them, and connect. Err says what's wrong, plainly.
pub async fn connect(state: &AppState, user: &str, app: &str) -> Result<SlackStatus, String> {
    let files = state.slack_files.get().ok_or("Slack isn't available in this daemon")?;
    let (user, app) = (user.trim(), app.trim());
    if !user.starts_with("xoxp-") {
        return Err("The User OAuth Token starts with xoxp-".into());
    }
    if !app.starts_with("xapp-") {
        return Err("The App-Level Token starts with xapp-".into());
    }
    let tokens = Tokens { user: user.into(), app: app.into() };
    let me = Client::new(tokens.clone())
        .me()
        .await
        .map_err(|e| format!("Slack didn't accept the user token: {}", e.plain()))?;
    tokens.save(&files.tokens).map_err(|e| format!("Couldn't save the tokens: {e}"))?;
    state.slack_reload.notify_one();
    Ok(SlackStatus {
        configured: true,
        team: Some(me.team),
        user: Some(me.user_name),
        channels: channels(state).await,
        ..SlackStatus::default()
    })
}

/// Forget the tokens: stop watching Slack.
pub fn disconnect(state: &AppState) -> std::io::Result<()> {
    let Some(files) = state.slack_files.get() else { return Ok(()) };
    match std::fs::remove_file(&files.tokens) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    state.slack_reload.notify_one();
    Ok(())
}

/// A message from Slack: one that may need you goes to the lead; one you wrote yourself may
/// settle things (see [`mine`]).
async fn record(state: &AppState, m: SlackMessage) {
    if m.why == SlackWhy::Mine {
        mine(state, m).await;
        return;
    }
    match intake::slack(&state.store, state.clock.now(), m).await {
        Ok(_) => state.recorded(),
        Err(e) => tracing::error!(error = %e, "slack: couldn't record a message"),
    }
}

/// Something you wrote in Slack. A reply drafted for that conversation isn't needed any more
/// (you answered yourself); and when it names the PR or issue of an open decision, the lead
/// looks at whether it settles it (you decided, or handed it to someone).
pub async fn mine(state: &AppState, m: SlackMessage) {
    let now = state.clock.now();
    let mut changed = false;
    for c in state.store.open_cards().await.unwrap_or_default() {
        let answered = c
            .reply
            .as_ref()
            .is_some_and(|r| r.sent_at.is_none() && r.channel == m.channel && r.thread_ts == m.thread_ts);
        if answered && state.store.dismiss_card(c.id, now).await.is_ok() {
            tracing::info!(card = %c.id, "slack: you replied yourself; the drafted reply goes");
            changed = true;
        }
    }
    let Ok(brief) = monism_core::brief::build(&state.store).await else { return };
    let named = monism_core::refs::find(&m.text, None);
    let same = |a: &monism_protocol::WorkRef, b: &monism_protocol::WorkRef| {
        (a.url.is_some() && a.url == b.url)
            || (a.id == b.id && (a.repo.is_none() || b.repo.is_none() || a.repo == b.repo))
    };
    let settles = brief.needs_you.iter().any(|d| d.refs.iter().any(|r| named.iter().any(|n| same(n, r))));
    if settles {
        match intake::slack(&state.store, now, m).await {
            Ok(_) => state.recorded(),
            Err(e) => tracing::error!(error = %e, "slack: couldn't record your message"),
        }
    } else if changed {
        state.changed.send_replace(());
    }
}

/// How you write, learned from your own Slack messages (drafts follow it). Err says why not.
pub async fn learn_style(state: &AppState, client: &Client) -> Result<monism_protocol::WritingStyle, String> {
    let model = state.chat.get().ok_or("there's no model to learn with")?.clone();
    let mine = client.my_messages(200).await.map_err(|e| format!("couldn't read your messages: {}", e.plain()))?;
    let style = monism_core::style::learn(&state.store, model.as_ref(), state.clock.now(), &mine).await?;
    tracing::info!(messages = style.messages, "slack: learned how you write");
    Ok(style)
}

/// Learn how you write if it's never been learned, or not lately.
async fn keep_style_fresh(state: Arc<AppState>, client: Client) {
    let known = monism_core::style::load(&state.store).await.ok().flatten();
    if !monism_core::style::stale(known.as_ref(), state.clock.now()) {
        return;
    }
    if let Err(e) = learn_style(&state, &client).await {
        tracing::warn!(error = %e, "slack: couldn't learn how you write");
    }
}

/// Watch Slack until the daemon closes.
pub async fn run(state: Arc<AppState>) {
    let Some(files) = state.slack_files.get().cloned() else { return };
    let mut closing = state.closing.subscribe();
    loop {
        let closed = *closing.borrow();
        if closed {
            return;
        }
        let watched = channels(&state).await;
        let stamp = modified(&files.tokens);
        let loaded = Tokens::load(&files.tokens);
        let Ok(Some(t)) = loaded else {
            let error = loaded.err().map(|e| format!("can't read {}: {e}", files.tokens.display()));
            state.set_replies(None);
            *state.slack_client.write().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            state.people.clear();
            state.slack.send_replace(SlackStatus {
                configured: false,
                error,
                channels: watched,
                ..SlackStatus::default()
            });
            if wait(&state, &mut closing, RECHECK).await {
                return;
            }
            continue;
        };

        let client = Client::new(t);
        state.set_replies(Some(Arc::new(SlackReplies(client.clone()))));
        *state.slack_client.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(client.clone());
        state.people.clear();
        state.slack.send_replace(SlackStatus { configured: true, channels: watched.clone(), ..SlackStatus::default() });
        let (tx, mut messages) = mpsc::channel(64);
        let (status_tx, mut status) = watch::channel(monism_slack::Status::default());
        let (stop_tx, stop_rx) = watch::channel(false);
        let watch = Watch { channels: watched.clone() };
        tokio::spawn(keep_style_fresh(state.clone(), client.clone()));
        let watching = tokio::spawn(monism_slack::watch(client, watch, files.threads.clone(), tx, status_tx, stop_rx));
        tracing::info!(channels = ?watched, "slack: watching");

        let mut recheck = tokio::time::interval(RECHECK);
        recheck.tick().await;
        let closed = loop {
            tokio::select! {
                Some(m) = messages.recv() => record(&state, message(m)).await,
                Ok(()) = status.changed() => {
                    let s = status.borrow_and_update().clone();
                    state.slack.send_replace(status_of(&s, &watched));
                    if let Some(me) = &s.me {
                        remember_team(&state, &me.team).await;
                    }
                }
                // Connected again, disconnected, or other channels (Settings): start over.
                () = state.slack_reload.notified() => break false,
                _ = recheck.tick() => {
                    // Tokens changed from the command line.
                    if modified(&files.tokens) != stamp {
                        break false;
                    }
                }
                _ = async { closing.wait_for(|c| *c).await.is_ok() } => break true,
            }
        };
        let _ = stop_tx.send(true);
        let _ = watching.await;
        if closed {
            return;
        }
        tracing::info!("slack: reconnecting");
    }
}

/// The workspace's name, for the space of cards from Slack that have no project.
async fn remember_team(state: &AppState, team: &str) {
    let key = monism_core::projects::SLACK_TEAM;
    if state.store.meta(key).await.ok().flatten().as_deref() == Some(team) {
        return;
    }
    if let Err(e) = state.store.set_meta(key, team).await {
        tracing::warn!(error = %e, "slack: couldn't keep the workspace's name");
    }
}

/// Wait `d`, or until told to look again; true if the daemon is closing.
async fn wait(state: &AppState, closing: &mut watch::Receiver<bool>, d: Duration) -> bool {
    tokio::select! {
        () = tokio::time::sleep(d) => false,
        () = state.slack_reload.notified() => false,
        _ = async { closing.wait_for(|c| *c).await.is_ok() } => true,
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn status_of(s: &monism_slack::Status, channels: &[String]) -> SlackStatus {
    SlackStatus {
        configured: true,
        connected: s.connected,
        team: s.me.as_ref().map(|m| m.team.clone()),
        user: s.me.as_ref().map(|m| m.user_name.clone()),
        last_event: s.last_event.map(Into::into),
        error: s.error.clone(),
        channels: channels.to_vec(),
    }
}

/// Slack's message, as monism records it.
pub fn message(m: monism_slack::Message) -> SlackMessage {
    SlackMessage {
        team: m.team,
        channel: m.channel,
        place: m.place,
        from: m.from,
        from_id: m.from_id,
        text: m.text,
        ts: m.ts,
        thread_ts: m.thread_ts,
        why: match m.why {
            monism_slack::Why::Dm => SlackWhy::Dm,
            monism_slack::Why::Mention => SlackWhy::Mention,
            monism_slack::Why::Thread => SlackWhy::Thread,
            monism_slack::Why::Channel => SlackWhy::Channel,
            monism_slack::Why::Mine => SlackWhy::Mine,
        },
        url: m.url,
        earlier: m.earlier,
    }
}
