//! The Socket Mode loop (connect, ack, reconnect) and the worker that turns message events into
//! [`Message`]s. The loop only parses and acks, so a slow Web API lookup never delays an ack
//! (Slack retries envelopes it doesn't hear back about).

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio::time::Instant;
use tokio_tungstenite::tungstenite::Message as Frame;

use crate::rules::{self, Envelope, Event, ReactionEvent, Seen, Threads};
use crate::{Ask, Client, Error, Me, Message, Reacted, Status, Watch, Why};

/// Where [`watch`] sends what it hears.
pub struct Out {
    /// Each message that needs the user.
    pub messages: mpsc::Sender<Message>,
    /// The user asking Pico from Slack (the shortcut, `/pico`).
    pub asks: mpsc::Sender<Ask>,
    /// Each reaction the user adds.
    pub reactions: mpsc::Sender<Reacted>,
}

/// What the socket hands the worker, in order.
enum Incoming {
    Message(Box<Event>),
    Reaction(ReactionEvent),
}

const MIN_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// We ping this often; a connection silent (not even a pong) for [`SILENT_FOR`] is dead.
const PING_EVERY: Duration = Duration::from_secs(30);
const SILENT_FOR: Duration = Duration::from_secs(90);

/// Run until `stop` is true: connect over Socket Mode (apps.connections.open with the app token),
/// ack every envelope, keep reconnecting (backoff 1s→30s; reconnect at once on `disconnect`),
/// and send what it hears to `out`: each message that needs the user, their asks, their
/// reactions. `threads` is a JSON file remembering the threads the user is in (create/update
/// it; keep the newest 1000). Report connection state on `status`.
///
/// If the `stop` sender is dropped without sending true, this keeps running (abort the task to end it).
pub async fn watch(
    client: Client,
    watch: Watch,
    threads: PathBuf,
    out: Out,
    status: tokio::sync::watch::Sender<Status>,
    mut stop: tokio::sync::watch::Receiver<bool>,
) {
    let Out { messages: tx, asks, reactions } = out;
    let (events, queue) = mpsc::unbounded_channel();
    let worker = tokio::spawn(work(client.clone(), watch, Threads::load(threads), queue, tx, reactions));
    // What you ask Pico from Slack (the shortcut, its box, /pico), handled on the side.
    let (requests, asked) = mpsc::unbounded_channel();
    let asker = tokio::spawn(crate::ask::asking(client.clone(), asked, asks));
    let mut backoff = MIN_BACKOFF;
    while !*stop.borrow() {
        let end = session(&client, &events, &requests, &status, &mut stop).await;
        status.send_modify(|s| s.connected = false);
        match end {
            End::Stopped => break,
            End::Disconnect(reason) => {
                tracing::info!(reason, "slack asked us to reconnect");
                backoff = MIN_BACKOFF;
            }
            End::Failed { error, was_connected } => {
                tracing::warn!(error, "slack connection failed");
                status.send_modify(|s| s.error = Some(error));
                if was_connected {
                    backoff = MIN_BACKOFF;
                }
                if paused(backoff, &mut stop).await {
                    break;
                }
                backoff = (backoff * 2).min(MAX_BACKOFF);
            }
        }
    }
    worker.abort();
    asker.abort();
    status.send_modify(|s| s.connected = false);
}

enum End {
    Stopped,
    /// Slack sent `disconnect` (refresh, warning, …): reconnect at once.
    Disconnect(String),
    /// In plain words; `was_connected` if we got as far as `hello`.
    Failed {
        error: String,
        was_connected: bool,
    },
}

