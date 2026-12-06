//! Notifications on linked phones, through Apple's push service (APNs).
//!
//! They go straight from this Mac to Apple and on to the phone, with no server of ours in between,
//! signed with a push key made for pico alone (topic-specific: `com.picolayer.Pico`). The key is
//! kept in pico's folder (`push/`, readable by you alone); `pico push key AuthKey_….p8 --team …`
//! puts it there. Each phone says where its notifications go when it turns them on
//! ([`Links::set_push`](crate::links::Links::set_push)).
//!
//! What goes: P0 and P1 (P2 and P3 only ever show in the brief and on the Mac). While you're at the
//! Mac (input in the last two minutes) only P0 goes to the phone too; `[phone] notify = "always"`
//! in `pico.toml` sends every one.
//!
//! What rings: the priorities each phone chose (Settings → Urgent alerts on the phone; P0 unless
//! changed). Those go time-sensitive (through Focus), or critical where the phone allows it
//! (sound on silent and in Do Not Disturb: Apple's entitlement), and say `ring`, which has the
//! phone ring an alarm (AlarmKit) until it's stopped. Their lock-screen buttons start with "I'm on
//! it", which stops the reminders ([`pico_core::ack`]).

use crate::AppState;
use crate::links::PushTarget;
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair};
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use pico_core::config::PhoneNotify;
use pico_protocol::api::{Alerts, PushEnv};
use pico_protocol::{Notification, Priority};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;

/// The iPhone app's bundle id: what its notifications are addressed to.
pub const TOPIC: &str = "com.picolayer.Pico";
/// Apple takes a provider token for up to an hour, and wants a new one no more often than every
/// 20 minutes.
const TOKEN_FOR: Duration = Duration::from_secs(50 * 60);
/// Input on the Mac this recently: you're at it, and it notifies you itself.
const AT_THE_MAC: Duration = Duration::from_secs(120);
/// How long Apple keeps trying an ordinary one, and one that rings: an alarm hours late is
/// noise (what's still open is brought up again anyway, every `remind_p0_minutes`).
const KEEP_TRYING: u64 = 24 * 3600;
const KEEP_TRYING_RING: u64 = 3600;

/// A push key: Apple's `.p8` file and what names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushKey {
    /// Its id (10 characters, in the file's name: `AuthKey_<id>.p8`).
    pub key_id: String,
    /// The Apple developer team it belongs to.
    pub team_id: String,
    /// The key itself (PKCS#8, PEM), as the `.p8` file has it.
    pub key: String,
}

impl PushKey {
    /// A key from Apple's `.p8` file; checked, so a wrong file says so now and not at the first
    /// notification.
    pub fn new(pem: &str, key_id: &str, team_id: &str) -> Result<PushKey, String> {
        let id_like = |s: &str| s.len() == 10 && s.chars().all(|c| c.is_ascii_alphanumeric());
        if !id_like(key_id) {
            return Err(format!("{key_id:?} isn't a key id (10 letters and digits, as in AuthKey_<id>.p8)"));
        }
        if !id_like(team_id) {
            return Err(format!("{team_id:?} isn't a team id (10 letters and digits)"));
        }
        let key = PushKey { key_id: key_id.into(), team_id: team_id.into(), key: pem.trim().to_string() };
        key.signer()?;
        Ok(key)
    }

    fn signer(&self) -> Result<EcdsaKeyPair, String> {
        let der: String = self.key.lines().filter(|l| !l.starts_with("-----")).map(str::trim).collect();
        let der = STANDARD.decode(der).map_err(|_| "that isn't a .p8 key file".to_string())?;
        EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &der)
            .map_err(|e| format!("that isn't a push key Apple made ({e})"))
    }

    /// A provider token (a JWT signed with ES256) issued at `now` (Unix seconds).
    pub fn token(&self, now: u64) -> Result<String, String> {
        let header = json!({ "alg": "ES256", "kid": self.key_id });
        let claims = json!({ "iss": self.team_id, "iat": now });
        let signing_input =
            format!("{}.{}", URL_SAFE_NO_PAD.encode(header.to_string()), URL_SAFE_NO_PAD.encode(claims.to_string()));
        let sig = self
            .signer()?
            .sign(&SystemRandom::new(), signing_input.as_bytes())
            .map_err(|_| "couldn't sign with the push key".to_string())?;
        Ok(format!("{signing_input}.{}", URL_SAFE_NO_PAD.encode(sig.as_ref())))
    }
}

