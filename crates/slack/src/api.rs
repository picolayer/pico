//! The Slack Web API calls we make: all with the user token, except `apps.connections.open`
//! (app token). Names of users, bots and channels are cached for the life of the client.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use reqwest::{StatusCode, header};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::rules::{self, Event};
use crate::{Error, Me, Tokens, clean};

const DEFAULT_BASE: &str = "https://slack.com/api";
/// A 429 asking us to wait at most this long is waited out and retried once; longer is an error.
const MAX_RETRY_WAIT: Duration = Duration::from_secs(10);
/// How many earlier messages a [`crate::Message`] carries.
const EARLIER: usize = 5;
/// Outside a thread, how far back (seconds) a message before it still counts as part of it.
const RECENT: u64 = 30 * 60;

/// A Slack Web API client for one installed app (its user and app tokens). Cheap to clone; clones
/// share the name caches.
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    tokens: Arc<Tokens>,
    base: String,
    cache: Arc<Mutex<Cache>>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client").field("base", &self.base).field("tokens", &self.tokens).finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Cache {
    me: Option<Me>,
    users: HashMap<String, String>,
    bots: HashMap<String, String>,
    channels: HashMap<String, Channel>,
    /// Group DMs' members, by conversation id.
    members: HashMap<String, Vec<String>>,
    /// User groups' handles by id, once [`Client::groups`] has been asked.
    groups: Option<HashMap<String, String>>,
}

/// What conversations.info tells us about a conversation.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Channel {
    /// Channel name without `#` (none for DMs).
    pub name: Option<String>,
    pub is_im: bool,
    pub is_mpim: bool,
}

#[derive(Clone, Copy)]
enum Token {
    User,
    App,
}

enum Req<'a> {
    /// POST with no arguments.
    Post,
    /// GET with query arguments (the read methods are documented as GET).
    Get(&'a [(&'a str, &'a str)]),
    /// POST with a JSON body.
    Json(Value),
}

