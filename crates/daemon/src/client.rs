//! A small typed client for the daemon's HTTP API (used by the CLI and tests).

use pico_protocol::api::{
    Ack, AnswerRequest, AnswerResponse, AskRequest, AskResponse, Attachment, ErrorBody, LogEntry, LogPage, Messages,
    SayRequest, SendRequest, SlackStatus, StopResponse, Suggestion, TaskTrace,
};
use pico_protocol::{Brief, Card, CardId, Decision, DecisionId, LeadMessage, MessageId, Scope, TaskId};
use serde::de::DeserializeOwned;

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("can't reach the Pico daemon at {url} (is `pico serve` running?)")]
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

    pub async fn usage(&self, days: u32, top: u32) -> Result<pico_protocol::UsageReport, ClientError> {
        self.send(self.http.get(format!("{}/v1/usage?days={days}&top={top}", self.base))).await
    }

    pub async fn spend(&self, days: u32, top: u32) -> Result<pico_protocol::SpendReport, ClientError> {
        self.send(self.http.get(format!("{}/v1/spend?days={days}&top={top}", self.base))).await
    }

    pub async fn say(&self, text: &str) -> Result<Ack, ClientError> {
        self.say_with(text, &[]).await
    }

    /// Say `text` with files attached (ids from [`Client::attach`]).
    pub async fn say_with(&self, text: &str, attachments: &[String]) -> Result<Ack, ClientError> {
        let body = SayRequest { text: text.into(), attachments: attachments.to_vec() };
        self.send(self.http.post(format!("{}/v1/messages", self.base)).json(&body)).await
    }

    /// Attach a file (`bytes`, called `name`) for a message to name.
    pub async fn attach(&self, name: &str, mime: Option<&str>, bytes: Vec<u8>) -> Result<Attachment, ClientError> {
        let mut req = self.http.post(format!("{}/v1/attachments", self.base)).query(&[("name", name)]).body(bytes);
        if let Some(mime) = mime {
            req = req.header(reqwest::header::CONTENT_TYPE, mime);
        }
        self.send(req).await
    }

    /// What the word being typed might be: people, files, projects.
    pub async fn suggest(&self, q: &str) -> Result<Vec<Suggestion>, ClientError> {
        self.send(self.http.get(format!("{}/v1/suggest", self.base)).query(&[("q", q)])).await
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

    /// Answer the card's message with a reaction (`white_check_mark`) instead of a reply.
    pub async fn react(&self, id: CardId, emoji: &str) -> Result<Card, ClientError> {
        let body = pico_protocol::api::ReactRequest { emoji: emoji.into() };
        self.send(self.http.post(format!("{}/v1/cards/{id}/react", self.base)).json(&body)).await
    }

    /// Send a card's drafted reply as `text`: it goes out a few seconds later, unless undone.
    pub async fn send_reply(&self, id: CardId, text: &str) -> Result<Card, ClientError> {
        let body = SendRequest { text: text.into() };
        self.send(self.http.post(format!("{}/v1/cards/{id}/send", self.base)).json(&body)).await
    }

    /// Undo sending a card's reply, before it goes out: it's a draft again.
    /// Take back your answer to decision `id` while it's held, before it counts.
    pub async fn unanswer(&self, id: DecisionId) -> Result<Decision, ClientError> {
        self.send(self.http.post(format!("{}/v1/decisions/{id}/unanswer", self.base))).await
    }

    pub async fn unsend_reply(&self, id: CardId) -> Result<Card, ClientError> {
        self.send(self.http.post(format!("{}/v1/cards/{id}/unsend", self.base))).await
    }

    /// A Slack message with its thread, or a conversation's latest messages.
    pub async fn slack_read(&self, link: &str) -> Result<serde_json::Value, ClientError> {
        self.send(self.http.get(format!("{}/v1/slack/read", self.base)).query(&[("link", link)])).await
    }

    /// Slack messages matching `q` (Slack's search), newest first.
    pub async fn slack_search(&self, q: &str) -> Result<serde_json::Value, ClientError> {
        self.send(self.http.get(format!("{}/v1/slack/search", self.base)).query(&[("q", q)])).await
    }

    /// People in the Slack workspace matching `q`.
    pub async fn slack_people(&self, q: &str) -> Result<serde_json::Value, ClientError> {
        self.send(self.http.get(format!("{}/v1/slack/people", self.base)).query(&[("q", q)])).await
    }

    /// How you write, as learned from your Slack messages; `learn` learns it again first.
    pub async fn slack_style(&self, learn: bool) -> Result<Option<pico_protocol::WritingStyle>, ClientError> {
        let url = format!("{}/v1/slack/style", self.base);
        if learn {
            return self.send(self.http.post(url)).await.map(Some);
        }
        self.send(self.http.get(url)).await
    }

    /// Draft a Slack message for the user to send: a card with Send.
    pub async fn slack_draft(
        &self,
        to: &str,
        text: &str,
        title: Option<String>,
        about: Option<String>,
        task: Option<TaskId>,
    ) -> Result<Card, ClientError> {
        let body = pico_protocol::api::SlackDraftRequest { to: to.into(), text: text.into(), title, about, task };
        self.send(self.http.post(format!("{}/v1/slack/drafts", self.base)).json(&body)).await
    }

    /// Whether Slack is connected, and as whom.
    /// The settings the daemon keeps (developer mode).
    pub async fn settings(&self) -> Result<pico_protocol::api::Settings, ClientError> {
        self.send(self.http.get(format!("{}/v1/settings", self.base))).await
    }

    pub async fn set_settings(
        &self,
        settings: pico_protocol::api::Settings,
    ) -> Result<pico_protocol::api::Settings, ClientError> {
        self.send(self.http.put(format!("{}/v1/settings", self.base)).json(&settings)).await
    }

    /// The worktrees Pico made for work, as they are on disk.
    pub async fn worktrees(&self) -> Result<Vec<pico_protocol::WorktreeInfo>, ClientError> {
        self.send(self.http.get(format!("{}/v1/worktrees", self.base))).await
    }

    /// Remove task `id`'s worktree (`force`: even with work not committed, which it loses).
    pub async fn remove_worktree(
        &self,
        id: TaskId,
        force: bool,
    ) -> Result<Vec<pico_protocol::WorktreeInfo>, ClientError> {
        let body = pico_protocol::api::WorktreeRemoveRequest { force };
        self.send(self.http.post(format!("{}/v1/worktrees/{}/remove", self.base, id.get())).json(&body)).await
    }

    pub async fn adversaries(&self) -> Result<Vec<pico_protocol::Adversary>, ClientError> {
        self.send(self.http.get(format!("{}/v1/adversaries", self.base))).await
    }

    pub async fn set_adversaries(
        &self,
        list: &[pico_protocol::Adversary],
    ) -> Result<Vec<pico_protocol::Adversary>, ClientError> {
        self.send(self.http.put(format!("{}/v1/adversaries", self.base)).json(list)).await
    }

    /// Say card `id` is an attack (it goes to quarantine), or that it isn't after all.
    pub async fn mark_danger(&self, id: CardId, why: Option<&str>) -> Result<Card, ClientError> {
        let body = pico_protocol::api::DangerRequest { why: why.map(String::from) };
        self.send(self.http.post(format!("{}/v1/cards/{id}/danger", self.base)).json(&body)).await
    }

    pub async fn mark_safe(&self, id: CardId) -> Result<Card, ClientError> {
        self.send(self.http.post(format!("{}/v1/cards/{id}/safe", self.base))).await
    }

    /// What Pico learned about how you want things and how your team works.
    pub async fn learned(&self) -> Result<Vec<pico_protocol::Learned>, ClientError> {
        self.send(self.http.get(format!("{}/v1/learned", self.base))).await
    }

    /// The rules as you want them (changed, added with id 0, deleted by leaving them out).
    pub async fn set_learned(
        &self,
        rules: &[pico_protocol::Learned],
    ) -> Result<Vec<pico_protocol::Learned>, ClientError> {
        self.send(self.http.put(format!("{}/v1/learned", self.base)).json(rules)).await
    }

    /// The modes of Pico's camera on the iPhone.
    pub async fn camera_modes(&self) -> Result<Vec<pico_protocol::CameraMode>, ClientError> {
        self.send(self.http.get(format!("{}/v1/camera/modes", self.base))).await
    }

    /// The camera's modes as you want them (changed, added with no id, removed by leaving them out).
    pub async fn set_camera_modes(
        &self,
        modes: &[pico_protocol::CameraMode],
    ) -> Result<Vec<pico_protocol::CameraMode>, ClientError> {
        self.send(self.http.put(format!("{}/v1/camera/modes", self.base)).json(modes)).await
    }

    /// Slack's user groups, yours first, and which you follow.
    pub async fn slack_groups(&self) -> Result<Vec<pico_protocol::api::SlackGroup>, ClientError> {
        self.send(self.http.get(format!("{}/v1/slack/groups", self.base))).await
    }

    /// Follow these user groups' mentions (by id), and no others.
    pub async fn follow_slack_groups(
        &self,
        groups: &[&str],
    ) -> Result<Vec<pico_protocol::api::SlackGroup>, ClientError> {
        let req = pico_protocol::api::SlackGroupsRequest { groups: groups.iter().map(|g| g.to_string()).collect() };
        self.send(self.http.put(format!("{}/v1/slack/groups", self.base)).json(&req)).await
    }

    pub async fn slack(&self) -> Result<SlackStatus, ClientError> {
        self.send(self.http.get(format!("{}/v1/slack", self.base))).await
    }

    /// The linked phones (Settings → Phone).
    pub async fn devices(&self) -> Result<pico_protocol::api::Devices, ClientError> {
        self.send(self.http.get(format!("{}/v1/devices", self.base))).await
    }

    /// A test notification to a phone, now.
    pub async fn test_push(&self, device: &str) -> Result<pico_protocol::api::PushTest, ClientError> {
        self.send(self.http.post(format!("{}/v1/devices/{device}/test", self.base))).await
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
        let body = pico_protocol::api::ActRequest { index };
        self.send(self.http.post(format!("{}/v1/cards/{card}/act", self.base)).json(&body)).await
    }

    /// Put card `card` in `project`.
    pub async fn move_card(&self, card: CardId, project: &str) -> Result<Card, ClientError> {
        let body = pico_protocol::api::ProjectMoveRequest { project: project.into() };
        self.send(self.http.post(format!("{}/v1/cards/{card}/project", self.base)).json(&body)).await
    }

    /// Put decision `id` in `project`.
    pub async fn move_decision(&self, id: DecisionId, project: &str) -> Result<Brief, ClientError> {
        let body = pico_protocol::api::ProjectMoveRequest { project: project.into() };
        self.send(self.http.post(format!("{}/v1/decisions/{id}/project", self.base)).json(&body)).await
    }

    /// Call project `from` `to` from now on.
    pub async fn rename_project(&self, from: &str, to: &str) -> Result<Brief, ClientError> {
        let body = pico_protocol::api::ProjectRenameRequest { from: from.into(), to: to.into() };
        self.send(self.http.post(format!("{}/v1/projects/rename", self.base)).json(&body)).await
    }

    /// Put `project` in `space` (empty: out of the one you gave it).
    pub async fn set_space(&self, project: &str, space: &str) -> Result<Brief, ClientError> {
        let body = pico_protocol::api::ProjectSpaceRequest { project: project.into(), space: space.into() };
        self.send(self.http.put(format!("{}/v1/projects/space", self.base)).json(&body)).await
    }

    pub async fn dismiss_card(&self, card: CardId) -> Result<Card, ClientError> {
        self.send(self.http.post(format!("{}/v1/cards/{card}/dismiss", self.base))).await
    }

    /// Put card `card` away, saying why: Pico learns from it.
    pub async fn dismiss_card_because(&self, card: CardId, why: &str) -> Result<Card, ClientError> {
        let body = pico_protocol::api::DismissRequest { why: Some(why.into()) };
        self.send(self.http.post(format!("{}/v1/cards/{card}/dismiss", self.base)).json(&body)).await
    }

    /// Card `card` out of sight until `until`.
    pub async fn card_later(&self, card: CardId, until: pico_protocol::Time) -> Result<Brief, ClientError> {
        let body = pico_protocol::api::LaterRequest { until };
        self.send(self.http.post(format!("{}/v1/cards/{card}/later", self.base)).json(&body)).await
    }

    /// What you handled and how, newest first.
    pub async fn history(&self) -> Result<Vec<pico_protocol::HistoryItem>, ClientError> {
        self.send(self.http.get(format!("{}/v1/history", self.base))).await
    }

    /// One thing from history (`c5`, `d12`) in full, with what the work behind it did.
    pub async fn history_detail(&self, key: &str) -> Result<pico_protocol::HistoryDetail, ClientError> {
        self.send(self.http.get(format!("{}/v1/history/{key}", self.base))).await
    }

    /// Threads, the one with the newest activity first.
    pub async fn threads(&self) -> Result<Vec<pico_protocol::ThreadSummary>, ClientError> {
        self.send(self.http.get(format!("{}/v1/threads", self.base))).await
    }

    /// The thread `key` (`c5`, `d12`, `t9`) is in, in full.
    pub async fn thread(&self, key: &str) -> Result<pico_protocol::Thread, ClientError> {
        self.send(self.http.get(format!("{}/v1/threads/{key}", self.base))).await
    }

    /// Bring back what you put off (`c5`), or cancel scheduled work (`s3`).
    pub async fn cancel_later(&self, key: &str) -> Result<Brief, ClientError> {
        self.send(self.http.post(format!("{}/v1/later/{key}/cancel", self.base))).await
    }

    pub async fn trace(&self, task: TaskId) -> Result<TaskTrace, ClientError> {
        self.send(self.http.get(format!("{}/v1/tasks/{task}/trace", self.base))).await
    }
}