/// The push keys this Mac has: `<dir>/production.json`, `<dir>/sandbox.json`.
#[derive(Debug, Clone)]
pub struct Keys {
    dir: PathBuf,
}

impl Keys {
    pub fn new(dir: PathBuf) -> Keys {
        Keys { dir }
    }

    fn path(&self, env: PushEnv) -> PathBuf {
        self.dir.join(format!("{}.json", env.as_str()))
    }

    pub fn load(&self, env: PushEnv) -> Option<PushKey> {
        serde_json::from_str(&std::fs::read_to_string(self.path(env)).ok()?).ok()
    }

    pub fn save(&self, env: PushEnv, key: &PushKey) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(key).expect("a push key serializes");
        pico_home::write_private(&self.path(env), &bytes)
    }

    /// The services there's a key for.
    pub fn present(&self) -> Vec<PushEnv> {
        [PushEnv::Production, PushEnv::Sandbox].into_iter().filter(|e| self.load(*e).is_some()).collect()
    }
}

/// How a notification fared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Sent,
    /// The phone's token is no good any more (Apple's reason): stop sending to it.
    Gone(String),
    /// It didn't go, in plain words.
    Failed(String),
}

/// Whether `n` rings on a phone that said `alerts` (none: an app older than ringing).
pub fn rings(n: &Notification, alerts: Option<&Alerts>) -> bool {
    alerts.is_some_and(|a| a.rings(n.priority))
}

/// What the notification says to a phone that said `alerts` about urgent ones. `category` names
/// the actions the lock screen offers (the app defines them): a decision's, a card's, their urgent
/// kinds (which start with "I'm on it"), or none.
pub fn payload(n: &Notification, alerts: Option<&Alerts>) -> Value {
    let ring = rings(n, alerts);
    let critical = ring && alerts.is_some_and(|a| a.critical);
    let kind = match n.about.as_deref().and_then(|a| a.chars().next()) {
        Some('d') => Some("decision"),
        Some('c') => Some("card"),
        _ => None,
    };
    let level = if critical {
        "critical"
    } else if ring || n.priority == Priority::P0 {
        // Urgent ones get through Focus.
        "time-sensitive"
    } else {
        "active"
    };
    // A critical alert sounds even on silent and in Do Not Disturb, at full volume.
    let sound = if critical { json!({ "critical": 1, "name": "default", "volume": 1.0 }) } else { json!("default") };
    let mut aps = json!({
        "alert": { "title": n.title, "body": n.body },
        "sound": sound,
        "interruption-level": level,
        "thread-id": n.about.as_deref().unwrap_or("pico"),
    });
    if let Some(k) = kind {
        aps["category"] = json!(if ring { format!("urgent-{k}") } else { k.to_string() });
    }
    if ring {
        // The phone's notification extension sees it before it shows, and rings the alarm; the
        // app, woken in the background, does it too if the extension couldn't (the same alarm).
        aps["mutable-content"] = json!(1);
        aps["content-available"] = json!(1);
    }
    let mut p = json!({ "aps": aps, "priority": n.priority });
    if ring {
        p["ring"] = json!(true);
    }
    if let Some(about) = &n.about {
        p["about"] = json!(about);
    }
    p
}

/// Talks to Apple's push service.
pub struct Apns {
    keys: Keys,
    http: reqwest::Client,
    /// Provider tokens made, by service: `(key id, token, made)`, reused for [`TOKEN_FOR`].
    tokens: Mutex<HashMap<PushEnv, (String, String, Instant)>>,
    /// Where to send instead of Apple (tests).
    base: Option<String>,
}

impl Apns {
    pub fn new(keys: Keys) -> Apns {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().expect("an HTTP client builds");
        Apns { keys, http, tokens: Mutex::default(), base: None }
    }

    /// Send to `base` instead of Apple (tests).
    pub fn at(keys: Keys, base: &str) -> Apns {
        Apns { base: Some(base.trim_end_matches('/').to_string()), ..Apns::new(keys) }
    }

    pub fn keys(&self) -> &Keys {
        &self.keys
    }

