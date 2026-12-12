//! Files attached to what you say, kept beside the log named by their SHA-256 (`files/<hash>`):
//! each written whole once and never changed, so what you said names one by its hash for ever.
//! The same bytes uploaded twice are one file.

use anyhow::{Context as _, Result};
use pico_protocol::FileHash;
use sha2::{Digest as _, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub enum Files {
    /// In this folder.
    Folder(PathBuf),
    /// Only in memory (a hub kept in memory, for tests).
    Memory(Mutex<HashMap<FileHash, Arc<[u8]>>>),
}

/// Why a file wasn't kept.
#[derive(Debug, thiserror::Error)]
pub enum KeepError {
    #[error("a file is at most {max} bytes")]
    TooBig { max: u64 },
    #[error(transparent)]
    Store(#[from] anyhow::Error),
}

/// A kept file, to send.
pub enum Kept {
    /// Open, at its start, and how long it is.
    File(std::fs::File, u64),
    Bytes(Arc<[u8]>),
}

/// How much is read at a time while hashing.
const CHUNK: usize = 64 << 10;

impl Files {
    /// Keep what `from` reads, up to `max` bytes (past it, nothing is kept): its hash and length.
    /// Written to a file of its own while hashed, then named by its hash.
    pub fn keep(&self, from: impl Read, max: u64) -> Result<(FileHash, u64), KeepError> {
        match self {
            Files::Folder(dir) => {
                std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
                let tmp = dir.join(format!(".upload.{}.tmp", uuid::Uuid::new_v4().simple()));
                let kept = write(&tmp, from, max).and_then(|(hash, bytes)| {
                    let path = dir.join(hash.to_string());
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
            Files::Memory(files) => {
                let mut bytes = vec![];
                from.take(max.saturating_add(1)).read_to_end(&mut bytes).context("reading the file")?;
                let len = bytes.len() as u64;
                if len > max {
                    return Err(KeepError::TooBig { max });
                }
                let hash: FileHash = format!("{:x}", Sha256::digest(&bytes)).parse().context("a file's hash")?;
                let mut files = files.lock().unwrap_or_else(PoisonError::into_inner);
                files.entry(hash.clone()).or_insert_with(|| bytes.into());
                Ok((hash, len))
            }
        }
    }

    /// How long the file kept as `hash` is, if it's kept.
    pub fn size(&self, hash: &FileHash) -> Result<Option<u64>> {
        match self {
            Files::Folder(dir) => match std::fs::metadata(dir.join(hash.to_string())) {
                Ok(m) => Ok(Some(m.len())),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e).with_context(|| format!("looking for file {hash}")),
            },
            Files::Memory(files) => {
                Ok(files.lock().unwrap_or_else(PoisonError::into_inner).get(hash).map(|b| b.len() as u64))
            }
        }
    }

    /// The file kept as `hash`, to send, if it's kept.
    pub fn get(&self, hash: &FileHash) -> Result<Option<Kept>> {
        match self {
            Files::Folder(dir) => match std::fs::File::open(dir.join(hash.to_string())) {
                Ok(f) => {
                    let len = f.metadata().with_context(|| format!("reading file {hash}"))?.len();
                    Ok(Some(Kept::File(f, len)))
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e).with_context(|| format!("reading file {hash}")),
            },
            Files::Memory(files) => {
                Ok(files.lock().unwrap_or_else(PoisonError::into_inner).get(hash).map(|b| Kept::Bytes(Arc::clone(b))))
            }
        }
    }
}

/// What `from` reads, up to `max` bytes, written to `tmp` and synced: its hash and length.
fn write(tmp: &Path, from: impl Read, max: u64) -> Result<(FileHash, u64), KeepError> {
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
            Err(e) => return Err(anyhow::Error::new(e).context("reading the file").into()),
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
    let hash = format!("{:x}", sha.finalize()).parse().context("a file's hash")?;
    Ok((hash, len))
}
