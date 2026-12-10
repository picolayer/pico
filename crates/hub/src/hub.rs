use crate::events::{Actor, Kind, Log};
use crate::requests::{Requests, patch_for, said};
use anyhow::Result;
use pico_protocol::{Patch, Request, View, now_ms};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::sync::broadcast;

/// Why something you said wasn't taken.
#[derive(Debug, thiserror::Error)]
pub enum SayError {
    #[error("nothing to say")]
    Blank,
    #[error("couldn't keep it: {0:#}")]
    Store(#[from] anyhow::Error),
}

type Clock = Box<dyn Fn() -> i64 + Send + Sync>;

/// The hub: the log, and the view built from it. Shared between the API's tasks; every write
/// goes through one lock, held only for the write itself, never across an `.await`.
pub struct Hub {
    inner: Mutex<Inner>,
    changes: broadcast::Sender<Patch>,
    clock: Clock,
}

struct Inner {
    log: Log,
    requests: Requests,
}

impl Hub {
    /// The hub whose log is at `path`, its view rebuilt from the log.
    pub fn open(path: &Path) -> Result<Hub> {
        Hub::with(Log::open(path)?)
    }

    /// A hub kept only in memory (tests).
    pub fn in_memory() -> Result<Hub> {
        Hub::with(Log::in_memory()?)
    }

    fn with(log: Log) -> Result<Hub> {
        let requests = Requests::from_events(&log.after(0)?);
        let (changes, _) = broadcast::channel(1024);
        Ok(Hub { inner: Mutex::new(Inner { log, requests }), changes, clock: Box::new(now_ms) })
    }

    /// The same hub with its time from `clock` (tests).
    #[must_use]
    pub fn with_clock(mut self, clock: impl Fn() -> i64 + Send + Sync + 'static) -> Hub {
        self.clock = Box::new(clock);
        self
    }

    /// The state, even if a writer panicked while holding it: each write is one append and one
    /// map insert, so what's there is always whole.
    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// You told Pico `text`: kept in the log, shown, and sent to every client.
    pub fn say(&self, text: &str) -> Result<Request, SayError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(SayError::Blank);
        }
        let text: Arc<str> = text.into();
        let mut inner = self.inner();
        let event = inner.log.append(Actor::You, Kind::Said { text: Arc::clone(&text) }, (self.clock)())?;
        let request = said(event.seq, event.at, text);
        inner.requests.insert(request.clone());
        drop(inner);
        let _ =
            self.changes.send(Patch { cursor: request.seq, key: request.key.clone(), value: Some(request.clone()) });
        Ok(request)
    }

    /// Everything clients show, now.
    pub fn view(&self) -> View {
        self.inner().requests.view()
    }

    /// The changes after `cursor`, in order: what a client that was away missed.
    pub fn since(&self, cursor: u64) -> Result<Vec<Patch>> {
        Ok(self.inner().log.after(cursor)?.iter().filter_map(patch_for).collect())
    }

    /// Every change from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<Patch> {
        self.changes.subscribe()
    }

    /// The view built again from the whole log, as a new hub would: it must equal [`Hub::view`].
    pub fn rebuilt(&self) -> Result<View> {
        Ok(Requests::from_events(&self.inner().log.after(0)?).view())
    }
}
