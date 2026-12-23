//! Files attached to what you say, and long texts.

use super::{AppState, Failure};
use crate::hub::blocking;
use crate::{Kept, Refused};
use axum::body::Body;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use futures::StreamExt as _;
use pico_protocol::{Attachment, FileHash, ProblemCode, TextHash};
use serde::Deserialize;

pub fn routes() -> Router<AppState> {
    Router::new()
        // A file is streamed to disk as it comes, and checked against the hub's own limit.
        .route("/v1/files", put(upload).layer(DefaultBodyLimit::disable()))
        .route("/v1/files/{hash}", get(file))
        .route("/v1/texts/{hash}", get(text))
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

async fn text(State(s): State<AppState>, hash: Result<Path<TextHash>, PathRejection>) -> Result<Response, Failure> {
    let Path(hash) = hash?;
    let name = hash.to_string();
    match blocking(&s.hub, move |hub| hub.text(&hash)).await?? {
        Some(text) => Ok(([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response()),
        None => Err(Failure(StatusCode::NOT_FOUND, ProblemCode::NotFound, format!("there's no text {name}"))),
    }
}
