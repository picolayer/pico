use crate::cards::Due;
use crate::events::{Actor, Event, Kind};
use crate::files::Files;
use crate::log::Log;
use crate::model::Model;
use crate::store::{KeepError, Kept};
use crate::texts::Texts;
use anyhow::Result;
use pico_protocol::{
    Answer, Attachment, Block, Card, CardContent, CardState, Change, Entity, EntityBody, FieldStyle, FileHash, Heard,
    Key, MAX_FILE, MAX_FILES, MAX_MENTIONS, Message, Patch, Request, Say, SetField, Settings, Text, TextHash, View,
    check, media_type,
};
use std::collections::{BTreeSet, HashSet};
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::sync::{broadcast, watch};

/// Why something you said wasn't taken.
#[derive(Debug, thiserror::Error)]
pub enum SayError {
    #[error("nothing to say")]
    Blank,
    #[error("{0}")]
    Invalid(String),
    #[error("Pico knows nothing of {0}")]
    Unknown(Key),
    #[error("there's no file {0}: upload it first")]
    NoFile(FileHash),
    #[error("couldn't keep it: {0:#}")]
    Store(#[from] anyhow::Error),
}

/// Why the hub refused what it was sent: a card, a message heard, an entity, an extension's
/// field, or something done with a card.
#[derive(Debug, thiserror::Error)]
pub enum Refused {
    #[error("there's no card {0} in the inbox")]
    NotFound(Key),
    #[error("Pico knows nothing of {0}")]
    Unknown(Key),
    #[error("{0}")]
    Invalid(String),
    #[error("card {0} isn't up: it's answered or snoozed")]
    NotUp(Key),
    #[error("card {0} has no answer to take back")]
    NotHeld(Key),
    #[error("card {0} isn't snoozed")]
    NotLater(Key),
    #[error("that time has passed")]
    Past,
    #[error("{0} is over: there's nothing to stop")]
    Over(Key),
    #[error("nothing went wrong with {0}, so there's nothing to try again")]
    NotFailed(Key),
    #[error("a file is at most {}", size(*max))]
    TooBig { max: u64 },
    #[error("card {key} has no option {option:?}")]
    NoSuchOption { key: Key, option: String },
    #[error("couldn't keep it: {0:#}")]
    Store(#[from] anyhow::Error),
}

type Clock = Box<dyn Fn() -> i64 + Send + Sync>;

/// The hub: the log, and the view built from it. Shared between the API's tasks; every write
/// goes through one lock, held for its check and the write together, never across an `.await`.
pub struct Hub {
    inner: Mutex<Inner>,
    changes: broadcast::Sender<Patch>,
    /// When the next time comes for something by itself (a hold ending, a snooze over, usage back;
    /// none while nothing waits on a time): what settles them waits on it.
    due: watch::Sender<Option<i64>>,
    /// The last event in the log: what does the work looks again as it moves.
    pub(crate) news: watch::Sender<u64>,
    /// How many times the agents' accounts were to be looked at.
    pub(crate) looks: watch::Sender<u64>,
    clock: Clock,
    /// How long answers are held, whatever the settings say (tests).
    hold_ms: Option<i64>,
    /// Long texts, each kept as a file the log names by its hash.
    pub(crate) texts: Texts,
    /// Files attached to what you say, each named by its hash.
    files: Files,
    /// The largest file taken, in bytes.
    max_file: u64,
}

pub(crate) struct Inner {
    log: Log,
    pub(crate) model: Model,
}

impl Inner {
    /// The card at `key`, if it's in the inbox.
    fn card(&self, key: &Key) -> Result<&Card, Refused> {
        self.model.card(key).ok_or_else(|| Refused::NotFound(key.clone()))
    }
}

/// Milliseconds since the Unix epoch, now: the one clock everything is stamped with.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Run `f` with the hub on the blocking pool: its calls touch SQLite and files.
pub(crate) async fn blocking<T: Send + 'static>(
    hub: &Arc<Hub>,
    f: impl FnOnce(&Hub) -> T + Send + 'static,
) -> Result<T> {
    let hub = Arc::clone(hub);
    Ok(tokio::task::spawn_blocking(move || f(&hub)).await?)
}

impl Hub {
    /// The hub whose log is at `path`, its view rebuilt from the log.
    /// Its long texts are in `texts/` beside the log, and attached files in `files/`.
    pub fn open(path: &Path) -> Result<Hub> {
        let dir = path.parent().unwrap_or_else(|| Path::new(""));
        Hub::with(Log::open(path)?, Texts::folder(dir.join("texts")), Files::folder(dir.join("files"), ""))
    }

