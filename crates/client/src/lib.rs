//! A client of the hub's HTTP API: blocking calls, and the live stream read on whatever thread
//! calls it.

use anyhow::{Context as _, Result, bail};
use pico_protocol::{
    Agent, AgentId, Answer, Attachment, Attended, Card, CardContent, Change, Entity, Health, Heard, Key, Listening,
    Message, Patch, Problem, Request, Say, SetField, Settings, Snooze, Spending, Task, TextHash, View,
};
use serde::de::DeserializeOwned;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::time::Duration;
use ureq::Body;
use ureq::http::Response;
use ureq::typestate::WithBody;

#[derive(Clone)]
pub struct Client {
    base: String,
    /// The `Authorization` header: the hub's token, as a bearer.
    authorization: String,
    agent: ureq::Agent,
}

impl Client {
    pub fn new(base: impl Into<String>, token: &str) -> Client {
        // A hub that hangs is an error, not a wait forever; a stream's body may take its time.
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(5)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .build()
            .into();
        Client { base: base.into(), authorization: format!("Bearer {token}"), agent }
    }

    /// The hub whose files are in `dir`: its port from `hub.json`, its token from `token`.
    pub fn from_dir(dir: &Path) -> Result<Client> {
        let listening = std::fs::read_to_string(dir.join("hub.json")).context("the hub hasn't started")?;
        let Listening { port } = serde_json::from_str(&listening).context("hub.json has no port")?;
        let token = std::fs::read_to_string(dir.join("token")).context("the hub has no token")?;
        Ok(Client::new(format!("http://127.0.0.1:{port}"), token.trim()))
    }

    pub fn health(&self) -> Result<Health> {
        read(self.agent.get(format!("{}/v1/health", self.base)).call()?)
    }

    /// Tell Pico `text`.
    pub fn say(&self, text: &str) -> Result<Request> {
        self.tell(&Say::from(text))
    }

    /// Tell Pico something, with files (uploaded first) and the people and things it mentions.
    pub fn tell(&self, said: &Say) -> Result<Request> {
        read(self.post("/v1/say").send_json(said)?)
    }

    /// Upload the file at `path`, streamed from disk, for what you say to attach: named by its
    /// file name, of media type `kind` (none: guessed from its extension).
    pub fn upload(&self, path: &Path, kind: Option<&str>) -> Result<Attachment> {
        let name = path.file_name().and_then(|n| n.to_str()).context("a file to upload has a name in UTF-8")?;
        let kind = kind.unwrap_or_else(|| media_type_of(path));
        let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
        let r = self.put("/v1/files").header("Content-Type", kind).query("name", name).send(file)?;
        read(r)
    }

    /// The file the view names by `hash`, written to `into`, streamed: how many bytes.
    pub fn file(&self, hash: &pico_protocol::FileHash, into: &mut impl std::io::Write) -> Result<u64> {
        let r = taken(self.get(&format!("/v1/files/{hash}")).call()?)?;
        Ok(std::io::copy(&mut r.into_body().into_reader(), into)?)
    }

