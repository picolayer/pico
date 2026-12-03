//! A small typed client for the daemon's HTTP API (used by the CLI and tests).

use monism_protocol::api::{
    Ack, AnswerRequest, AnswerResponse, AskRequest, AskResponse, ErrorBody, LogEntry, LogPage, Messages, SayRequest,
    StopResponse, TaskTrace,
};
use monism_protocol::{Brief, Card, CardId, Decision, DecisionId, LeadMessage, MessageId, Scope, TaskId};
use serde::de::DeserializeOwned;

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("can't reach the monism daemon at {url} (is `monism serve` running?)")]
    Unreachable {
        url: String,
        #[source]
        source: reqwest::Error,
    },
    /// The daemon answered with an error: `status` is the HTTP status, `message` its explanation.
    #[error("{message}")]
    Api { status: u16, message: String },
    #[error("unreadable reply from the daemon")]
    Decode(#[from] serde_json::Error),
}

pub struct Client {
    http: reqwest::Client,
    base: String,
    token: String,
}

impl Client {
    pub fn new(base: impl Into<String>, token: impl Into<String>) -> Client {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(crate::CLIENT_HEADER, reqwest::header::HeaderValue::from_static("cli"));
        Client {
            http: reqwest::Client::builder().default_headers(headers).build().unwrap_or_default(),
            base: base.into().trim_end_matches('/').to_string(),
            token: token.into(),
        }
    }

    async fn send<T: DeserializeOwned>(&self, req: reqwest::RequestBuilder) -> Result<T, ClientError> {
        let unreachable = |source| ClientError::Unreachable { url: self.base.clone(), source };
        let resp = req.bearer_auth(&self.token).send().await.map_err(unreachable)?;
        let status = resp.status();
        let body = resp.text().await.map_err(unreachable)?;
        if !status.is_success() {
            let message = serde_json::from_str::<ErrorBody>(&body).map_or(body, |e| e.error);
            return Err(ClientError::Api { status: status.as_u16(), message });
        }
        Ok(serde_json::from_str(&body)?)
    }

    pub async fn brief(&self) -> Result<Brief, ClientError> {
        self.send(self.http.get(format!("{}/v1/brief", self.base))).await
    }

    pub async fn usage(&self, days: u32, top: u32) -> Result<monism_protocol::UsageReport, ClientError> {
        self.send(self.http.get(format!("{}/v1/usage?days={days}&top={top}", self.base))).await
    }

    pub async fn say(&self, text: &str) -> Result<Ack, ClientError> {
        self.send(self.http.post(format!("{}/v1/messages", self.base)).json(&SayRequest { text: text.into() })).await
    }

    pub async fn messages_after(&self, after: MessageId) -> Result<Vec<LeadMessage>, ClientError> {
        let m: Messages = self.send(self.http.get(format!("{}/v1/messages?after={}", self.base, after.get()))).await?;
        Ok(m.messages)
    }

    pub async fn decision(&self, id: DecisionId) -> Result<Decision, ClientError> {
        self.send(self.http.get(format!("{}/v1/decisions/{id}", self.base))).await
    }

    pub async fn answer(
        &self,
        id: DecisionId,
        answer: &str,
        scope: Option<Scope>,
        reason: Option<String>,
    ) -> Result<AnswerResponse, ClientError> {
        let body = AnswerRequest { answer: answer.into(), scope, reason };
        self.send(self.http.post(format!("{}/v1/decisions/{id}/answer", self.base)).json(&body)).await
    }

    /// Ask about an open decision; the answer comes with the decision, in the brief.
    pub async fn ask(&self, id: DecisionId, question: &str) -> Result<AskResponse, ClientError> {
        let body = AskRequest { question: question.into() };
        self.send(self.http.post(format!("{}/v1/decisions/{id}/ask", self.base)).json(&body)).await
    }

    pub async fn stop(&self) -> Result<StopResponse, ClientError> {
        self.send(self.http.post(format!("{}/v1/stop", self.base))).await
    }

    /// Raw log entries; see `GET /v1/log`.
    pub async fn log(
        &self,
        after: i64,
        task: Option<TaskId>,
        kinds: &[String],
        tail: Option<u32>,
    ) -> Result<Vec<LogEntry>, ClientError> {
        let mut query = vec![("after", after.to_string())];
        if let Some(t) = task {
            query.push(("task", t.get().to_string()));
        }
        if !kinds.is_empty() {
            query.push(("kind", kinds.join(",")));
        }
        if let Some(n) = tail {
            query.push(("tail", n.to_string()));
        }
        let page: LogPage = self.send(self.http.get(format!("{}/v1/log", self.base)).query(&query)).await?;
        Ok(page.entries)
    }

    pub async fn act(&self, card: CardId, index: u32) -> Result<Ack, ClientError> {
        let body = monism_protocol::api::ActRequest { index };
        self.send(self.http.post(format!("{}/v1/cards/{card}/act", self.base)).json(&body)).await
    }

    pub async fn dismiss_card(&self, card: CardId) -> Result<Card, ClientError> {
        self.send(self.http.post(format!("{}/v1/cards/{card}/dismiss", self.base))).await
    }

    pub async fn trace(&self, task: TaskId) -> Result<TaskTrace, ClientError> {
        self.send(self.http.get(format!("{}/v1/tasks/{task}/trace", self.base))).await
    }
}