    /// A hub kept only in memory (tests).
    pub fn in_memory() -> Result<Hub> {
        Hub::with(Log::in_memory()?, Texts::memory(), Files::memory())
    }

    fn with(log: Log, texts: Texts, files: Files) -> Result<Hub> {
        let model = Model::from_events(&log.after(0)?);
        let (changes, _) = broadcast::channel(1024);
        let due = watch::Sender::new(model.next_time());
        let news = watch::Sender::new(model.cursor());
        Ok(Hub {
            inner: Mutex::new(Inner { log, model }),
            changes,
            due,
            news,
            looks: watch::Sender::new(0),
            clock: Box::new(now_ms),
            hold_ms: None,
            texts,
            files,
            max_file: MAX_FILE,
        })
    }

    /// The same hub taking files of at most `bytes` (tests).
    #[must_use]
    pub fn with_max_file(mut self, bytes: u64) -> Hub {
        self.max_file = bytes;
        self
    }

    /// The largest file it takes, in bytes.
    pub fn max_file(&self) -> u64 {
        self.max_file
    }

    /// The same hub with its time from `clock` (tests).
    #[must_use]
    pub fn with_clock(mut self, clock: impl Fn() -> i64 + Send + Sync + 'static) -> Hub {
        self.clock = Box::new(clock);
        self
    }

    /// The same hub holding answers for `ms` before they count, whatever the settings say (tests).
    #[must_use]
    pub fn with_hold(mut self, ms: i64) -> Hub {
        self.hold_ms = Some(ms);
        self
    }

    /// Now, by the hub's clock.
    pub(crate) fn now(&self) -> i64 {
        (self.clock)()
    }

    /// The state, even if a writer panicked while holding it. A panic between an append and its
    /// model change would leave the view one event behind the log until the hub restarts (which
    /// builds it again from the log); carrying on beats refusing every call after.
    pub(crate) fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Append `kind` to the log, take it into the view and tell every client, all under the lock
    /// the caller has held since its checks: nothing changes in between, and clients hear the
    /// changes in the order of the log (a patch heard after a later one would be skipped).
    pub(crate) fn commit(&self, inner: &mut Inner, actor: Actor, kind: Kind, at: i64) -> Result<Event> {
        let event = inner.log.append(actor, kind, at)?;
        self.take_in(inner, &event);
        Ok(event)
    }

    /// [`commit`](Self::commit) several facts that stand or fall together: all in the log, or none.
    pub(crate) fn commit_all(&self, inner: &mut Inner, facts: Vec<(Actor, Kind)>, at: i64) -> Result<()> {
        for event in inner.log.append_all(facts, at)? {
            self.take_in(inner, &event);
        }
        Ok(())
    }

    /// An event just appended, into the view and out to every client.
    fn take_in(&self, inner: &mut Inner, event: &Event) {
        let patch = inner.model.apply(event);
        let next = inner.model.next_time();
        self.due.send_if_modified(|d| std::mem::replace(d, next) != next);
        if let Some(p) = patch {
            let _ = self.changes.send(p);
        }
        self.news.send_replace(event.seq);
    }

    /// You told Pico `text`, with no files or mentions.
    pub fn say(&self, text: &str) -> Result<Request, SayError> {
        self.tell(Say::from(text))
    }

    /// You told Pico something: kept in the log, shown, and sent to every client. Long, its text is
    /// kept as a file, its start shown. Its files must be uploaded first, and what it mentions
    /// known; a file or a mention named twice counts once.
    pub fn tell(&self, what: Say) -> Result<Request, SayError> {
        let Say { text, mut files, mut about, wrote_ms } = what;
        let text = text.trim();
        if text.is_empty() && files.is_empty() {
            return Err(SayError::Blank);
        }
        let mut text = Text::from(text);
        if !text.preview().is_empty() {
            check::body("what you say", &text).map_err(SayError::Invalid)?;
        }
        if let Some(problem) = files.iter().find_map(Attachment::problem) {
            return Err(SayError::Invalid(problem));
        }
        let mut seen = HashSet::new();
        files.retain(|f| seen.insert(f.hash.clone()));
        let mut seen = HashSet::new();
        about.retain(|k| seen.insert(k.clone()));
        if files.len() > MAX_FILES || about.len() > MAX_MENTIONS {
            return Err(SayError::Invalid(format!(
                "what you say has at most {MAX_FILES} files and {MAX_MENTIONS} mentions"
            )));
        }
        // Files are never changed or removed once kept, so what's checked here holds at the commit.
        for f in &files {
            match self.files.size(&f.hash)? {
                None => return Err(SayError::NoFile(f.hash.clone())),
                Some(bytes) if bytes != f.bytes => {
                    return Err(SayError::Invalid(format!("file {} is {bytes} bytes, not {}", f.hash, f.bytes)));
                }
                Some(_) => {}
            }
        }
        // Kept before the lock, so a long text's write doesn't hold up others; refused, it's only
        // a file no event names.
        self.texts.keep(&mut text)?;
        let mut inner = self.inner();
        if let Some(k) = about.iter().find(|k| inner.model.entity(k).is_none()) {
            return Err(SayError::Unknown(Key::Entity(k.clone())));
        }
        let event = self.commit(&mut inner, Actor::You, Kind::Said { text, files, about, wrote_ms }, self.now())?;
        self.stop_if_asked(&mut inner, event.seq)?;
        inner.model.requests.get(event.seq).cloned().ok_or(SayError::Unknown(Key::Message(event.seq)))
    }