    fn token(&self, env: PushEnv, key: &PushKey) -> Result<String, String> {
        let mut tokens = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((id, token, made)) = tokens.get(&env)
            && *id == key.key_id
            && made.elapsed() < TOKEN_FOR
        {
            return Ok(token.clone());
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let token = key.token(now)?;
        tokens.insert(env, (key.key_id.clone(), token.clone(), Instant::now()));
        Ok(token)
    }

    pub async fn send(&self, to: &PushTarget, n: &Notification) -> Outcome {
        let Some(key) = self.keys.load(to.env) else {
            return Outcome::Failed(format!(
                "this Mac has no {} push key yet: pico push key AuthKey_….p8 --team …{}",
                to.env.as_str(),
                if to.env == PushEnv::Sandbox { " --sandbox" } else { "" }
            ));
        };
        let token = match self.token(to.env, &key) {
            Ok(t) => t,
            Err(e) => return Outcome::Failed(e),
        };
        let base = self.base.clone().unwrap_or_else(|| match to.env {
            PushEnv::Production => "https://api.push.apple.com".into(),
            PushEnv::Sandbox => "https://api.sandbox.push.apple.com".into(),
        });
        let alerts = to.alerts.as_ref();
        let keep = if rings(n, alerts) { KEEP_TRYING_RING } else { KEEP_TRYING };
        let expires = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) + keep;
        let mut req = self
            .http
            .post(format!("{base}/3/device/{}", to.token))
            .bearer_auth(&token)
            .header("apns-topic", TOPIC)
            .header("apns-push-type", "alert")
            .header("apns-priority", "10")
            .header("apns-expiration", expires.to_string())
            .json(&payload(n, alerts));
        // A reminder about the same card replaces the one before it.
        if let Some(about) = &n.about {
            req = req.header("apns-collapse-id", about);
        }
        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => return Outcome::Failed(format!("couldn't reach Apple's push service: {e}")),
        };
        let status = resp.status().as_u16();
        if status == 200 {
            return Outcome::Sent;
        }
        let reason = resp
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| v.get("reason").and_then(Value::as_str).map(String::from))
            .unwrap_or_else(|| format!("HTTP {status}"));
        if status == 403 && reason == "ExpiredProviderToken" {
            self.tokens.lock().unwrap_or_else(PoisonError::into_inner).remove(&to.env);
        }
        match reason.as_str() {
            "Unregistered" | "BadDeviceToken" | "DeviceTokenNotForTopic" => Outcome::Gone(reason),
            _ => Outcome::Failed(said(&reason, to.env)),
        }
    }
}

/// Apple's reason, in plain words.
fn said(reason: &str, env: PushEnv) -> String {
    let env = env.as_str();
    match reason {
        "InvalidProviderToken" | "MissingProviderToken" => {
            format!("Apple didn't take the {env} push key: check its key id and team (pico push key)")
        }
        "BadEnvironmentKeyInToken" => format!("the push key isn't for {env}: make one for {env}, or one for both"),
        "TopicDisallowed" | "BadTopic" => format!("the push key isn't for {TOPIC}"),
        "TooManyProviderTokenUpdates" | "TooManyRequests" => "Apple says too many, too fast; it'll go later".into(),
        "PayloadTooLarge" => "the notification was too long".into(),
        other => format!("Apple's push service said {other}"),
    }
}

/// Hands what the lead notifies to [`run`], which sends it on to the phones.
pub struct PhoneNotifier(pub mpsc::UnboundedSender<Notification>);

impl pico_core::Notifier for PhoneNotifier {
    fn send(&self, n: &Notification) {
        if matches!(n.priority, Priority::P0 | Priority::P1) {
            let _ = self.0.send(n.clone());
        }
    }
}

/// Every notifier: the Mac and the phones.
pub struct Everywhere(pub Vec<Box<dyn pico_core::Notifier>>);

impl pico_core::Notifier for Everywhere {
    fn send(&self, n: &Notification) {
        for to in &self.0 {
            to.send(n);
        }
    }
}

/// Seconds since the last keyboard or mouse input on this Mac; `None` where it can't tell.
async fn idle() -> Option<Duration> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let out = tokio::process::Command::new("/usr/sbin/ioreg")
        .args(["-c", "IOHIDSystem", "-r", "-k", "HIDIdleTime", "-d", "1"])
        .output()
        .await
        .ok()?;
    idle_in(&String::from_utf8_lossy(&out.stdout))
}

