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
//! What clients do with the agents and ask of what they used is in `server/agents.rs`.
//!
//! Names, titles, ids and links are one line each, within their limits (`pico_protocol::check`):
//! past them, or holding a control or direction character, what's sent is refused (422,
//! `invalid`, naming the field).
//!
//! The hub's calls touch SQLite, so they run on the blocking pool, never on the async threads.
//! While the API is served, held cards close as their holds end, and snoozed ones come back as
//! their snoozes do.

mod agents;

use crate::hub::blocking;
use crate::{Engine, Hub, Kept, Refused, SayError};
use axum::body::Body;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use futures::stream::{self, StreamExt as _};
use pico_protocol::{
    Answer, Attachment, Card, CardContent, Entity, FileHash, Health, Heard, Key, Message, Patch, Problem, ProblemCode,
    Say, SetField, Snooze, Task, TextHash, View,
};
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tokio_stream::wrappers::BroadcastStream;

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
        .route("/v1/say", post(say))
        .route("/v1/cards", post(put_up))
        .route("/v1/entities", post(claim))
        .route("/v1/heard", post(hear))
        .route("/v1/cards/{key}/open", post(open_card))
        .route("/v1/cards/{key}/answer", post(answer))
        .route("/v1/cards/{key}/undo", post(undo))
        .route("/v1/cards/{key}/snooze", post(snooze))
        .route("/v1/cards/{key}/unsnooze", post(unsnooze))
        .route("/v1/cards/{key}/fields", post(set_field))
        .route("/v1/requests/{key}/retry", post(retry))
        .route("/v1/tasks/{key}/stop", post(stop_task))
        .route("/v1/texts/{hash}", get(text))
        // A file is streamed to disk as it comes, and checked against the hub's own limit.
        .route("/v1/files", put(upload).layer(DefaultBodyLimit::disable()))
        .route("/v1/files/{hash}", get(file))
        .route("/v1/view", get(view))
        .route("/v1/stream", get(stream))
        .route("/v1/stop", post(stop))
        .merge(agents::routes())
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

/// An error the client sees: a status, and a [`Problem`] (a code, and a sentence) as JSON.
struct Failure(StatusCode, ProblemCode, String);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, Json(Problem { code: self.1, message: self.2 })).into_response()
    }
}

impl From<anyhow::Error> for Failure {
    fn from(e: anyhow::Error) -> Failure {
        Failure(StatusCode::INTERNAL_SERVER_ERROR, ProblemCode::Internal, format!("{e:#}"))
    }
}

// What doesn't parse is refused as any other problem is, not in axum's own words alone.
impl From<JsonRejection> for Failure {
    fn from(e: JsonRejection) -> Failure {
        Failure(StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::Invalid, e.body_text())
    }
}

impl From<QueryRejection> for Failure {
    fn from(e: QueryRejection) -> Failure {
        Failure(StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::Invalid, e.body_text())
    }
}

// A path naming something that can't be a key names nothing there is.
impl From<PathRejection> for Failure {
    fn from(e: PathRejection) -> Failure {
        match e {
            PathRejection::FailedToDeserializePathParams(e) => {
                Failure(StatusCode::NOT_FOUND, ProblemCode::NotFound, e.body_text())
            }
            e => Failure(StatusCode::INTERNAL_SERVER_ERROR, ProblemCode::Internal, e.body_text()),
        }
    }
}

impl From<SayError> for Failure {
    fn from(e: SayError) -> Failure {
        let (status, code) = match e {
            SayError::Blank => (StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::Blank),
            SayError::Invalid(_) => (StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::Invalid),
            SayError::Unknown(_) | SayError::NoFile(_) => (StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::NotFound),
            SayError::Store(_) => (StatusCode::INTERNAL_SERVER_ERROR, ProblemCode::Store),
        };
        Failure(status, code, e.to_string())
    }
}