    /// Keep the file `from` reads, called `name`, of media type `kind` (a `Content-Type`; none:
    /// not known), for what you say to attach. The same bytes kept twice are one file.
    pub fn upload(&self, name: &str, kind: Option<&str>, from: impl Read) -> Result<Attachment, Refused> {
        check::file_name("a file's name", name).map_err(Refused::Invalid)?;
        let kind = media_type(kind).map_err(Refused::Invalid)?;
        let (hash, bytes) = self.files.keep(from, self.max_file).map_err(|e| match e {
            KeepError::TooBig { max } => Refused::TooBig { max },
            KeepError::Store(e) => Refused::Store(e),
        })?;
        Ok(Attachment { hash, name: name.into(), bytes, kind })
    }

    /// The file kept as `hash`, to send (none: no such file). Read outside the hub's lock.
    pub fn file(&self, hash: &FileHash) -> Result<Option<Kept>> {
        self.files.get(hash)
    }

    /// Put a card up in the inbox, as Pico. What it's about must be known, and what it came
    /// from said or heard, first.
    /// Its long paragraphs are kept as files, their start shown.
    pub fn put_up(&self, mut card: CardContent) -> Result<Card, Refused> {
        if let Some(problem) = card.problem() {
            return Err(Refused::Invalid(problem));
        }
        for block in &mut card.blocks {
            if let Block::Text { text } = block {
                self.texts.keep(text)?;
            }
        }
        let mut inner = self.inner();
        if let Some(k) = card.about.iter().find(|k| inner.model.entity(k).is_none()) {
            return Err(Refused::Unknown(Key::Entity(k.clone())));
        }
        if let Some(k) = card.from.iter().find(|k| inner.model.message(k).is_none()) {
            return Err(Refused::Unknown(k.clone()));
        }
        let event = self.commit(&mut inner, Actor::Pico, Kind::CardUp { card, asks: None }, self.now())?;
        Ok(inner.card(&Key::Card(event.seq))?.clone())
    }

    /// Pico heard `message` said elsewhere: kept as it was, for cards to come from. Long, its text
    /// is kept as a file, its start shown.
    pub fn hear(&self, mut message: Heard) -> Result<Message, Refused> {
        if let Some(problem) = message.problem() {
            return Err(Refused::Invalid(problem));
        }
        self.texts.keep(&mut message.text)?;
        let mut inner = self.inner();
        if let Some(p) = message.person.as_ref().filter(|p| inner.model.entity(p).is_none()) {
            return Err(Refused::Unknown(Key::Entity(p.clone())));
        }
        let event = self.commit(&mut inner, Actor::Pico, Kind::Heard { message }, self.now())?;
        inner.model.message(&Key::Message(event.seq)).cloned().ok_or(Refused::NotFound(Key::Message(event.seq)))
    }

    /// What's known of an entity now (all of it, replacing what was), as Pico. A subproject's
    /// project, and the issues a PR closes, must be known first.
    pub fn claim(&self, mut entity: Entity) -> Result<Entity, Refused> {
        if let Some(problem) = entity.problem() {
            return Err(Refused::Invalid(problem));
        }
        let mut inner = self.inner();
        let names: Vec<&pico_protocol::EntityKey> = match &entity.body {
            EntityBody::Project { part_of: Some(p), .. } => vec![p],
            EntityBody::Ref { closes, .. } => closes.iter().collect(),
            _ => vec![],
        };
        if let Some(k) = names.into_iter().find(|k| inner.model.entity(k).is_none()) {
            return Err(Refused::Unknown(Key::Entity(k.clone())));
        }
        // A person's count of reports is the hub's, whatever the claim says.
        if let EntityBody::Person { reported, .. } = &mut entity.body {
            *reported = match inner.model.entity(&entity.key).map(|e| &e.body) {
                Some(EntityBody::Person { reported, .. }) => *reported,
                _ => 0,
            };
        }
        if inner.model.entity(&entity.key) != Some(&entity) {
            self.commit(&mut inner, Actor::Pico, Kind::Claimed { entity: entity.clone() }, self.now())?;
        }
        Ok(entity)
    }