/// `"HIDIdleTime" = 43276291` (nanoseconds), from `ioreg`.
fn idle_in(ioreg: &str) -> Option<Duration> {
    let line = ioreg.lines().find(|l| l.contains("\"HIDIdleTime\""))?;
    let ns: u64 = line.split('=').nth(1)?.trim().parse().ok()?;
    Some(Duration::from_nanos(ns))
}

/// Whether `n` goes to the phones: urgent ones always; the rest when you're away from the Mac,
/// unless they're all wanted.
fn wanted(n: &Notification, notify: PhoneNotify, idle: Option<Duration>) -> bool {
    match n.priority {
        Priority::P0 => true,
        Priority::P1 => notify == PhoneNotify::Always || idle.is_none_or(|i| i >= AT_THE_MAC),
        Priority::P2 | Priority::P3 => false,
    }
}

/// Send `n` to every phone that turned notifications on; tokens Apple turns down are let go.
/// What happened, by phone.
pub async fn deliver(state: &AppState, n: &Notification, only: Option<&str>) -> Vec<(String, Outcome)> {
    let Some(apns) = state.push.get() else { return vec![] };
    let mut out = vec![];
    for (phone, target) in state.links.push_targets() {
        if only.is_some_and(|o| o != phone) {
            continue;
        }
        let outcome = apns.send(&target, n).await;
        let entry = match &outcome {
            Outcome::Sent => json!({ "phone": phone, "about": n.about, "sent": true }),
            Outcome::Gone(why) => {
                state.links.drop_push(&target.token);
                json!({ "phone": phone, "about": n.about, "sent": false, "gone": why })
            }
            Outcome::Failed(why) => json!({ "phone": phone, "about": n.about, "sent": false, "problem": why }),
        };
        tracing::info!(%entry, "push");
        if let Err(e) = state.store.append_log(state.clock.now(), "push", None, &entry).await {
            tracing::warn!(error = %e, "couldn't log a push");
        }
        out.push((phone, outcome));
    }
    out
}

