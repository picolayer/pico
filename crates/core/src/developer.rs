//! Developer mode (Settings → Developer): ids on everything in the panel (`c95`, `d12`, `t58`), so
//! a screenshot says which card it is, and the heavy logs: each lead step's whole context, the
//! panel's own events, every change made through the API. Off, monism logs what it needs to work
//! and what went wrong.

use monism_store::Store;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const KEY: &str = "developer";

/// Whether developer mode is on: shared by the daemon (which sets it) and the lead (which logs
/// more when it is).
#[derive(Debug, Clone, Default)]
pub struct Developer(Arc<AtomicBool>);

impl Developer {
    pub fn on(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn set(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }

    /// As it was left (off until you turn it on).
    pub async fn load(&self, store: &Store) -> monism_store::Result<bool> {
        let on = store.meta(KEY).await?.as_deref() == Some("on");
        self.set(on);
        Ok(on)
    }

    /// Turn it on or off, from now on.
    pub async fn save(&self, store: &Store, on: bool) -> monism_store::Result<()> {
        store.set_meta(KEY, if on { "on" } else { "off" }).await?;
        self.set(on);
        Ok(())
    }
}
