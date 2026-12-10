use crate::log::{Actor, Kind, Log};
use crate::requests::{Requests, patch_for};
use anyhow::Result;
use pico_protocol::{Patch, Request, View};
use std::path::Path;
use std::sync::Mutex;
use tokio::sync::broadcast;

/// Why something you said wasn't taken.
#[derive(Debug)]
pub enum SayError {
    /// Nothing but spaces.
    Blank,
    Store(anyhow::Error),
}

impl std::fmt::Display for SayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SayError::Blank => write!(f, "nothing to say"),
            SayError::Store(e) => write!(f, "couldn't keep it: {e:#}"),
        }
    }
}

impl std::error::Error for SayError {}

type Clock = Box<dyn Fn() -> i64 + Send + Sync>;

/// The hub: the log, and the view built from it. Safe to share between threads.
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
        Ok(Hub { inner: Mutex::new(Inner { log, requests }), changes, clock: Box::new(crate::now_ms) })
    }

    /// The same hub with its time from `clock` (tests).
    pub fn with_clock(mut self, clock: impl Fn() -> i64 + Send + Sync + 'static) -> Hub {
        self.clock = Box::new(clock);
        self
    }

    /// You told Pico `text`: kept in the log, shown, and sent to every client.
    pub fn say(&self, text: &str) -> Result<Request, SayError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(SayError::Blank);
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let event = inner
            .log
            .append(Actor::You, Kind::Said { text: text.to_string() }, (self.clock)())
            .map_err(SayError::Store)?;
        let patch = inner.requests.apply(&event).expect("what you said is always shown");
        drop(inner);
        let _ = self.changes.send(patch.clone());
        Ok(patch.value.expect("what you said has a value"))
    }

    /// Everything clients show, now.
    pub fn view(&self) -> View {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).requests.view()
    }

    /// The changes after `cursor`, in order: what a client that was away missed.
    pub fn since(&self, cursor: u64) -> Result<Vec<Patch>> {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Ok(inner.log.after(cursor)?.iter().filter_map(patch_for).collect())
    }

    /// Every change from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<Patch> {
        self.changes.subscribe()
    }

    /// The view built again from the whole log, as a new hub would: it must equal [`Hub::view`].
    pub fn rebuilt(&self) -> Result<View> {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Ok(Requests::from_events(&inner.log.after(0)?).view())
    }
}
