//! The hub's HTTP API, on this machine only, behind a token:
//!
//! - `GET /v1/health`: up, and which build (no token needed).
//! - `POST /v1/say` `{text, files?, about?}`: tell Pico something, with files uploaded first and the
//!   people and things you mentioned (entity keys, each known); the request as shown. The text
//!   may be blank when there's a file. At most 20 files and 20 mentions; one named twice counts
//!   once. A file not uploaded, or whose `bytes` aren't its own, is refused.
//! - `PUT /v1/files?name=NAME` (the file's bytes; its `Content-Type`, its media type): keep a
//!   file, up to 1 GiB, for what you say to attach; `{hash, name, bytes, type}` back, to send as
//!   one of `files`. Named by its SHA-256: the same bytes twice are one file. Past 1 GiB it's
//!   refused (413, `too_big`); a name that's a path, or a type that isn't one, too (422).
//! - `GET /v1/files/{hash}`: a kept file's bytes, as an attachment to save (never shown as what
//!   its type says).
//! - `POST /v1/cards` (a card's content): put a card up, as Pico; the card as shown.
//! - `POST /v1/cards/{key}/open`: you opened it, so it's no longer new.
//! - `POST /v1/cards/{key}/answer` (`{"type":"chose","option":id}`, `{"type":"done"}` or
//!   `{"type":"threat"}`): held for a few seconds, then it counts and the card closes (a threat
//!   reports whoever said what the card came from).
//! - `POST /v1/cards/{key}/undo`: take the answer back while it's held; the card is up again.
//! - `POST /v1/cards/{key}/snooze` `{until}` (ms since the epoch, or none): out of sight until
//!   then, when it's up again and new; with no time, until it's brought back.
//! - `POST /v1/cards/{key}/unsnooze`: bring a snoozed card back now.
//! - `POST /v1/cards/{key}/fields` `{extension, field, value}`: an extension sets one of its fields
//!   on a card (no value clears it).
//! - `POST /v1/requests/{key}/retry`: try again with something you said that couldn't be dealt with.
//! - `POST /v1/tasks/{key}/stop`: stop a task; a run on it ends, and its cards go.
//! - `POST /v1/entities` (an entity): what's known of a person, project, context, PR or issue, or
//!   extension, replacing what was.
//! - `POST /v1/heard` (a message): something said elsewhere (Slack…), for cards to come from.
//! - `PUT /v1/settings` (a change: `{"set":"hold","hold":{…}}`): how Pico works, the same on every
//!   device; all the settings back, as the view has them.
//! - `GET /v1/view`: everything clients show, with its cursor.
//! - `GET /v1/texts/{hash}`: the whole of a long text, as `text/plain`. Free text (what you say, a
//!   message's text, a card's paragraph) is up to 1 MB, sent whole; past 4 KB the hub keeps it as
//!   a file named by its SHA-256, and events and views carry `{preview, hash, bytes}` instead of
//!   the string.
//! - `GET /v1/stream?after=N`: server-sent events, one patch each: first what was missed after
//!   `N`, then every change as it happens. Reconnect with the last cursor to resume.
//! - `POST /v1/stop`: finish what's under way, end the streams and exit; for an app that brings
//!   a newer hub.
//!
//! What clients do with the agents, and ask of what they used, is in `server/agents.rs`.
//!
//! Names, titles, ids and links are one line each, within their limits (`pico_protocol::check`):
//! past them, or holding a control or direction character, what's sent is refused (422,
//! `invalid`, naming the field).
//!
//! The hub's calls touch SQLite, so they run on the blocking pool, never on the async threads.
//! While the API is served, held cards close as their holds end, and snoozed ones come back as
//! their snoozes do.

mod agents;
mod cards;
mod failure;
mod files;
mod live;
mod settings;
mod work;
mod world;

use crate::hub::blocking;
use crate::{Engine, Hub};
use axum::extract::rejection::PathRejection;
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use failure::Failure;
use pico_protocol::{Health, Key, ProblemCode};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

/// The key a path names.
type NamedKey = Result<Path<Key>, PathRejection>;

#[derive(Clone)]
struct AppState {
    hub: Arc<Hub>,
    token: Arc<str>,
    /// Set once the hub is stopping.
    stopping: watch::Sender<bool>,
}