impl From<Refused> for Failure {
    fn from(e: Refused) -> Failure {
        let (status, code) = match e {
            Refused::NotFound(_) => (StatusCode::NOT_FOUND, ProblemCode::NotFound),
            Refused::Unknown(_) => (StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::NotFound),
            Refused::Invalid(_) => (StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::Invalid),
            Refused::NoSuchOption { .. } => (StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::NoSuchOption),
            Refused::NotUp(_) => (StatusCode::CONFLICT, ProblemCode::NotUp),
            Refused::NotHeld(_) => (StatusCode::CONFLICT, ProblemCode::NotHeld),
            Refused::NotLater(_) => (StatusCode::CONFLICT, ProblemCode::NotLater),
            Refused::Over(_) => (StatusCode::CONFLICT, ProblemCode::Over),
            Refused::NotFailed(_) => (StatusCode::CONFLICT, ProblemCode::NotFailed),
            Refused::Past => (StatusCode::UNPROCESSABLE_ENTITY, ProblemCode::Past),
            Refused::TooBig { .. } => (StatusCode::PAYLOAD_TOO_LARGE, ProblemCode::TooBig),
            Refused::Store(_) => (StatusCode::INTERNAL_SERVER_ERROR, ProblemCode::Store),
        };
        Failure(status, code, e.to_string())
    }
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

async fn say(
    State(s): State<AppState>,
    body: Result<Json<Say>, JsonRejection>,
) -> Result<Json<pico_protocol::Request>, Failure> {
    let Json(body) = body?;
    Ok(Json(blocking(&s.hub, move |hub| hub.tell(body)).await??))
}

#[derive(Deserialize)]
struct Upload {
    name: String,
}

async fn upload(
    State(s): State<AppState>,
    q: Result<Query<Upload>, QueryRejection>,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<Attachment>, Failure> {
    let Query(Upload { name }) = q?;
    let kind = match headers.get(header::CONTENT_TYPE).map(|v| v.to_str()) {
        None => None,
        Some(Ok(v)) => Some(v.to_owned()),
        Some(Err(_)) => return Err(Refused::Invalid("a file's type isn't a media type".into()).into()),
    };
    // Said to be too big: refused before a byte is read.
    let max = s.hub.max_file();
    let length = headers.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()?.parse::<u64>().ok());
    if length.is_some_and(|l| l > max) {
        return Err(Refused::TooBig { max }.into());
    }
    let stream = body.into_data_stream().map(|chunk| chunk.map_err(std::io::Error::other));
    // Read on the blocking pool, as it's written there.
    let from = tokio_util::io::SyncIoBridge::new(tokio_util::io::StreamReader::new(stream));
    Ok(Json(blocking(&s.hub, move |hub| hub.upload(&name, kind.as_deref(), from)).await??))
}

async fn file(State(s): State<AppState>, hash: Result<Path<FileHash>, PathRejection>) -> Result<Response, Failure> {
    let Path(hash) = hash?;
    let name = hash.to_string();
    let kept = blocking(&s.hub, move |hub| hub.file(&hash)).await??;
    let (body, length) = match kept {
        Some(Kept::File(f, len)) => {
            (Body::from_stream(tokio_util::io::ReaderStream::new(tokio::fs::File::from_std(f))), len)
        }
        Some(Kept::Bytes(b)) => (Body::from(b.to_vec()), b.len() as u64),
        None => return Err(Failure(StatusCode::NOT_FOUND, ProblemCode::NotFound, format!("there's no file {name}"))),
    };
    // Bytes to save, never a page or a script to run, whatever the file is.
    let headers = [
        (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        (header::CONTENT_DISPOSITION, "attachment".to_owned()),
        (header::CONTENT_LENGTH, length.to_string()),
    ];
    Ok((headers, body).into_response())
}

async fn put_up(
    State(s): State<AppState>,
    card: Result<Json<CardContent>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let Json(card) = card?;
    Ok(Json(blocking(&s.hub, move |hub| hub.put_up(card)).await??))
}

async fn claim(
    State(s): State<AppState>,
    entity: Result<Json<Entity>, JsonRejection>,
) -> Result<Json<Entity>, Failure> {
    let Json(entity) = entity?;
    Ok(Json(blocking(&s.hub, move |hub| hub.claim(entity)).await??))
}

async fn hear(
    State(s): State<AppState>,
    message: Result<Json<Heard>, JsonRejection>,
) -> Result<Json<Message>, Failure> {
    let Json(message) = message?;
    Ok(Json(blocking(&s.hub, move |hub| hub.hear(message)).await??))
}

async fn set_field(
    State(s): State<AppState>,
    key: CardKey,
    set: Result<Json<SetField>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    let Json(set) = set?;
    Ok(Json(blocking(&s.hub, move |hub| hub.set_field(&key, set)).await??))
}

/// The key a path names.
type CardKey = Result<Path<Key>, PathRejection>;

async fn open_card(State(s): State<AppState>, key: CardKey) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.open_card(&key)).await??))
}