impl Client {
    pub fn new(tokens: Tokens) -> Client {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(30)).build().unwrap_or_default();
        Client { http, tokens: Arc::new(tokens), base: DEFAULT_BASE.to_string(), cache: Arc::default() }
    }

    /// For tests: Web API base (default "https://slack.com/api").
    pub fn with_base_url(mut self, url: impl Into<String>) -> Client {
        self.base = url.into().trim_end_matches('/').to_string();
        self
    }

    /// Who the user token belongs to (auth.test). Also checks the user token works.
    pub async fn me(&self) -> Result<Me, Error> {
        #[derive(Deserialize)]
        struct AuthTest {
            user_id: String,
            #[serde(default)]
            user: Option<String>,
            #[serde(default)]
            team: Option<String>,
            #[serde(default)]
            team_id: Option<String>,
            #[serde(default)]
            url: Option<String>,
        }
        let a: AuthTest = self.call("auth.test", Token::User, Req::Post).await?;
        let me = Me {
            user_id: a.user_id,
            user_name: a.user.unwrap_or_default(),
            team: a.team.unwrap_or_default(),
            team_id: a.team_id.unwrap_or_default(),
            url: a.url.unwrap_or_default(),
        };
        self.cache().me = Some(me.clone());
        Ok(me)
    }

    /// React to message `ts` in `channel` as the user, with emoji `name` (`white_check_mark`, no
    /// colons; needs `reactions:write`). Reacting again with the same one is fine.
    pub async fn react(&self, channel: &str, ts: &str, name: &str) -> Result<(), Error> {
        #[derive(Deserialize)]
        struct Reacted {}
        let name = name.trim().trim_matches(':');
        let body = json!({ "channel": channel, "timestamp": ts, "name": name });
        match self.call::<Reacted>("reactions.add", Token::User, Req::Json(body)).await {
            Err(e) if e.code() == Some("already_reacted") => Ok(()),
            other => other.map(drop),
        }
    }

    /// Post as the user (user token); returns the new message's ts.
    pub async fn post(&self, channel: &str, thread_ts: Option<&str>, text: &str) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Posted {
            ts: String,
        }
        let mut body = json!({ "channel": channel, "text": text });
        if let Some(thread_ts) = thread_ts {
            body["thread_ts"] = json!(thread_ts);
        }
        let posted: Posted = self.call("chat.postMessage", Token::User, Req::Json(body)).await?;
        Ok(posted.ts)
    }

    /// Open `view` (a modal) for the person who just clicked: `trigger_id` comes with their click,
    /// and lasts seconds.
    pub async fn open_view(&self, trigger_id: &str, view: &Value) -> Result<(), Error> {
        let _: Value =
            self.call("views.open", Token::User, Req::Json(json!({ "trigger_id": trigger_id, "view": view }))).await?;
        Ok(())
    }

    /// Answer a click or a slash command with a message only its person sees, at the
    /// `response_url` Slack gave with it (only ever Slack's own hooks address).
    pub async fn respond(&self, response_url: &str, text: &str) -> Result<(), Error> {
        if !response_url.starts_with("https://hooks.slack.com/") {
            return Err(Error::Slack("not_a_response_url".into()));
        }
        self.http
            .post(response_url)
            .json(&json!({ "response_type": "ephemeral", "replace_original": false, "text": text }))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    /// What a Slack link points at, read: a message with its thread, or a conversation's latest
    /// messages (up to `limit`), oldest first, names and markup cleaned.
    pub async fn read(&self, link: &str, limit: usize) -> Result<Read, Error> {
        let to = Link::parse(link).ok_or_else(|| Error::Slack("not_a_slack_link".into()))?;
        #[derive(Deserialize)]
        struct Page {
            #[serde(default)]
            messages: Vec<Event>,
        }
        let limit_s = limit.clamp(1, 200).to_string();
        let messages = match to.thread_ts.as_deref().or(to.ts.as_deref()) {
            Some(root) => {
                let query = [("channel", to.channel.as_str()), ("ts", root), ("limit", limit_s.as_str())];
                let page: Page = self.call("conversations.replies", Token::User, Req::Get(&query)).await?;
                page.messages
            }
            None => {
                let query = [("channel", to.channel.as_str()), ("limit", limit_s.as_str())];
                let mut page: Page = self.call("conversations.history", Token::User, Req::Get(&query)).await?;
                page.messages.reverse(); // newest first from Slack
                page.messages
            }
        };
        let mut lines = Vec::new();
        for m in messages.iter().filter(|m| {
            m.subtype.as_deref().is_none_or(|s| s == "thread_broadcast" || s == "file_share" || s == "bot_message")
        }) {
            let (from, from_id) = self.sender(m).await;
            lines.push(Line { from, from_id, text: self.clean(m.text()).await, ts: m.ts.clone() });
        }
        let channel = Event { channel: to.channel.clone(), ..Event::default() };
        Ok(Read {
            place: self.place(&channel).await,
            channel: to.channel,
            thread_ts: to.thread_ts.or(to.ts),
            messages: lines,
        })
    }

    /// What you wrote lately (newest first, mentions as names), for learning how you write:
    /// from Slack search when the app may search (`search:read`), else from the DMs and group
    /// DMs you're in.
    pub async fn my_messages(&self, limit: usize) -> Result<Vec<String>, Error> {
        let me = self.me().await?;
        match self.searched_mine(&me.user_id, limit).await {
            Ok(found) if !found.is_empty() => return Ok(found),
            Ok(_) => {}
            Err(Error::Slack(code)) if code == "missing_scope" || code == "not_allowed_token_type" => {}
            Err(e) => return Err(e),
        }
        self.mine_in_dms(&me.user_id, limit).await
    }

    /// Messages matching `query` (Slack's search: words, `from:@anna`, `in:#on-call`, `after:2026-12-01`),
    /// newest first, each with where it was said and its link. Needs the app's `search:read`.
    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<Found>, Error> {
        #[derive(Deserialize)]
        struct Result_ {
            messages: Matches,
        }
        #[derive(Deserialize)]
        struct Matches {
            #[serde(default)]
            matches: Vec<Match>,
        }
        #[derive(Deserialize)]
        struct Match {
            #[serde(default)]
            user: Option<String>,
            #[serde(default)]
            username: Option<String>,
            #[serde(default)]
            text: String,
            ts: String,
            #[serde(default)]
            permalink: Option<String>,
            #[serde(default)]
            channel: Option<Channel>,
        }
        #[derive(Deserialize)]
        struct Channel {
            #[serde(default)]
            name: Option<String>,
            #[serde(default)]
            is_im: bool,
            #[serde(default)]
            is_mpim: bool,
        }
        let count = limit.clamp(1, 50).to_string();
        let params = [("query", query), ("count", count.as_str()), ("sort", "timestamp"), ("sort_dir", "desc")];
        let found: Result_ = self.call("search.messages", Token::User, Req::Get(&params)).await?;
        let mut out = vec![];
        for m in found.messages.matches {
            let from = match m.user.as_deref() {
                Some(id) => match self.user_name(id).await {
                    Ok(name) => name,
                    Err(_) => m.username.clone().unwrap_or_else(|| id.to_string()),
                },
                None => m.username.clone().unwrap_or_default(),
            };
            let place = match &m.channel {
                Some(c) if c.is_im => "DM".to_string(),
                Some(c) if c.is_mpim => "group DM".to_string(),
                Some(c) => c.name.as_deref().map_or_else(String::new, |n| format!("#{n}")),
                None => String::new(),
            };
            out.push(Found { from, place, text: self.clean(&m.text).await, ts: m.ts, url: m.permalink });
        }
        Ok(out)
    }

    async fn searched_mine(&self, me: &str, limit: usize) -> Result<Vec<String>, Error> {
        #[derive(Deserialize)]
        struct Found {
            messages: Matches,
        }
        #[derive(Deserialize)]
        struct Matches {
            #[serde(default)]
            matches: Vec<Event>,
        }
        let query = format!("from:<@{me}>");
        let count = limit.clamp(1, 100).to_string();
        let params =
            [("query", query.as_str()), ("count", count.as_str()), ("sort", "timestamp"), ("sort_dir", "desc")];
        let found: Found = self.call("search.messages", Token::User, Req::Get(&params)).await?;
        let mut out = vec![];
        for m in found.messages.matches.iter().filter(|m| !m.text().trim().is_empty()) {
            out.push(self.clean(m.text()).await);
        }
        Ok(out)
    }

    async fn mine_in_dms(&self, me: &str, limit: usize) -> Result<Vec<String>, Error> {
        #[derive(Deserialize)]
        struct Convos {
            #[serde(default)]
            channels: Vec<Convo>,
        }
        #[derive(Deserialize)]
        struct Convo {
            id: String,
        }
        #[derive(Deserialize)]
        struct Page {
            #[serde(default)]
            messages: Vec<Event>,
        }
        let params = [("types", "im,mpim"), ("exclude_archived", "true"), ("limit", "40")];
        let convos: Convos = self.call("users.conversations", Token::User, Req::Get(&params)).await?;
        let mut out = vec![];
        for c in convos.channels.iter().take(20) {
            let query = [("channel", c.id.as_str()), ("limit", "100")];
            let Ok(page) = self.call::<Page>("conversations.history", Token::User, Req::Get(&query)).await else {
                continue;
            };
            for m in page.messages.iter().filter(|m| m.user.as_deref() == Some(me) && m.subtype.is_none()) {
                if !m.text().trim().is_empty() {
                    out.push(self.clean(m.text()).await);
                }
            }
            if out.len() >= limit {
                break;
            }
        }
        out.truncate(limit);
        Ok(out)
    }

    /// People in the workspace whose name, display name or handle contains `query` (any case),
    /// best match first. Deactivated accounts and bots aren't people.
    pub async fn people(&self, query: &str) -> Result<Vec<Person>, Error> {
        #[derive(Deserialize)]
        struct Page {
            #[serde(default)]
            members: Vec<Member>,
            #[serde(default)]
            response_metadata: Option<Meta>,
        }
        #[derive(Deserialize)]
        struct Meta {
            #[serde(default)]
            next_cursor: String,
        }
        #[derive(Deserialize)]
        struct Member {
            id: String,
            #[serde(default)]
            name: String,
            #[serde(default)]
            deleted: bool,
            #[serde(default)]
            is_bot: bool,
            #[serde(default)]
            real_name: Option<String>,
            #[serde(default)]
            profile: Option<MemberProfile>,
        }
        #[derive(Deserialize)]
        struct MemberProfile {
            #[serde(default)]
            display_name: Option<String>,
            #[serde(default)]
            real_name: Option<String>,
            #[serde(default)]
            title: Option<String>,
            #[serde(default)]
            image_72: Option<String>,
        }
        let want = norm(query);
        let mut found: Vec<(usize, Person)> = Vec::new();
        let mut cursor = String::new();
        for _ in 0..20 {
            let query = [("limit", "500"), ("cursor", cursor.as_str())];
            let page: Page = self.call("users.list", Token::User, Req::Get(&query)).await?;
            for m in page.members.into_iter().filter(|m| !m.deleted && !m.is_bot && m.id != "USLACKBOT") {
                let p = m.profile.as_ref();
                let real = p.and_then(|p| p.real_name.clone()).or(m.real_name.clone()).unwrap_or_default();
                let display = p.and_then(|p| p.display_name.clone()).unwrap_or_default();
                let names = [norm(&real), norm(&display), norm(&m.name)];
                // Exact name first, then a name that starts with it, then one that contains it.
                let rank = if names.contains(&want) {
                    0
                } else if names.iter().any(|n| n.starts_with(&want) || n.split(' ').any(|w| w.starts_with(&want))) {
                    1
                } else if names.iter().any(|n| n.contains(&want)) {
                    2
                } else {
                    continue;
                };
                let name = if real.trim().is_empty() { display } else { real };
                found.push((
                    rank,
                    Person {
                        id: m.id,
                        name: if name.trim().is_empty() { m.name.clone() } else { name },
                        handle: m.name,
                        title: p.and_then(|p| p.title.clone()).filter(|t| !t.trim().is_empty()),
                        avatar: p.and_then(|p| p.image_72.clone()),
                        display: p
                            .and_then(|p| p.display_name.clone())
                            .map(|d| d.trim().to_string())
                            .filter(|d| !d.is_empty()),
                    },
                ));
            }
            cursor = page.response_metadata.map(|m| m.next_cursor).unwrap_or_default();
            if cursor.is_empty() {
                break;
            }
        }
        found.sort_by_key(|(rank, p)| (*rank, p.name.to_lowercase()));
        Ok(found.into_iter().map(|(_, p)| p).collect())
    }

    /// The workspace's channels: the public ones and the private ones you're in (not archived),
    /// yours first, then by name (needs `channels:read`, `groups:read`).
    pub async fn channels(&self) -> Result<Vec<WorkspaceChannel>, Error> {
        #[derive(Deserialize)]
        struct Page {
            #[serde(default)]
            channels: Vec<Conv>,
            #[serde(default)]
            response_metadata: Option<Meta>,
        }
        #[derive(Deserialize)]
        struct Meta {
            #[serde(default)]
            next_cursor: String,
        }
        #[derive(Deserialize)]
        struct Conv {
            id: String,
            #[serde(default)]
            name: String,
            #[serde(default)]
            is_private: bool,
            #[serde(default)]
            is_member: bool,
            #[serde(default)]
            num_members: Option<u32>,
            #[serde(default)]
            purpose: Option<Text>,
            #[serde(default)]
            topic: Option<Text>,
        }
        #[derive(Deserialize)]
        struct Text {
            #[serde(default)]
            value: String,
        }
        let mut out = Vec::new();
        let mut cursor = String::new();
        for _ in 0..20 {
            let query = [
                ("types", "public_channel,private_channel"),
                ("exclude_archived", "true"),
                ("limit", "1000"),
                ("cursor", cursor.as_str()),
            ];
            let page: Page = self.call("conversations.list", Token::User, Req::Get(&query)).await?;
            for c in page.channels.into_iter().filter(|c| !c.name.is_empty()) {
                let about = [c.purpose, c.topic]
                    .into_iter()
                    .flatten()
                    .map(|t| t.value.trim().to_string())
                    .find(|t| !t.is_empty());
                out.push(WorkspaceChannel {
                    id: c.id,
                    name: c.name,
                    private: c.is_private,
                    member: c.is_member,
                    members: c.num_members,
                    about,
                });
            }
            cursor = page.response_metadata.map(|m| m.next_cursor).unwrap_or_default();
            if cursor.is_empty() {
                break;
            }
        }
        out.sort_by(|a, b| b.member.cmp(&a.member).then_with(|| a.name.cmp(&b.name)));
        Ok(out)
    }

    /// The workspace's user groups (`@infrastructure-team`), not disabled: yours first, then by
    /// handle (`usergroups.list`, needs `usergroups:read`).
    pub async fn groups(&self) -> Result<Vec<Group>, Error> {
        #[derive(Deserialize)]
        struct List {
            #[serde(default)]
            usergroups: Vec<UserGroup>,
        }
        #[derive(Deserialize)]
        struct UserGroup {
            id: String,
            #[serde(default)]
            handle: String,
            #[serde(default)]
            name: String,
            #[serde(default)]
            date_delete: i64,
            #[serde(default)]
            users: Vec<String>,
        }
        let me = self.me_cached().await?;
        let query = [("include_users", "true")];
        let list: List = self.call("usergroups.list", Token::User, Req::Get(&query)).await?;
        let mut out: Vec<Group> = list
            .usergroups
            .into_iter()
            .filter(|g| g.date_delete == 0 && !g.handle.is_empty())
            .map(|g| Group { mine: g.users.contains(&me.user_id), id: g.id, handle: g.handle, name: g.name })
            .collect();
        out.sort_by(|a, b| b.mine.cmp(&a.mine).then_with(|| a.handle.cmp(&b.handle)));
        self.cache().groups = Some(out.iter().map(|g| (g.id.clone(), g.handle.clone())).collect());
        Ok(out)
    }

    /// The direct message conversation with `users` (one for a DM, several for a group DM),
    /// opened if it isn't yet (needs `im:write` / `mpim:write`).
    pub async fn open_dm(&self, users: &[&str]) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Opened {
            channel: Ch,
        }
        #[derive(Deserialize)]
        struct Ch {
            id: String,
        }
        let opened: Opened =
            self.call("conversations.open", Token::User, Req::Json(json!({ "users": users.join(",") }))).await?;
        Ok(opened.channel.id)
    }

    /// [`Client::me`], from the cache when we've asked before.
    pub(crate) async fn me_cached(&self) -> Result<Me, Error> {
        let cached = self.cache().me.clone();
        match cached {
            Some(me) => Ok(me),
            None => self.me().await,
        }
    }

    /// A fresh Socket Mode URL (apps.connections.open, app token). Used as given.
    pub(crate) async fn socket_url(&self) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Opened {
            url: String,
        }
        let opened: Opened = self.call("apps.connections.open", Token::App, Req::Post).await?;
        Ok(opened.url)
    }

    /// A user's display name (users.info): display_name, else real_name, else name.
    pub(crate) async fn user_name(&self, id: &str) -> Result<String, Error> {
        if let Some(name) = self.cache().users.get(id) {
            return Ok(name.clone());
        }
        #[derive(Deserialize)]
        struct Info {
            user: User,
        }
        #[derive(Deserialize)]
        struct User {
            #[serde(default)]
            name: Option<String>,
            #[serde(default)]
            real_name: Option<String>,
            #[serde(default)]
            profile: Option<Profile>,
        }
        #[derive(Deserialize)]
        struct Profile {
            #[serde(default)]
            display_name: Option<String>,
            #[serde(default)]
            real_name: Option<String>,
        }
        let info: Info = self.call("users.info", Token::User, Req::Get(&[("user", id)])).await?;
        let profile = info.user.profile.as_ref();
        let name = [
            profile.and_then(|p| p.display_name.as_deref()),
            profile.and_then(|p| p.real_name.as_deref()),
            info.user.real_name.as_deref(),
            info.user.name.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|n| !n.is_empty())
        .unwrap_or(id)
        .to_string();
        self.cache().users.insert(id.to_string(), name.clone());
        Ok(name)
    }

    /// A bot's name (bots.info, needs `users:read`).
    pub(crate) async fn bot_name(&self, id: &str) -> Result<String, Error> {
        if let Some(name) = self.cache().bots.get(id) {
            return Ok(name.clone());
        }
        #[derive(Deserialize)]
        struct Info {
            bot: Bot,
        }
        #[derive(Deserialize)]
        struct Bot {
            name: String,
        }
        let info: Info = self.call("bots.info", Token::User, Req::Get(&[("bot", id)])).await?;
        self.cache().bots.insert(id.to_string(), info.bot.name.clone());
        Ok(info.bot.name)
    }

    /// A conversation's name and kind (conversations.info).
    pub(crate) async fn channel(&self, id: &str) -> Result<Channel, Error> {
        if let Some(channel) = self.cache().channels.get(id) {
            return Ok(channel.clone());
        }
        #[derive(Deserialize)]
        struct Info {
            channel: Raw,
        }
        #[derive(Deserialize)]
        struct Raw {
            #[serde(default)]
            name: Option<String>,
            #[serde(default)]
            is_im: bool,
            #[serde(default)]
            is_mpim: bool,
        }
        let info: Info = self.call("conversations.info", Token::User, Req::Get(&[("channel", id)])).await?;
        let channel = Channel {
            name: info.channel.name.filter(|n| !n.is_empty()),
            is_im: info.channel.is_im,
            is_mpim: info.channel.is_mpim,
        };
        self.cache().channels.insert(id.to_string(), channel.clone());
        Ok(channel)
    }

    /// Who's in a conversation, by user id (conversations.members; a group DM has a few).
    pub(crate) async fn members(&self, id: &str) -> Result<Vec<String>, Error> {
        if let Some(members) = self.cache().members.get(id) {
            return Ok(members.clone());
        }
        #[derive(Deserialize)]
        struct Members {
            #[serde(default)]
            members: Vec<String>,
        }
        let got: Members =
            self.call("conversations.members", Token::User, Req::Get(&[("channel", id), ("limit", "50")])).await?;
        self.cache().members.insert(id.to_string(), got.members.clone());
        Ok(got.members)
    }

    /// Who else is in a message, by name: a group DM's members and the people it mentions,
    /// without `me` and the sender. What Slack won't say is left out.
    pub(crate) async fn involved(&self, ev: &Event, me: &str, from_id: &str) -> Vec<String> {
        let mut ids = clean::refs(ev.text()).users;
        if self.place(ev).await == "group DM" {
            match self.members(&ev.channel).await {
                Ok(members) => ids.extend(members),
                Err(e) => tracing::debug!(error = %e, "slack: couldn't list the group DM's members"),
            }
        }
        let mut names: Vec<String> = vec![];
        for id in ids.iter().filter(|id| id.as_str() != me && id.as_str() != from_id) {
            if let Ok(name) = self.user_name(id).await
                && !names.contains(&name)
            {
                names.push(name);
            }
        }
        names
    }

    /// A message's permalink (chat.getPermalink).
    pub(crate) async fn permalink(&self, channel: &str, ts: &str) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Link {
            permalink: String,
        }
        let link: Link =
            self.call("chat.getPermalink", Token::User, Req::Get(&[("channel", channel), ("message_ts", ts)])).await?;
        Ok(link.permalink)
    }

    /// The messages of a thread up to (not including) `before` (conversations.replies), oldest
    /// first: one page of up to 200, which covers all but very long threads.
    async fn replies(&self, channel: &str, thread_ts: &str, before: &str) -> Result<Vec<Event>, Error> {
        #[derive(Deserialize)]
        struct Replies {
            #[serde(default)]
            messages: Vec<Event>,
        }
        let query =
            [("channel", channel), ("ts", thread_ts), ("latest", before), ("inclusive", "false"), ("limit", "200")];
        let replies: Replies = self.call("conversations.replies", Token::User, Req::Get(&query)).await?;
        Ok(replies.messages)
    }

    /// The conversation's messages before `before` (newest first, as Slack gives them).
    async fn history(&self, channel: &str, before: &str) -> Result<Vec<Event>, Error> {
        #[derive(Deserialize)]
        struct History {
            #[serde(default)]
            messages: Vec<Event>,
        }
        let limit = EARLIER.to_string();
        let query = [("channel", channel), ("latest", before), ("inclusive", "false"), ("limit", limit.as_str())];
        let history: History = self.call("conversations.history", Token::User, Req::Get(&query)).await?;
        Ok(history.messages.into_iter().map(|m| Event { channel: channel.to_string(), ..m }).collect())
    }

    /// Up to 5 earlier messages, oldest first, as "Name: text" (a file shared shown as `[image:
    /// name]`), and the files shared with them: of the thread `ev` replies in, or, when it isn't a
    /// reply, of the conversation in the half hour before it ("^" points at the one above).
    pub(crate) async fn earlier(&self, ev: &Event) -> Result<(Vec<String>, Vec<crate::File>), Error> {
        let messages = match ev.reply_to() {
            Some(parent) => rules::last_before(self.replies(&ev.channel, parent, &ev.ts).await?, &ev.ts, EARLIER),
            None => rules::recent_before(self.history(&ev.channel, &ev.ts).await?, &ev.ts, EARLIER, RECENT),
        };
        let mut lines = Vec::new();
        let mut files = Vec::new();
        for m in messages {
            let (name, _) = self.sender(&m).await;
            let shared = crate::socket::files_of(&m, &name);
            let mut text = self.clean(m.text()).await;
            for f in &shared {
                let kind = if f.mimetype.starts_with("image/") { "image" } else { "file" };
                text = format!("{text} [{kind}: {}]", f.name).trim().to_string();
            }
            lines.push(format!("{name}: {text}"));
            files.extend(shared);
        }
        Ok((lines, files))
    }

    /// A file shared in Slack (its private link), with the user token: at most `max` bytes. Err
    /// when Slack won't give it (no `files:read`: it answers with its sign-in page instead).
    pub async fn download(&self, url: &str, max: u64) -> Result<Vec<u8>, Error> {
        let r = self.http.get(url).bearer_auth(&self.tokens.user).send().await?.error_for_status()?;
        let html = r
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|t| t.starts_with("text/html"));
        if html {
            return Err(Error::Slack("missing_scope".into()));
        }
        if r.content_length().is_some_and(|n| n > max) {
            return Err(Error::Slack("file_too_large".into()));
        }
        let bytes = r.bytes().await?;
        if bytes.len() as u64 > max {
            return Err(Error::Slack("file_too_large".into()));
        }
        Ok(bytes.to_vec())
    }

    /// Who sent `ev`: (name, id). A user's display name, or a bot's name and bot id.
    pub(crate) async fn sender(&self, ev: &Event) -> (String, String) {
        let non_empty = |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
        if ev.is_bot() {
            let id = ev.bot_id.clone().or_else(|| ev.user.clone()).unwrap_or_default();
            if let Some(name) = non_empty(&ev.bot_profile.as_ref().and_then(|p| p.name.clone())) {
                return (name, id);
            }
            if let Some(name) = non_empty(&ev.username) {
                return (name, id);
            }
            if let Some(bot) = &ev.bot_id
                && let Ok(name) = self.bot_name(bot).await
            {
                return (name, id);
            }
            if let Some(user) = &ev.user
                && let Ok(name) = self.user_name(user).await
            {
                return (name, id);
            }
            let name = if id.is_empty() { "a bot".to_string() } else { id.clone() };
            return (name, id);
        }
        match &ev.user {
            Some(user) => {
                let name = self.user_name(user).await.unwrap_or_else(|e| {
                    tracing::debug!(user, error = %e, "slack users.info failed");
                    user.clone()
                });
                (name, user.clone())
            }
            None => ("someone".to_string(), String::new()),
        }
    }

    /// "#name" for channels, "DM" for DMs, "group DM" for group DMs.
    pub(crate) async fn place(&self, ev: &Event) -> String {
        match ev.channel_type.as_deref() {
            Some("im") => return "DM".to_string(),
            Some("mpim") => return "group DM".to_string(),
            _ => {}
        }
        match self.channel(&ev.channel).await {
            Ok(c) if c.is_im => "DM".to_string(),
            Ok(c) if c.is_mpim => "group DM".to_string(),
            Ok(Channel { name: Some(name), .. }) => format!("#{name}"),
            _ if ev.is_dm() => "DM".to_string(),
            _ => format!("#{}", ev.channel),
        }
    }

    /// Slack markup in `text` to plain text, looking up the names it refers to.
    pub(crate) async fn clean(&self, text: &str) -> String {
        let refs = clean::refs(text);
        let mut users = HashMap::new();
        for id in refs.users {
            if let Ok(name) = self.user_name(&id).await {
                users.insert(id, name);
            }
        }
        let mut channels = HashMap::new();
        for id in refs.channels {
            if let Ok(Channel { name: Some(name), .. }) = self.channel(&id).await {
                channels.insert(id, name);
            }
        }
        // User groups: asked of Slack once (it needs `usergroups:read`; without it they stay ids).
        let mut groups = HashMap::new();
        if !refs.groups.is_empty() {
            let known = self.cache().groups.clone();
            let known = match known {
                Some(known) => known,
                None => {
                    if let Err(e) = self.groups().await {
                        tracing::debug!(error = %e, "slack: couldn't list user groups");
                        self.cache().groups = Some(HashMap::new());
                    }
                    self.cache().groups.clone().unwrap_or_default()
                }
            };
            groups = refs.groups.into_iter().filter_map(|id| known.get(&id).map(|h| (id, h.clone()))).collect();
        }
        clean::clean(text, &clean::Names { users, channels, groups })
    }

    fn cache(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Calls a Web API method; `ok: false` becomes [`Error::Slack`] with Slack's code. A 429 with a
    /// short Retry-After is waited out once.
    async fn call<T: DeserializeOwned>(&self, method: &str, token: Token, req: Req<'_>) -> Result<T, Error> {
        let token = match token {
            Token::User => &self.tokens.user,
            Token::App => &self.tokens.app,
        };
        let url = format!("{}/{method}", self.base);
        let mut retried = false;
        loop {
            let request = match &req {
                Req::Post => self.http.post(&url).header(header::CONTENT_TYPE, "application/x-www-form-urlencoded"),
                Req::Get(query) => self.http.get(&url).query(query),
                Req::Json(body) => {
                    self.http.post(&url).header(header::CONTENT_TYPE, "application/json; charset=utf-8").json(body)
                }
            };
            let response = request.bearer_auth(token).send().await?;
            if response.status() == StatusCode::TOO_MANY_REQUESTS {
                let wait = retry_after(&response);
                if !retried && wait <= MAX_RETRY_WAIT {
                    tracing::debug!(method, wait_s = wait.as_secs(), "slack rate limited; waiting");
                    retried = true;
                    tokio::time::sleep(wait).await;
                    continue;
                }
                return Err(Error::RateLimited(wait));
            }
            let body = response.error_for_status()?.bytes().await?;
            let value: Value = serde_json::from_slice(&body)?;
            if value.get("ok").and_then(Value::as_bool) != Some(true) {
                let code = value.get("error").and_then(Value::as_str).unwrap_or("unknown_error");
                return Err(Error::Slack(code.to_string()));
            }
            return Ok(serde_json::from_value(value)?);
        }
    }
}