/// Sends what the lead notifies to the phones, as `notify` says (see the module doc).
pub async fn run(state: Arc<AppState>, mut notes: mpsc::UnboundedReceiver<Notification>, notify: PhoneNotify) {
    while let Some(n) = notes.recv().await {
        if state.links.push_targets().is_empty() {
            continue;
        }
        let idle = if n.priority == Priority::P0 || notify == PhoneNotify::Always { None } else { idle().await };
        if wanted(&n, notify, idle) {
            deliver(&state, &n, None).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED, KeyPair as _, UnparsedPublicKey};

    /// A key like Apple's: P-256, PKCS#8, PEM.
    fn apple_like_key() -> (String, Vec<u8>) {
        let doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &SystemRandom::new()).unwrap();
        let public = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, doc.as_ref())
            .unwrap()
            .public_key()
            .as_ref()
            .to_vec();
        let body = STANDARD.encode(doc.as_ref());
        let lines: Vec<&str> = body.as_bytes().chunks(64).map(|c| std::str::from_utf8(c).unwrap()).collect();
        (format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", lines.join("\n")), public)
    }

    fn note(priority: Priority, about: Option<&str>) -> Notification {
        Notification {
            priority,
            title: "d12: Retry the deploy?".into(),
            body: "t5".into(),
            about: about.map(String::from),
        }
    }

    #[test]
    fn a_push_key_signs_tokens_apple_can_check() {
        let (pem, public) = apple_like_key();
        assert!(PushKey::new("not a key", "ABC123DEFG", "TEAM123456").is_err());
        assert!(PushKey::new(&pem, "short", "TEAM123456").is_err());
        let key = PushKey::new(&pem, "ABC123DEFG", "TEAM123456").unwrap();
        let token = key.token(1_800_000_000).unwrap();
        let parts: Vec<&str> = token.split('.').collect();
        let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).unwrap()).unwrap();
        let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(header, json!({ "alg": "ES256", "kid": "ABC123DEFG" }));
        assert_eq!(claims, json!({ "iss": "TEAM123456", "iat": 1_800_000_000u64 }));
        let sig = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, public)
            .verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &sig)
            .expect("the signature checks out");
    }

    #[test]
    fn what_the_phone_is_told() {
        let p = payload(&note(Priority::P1, Some("d12")), None);
        assert_eq!(p["aps"]["category"], "decision");
        assert_eq!(p["aps"]["interruption-level"], "active");
        assert_eq!(p["aps"]["alert"]["title"], "d12: Retry the deploy?");
        assert_eq!(p["about"], "d12");
        assert_eq!(p["priority"], "P1");
        let p = payload(&note(Priority::P0, Some("c7")), None);
        assert_eq!(
            (p["aps"]["category"].as_str(), p["aps"]["interruption-level"].as_str()),
            (Some("card"), Some("time-sensitive"))
        );
        // An app older than ringing: urgent ones go as they always did.
        assert!(p.get("ring").is_none() && p["aps"].get("mutable-content").is_none());
        let p = payload(&note(Priority::P1, None), None);
        assert!(p["aps"].get("category").is_none() && p.get("about").is_none());
    }

    #[test]
    fn urgent_ones_ring_where_the_phone_said_so() {
        let p0 = Alerts::default();
        let p = payload(&note(Priority::P0, Some("c7")), Some(&p0));
        assert_eq!(p["ring"], true);
        assert_eq!(p["aps"]["category"], "urgent-card", "its buttons start with I'm on it");
        assert_eq!(p["aps"]["interruption-level"], "time-sensitive");
        assert_eq!(p["aps"]["sound"], "default");
        assert_eq!((p["aps"]["mutable-content"].as_i64(), p["aps"]["content-available"].as_i64()), (Some(1), Some(1)));
        // P1 doesn't ring unless the phone asked for it.
        let p = payload(&note(Priority::P1, Some("d12")), Some(&p0));
        assert!(p.get("ring").is_none());
        assert_eq!(
            (p["aps"]["category"].as_str(), p["aps"]["interruption-level"].as_str()),
            (Some("decision"), Some("active"))
        );
        let both = Alerts { ring: vec![Priority::P0, Priority::P1], ..Alerts::default() };
        let p = payload(&note(Priority::P1, Some("d12")), Some(&both));
        assert_eq!((p["ring"].as_bool(), p["aps"]["category"].as_str()), (Some(true), Some("urgent-decision")));
        assert_eq!(p["aps"]["interruption-level"], "time-sensitive");
        // Ringing turned off: P0 is still time-sensitive, nothing rings.
        let off = Alerts { ring: vec![], ..Alerts::default() };
        let p = payload(&note(Priority::P0, Some("c7")), Some(&off));
        assert!(p.get("ring").is_none());
        assert_eq!(
            (p["aps"]["category"].as_str(), p["aps"]["interruption-level"].as_str()),
            (Some("card"), Some("time-sensitive"))
        );
    }

    #[test]
    fn critical_alerts_sound_on_silent_where_apple_and_the_phone_allow_them() {
        let critical = Alerts { critical: true, ..Alerts::default() };
        let p = payload(&note(Priority::P0, Some("c7")), Some(&critical));
        assert_eq!(p["aps"]["interruption-level"], "critical");
        assert_eq!(p["aps"]["sound"], json!({ "critical": 1, "name": "default", "volume": 1.0 }));
        // Only what rings is critical.
        let p = payload(&note(Priority::P1, Some("d12")), Some(&critical));
        assert_eq!(
            (p["aps"]["interruption-level"].as_str(), p["aps"]["sound"].as_str()),
            (Some("active"), Some("default"))
        );
    }

    #[test]
    fn the_phone_gets_them_when_youre_away_and_urgent_ones_always() {
        let at_mac = Some(Duration::from_secs(5));
        let away = Some(Duration::from_secs(600));
        assert!(wanted(&note(Priority::P0, None), PhoneNotify::Away, at_mac));
        assert!(!wanted(&note(Priority::P1, None), PhoneNotify::Away, at_mac));
        assert!(wanted(&note(Priority::P1, None), PhoneNotify::Away, away));
        assert!(wanted(&note(Priority::P1, None), PhoneNotify::Always, at_mac));
        assert!(wanted(&note(Priority::P1, None), PhoneNotify::Away, None), "can't tell: send");
        assert!(!wanted(&note(Priority::P3, None), PhoneNotify::Always, away));
        assert_eq!(idle_in("    \"HIDIdleTime\" = 43276291\n"), Some(Duration::from_nanos(43_276_291)));
        assert_eq!(idle_in("nothing"), None);
    }

    /// A stand-in for Apple: answers each device token as told, and keeps what it got.
    async fn fake_apple(answers: Vec<(&'static str, u16, Value)>) -> (String, Arc<Mutex<Vec<(String, Value, Value)>>>) {
        use axum::extract::{Path, State};
        use axum::http::HeaderMap;
        type Got = Arc<Mutex<Vec<(String, Value, Value)>>>;
        type Answers = Arc<HashMap<String, (u16, Value)>>;
        let got: Got = Arc::default();
        let answers: Answers = Arc::new(answers.into_iter().map(|(t, s, v)| (t.to_string(), (s, v))).collect());
        let app = axum::Router::new()
            .route(
                "/3/device/{token}",
                axum::routing::post(
                    |State((got, answers)): State<(Got, Answers)>,
                     Path(token): Path<String>,
                     headers: HeaderMap,
                     axum::Json(body): axum::Json<Value>| async move {
                        let h: serde_json::Map<String, Value> = headers
                            .iter()
                            .filter(|(k, _)| k.as_str().starts_with("apns-") || k.as_str() == "authorization")
                            .map(|(k, v)| (k.to_string(), json!(v.to_str().unwrap_or_default())))
                            .collect();
                        got.lock().unwrap().push((token.clone(), Value::Object(h), body));
                        let (status, reply) = answers.get(&token).cloned().unwrap_or((200, Value::Null));
                        (axum::http::StatusCode::from_u16(status).unwrap(), axum::Json(reply))
                    },
                ),
            )
            .with_state((got.clone(), answers));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (format!("http://{addr}"), got)
    }

    #[tokio::test]
    async fn it_goes_to_apple_signed_and_addressed_to_pico() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Keys::new(dir.path().join("push"));
        let (base, got) = fake_apple(vec![
            ("gone", 410, json!({ "reason": "Unregistered" })),
            ("wrong", 403, json!({ "reason": "InvalidProviderToken" })),
        ])
        .await;
        let apns = Apns::at(keys.clone(), &base);
        let phone = |token: &str| PushTarget { token: token.into(), env: PushEnv::Production, alerts: None };
        let n = note(Priority::P1, Some("d12"));

        let Outcome::Failed(no_key) = apns.send(&phone("aa"), &n).await else { panic!("sent without a key") };
        assert!(no_key.contains("pico push key"), "{no_key}");

        let (pem, _) = apple_like_key();
        keys.save(PushEnv::Production, &PushKey::new(&pem, "ABC123DEFG", "TEAM123456").unwrap()).unwrap();
        assert_eq!(keys.present(), vec![PushEnv::Production]);
        assert_eq!(apns.send(&phone("aa"), &n).await, Outcome::Sent);
        assert_eq!(apns.send(&phone("gone"), &n).await, Outcome::Gone("Unregistered".into()));
        let Outcome::Failed(why) = apns.send(&phone("wrong"), &n).await else { panic!() };
        assert!(why.contains("key id and team"), "{why}");

        {
            let seen = got.lock().unwrap();
            let (token, headers, body) = &seen[0];
            assert_eq!(token, "aa");
            assert_eq!(headers["apns-topic"], TOPIC);
            assert_eq!(headers["apns-push-type"], "alert");
            assert_eq!(headers["apns-collapse-id"], "d12");
            assert!(headers["authorization"].as_str().unwrap().starts_with("Bearer ey"));
            assert_eq!(body["about"], "d12");
            // One provider token, reused.
            assert_eq!(headers["authorization"], seen[1].1["authorization"]);
        }

        // A phone that rings for P0: told to ring, and Apple gives up on it sooner.
        let ringing = PushTarget { alerts: Some(Alerts::default()), ..phone("bb") };
        assert_eq!(apns.send(&ringing, &note(Priority::P0, Some("c7"))).await, Outcome::Sent);
        let got = got.lock().unwrap();
        let (_, ordinary, _) = &got[0];
        let (token, headers, body) = got.last().unwrap();
        assert_eq!((token.as_str(), &body["ring"]), ("bb", &json!(true)));
        let expires = |h: &Value| h["apns-expiration"].as_str().unwrap().parse::<u64>().unwrap();
        assert!(expires(headers) + 3600 < expires(ordinary), "{headers} vs {ordinary}");
    }
}
