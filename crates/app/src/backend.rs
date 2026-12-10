//! What the panel asks of the hub. In the app it's the hub over HTTP; in tests, a hub in the
//! same process, so tests drive the real panel. Following the hub's changes is separate
//! ([`crate::spotlight::follow`]): the app runs it on a thread, tests feed changes themselves.

use anyhow::Result;
use pico_protocol::Request;

pub trait Backend: Send + Sync + 'static {
    /// Tell Pico `text`.
    fn say(&self, text: &str) -> Result<Request>;
}

impl Backend for pico_client::Client {
    fn say(&self, text: &str) -> Result<Request> {
        pico_client::Client::say(self, text)
    }
}
