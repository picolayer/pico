//! A client of the hub's HTTP API: blocking calls, and the live stream read on whatever thread
//! calls it.

use anyhow::{Context as _, Result, bail};
use pico_protocol::{Health, Patch, Request, Say, View};
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Clone)]
pub struct Client {
    base: String,
    token: String,
    agent: ureq::Agent,
}

impl Client {
    pub fn new(base: impl Into<String>, token: impl Into<String>) -> Client {
        let agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
        Client { base: base.into(), token: token.into(), agent }
    }

    /// The hub whose files are in `dir`: its port from `hub.json`, its token from `token`.
    pub fn from_dir(dir: &Path) -> Result<Client> {
        let hub: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("hub.json")).context("the hub hasn't started")?)?;
        let port = hub["port"].as_u64().context("hub.json has no port")?;
        let token = std::fs::read_to_string(dir.join("token")).context("the hub has no token")?;
        Ok(Client::new(format!("http://127.0.0.1:{port}"), token.trim()))
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.token)
    }

    pub fn health(&self) -> Result<Health> {
        let mut r = self.agent.get(format!("{}/v1/health", self.base)).call()?;
        Ok(r.body_mut().read_json()?)
    }

    /// Tell Pico `text`.
    pub fn say(&self, text: &str) -> Result<Request> {
        let mut r = self
            .agent
            .post(format!("{}/v1/say", self.base))
            .header("Authorization", &self.auth())
            .send_json(Say { text: text.into() })?;
        if !r.status().is_success() {
            bail!("{}", r.body_mut().read_to_string().unwrap_or_else(|_| r.status().to_string()));
        }
        Ok(r.body_mut().read_json()?)
    }

    /// Ask the hub to stop: it finishes what's under way, ends the streams and exits.
    pub fn stop(&self) -> Result<()> {
        let r = self.agent.post(format!("{}/v1/stop", self.base)).header("Authorization", &self.auth()).send_empty()?;
        if !r.status().is_success() {
            bail!("{}", r.status());
        }
        Ok(())
    }

    pub fn view(&self) -> Result<View> {
        let mut r = self.agent.get(format!("{}/v1/view", self.base)).header("Authorization", &self.auth()).call()?;
        if !r.status().is_success() {
            bail!("{}", r.status());
        }
        Ok(r.body_mut().read_json()?)
    }

    /// Read the live stream from after `cursor`, calling `on_patch` for each change, until it
    /// returns false or the connection ends (then call again with the last cursor).
    pub fn stream(&self, cursor: u64, mut on_patch: impl FnMut(Patch) -> bool) -> Result<()> {
        let r = self
            .agent
            .get(format!("{}/v1/stream?after={cursor}", self.base))
            .header("Authorization", &self.auth())
            .header("Accept", "text/event-stream")
            .call()?;
        if !r.status().is_success() {
            bail!("{}", r.status());
        }
        let reader = BufReader::new(r.into_body().into_reader());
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
