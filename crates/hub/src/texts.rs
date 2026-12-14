//! Long texts, kept beside the log in a [`Store`] (`texts/<hash>.txt`), so an event names one by
//! its hash for ever. The log and the view carry a preview; `GET /v1/texts/{hash}` gives the rest.

use crate::store::Store;
use anyhow::{Context as _, Result};
use pico_protocol::{INLINE_TEXT, Text, TextHash};
use std::path::PathBuf;

pub struct Texts(Store<TextHash>);

impl Texts {
    /// Kept in `dir`.
    pub fn folder(dir: PathBuf) -> Texts {
        Texts(Store::folder(dir, ".txt"))
    }

    /// Kept only in memory (a hub kept in memory, for tests).
    pub fn memory() -> Texts {
        Texts(Store::memory())
    }

    /// `text`, kept as a file if it's longer than [`INLINE_TEXT`]: what the log keeps of it.
    pub fn keep(&self, text: &mut Text) -> Result<()> {
        let whole = match &*text {
            Text::Whole(t) if t.len() > INLINE_TEXT => std::sync::Arc::clone(t),
            _ => return Ok(()),
        };
        let (hash, _) = self.0.keep(whole.as_bytes(), u64::MAX).map_err(anyhow::Error::from)?;
        *text = Text::kept(&whole, hash);
        Ok(())
    }

    /// The whole text kept as `hash`, if it is.
    pub fn get(&self, hash: &TextHash) -> Result<Option<String>> {
        self.0
            .read(hash)?
            .map(|bytes| String::from_utf8(bytes).with_context(|| format!("reading text {hash}")))
            .transpose()
    }
}