/// The API's routes, for `hub`, accepting `token`; `stopping` is set when a client asks the hub
/// to stop.
fn router(hub: Arc<Hub>, token: &str, stopping: watch::Sender<bool>) -> Router {
    let state = AppState { hub, token: token.into(), stopping };
    let authed = Router::new()
        .merge(agents::routes())
        .merge(work::routes())
        .merge(cards::routes())
        .merge(world::routes())
        .merge(files::routes())
        .merge(live::routes())
        .merge(settings::routes())
        .route("/v1/stop", post(stop))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth))
        // Room for a text of 1 MB however much of it JSON escapes.
        .layer(DefaultBodyLimit::max(MAX_BODY));
    Router::new().route("/v1/health", get(health)).merge(authed).with_state(state)
}

/// The most a call's body holds, in bytes.
const MAX_BODY: usize = 8 << 20;

/// Makes the engine that does the work, on the blocking pool once the hub is up (it asks your
/// login shell for its `PATH`, which can take seconds).
pub type MakeEngine = Box<dyn FnOnce(Arc<Hub>) -> Engine + Send>;

/// Serve the API on `listener` until a client asks it to stop or the process is told to (Ctrl-C,
/// SIGTERM). Requests under way finish and streams end first. Pico acts on what you say with
/// `engine`; without one, it only keeps it.
pub async fn serve(
    hub: Arc<Hub>,
    listener: tokio::net::TcpListener,
    token: &str,
    engine: Option<MakeEngine>,
) -> anyhow::Result<()> {
    let (stopping, mut stopped) = watch::channel(false);
    // Before anything can be said.
    let acts = engine.is_some();
    blocking(&hub, move |hub| hub.act(acts)).await??;
    let working = engine.map(|make| {
        let (hub, stopping) = (Arc::clone(&hub), stopping.subscribe());
        tokio::spawn(async move {
            match blocking(&Arc::clone(&hub), move |_| make(hub)).await {
                Ok(engine) => engine.run(stopping).await,
                Err(e) => tracing::error!("nothing will be done with what's said: {e:#}"),
            }
        })
    });
    let on_signal = stopping.clone();
    tokio::spawn(async move {
        signal().await;
        on_signal.send_replace(true);
    });
    tokio::spawn(settle_cards(Arc::clone(&hub)));
    axum::serve(listener, router(hub, token, stopping))
        .with_graceful_shutdown(async move {
            let _ = stopped.wait_for(|s| *s).await;
            tracing::info!("stopping");
        })
        .await?;
    // Its agents are gone before the hub is.
    if let Some(working) = working {
        working.await?;
    }
    Ok(())
}

/// Settle each card as its time comes: a held one closes as its hold ends, a snoozed one comes
/// back as its snooze does (and, at the start, any whose time came while the hub was stopped:
/// the answer still counts, the card still comes back). Waits on the hub's next time, not on a
/// timer.
async fn settle_cards(hub: Arc<Hub>) {
    let mut due = hub.due();
    loop {
        let next = *due.borrow_and_update();
        let Some(until) = next else {
            if due.changed().await.is_err() {
                return;
            }
            continue;
        };
        // Looked at again at least every 30 s: tokio's clock stops while the Mac sleeps, so a long
        // wait would come back late by the time asleep. Settling early settles nothing.
        let wait = Duration::from_millis(u64::try_from(until - hub.now()).unwrap_or(0)).min(MAX_WAIT);
        tokio::select! {
            () = tokio::time::sleep(wait) => {
                if let Err(e) = blocking(&hub, Hub::settle).await.flatten() {
                    tracing::error!("couldn't settle the cards due, trying again in a second: {e:#}");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
            changed = due.changed() => if changed.is_err() { return },
        }
    }
}

/// The longest the settling task sleeps before looking at the clock again.
const MAX_WAIT: Duration = Duration::from_secs(30);

/// Ctrl-C, or SIGTERM where there is one.
async fn signal() {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { () = ctrl_c => {}, () = term => {} }
}

async fn auth(State(s): State<AppState>, req: Request, next: Next) -> Response {
    let token =
        req.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    if token == Some(&*s.token) {
        next.run(req).await
    } else {
        Failure(StatusCode::UNAUTHORIZED, ProblemCode::Unauthorized, "a token is needed".into()).into_response()
    }
}

async fn stop(State(s): State<AppState>) -> StatusCode {
    s.stopping.send_replace(true);
    StatusCode::ACCEPTED
}

async fn health() -> Json<Health> {
    Json(Health { version: env!("CARGO_PKG_VERSION").into() })
}