async fn answer(
    State(s): State<AppState>,
    key: CardKey,
    answer: Result<Json<Answer>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let (Path(key), Json(answer)) = (key?, answer?);
    Ok(Json(blocking(&s.hub, move |hub| hub.answer(&key, answer)).await??))
}

async fn undo(State(s): State<AppState>, key: CardKey) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.undo(&key)).await??))
}

async fn snooze(
    State(s): State<AppState>,
    key: CardKey,
    snooze: Result<Json<Snooze>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let (Path(key), Json(snooze)) = (key?, snooze?);
    Ok(Json(blocking(&s.hub, move |hub| hub.snooze(&key, snooze.until)).await??))
}

async fn unsnooze(State(s): State<AppState>, key: CardKey) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.unsnooze(&key)).await??))
}

async fn retry(State(s): State<AppState>, key: CardKey) -> Result<Json<pico_protocol::Request>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.retry(&key)).await??))
}

async fn stop_task(State(s): State<AppState>, key: CardKey) -> Result<Json<Task>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.stop_task(&key)).await??))
}

async fn text(State(s): State<AppState>, hash: Result<Path<TextHash>, PathRejection>) -> Result<Response, Failure> {
    let Path(hash) = hash?;
    let name = hash.to_string();
    match blocking(&s.hub, move |hub| hub.text(&hash)).await?? {
        Some(text) => Ok(([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response()),
        None => Err(Failure(StatusCode::NOT_FOUND, ProblemCode::NotFound, format!("there's no text {name}"))),
    }
}

async fn view(State(s): State<AppState>) -> Result<Json<View>, Failure> {
    Ok(Json(blocking(&s.hub, Hub::view).await?))
}

#[derive(Deserialize)]
struct After {
    #[serde(default)]
    after: u64,
}

async fn stream(State(s): State<AppState>, q: Result<Query<After>, QueryRejection>) -> Result<Response, Failure> {
    let Query(q) = q?;
    // Resuming from past the log's end (another log, one started anew): nothing would ever come.
    // The client loads the view again instead.
    let cursor = blocking(&s.hub, Hub::cursor).await?;
    if q.after > cursor {
        return Err(Failure(
            StatusCode::CONFLICT,
            ProblemCode::Ahead,
            format!("the log ends at {cursor}, before {}", q.after),
        ));
    }
    // Subscribe before reading what was missed, so nothing falls between the two.
    let live = BroadcastStream::new(s.hub.subscribe());
    let missed = blocking(&s.hub, move |hub| hub.since(q.after)).await??;
    let last = missed.last().map_or(q.after, |p| p.cursor);
    // A client too slow to keep up is cut off, and resumes from its cursor.
    let live = live
        .take_while(|r| std::future::ready(r.is_ok()))
        .filter_map(move |r| std::future::ready(r.ok().filter(|p| p.cursor > last)));
    let mut stopping = s.stopping.subscribe();
    let events = stream::iter(missed)
        .chain(live)
        .filter_map(|p| std::future::ready(sse_event(&p).map(Ok::<_, Infallible>)))
        // A stream would otherwise keep a stopping hub waiting for ever.
        .take_until(async move {
            let _ = stopping.wait_for(|s| *s).await;
        });
    Ok(Sse::new(events).keep_alive(KeepAlive::default()).into_response())
}

/// One patch as a server-sent event, its cursor as the event's id.
fn sse_event(p: &Patch) -> Option<Event> {
    match Event::default().id(p.cursor.to_string()).json_data(p) {
        Ok(e) => Some(e),
        Err(e) => {
            tracing::error!(cursor = p.cursor, "a patch that can't be sent: {e}");
            None
        }
    }
}
