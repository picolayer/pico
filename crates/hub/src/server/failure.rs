//! Why a call failed, as the client is told.

use crate::{Refused, SayError};
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use pico_protocol::{Problem, ProblemCode};

/// An error the client sees: a status, and a [`Problem`] (a code, and a sentence) as JSON.
pub struct Failure(pub StatusCode, pub ProblemCode, pub String);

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