    /// You changed how Pico works: the settings as they are now.
    pub fn change(&self, change: Change) -> Result<Settings, Refused> {
        if let Some(problem) = change.problem() {
            return Err(Refused::Invalid(problem));
        }
        let mut inner = self.inner();
        let mut changed = inner.model.settings.clone();
        changed.apply(&change);
        if changed != inner.model.settings {
            self.commit(&mut inner, Actor::You, Kind::SettingChanged { change }, self.now())?;
        }
        Ok(changed)
    }

    /// You opened card `key`: it's no longer new, on any device.
    pub fn open_card(&self, key: &Key) -> Result<Card, Refused> {
        let mut inner = self.inner();
        let card = inner.card(key)?;
        if card.is_new() {
            let card = card.seq;
            self.commit(&mut inner, Actor::You, Kind::CardOpened { card }, self.now())?;
        }
        Ok(inner.card(key)?.clone())
    }

    /// You answered card `key`: held for a while, then it closes unless you take it back.
    pub fn answer(&self, key: &Key, answer: Answer) -> Result<Card, Refused> {
        let mut inner = self.inner();
        let card = inner.card(key)?;
        if !matches!(card.state, CardState::Up { .. }) {
            return Err(Refused::NotUp(key.clone()));
        }
        if let Answer::Chose { option } = &answer
            && !card.content.options.iter().any(|o| &o.id == option)
        {
            return Err(Refused::NoSuchOption { key: key.clone(), option: option.clone() });
        }
        let card = card.seq;
        let now = self.now();
        let hold = self.hold_ms.unwrap_or_else(|| i64::from(inner.model.settings.hold.answers) * 1_000);
        let kind = Kind::CardAnswered { card, answer, until: now + hold };
        self.commit(&mut inner, Actor::You, kind, now)?;
        Ok(inner.card(key)?.clone())
    }

    /// You took back your answer to card `key` before it counted: it's up again.
    pub fn undo(&self, key: &Key) -> Result<Card, Refused> {
        let mut inner = self.inner();
        let card = inner.card(key)?;
        if !matches!(card.state, CardState::Held { .. }) {
            return Err(Refused::NotHeld(key.clone()));
        }
        let card = card.seq;
        self.commit(&mut inner, Actor::You, Kind::CardUnheld { card }, self.now())?;
        Ok(inner.card(key)?.clone())
    }

    /// You snoozed card `key` until `until` (none: until you bring it back): out of sight till
    /// then. A snoozed card can be snoozed again, to another time.
    pub fn snooze(&self, key: &Key, until: Option<i64>) -> Result<Card, Refused> {
        let mut inner = self.inner();
        let card = inner.card(key)?;
        if !matches!(card.state, CardState::Up { .. } | CardState::Later { .. }) {
            return Err(Refused::NotUp(key.clone()));
        }
        let card = card.seq;
        let now = self.now();
        if until.is_some_and(|u| u <= now) {
            return Err(Refused::Past);
        }
        self.commit(&mut inner, Actor::You, Kind::CardSnoozed { card, until }, now)?;
        Ok(inner.card(key)?.clone())
    }

    /// An extension set one of its fields on card `key` (any card in the inbox), or cleared it. The
    /// extension must be known, offering that field.
    pub fn set_field(&self, key: &Key, set: SetField) -> Result<Card, Refused> {
        if let Some(problem) = set.value.as_ref().and_then(pico_protocol::FieldValue::problem) {
            return Err(Refused::Invalid(problem));
        }
        let mut inner = self.inner();
        let card = inner.card(key)?.seq;
        let spec = match inner.model.entity(&set.extension).map(|e| &e.body) {
            Some(EntityBody::Extension { fields, .. }) => fields.iter().find(|f| f.id == set.field),
            Some(_) => return Err(Refused::Invalid(format!("{} isn't an extension", set.extension))),
            None => return Err(Refused::Unknown(Key::Entity(set.extension))),
        };
        let Some(spec) = spec else {
            return Err(Refused::Invalid(format!("{} offers no field {:?}", set.extension, set.field)));
        };
        // A bar has a progress; a tag or text has none.
        if let Some(v) = &set.value
            && v.progress.is_some() != (spec.style == FieldStyle::Progress)
        {
            return Err(Refused::Invalid(format!("{} is drawn as {:?}", set.field, spec.style)));
        }
        let kind = Kind::CardField { card, extension: set.extension, field: set.field, value: set.value };
        self.commit(&mut inner, Actor::Pico, kind, self.now())?;
        Ok(inner.card(key)?.clone())
    }

