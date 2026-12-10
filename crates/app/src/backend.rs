//! What the panel talks to: the hub. In the app it's the hub over HTTP; in tests, a hub in the
//! same process. Both behave the same, so tests drive the real panel.

use anyhow::Result;
use pico_protocol::{Patch, Request, View};

pub trait Backend: Send + Sync + 'static {
    fn view(&self) -> Result<View>;
    fn say(&self, text: &str) -> Result<Request>;
    /// Call `on_patch` for each change after `cursor`, until it returns false or the
    /// connection ends.
    fn stream(&self, cursor: u64, on_patch: &mut dyn FnMut(Patch) -> bool) -> Result<()>;
}

impl Backend for pico_client::Client {
    fn view(&self) -> Result<View> {
        pico_client::Client::view(self)
    }
    fn say(&self, text: &str) -> Result<Request> {
        pico_client::Client::say(self, text)
    }
    fn stream(&self, cursor: u64, on_patch: &mut dyn FnMut(Patch) -> bool) -> Result<()> {
        pico_client::Client::stream(self, cursor, on_patch)
    }
}