/// Retry-After in seconds; 1s if missing or unreadable.
fn retry_after(response: &reqwest::Response) -> Duration {
    response
        .headers()
        .get(header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map_or(Duration::from_secs(1), Duration::from_secs)
}

/// Lowercase, words only, single spaces: for matching names.
fn norm(s: &str) -> String {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// A Slack link: `https://<team>.slack.com/archives/<channel>[/p<ts>][?thread_ts=<ts>]`, or a
/// bare conversation id (`C0123`, `D0123`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub channel: String,
    /// The message it points at.
    pub ts: Option<String>,
    /// The thread the message is in, when it's a reply.
    pub thread_ts: Option<String>,
}

impl Link {
    pub fn parse(link: &str) -> Option<Link> {
        let link = link.trim();
        if !link.contains('/') {
            let id = link.trim_start_matches('#');
            let looks_like_id =
                id.len() >= 9 && id.starts_with(['C', 'D', 'G']) && id.chars().all(|c| c.is_ascii_alphanumeric());
            return looks_like_id.then(|| Link { channel: id.to_string(), ts: None, thread_ts: None });
        }
        let (path, query) = link.split_once('?').unwrap_or((link, ""));
        let mut parts = path.split("/archives/").nth(1)?.split('/');
        let channel = parts.next().filter(|c| !c.is_empty())?.to_string();
        // `p1764666000000100` is ts `1764666000.000100`.
        let ts = parts
            .next()
            .and_then(|p| p.strip_prefix('p'))
            .filter(|d| d.len() > 6 && d.bytes().all(|b| b.is_ascii_digit()))
            .map(|d| format!("{}.{}", &d[..d.len() - 6], &d[d.len() - 6..]));
        let thread_ts = query.split('&').find_map(|kv| kv.strip_prefix("thread_ts=")).map(str::to_string);
        Some(Link { channel, ts, thread_ts })
    }
}

/// A conversation or thread, read.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Read {
    /// "#name", "DM" or "group DM".
    pub place: String,
    pub channel: String,
    /// The thread, when the link pointed into one.
    pub thread_ts: Option<String>,
    pub messages: Vec<Line>,
}