    /// You brought snoozed card `key` back before its time: it's up again.
    pub fn unsnooze(&self, key: &Key) -> Result<Card, Refused> {
        let mut inner = self.inner();
        let card = inner.card(key)?;
        if !matches!(card.state, CardState::Later { .. }) {
            return Err(Refused::NotLater(key.clone()));
        }
        let card = card.seq;
        self.commit(&mut inner, Actor::You, Kind::CardUnsnoozed { card }, self.now())?;
        Ok(inner.card(key)?.clone())
    }

    /// Settle everything whose time has come, each in the order it came: a held answer counts and
    /// its card leaves the inbox; a snoozed card is up again, new; an agent's usage is back. How
    /// many.
    pub fn settle(&self) -> Result<usize> {
        let mut settled = 0;
        loop {
            let mut inner = self.inner();
            let now = self.now();
            let due = inner.model.next_due(now);
            let kind = match &due {
                None => match inner.model.next_back(now) {
                    None => return Ok(settled),
                    Some(agent) => Kind::UsageBack { agent },
                },
                Some(Due::Close(card, answer)) => Kind::CardClosed { card: *card, answer: answer.clone() },
                Some(Due::Wake(card)) => Kind::CardWoke { card: *card },
            };
            let mut events = vec![(Actor::Pico, kind)];
            // An answer to some work's card: what it does comes with the close.
            if let Some(Due::Close(card, answer)) = &due {
                events.extend(inner.follows(*card, answer).into_iter().map(|k| (Actor::You, k)));
            }
            // A threat closing: whoever said what it came from is reported, each once, by you (it
            // was your answer), with the close or not at all.
            if let Some(Due::Close(card, Answer::Threat)) = due {
                let people: BTreeSet<_> = inner
                    .model
                    .card(&Key::Card(card))
                    .into_iter()
                    .flat_map(|c| c.sources.iter().filter_map(|m| m.heard.person.clone()))
                    .collect();
                events.extend(people.into_iter().map(|person| (Actor::You, Kind::Reported { person, card })));
            }
            self.commit_all(&mut inner, events, now)?;
            settled += 1;
        }
    }

    /// The whole of a long text, kept as `hash` (none: no such text). Read from its file, outside
    /// the hub's lock.
    pub fn text(&self, hash: &TextHash) -> Result<Option<String>> {
        self.texts.get(hash)
    }

    /// When the next time comes for something by itself, from now on.
    pub fn due(&self) -> watch::Receiver<Option<i64>> {
        self.due.subscribe()
    }

    /// The last event in the log.
    pub fn cursor(&self) -> u64 {
        self.inner().model.cursor()
    }

    /// Everything clients show, now.
    pub fn view(&self) -> View {
        self.inner().model.view()
    }

    /// What changed after `cursor`: each item touched since, as it is now, in the order of its
    /// last change. Applied to the view as of `cursor`, they give the view now. Built from what the
    /// model keeps of each item's last change, not by reading the log, so catching up from far
    /// back doesn't hold up writes.
    pub fn since(&self, cursor: u64) -> Result<Vec<Patch>> {
        Ok(self.inner().model.since(cursor))
    }

    /// Every change from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<Patch> {
        self.changes.subscribe()
    }

    /// The view built again from the whole log, as a new hub would: it must equal [`Hub::view`].
    pub fn rebuilt(&self) -> Result<View> {
        Ok(Model::from_events(&self.inner().log.after(0)?).view())
    }
}

/// `bytes` in the largest unit it's a whole number of (`1 GiB`, `100 bytes`).
fn size(bytes: u64) -> String {
    let unit = [(30, "GiB"), (20, "MiB"), (10, "KiB")]
        .into_iter()
        .find(|(shift, _)| bytes >= 1 << shift && bytes.is_multiple_of(1 << shift));
    match unit {
        Some((shift, name)) => format!("{} {name}", bytes >> shift),
        None => format!("{bytes} bytes"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_size_is_said_in_the_unit_it_fits() {
        assert_eq!(super::size(1 << 30), "1 GiB");
        assert_eq!(super::size(5 << 20), "5 MiB");
        assert_eq!(super::size(100), "100 bytes");
        assert_eq!(super::size(1536), "1536 bytes");
    }
}