/// Resolves once `stop` is true; never, if its sender is gone.
async fn until_stop(stop: &mut tokio::sync::watch::Receiver<bool>) {
    if stop.wait_for(|s| *s).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Sleeps for `d`; true if stopped meanwhile.
async fn paused(d: Duration, stop: &mut tokio::sync::watch::Receiver<bool>) -> bool {
    tokio::select! {
        _ = tokio::time::sleep(d) => false,
        _ = until_stop(stop) => true,
    }
}

/// One connection, from auth.test to its end.
async fn session(
    client: &Client,
    events: &mpsc::UnboundedSender<Incoming>,
    requests: &mpsc::UnboundedSender<serde_json::Value>,
    status: &tokio::sync::watch::Sender<Status>,
    stop: &mut tokio::sync::watch::Receiver<bool>,
) -> End {
    let fail = |error: String| End::Failed { error, was_connected: false };
    let me = tokio::select! {
        me = client.me() => me,
        _ = until_stop(stop) => return End::Stopped,
    };
    match me {
        Ok(me) => status.send_modify(|s| s.me = Some(me)),
        Err(e) => return fail(token_error("user token", &e)),
    }
    let url = tokio::select! {
        url = client.socket_url() => url,
        _ = until_stop(stop) => return End::Stopped,
    };
    let url = match url {
        Ok(url) => url,
        Err(e) => return fail(token_error("app token", &e)),
    };
    let connected = tokio::select! {
        c = tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(url.as_str())) => c,
        _ = until_stop(stop) => return End::Stopped,
    };
    let socket = match connected {
        Ok(Ok((socket, _))) => socket,
        Ok(Err(e)) => return fail(Error::from(e).plain()),
        Err(_) => return fail("connecting to Slack timed out".into()),
    };
    let (mut sink, mut stream) = socket.split();
    let mut was_connected = false;
    let lost = |e: Error, was_connected| End::Failed { error: e.plain(), was_connected };
    let mut ping = tokio::time::interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    let mut heard = Instant::now();
    loop {
        let frame = tokio::select! {
            _ = until_stop(stop) => {
                let _ = sink.send(Frame::Close(None)).await;
                return End::Stopped;
            }
            _ = ping.tick() => {
                if heard.elapsed() > SILENT_FOR {
                    return End::Failed { error: "Slack stopped answering".into(), was_connected };
                }
                if let Err(e) = sink.send(Frame::Ping(Default::default())).await {
                    return lost(e.into(), was_connected);
                }
                continue;
            }
            frame = stream.next() => frame,
        };
        heard = Instant::now();
        let text = match frame {
            Some(Ok(Frame::Text(text))) => text,
            Some(Ok(Frame::Close(_))) | None => {
                return End::Failed { error: "Slack closed the connection".into(), was_connected };
            }
            Some(Ok(_)) => continue,
            Some(Err(e)) => return lost(e.into(), was_connected),
        };
        let envelope = match Envelope::parse(&text) {
            Ok(envelope) => envelope,
            Err(e) => {
                tracing::warn!(error = %e, "unreadable slack frame");
                continue;
            }
        };
        if let Some(id) = &envelope.envelope_id {
            let ack = serde_json::json!({ "envelope_id": id }).to_string();
            if let Err(e) = sink.send(Frame::text(ack)).await {
                return lost(e.into(), was_connected);
            }
        }
        match envelope.kind.as_str() {
            "hello" => {
                was_connected = true;
                status.send_modify(|s| {
                    s.connected = true;
                    s.error = None;
                });
            }
            "disconnect" => {
                let _ = sink.send(Frame::Close(None)).await;
                return End::Disconnect(envelope.reason.unwrap_or_default());
            }
            "events_api" => {
                status.send_modify(|s| s.last_event = Some(SystemTime::now()));
                // Fails only once the worker is gone, i.e. we're stopping.
                if let Some(ev) = envelope.message() {
                    let _ = events.send(Incoming::Message(Box::new(ev)));
                } else if let Some(r) = envelope.reaction() {
                    let _ = events.send(Incoming::Reaction(r));
                }
            }
            // You asking pico: the shortcut and its box (`interactive`), or `/pico`.
            "interactive" | "slash_commands" => {
                if let Some(payload) = envelope.payload {
                    let _ = requests.send(payload);
                }
            }
            _ => {}
        }
    }
}

/// `e` in plain words, naming the token when Slack rejected it.
fn token_error(token: &str, e: &Error) -> String {
    match e.code() {
        Some(
            code @ ("invalid_auth"
            | "not_authed"
            | "token_revoked"
            | "token_expired"
            | "account_inactive"
            | "not_allowed_token_type"),
        ) => format!("Slack rejected the {token} ({code})"),
        _ => e.plain(),
    }
}

