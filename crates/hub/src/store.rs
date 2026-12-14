//! Content-addressed storage beside the log: each thing kept is named by its SHA-256, written
//! whole once and never changed, so an event can name it by its hash for ever. The same bytes
//! kept twice are one. Long texts (`texts/`) and attached files (`files/`) are each one.

use anyhow::{Context as _, Result};
use sha2::{Digest as _, Sha256};
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};

/// Where things are kept.
enum Place<H> {
    /// In this folder.
    Folder(PathBuf),
    /// Only in memory (a hub kept in memory, for tests).
    Memory(Mutex<HashMap<H, Arc<[u8]>>>),
}

/// A store of things named by their hash, `H`: each a file `<hash><suffix>` in its folder.
pub struct Store<H> {
    place: Place<H>,
    suffix: &'static str,
}

/// Why something wasn't kept.
#[derive(Debug, thiserror::Error)]
pub enum KeepError {
    #[error("a file is at most {max} bytes")]
    TooBig { max: u64 },
    #[error(transparent)]
    Store(#[from] anyhow::Error),
}

/// Something kept, to send.
pub enum Kept {
    /// Open, at its start, and how long it is.
    File(std::fs::File, u64),
    Bytes(Arc<[u8]>),
}

/// How much is read at a time while hashing.
const CHUNK: usize = 64 << 10;

impl<H> Store<H>
where
    H: FromStr + Display + Eq + Hash + Clone,
    H::Err: std::error::Error + Send + Sync + 'static,
{
    /// Kept in `dir`, each named `<hash><suffix>`.
    pub fn folder(dir: PathBuf, suffix: &'static str) -> Store<H> {
        Store { place: Place::Folder(dir), suffix }
    }

    /// Kept only in memory.
    pub fn memory() -> Store<H> {
        Store { place: Place::Memory(Mutex::default()), suffix: "" }
    }

    fn path(&self, dir: &Path, hash: &H) -> PathBuf {
        dir.join(format!("{hash}{}", self.suffix))
    }

    /// Keep what `from` reads, up to `max` bytes (past it, nothing is kept): its hash and length.
    /// Written to a file of its own while hashed, then named by its hash.
    pub fn keep(&self, from: impl Read, max: u64) -> Result<(H, u64), KeepError> {
        match &self.place {
            Place::Folder(dir) => {
                std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
                let tmp = dir.join(format!(".keep.{}.tmp", uuid::Uuid::new_v4().simple()));
                let kept = write(&tmp, from, max).and_then(|(hash, bytes)| {
                    let path = self.path(dir, &hash);
                    // The same bytes are the same file: already there, it's already whole.
                    if path.exists() {
                        std::fs::remove_file(&tmp).with_context(|| format!("removing {}", tmp.display()))?;
                    } else {
                        std::fs::rename(&tmp, &path).with_context(|| format!("keeping {}", path.display()))?;
                    }
                    Ok((hash, bytes))
                });
                if kept.is_err() {
                    let _ = std::fs::remove_file(&tmp);
                }
                kept
            }
            Place::Memory(kept) => {
                let mut bytes = vec![];
                from.take(max.saturating_add(1)).read_to_end(&mut bytes).context("reading what's kept")?;
                let len = bytes.len() as u64;
                if len > max {
                    return Err(KeepError::TooBig { max });
                }
                let hash: H = hash_of(Sha256::digest(&bytes))?;
                let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
                kept.entry(hash.clone()).or_insert_with(|| bytes.into());
                Ok((hash, len))
            }
        }
    }

    /// How long what's kept as `hash` is, if it's kept.
    pub fn size(&self, hash: &H) -> Result<Option<u64>> {
        match &self.place {
            Place::Folder(dir) => match std::fs::metadata(self.path(dir, hash)) {
                Ok(m) => Ok(Some(m.len())),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e).with_context(|| format!("looking for {hash}")),
            },
            Place::Memory(kept) => {
                Ok(kept.lock().unwrap_or_else(PoisonError::into_inner).get(hash).map(|b| b.len() as u64))
            }
        }
    }

    /// What's kept as `hash`, to send, if it's kept.
    pub fn get(&self, hash: &H) -> Result<Option<Kept>> {
        match &self.place {
            Place::Folder(dir) => match std::fs::File::open(self.path(dir, hash)) {
                Ok(f) => {
                    let len = f.metadata().with_context(|| format!("reading {hash}"))?.len();
                    Ok(Some(Kept::File(f, len)))
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e).with_context(|| format!("reading {hash}")),
            },
            Place::Memory(kept) => {
                Ok(kept.lock().unwrap_or_else(PoisonError::into_inner).get(hash).map(|b| Kept::Bytes(Arc::clone(b))))
            }
        }
    }

    /// The whole of what's kept as `hash`, read, if it's kept.
    pub fn read(&self, hash: &H) -> Result<Option<Vec<u8>>> {
        match &self.place {
            Place::Folder(dir) => match std::fs::read(self.path(dir, hash)) {
                Ok(b) => Ok(Some(b)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e).with_context(|| format!("reading {hash}")),
            },
            Place::Memory(kept) => {
                Ok(kept.lock().unwrap_or_else(PoisonError::into_inner).get(hash).map(|b| b.to_vec()))
            }
        }
    }
}

/// A SHA-256, as the hash it names.
fn hash_of<H>(digest: impl std::fmt::LowerHex) -> Result<H>
where
    H: FromStr,
    H::Err: std::error::Error + Send + Sync + 'static,
{
    format!("{digest:x}").parse().context("a SHA-256 as a hash")
}

/// What `from` reads, up to `max` bytes, written to `tmp` and synced: its hash and length.
fn write<H>(tmp: &Path, from: impl Read, max: u64) -> Result<(H, u64), KeepError>
where
    H: FromStr,
    H::Err: std::error::Error + Send + Sync + 'static,
{
    let mut file = std::fs::File::create(tmp).with_context(|| format!("making {}", tmp.display()))?;
    let mut from = from.take(max.saturating_add(1));
    let mut sha = Sha256::new();
    let mut len: u64 = 0;
    let mut buf = vec![0; CHUNK];
    loop {
        let n = match from.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(anyhow::Error::new(e).context("reading what's kept").into()),
        };
        len += n as u64;
        if len > max {
            return Err(KeepError::TooBig { max });
        }
        sha.update(&buf[..n]);
        file.write_all(&buf[..n]).with_context(|| format!("writing {}", tmp.display()))?;
    }
    // On disk before anything names it.
    file.sync_all().with_context(|| format!("writing {}", tmp.display()))?;
    Ok((hash_of(sha.finalize())?, len))
}