    /// A GET of `path`, with the token.
    fn get(&self, path: &str) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
        self.agent.get(format!("{}{path}", self.base)).header("Authorization", &self.authorization)
    }

    /// A POST to `path`, with the token.
    fn post(&self, path: &str) -> ureq::RequestBuilder<WithBody> {
        self.agent.post(format!("{}{path}", self.base)).header("Authorization", &self.authorization)
    }

    /// A PUT to `path`, with the token.
    fn put(&self, path: &str) -> ureq::RequestBuilder<WithBody> {
        self.agent.put(format!("{}{path}", self.base)).header("Authorization", &self.authorization)
    }

    /// Put a card up in the inbox.
    pub fn put_up(&self, card: &CardContent) -> Result<Card> {
        read(self.post("/v1/cards").send_json(card)?)
    }

    /// What's known of an entity now (all of it).
    pub fn claim(&self, entity: &Entity) -> Result<Entity> {
        read(self.post("/v1/entities").send_json(entity)?)
    }

    /// A message heard elsewhere, for cards to come from.
    pub fn hear(&self, message: &Heard) -> Result<Message> {
        read(self.post("/v1/heard").send_json(message)?)
    }

    /// Set (or clear) an extension's field on card `key`.
    pub fn set_field(&self, key: &Key, set: &SetField) -> Result<Card> {
        read(self.post(&format!("/v1/cards/{key}/fields")).send_json(set)?)
    }

    /// Change how Pico works: the settings as they are now.
    pub fn change(&self, change: &Change) -> Result<Settings> {
        read(self.put("/v1/settings").send_json(change)?)
    }

    /// You opened card `key`.
    pub fn open_card(&self, key: &Key) -> Result<Card> {
        read(self.post(&format!("/v1/cards/{key}/open")).send_empty()?)
    }

    /// Answer card `key`: held for a few seconds, then it counts.
    pub fn answer(&self, key: &Key, answer: &Answer) -> Result<Card> {
        read(self.post(&format!("/v1/cards/{key}/answer")).send_json(answer)?)
    }

    /// Take back the answer to card `key` while it's held.
    pub fn undo(&self, key: &Key) -> Result<Card> {
        read(self.post(&format!("/v1/cards/{key}/undo")).send_empty()?)
    }

    /// Snooze card `key` until `until` (ms since the epoch), or with none until it's brought back.
    pub fn snooze(&self, key: &Key, until: Option<i64>) -> Result<Card> {
        read(self.post(&format!("/v1/cards/{key}/snooze")).send_json(Snooze { until })?)
    }

    /// Bring snoozed card `key` back now.
    pub fn unsnooze(&self, key: &Key) -> Result<Card> {
        read(self.post(&format!("/v1/cards/{key}/unsnooze")).send_empty()?)
    }

    /// Try again with something you said that couldn't be dealt with.
    pub fn retry(&self, key: &Key) -> Result<Request> {
        read(self.post(&format!("/v1/requests/{key}/retry")).send_empty()?)
    }

    /// Stop a task.
    pub fn stop_task(&self, key: &Key) -> Result<Task> {
        read(self.post(&format!("/v1/tasks/{key}/stop")).send_empty()?)
    }

    /// Have a task go on with what's kept for critical work.
    pub fn run_now(&self, key: &Key) -> Result<Task> {
        read(self.post(&format!("/v1/tasks/{key}/now")).send_empty()?)
    }

    /// Have the hub ask the agents' programs, soon, whose accounts they're signed in to.
    pub fn look(&self) -> Result<()> {
        taken(self.post("/v1/agents/look").send_empty()?)?;
        Ok(())
    }

    /// Open the agent's own sign-in, on the hub's machine.
    pub fn sign_in(&self, agent: AgentId) -> Result<Agent> {
        read(self.post(&format!("/v1/agents/{agent}/sign-in")).send_empty()?)
    }

    /// Go on now with what waits for the agent's usage.
    pub fn resume(&self, agent: AgentId) -> Result<Agent> {
        read(self.post(&format!("/v1/agents/{agent}/resume")).send_empty()?)
    }

    /// You spent time on something.
    pub fn attend(&self, spent: &Attended) -> Result<()> {
        taken(self.post("/v1/attention").send_json(spent)?)?;
        Ok(())
    }

    /// Where usage and time went over the last `days`.
    pub fn usage(&self, days: u32) -> Result<Spending> {
        read(self.get(&format!("/v1/usage?days={days}")).call()?)
    }

    /// Ask the hub to stop: it finishes what's under way, ends the streams and exits.
    pub fn stop(&self) -> Result<()> {
        taken(self.post("/v1/stop").send_empty()?)?;
        Ok(())
    }

    /// The whole of a long text the view names by `hash` (it shows its start).
    pub fn text(&self, hash: &TextHash) -> Result<String> {
        Ok(taken(self.get(&format!("/v1/texts/{hash}")).call()?)?.body_mut().read_to_string()?)
    }

    pub fn view(&self) -> Result<View> {
        read(self.get("/v1/view").call()?)
    }

    /// Read the live stream from after `cursor`, calling `on_patch` for each change, until it
    /// returns false or the connection ends (then call again with the last cursor).
    pub fn stream(&self, cursor: u64, mut on_patch: impl FnMut(Patch) -> bool) -> Result<()> {
        let r = self.get(&format!("/v1/stream?after={cursor}")).header("Accept", "text/event-stream").call()?;
        let reader = BufReader::new(taken(r)?.into_body().into_reader());
        for line in reader.lines() {
            let line = line?;
            if let Some(data) = line.strip_prefix("data:") {
                let patch: Patch = serde_json::from_str(data.trim())?;
                if !on_patch(patch) {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}

/// The media type of a file named `path`, by its extension, for the common kinds;
/// `application/octet-stream` for any other.
pub fn media_type_of(path: &Path) -> &'static str {
    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("heic") => "image/heic",
        Some("mov") => "video/quicktime",
        Some("mp4") => "video/mp4",
        Some("pdf") => "application/pdf",
        Some("txt") => "text/plain",
        Some("md") => "text/markdown",
        Some("json") => "application/json",
        Some("csv") => "text/csv",
        Some("zip") => "application/zip",
        _ => pico_protocol::OCTET_STREAM,
    }
}

/// The hub's answer, if it took the call; if not, the hub's sentence for why (its [`Problem`]'s,
/// or what it said, or the status, when it gave nothing) as the error.
fn taken(mut r: Response<Body>) -> Result<Response<Body>> {
    let status = r.status();
    if !status.is_success() {
        let body = r.body_mut().read_to_string().unwrap_or_default();
        let why = serde_json::from_str::<Problem>(&body).map(|p| p.message).unwrap_or(body);
        bail!("{}", if why.is_empty() { status.to_string() } else { why });
    }
    Ok(r)
}

/// What the hub answered with, if it took the call.
fn read<T: DeserializeOwned>(r: Response<Body>) -> Result<T> {
    Ok(taken(r)?.body_mut().read_json()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_s_media_type_is_guessed_from_its_extension_whatever_its_case() {
        assert_eq!(media_type_of(Path::new("/tmp/Shot.PNG")), "image/png");
        assert_eq!(media_type_of(Path::new("clip.mov")), "video/quicktime");
        assert_eq!(media_type_of(Path::new("notes.md")), "text/markdown");
        assert_eq!(media_type_of(Path::new("Makefile")), "application/octet-stream");
        assert_eq!(media_type_of(Path::new("a.exe")), "application/octet-stream");
    }
}