/// Turns message events into [`Message`]s, in order: dedupes, learns the user's threads from
/// their own messages, applies [`rules::why`], then looks up names, permalink and thread context.
/// Reactions the user adds go to `reactions`; others' are ignored.
async fn work(
    client: Client,
    watch: Watch,
    mut threads: Threads,
    mut queue: mpsc::UnboundedReceiver<Incoming>,
    tx: mpsc::Sender<Message>,
    reactions: mpsc::Sender<Reacted>,
) {
    let mut seen = Seen::default();
    while let Some(incoming) = queue.recv().await {
        let ev = match incoming {
            Incoming::Message(ev) => *ev,
            Incoming::Reaction(r) => {
                let mine = client.me_cached().await.is_ok_and(|me| me.user_id == r.user);
                if mine && reactions.send(Reacted { channel: r.channel, ts: r.ts, name: r.name }).await.is_err() {
                    tracing::debug!("slack reaction dropped: nobody is listening");
                }
                continue;
            }
        };
        if !rules::counted(&ev) || !seen.first_time(&ev.channel, &ev.ts) {
            continue;
        }
        let me = match client.me_cached().await {
            Ok(me) => me,
            Err(e) => {
                tracing::warn!(error = %e, "slack message dropped: don't know who the user is");
                continue;
            }
        };
        if rules::is_mine(&ev, &me.user_id) {
            let thread = ev.thread_ts.as_deref().unwrap_or(&ev.ts);
            if threads.remember(&ev.channel, thread)
                && let Err(e) = threads.save()
            {
                tracing::warn!(error = %e, "can't save slack threads");
            }
            // What you write may settle something Pico is holding for you.
            if !ev.text().trim().is_empty() {
                let message = build(&client, &me, &ev, Why::Mine, None).await;
                if tx.send(message).await.is_err() {
                    tracing::debug!("slack message dropped: nobody is listening");
                }
            }
            continue;
        }
        let name = if rules::needs_name(&ev, &watch) {
            client.channel(&ev.channel).await.ok().and_then(|c| c.name)
        } else {
            None
        };
        let Some(why) = rules::why(&ev, &me.user_id, &threads, &watch, name.as_deref()) else { continue };
        // Here for one of your groups, not for you by name: say which.
        let group = (why == Why::Mention && !rules::mentions(ev.text(), &me.user_id))
            .then(|| rules::group(ev.text(), &watch).map(|g| g.handle.clone()))
            .flatten();
        let message = build(&client, &me, &ev, why, group).await;
        if tx.send(message).await.is_err() {
            tracing::debug!("slack message dropped: nobody is listening");
        }
    }
}

async fn build(client: &Client, me: &Me, ev: &Event, why: Why, group: Option<String>) -> Message {
    let (from, from_id) = client.sender(ev).await;
    let url = client
        .permalink(&ev.channel, &ev.ts)
        .await
        .inspect_err(|e| tracing::debug!(error = %e, "slack permalink failed"))
        .ok();
    let (earlier, mut files) = client.earlier(ev).await.unwrap_or_else(|e| {
        tracing::debug!(error = %e, "slack thread lookup failed");
        (Vec::new(), Vec::new())
    });
    files.extend(files_of(ev, &from));
    let people = client.involved(ev, &me.user_id, &from_id).await;
    Message {
        team: me.team.clone(),
        channel: ev.channel.clone(),
        place: client.place(ev).await,
        from,
        from_id,
        text: client.clean(ev.text()).await,
        ts: ev.ts.clone(),
        thread_ts: ev.thread_ts.clone(),
        why,
        group,
        url,
        earlier,
        files,
        people,
    }
}

/// The files shared with `ev`, which `from` sent.
pub(crate) fn files_of(ev: &Event, from: &str) -> Vec<crate::File> {
    ev.files
        .iter()
        .filter(|f| !f.name.is_empty())
        .map(|f| crate::File {
            name: f.name.clone(),
            mimetype: f.mimetype.clone(),
            size: f.size,
            url: f.url_private.clone(),
            from: from.to_string(),
            ts: ev.ts.clone(),
        })
        .collect()
}