/// A message Slack's search found.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Found {
    pub from: String,
    /// "#on-call", "DM" or "group DM".
    pub place: String,
    pub text: String,
    pub ts: String,
    /// Its link, for `read` (the thread around it) and for the user.
    pub url: Option<String>,
}

/// One message, cleaned.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Line {
    pub from: String,
    pub from_id: String,
    pub text: String,
    pub ts: String,
}

/// Someone in the workspace.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Person {
    pub id: String,
    /// Their real name (else display name).
    pub name: String,
    /// Their Slack handle.
    pub handle: String,
    pub title: Option<String>,
    pub avatar: Option<String>,
    /// What they go by in Slack, when it isn't their name ("Nadir" for Mohamed Nadir Rhazi).
    pub display: Option<String>,
}

/// A user group in the workspace: the people `@infrastructure-team` notifies.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Group {
    /// `S0123…`: how messages mention it (`<!subteam^S0123…>`).
    pub id: String,
    /// Without the `@`.
    pub handle: String,
    #[serde(default)]
    pub name: String,
    /// You're in it.
    #[serde(default)]
    pub mine: bool,
}

/// A channel in the workspace.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct WorkspaceChannel {
    pub id: String,
    /// Without the `#`.
    pub name: String,
    pub private: bool,
    /// You're in it.
    pub member: bool,
    pub members: Option<u32>,
    /// Its purpose, else its topic.
    pub about: Option<String>,
}

