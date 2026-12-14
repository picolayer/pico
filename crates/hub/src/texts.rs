//! Long texts, kept beside the log as files named by their SHA-256 (`texts/<hash>.txt`): each
//! written whole once and never changed, so an event names one by its hash for ever. The log and
//! the view carry a preview; `GET /v1/texts/{hash}` gives the rest.

use anyhow::{Context as _, Result};
use pico_protocol::{INLINE_TEXT, Text, TextHash};
use sha2::{Digest as _, Sha256};
use std::collections::HashMap;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub enum Texts {
    /// In this folder.
    Folder(PathBuf),
    /// Only in memory (a hub kept in memory, for tests).
    Memory(Mutex<HashMap<TextHash, Arc<str>>>),
}

impl Texts {
    /// `text`, kept as a file if it's longer than [`INLINE_TEXT`]: what the log keeps of it.
    pub fn keep(&self, text: &mut Text) -> Result<()> {
        let whole = match &*text {
            Text::Whole(t) if t.len() > INLINE_TEXT => Arc::clone(t),
            _ => return Ok(()),
        };
        let hash: TextHash = format!("{:x}", Sha256::digest(whole.as_bytes())).parse()?;
        match self {
            Texts::Folder(dir) => {
                let path = dir.join(format!("{hash}.txt"));
                // The same text is the same file: already there, it's already whole.
                if !path.exists() {
                    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
                    let tmp = dir.join(format!(".{hash}.{}.tmp", uuid::Uuid::new_v4().simple()));
                    let kept = (|| -> Result<()> {
                        let mut file =
                            std::fs::File::create(&tmp).with_context(|| format!("making {}", tmp.display()))?;
                        file.write_all(whole.as_bytes())?;
                        // On disk before the event naming it is.
                        file.sync_all()?;
                        std::fs::rename(&tmp, &path).with_context(|| format!("keeping {}", path.display()))
                    })();
                    if kept.is_err() {
                        let _ = std::fs::remove_file(&tmp);
                    }
                    kept?;
                }
            }
            Texts::Memory(texts) => {
                let mut texts = texts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                texts.entry(hash.clone()).or_insert_with(|| Arc::clone(&whole));
            }
        }
        *text = Text::kept(&whole, hash);
        Ok(())
    }

    /// The whole text kept as `hash`, if it is.
    pub fn get(&self, hash: &TextHash) -> Result<Option<String>> {
        match self {
            Texts::Folder(dir) => match std::fs::read_to_string(dir.join(format!("{hash}.txt"))) {
                Ok(t) => Ok(Some(t)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e).with_context(|| format!("reading text {hash}")),
            },
            Texts::Memory(texts) => {
                Ok(texts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(hash).map(|t| t.to_string()))
            }
        }
    }
}
