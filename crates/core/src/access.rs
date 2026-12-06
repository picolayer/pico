//! How much work may do without asking you (the shield by the prompt; `Access`): everything but
//! reading asks (the default), edits to its own files go ahead, Pico approves what shows no sign
//! of harm, or everything goes ahead. Read at every permission request, so a change applies to
//! work already running too.

use pico_protocol::api::Access;
use pico_store::Store;
use std::sync::{Arc, Mutex, PoisonError};

const KEY: &str = "access";

/// The access work has: shared by the daemon (which sets it) and the lead (which answers
/// permission requests by it).
#[derive(Debug, Clone, Default)]
pub struct AccessMode(Arc<Mutex<Access>>);

impl AccessMode {
    pub fn get(&self) -> Access {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set(&self, access: Access) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = access;
    }

    /// As it was left (asking, until you change it).
    pub async fn load(&self, store: &Store) -> pico_store::Result<Access> {
        let access = match store.meta(KEY).await?.as_deref() {
            Some("edits") => Access::Edits,
            Some("lead") => Access::Lead,
            Some("full") => Access::Full,
            _ => Access::Ask,
        };
        self.set(access);
        Ok(access)
    }

    /// From now on.
    pub async fn save(&self, store: &Store, access: Access) -> pico_store::Result<()> {
        store.set_meta(KEY, access.as_str()).await?;
        self.set(access);
        Ok(())
    }
}