#[cfg(test)]
mod link_tests {
    use super::Link;

    #[test]
    fn slack_links_say_where_and_which_message() {
        assert_eq!(
            Link::parse(
                "https://acme.slack.com/archives/C01ABCDEF/p1764666000000100?thread_ts=1764665000.000200&cid=C01"
            ),
            Some(Link {
                channel: "C01ABCDEF".into(),
                ts: Some("1764666000.000100".into()),
                thread_ts: Some("1764665000.000200".into())
            })
        );
        assert_eq!(
            Link::parse("https://acme.slack.com/archives/D07XYZ123").map(|l| (l.channel, l.ts)),
            Some(("D07XYZ123".into(), None))
        );
        assert_eq!(Link::parse("C01ABCDEF2").map(|l| l.channel), Some("C01ABCDEF2".into()));
        assert_eq!(Link::parse("hello"), None);
    }
}

/// `text` with each `@Name` or `@handle` of someone in `people` as a real Slack mention
/// (`<@U123>`), so they're notified: drafts say `@Anass Belfatmi`, Slack needs the id. Longest
/// match wins (`@Ana Lima` over `@Ana`); a first name alone counts only when one person has it.
/// Emails and mentions already made are left alone.
pub fn link_mentions(text: &str, people: &[Person]) -> String {
    let lower = |s: &str| s.to_lowercase();
    let mut needles: Vec<(String, &str)> = vec![];
    for p in people {
        for n in [p.name.as_str(), p.handle.as_str()] {
            if !n.trim().is_empty() {
                needles.push((lower(n.trim()), p.id.as_str()));
            }
        }
    }
    for p in people {
        if let Some(d) = p.display.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
            needles.push((lower(d), p.id.as_str()));
        }
    }
    // Any one word of a name (a first name, a middle name they go by) only one person has.
    let words = |p: &Person| p.name.split_whitespace().map(lower).collect::<Vec<_>>();
    for p in people {
        for w in words(p) {
            if w.chars().count() >= 3 && people.iter().filter(|q| words(q).contains(&w)).count() == 1 {
                needles.push((w, p.id.as_str()));
            }
        }
    }
    // Longest first, so a full name wins over a first name.
    needles.sort_by_key(|(n, _)| std::cmp::Reverse(n.chars().count()));

    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('@') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let word_before = out.chars().last().is_some_and(|c| c.is_alphanumeric() || c == '<' || c == '.');
        let found = if word_before {
            None
        } else {
            needles.iter().find_map(|(needle, id)| {
                let n = needle.chars().count();
                let end = after.char_indices().nth(n).map_or(after.len(), |(i, _)| i);
                let head = &after[..end];
                let next = after[end..].chars().next();
                (head.chars().count() == n && lower(head) == *needle && !next.is_some_and(|c| c.is_alphanumeric()))
                    .then_some((end, *id))
            })
        };
        match found {
            Some((len, id)) => {
                out.push_str("<@");
                out.push_str(id);
                out.push('>');
                rest = &after[len..];
            }
            None => {
                out.push('@');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod mention_tests {
    use super::{Person, link_mentions};

    fn person(id: &str, name: &str, handle: &str) -> Person {
        Person { id: id.into(), name: name.into(), handle: handle.into(), title: None, avatar: None, display: None }
    }

    #[test]
    fn names_and_handles_become_mentions_that_notify() {
        let people = [
            person("U1", "Anass Belfatmi", "anass"),
            person("U2", "Ana Lima", "ana"),
            person("U3", "Hassan Ali", "hassan"),
        ];
        assert_eq!(
            link_mentions("@Anass Belfatmi two questions, cc @ana and @hassan:", &people),
            "<@U1> two questions, cc <@U2> and <@U3>:"
        );
        // A first name that only one person has.
        assert_eq!(link_mentions("@Hassan can you look?", &people), "<@U3> can you look?");
        // The longest name wins; an unknown name, an email and a mention already made stay.
        assert_eq!(
            link_mentions("@Ana Lima, @Bob, me@example.com, <@U9>", &people),
            "<@U2>, @Bob, me@example.com, <@U9>"
        );
        // Part of a longer word isn't them.
        assert_eq!(link_mentions("@anassx", &people), "@anassx");

        // The name they go by: a middle name only they have, or their Slack display name.
        let mut nadir = person("U4", "Mohamed Nadir RHAZI", "mohamed.rhazi890");
        let mut kim = person("U5", "Kim Park", "kpark");
        kim.display = Some("KP".into());
        let people = [nadir.clone(), kim, person("U6", "Mohamed Ali", "mali")];
        assert_eq!(link_mentions("@Nadir done, cc @KP", &people), "<@U4> done, cc <@U5>");
        assert_eq!(link_mentions("@Mohamed hi", &people), "@Mohamed hi", "two Mohameds: not a guess");
        nadir.display = Some("Nadir".into());
        assert_eq!(link_mentions("@nadir", &[nadir]), "<@U4>");
    }
}
