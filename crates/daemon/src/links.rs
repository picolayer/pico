//! Phones linked to this Mac, over Tailscale.
//!
//! A phone links by scanning a code the desktop app shows (Settings → Phone). The code holds this
//! Mac's address on the tailnet and a one-time secret, good for one phone and ten minutes; the
//! phone trades it for a token of its own (`POST /v1/link`). Tokens are kept hashed in
//! `devices.json`; unlinking a phone ends its access at once, live stream included.
//!
//! The daemon listens on the tailnet only while a phone is linked or a code is out, only on the
//! Tailscale address (never every interface), and only answers tailnet addresses there. Tailscale
//! encrypts the connection end to end (WireGuard), so it's plain HTTP inside the tunnel. The
//! localhost API is unchanged, and its token never leaves the Mac: on the tailnet only phone
//! tokens count, and only the Mac links and unlinks phones (a phone may unlink itself).

use crate::AppState;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use pico_protocol::Time;
use pico_protocol::api::{Device, LinkResponse, PushEnv, Tailnet};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::sync::watch;

/// How long a code is good for.
pub const OFFER_FOR: chrono::TimeDelta = chrono::TimeDelta::minutes(10);
/// Wrong codes before the one out is withdrawn (it's 122 random bits; this is belt and braces).
const MAX_FAILURES: u32 = 20;
/// How often `last_seen` is written to disk, at most, per phone.
const SEEN_EVERY: chrono::TimeDelta = chrono::TimeDelta::minutes(5);
/// Set it to listen for phones on another address than Tailscale's (`::1`, to try the phone app
/// in the Simulator): any peer is answered there.
pub const ADDRESS_ENV: &str = "PICO_TAILNET_ADDRESS";

/// Who made a request (set by the token check).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caller {
    /// This Mac: the CLI, the desktop app, the browser (the API token).
    Mac,
    /// A linked phone, by id.
    Phone(String),
}

/// Marks requests that came in over the tailnet (only phone tokens count there).
#[derive(Debug, Clone, Copy)]
pub struct ViaTailnet;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Stored {
    id: String,
    name: String,
    model: Option<String>,
    /// SHA-256 of its token, hex.
    token_sha256: String,
    linked_at: Time,
    last_seen: Option<Time>,
    /// Where its notifications go (`POST /v1/devices/{id}/push`), once it turned them on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    push: Option<PushTarget>,
    /// Where Pico in its Dynamic Island is started and moved (`POST /v1/devices/{id}/island`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    island: Option<IslandTarget>,
}

/// A phone's address at Apple's push service: its device token (hex) and which service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushTarget {
    pub token: String,
    pub env: PushEnv,
    /// The app's bundle id, when it isn't Pico's own (a developer build: `com.picolayer.Pico.dev`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
}

/// Apple's addresses for a phone's Live Activity (hex tokens): the one that starts it, and the
/// running one's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IslandTarget {
    pub start: Option<String>,
    pub activity: Option<String>,
    pub env: PushEnv,
    /// The accent's shade Pico is drawn in.
    pub colour: u32,
    /// The app's bundle id, as in [`PushTarget`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
}

impl Stored {
    fn device(&self) -> Device {
        Device {
            id: self.id.clone(),
            name: self.name.clone(),
            model: self.model.clone(),
            linked_at: self.linked_at,
            last_seen: self.last_seen,
            push: self.push.as_ref().map(|p| p.env),
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    devices: Vec<Stored>,
}

struct Offer {
    code: String,
    expires_at: Time,
    failures: u32,
}

#[derive(Default)]
struct Inner {
    devices: Vec<Stored>,
    offer: Option<Offer>,
    /// Where they're kept; none in tests.
    path: Option<PathBuf>,
    /// When each phone's `last_seen` was last written.
    saved_seen: std::collections::HashMap<String, Time>,
}

/// Why a code didn't link a phone.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LinkError {
    #[error("that code isn't one this Mac gave out, or it was used; show a new one in Settings → Phone")]
    Unknown,
    #[error("that code expired; show a new one in Settings → Phone")]
    Expired,
    #[error("give the phone a name")]
    NoName,
}

/// The linked phones and the code that's out, if one is.
pub struct Links {
    inner: Mutex<Inner>,
    /// Bumped when phones or the code change: the tailnet listener and phones' streams watch it.
    changed: watch::Sender<u64>,
}

impl Default for Links {
    fn default() -> Self {
        Links { inner: Mutex::default(), changed: watch::Sender::new(0) }
    }
}

fn sha256_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn random() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

impl Links {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keep phones in `path` from now on, starting with the ones already there.
    pub fn open(&self, path: PathBuf) -> std::io::Result<()> {
        let file: File = match std::fs::read_to_string(&path) {
            Ok(text) => {
                serde_json::from_str(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => File::default(),
            Err(e) => return Err(e),
        };
        let mut inner = self.lock();
        inner.devices = file.devices;
        inner.path = Some(path);
        drop(inner);
        self.bump();
        Ok(())
    }

    fn save(inner: &Inner) {
        let Some(path) = &inner.path else { return };
        let file = File { devices: inner.devices.clone() };
        let bytes = serde_json::to_vec_pretty(&file).expect("devices serialize");
        if let Err(e) = pico_home::write_private(path, &bytes) {
            tracing::error!(error = %e, path = %path.display(), "couldn't save the linked phones");
        }
    }

    fn bump(&self) {
        self.changed.send_modify(|n| *n += 1);
    }

    pub fn devices(&self) -> Vec<Device> {
        self.lock().devices.iter().map(Stored::device).collect()
    }

    /// A new code for one phone, good for [`OFFER_FOR`]; any code already out stops working.
    pub fn offer(&self, now: Time) -> (String, Time) {
        let code = uuid::Uuid::new_v4().simple().to_string();
        let expires_at = now + OFFER_FOR;
        self.lock().offer = Some(Offer { code: code.clone(), expires_at, failures: 0 });
        self.bump();
        (code, expires_at)
    }

    /// Trade a code for a phone's own token. The code works once.
    pub fn redeem(
        &self,
        code: &str,
        name: &str,
        model: Option<&str>,
        now: Time,
    ) -> Result<(Device, String), LinkError> {
        let name: String = name.trim().chars().take(80).collect();
        let mut inner = self.lock();
        let Some(offer) = inner.offer.as_mut() else { return Err(LinkError::Unknown) };
        if !crate::constant_time_eq(offer.code.as_bytes(), code.trim().as_bytes()) {
            offer.failures += 1;
            if offer.failures >= MAX_FAILURES {
                inner.offer = None;
                drop(inner);
                self.bump();
            }
            return Err(LinkError::Unknown);
        }
        if offer.expires_at <= now {
            inner.offer = None;
            drop(inner);
            self.bump();
            return Err(LinkError::Expired);
        }
        if name.is_empty() {
            return Err(LinkError::NoName);
        }
        inner.offer = None;
        let token = format!("mp_{}", random());
        let stored = Stored {
            id: format!("p{}", &uuid::Uuid::new_v4().simple().to_string()[..12]),
            name,
            model: model.map(|m| m.trim().chars().take(80).collect()).filter(|m: &String| !m.is_empty()),
            token_sha256: sha256_hex(&token),
            linked_at: now,
            last_seen: Some(now),
            push: None,
            island: None,
        };
        let device = stored.device();
        inner.devices.push(stored);
        Links::save(&inner);
        drop(inner);
        self.bump();
        Ok((device, token))
    }

    /// The phone `token` belongs to, if it's linked; notes that it was seen.
    pub fn check(&self, token: &str, now: Time) -> Option<String> {
        let hash = sha256_hex(token);
        let mut inner = self.lock();
        let i =
            inner.devices.iter().position(|d| crate::constant_time_eq(d.token_sha256.as_bytes(), hash.as_bytes()))?;
        let id = inner.devices[i].id.clone();
        inner.devices[i].last_seen = Some(now);
        let due = inner.saved_seen.get(&id).is_none_or(|at| now - *at >= SEEN_EVERY);
        if due {
            inner.saved_seen.insert(id.clone(), now);
            Links::save(&inner);
        }
        Some(id)
    }

    /// Unlink a phone: its token stops working, and its live stream ends.
    pub fn unlink(&self, id: &str) -> bool {
        let mut inner = self.lock();
        let before = inner.devices.len();
        inner.devices.retain(|d| d.id != id);
        let gone = inner.devices.len() != before;
        if gone {
            Links::save(&inner);
        }
        drop(inner);
        if gone {
            self.bump();
        }
        gone
    }

    /// Send `id`'s notifications to `target` from now on (`None`: stop). `false`: no such phone.
    /// A device token is one phone's: any other phone that had it (a re-link) lets go of it.
    pub fn set_push(&self, id: &str, target: Option<&PushTarget>) -> bool {
        let mut inner = self.lock();
        if !inner.devices.iter().any(|d| d.id == id) {
            return false;
        }
        for d in &mut inner.devices {
            if d.id == id {
                d.push = target.cloned();
            } else if target.is_some_and(|t| d.push.as_ref().is_some_and(|p| p.token == t.token)) {
                d.push = None;
            }
        }
        Links::save(&inner);
        true
    }

    /// Where each phone's notifications go, for those that turned them on: `(phone, target)`.
    pub fn push_targets(&self) -> Vec<(String, PushTarget)> {
        self.lock().devices.iter().filter_map(|d| Some((d.id.clone(), d.push.clone()?))).collect()
    }

    /// Apple said `token` is no good any more (the app was deleted, or notifications turned off
    /// for good): stop sending to it.
    pub fn drop_push(&self, token: &str) {
        let mut inner = self.lock();
        let mut changed = false;
        for d in &mut inner.devices {
            if d.push.as_ref().is_some_and(|p| p.token == token) {
                d.push = None;
                changed = true;
            }
        }
        if changed {
            Links::save(&inner);
        }
    }

    /// Start and move `id`'s Live Activity at `target` from now on (`None`: the island is off).
    /// `false`: no such phone.
    pub fn set_island(&self, id: &str, target: Option<IslandTarget>) -> bool {
        let mut inner = self.lock();
        let Some(d) = inner.devices.iter_mut().find(|d| d.id == id) else { return false };
        d.island = target;
        Links::save(&inner);
        true
    }

    /// Where each phone's Live Activity goes, for those with the island on: `(phone, target)`.
    pub fn island_targets(&self) -> Vec<(String, IslandTarget)> {
        self.lock().devices.iter().filter_map(|d| Some((d.id.clone(), d.island.clone()?))).collect()
    }

    /// Apple said `token` (a start or an activity token) is no good any more, or the activity it
    /// moved has ended: let go of it.
    pub fn drop_island_token(&self, token: &str) {
        let mut inner = self.lock();
        let mut changed = false;
        for d in &mut inner.devices {
            let Some(island) = &mut d.island else { continue };
            for t in [&mut island.start, &mut island.activity] {
                if t.as_deref() == Some(token) {
                    *t = None;
                    changed = true;
                }
            }
        }
        if changed {
            Links::save(&inner);
        }
    }

    pub fn is_linked(&self, id: &str) -> bool {
        self.lock().devices.iter().any(|d| d.id == id)
    }

    /// Whether to listen on the tailnet: a phone is linked, or a code is out.
    pub fn wanted(&self, now: Time) -> bool {
        let inner = self.lock();
        !inner.devices.is_empty() || inner.offer.as_ref().is_some_and(|o| o.expires_at > now)
    }

    /// Resolves once phone `id` is unlinked.
    pub async fn gone(state: Arc<AppState>, id: String) {
        let mut rx = state.links.changed.subscribe();
        while state.links.is_linked(&id) {
            if rx.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
        }
    }
}

// ---------- Tailscale ----------

/// Tailscale's addresses: 100.64.0.0/10 and fd7a:115c:a1e0::/48.
pub fn on_tailnet(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            a == 100 && (64..128).contains(&b)
        }
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => on_tailnet(IpAddr::V4(v4)),
            None => v6.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0],
        },
    }
}

/// Where the `tailscale` command is: on the PATH, or inside the app (the App Store version).
fn tailscale_cli() -> Option<PathBuf> {
    let candidates = [
        "/usr/local/bin/tailscale",
        "/opt/homebrew/bin/tailscale",
        "/Applications/Tailscale.app/Contents/MacOS/Tailscale",
        "/usr/bin/tailscale",
    ];
    candidates.iter().map(PathBuf::from).find(|p| p.is_file())
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct CliStatus {
    backend_state: String,
    #[serde(rename = "Self")]
    me: Option<CliSelf>,
}

#[derive(Deserialize)]
struct CliSelf {
    #[serde(rename = "DNSName", default)]
    dns_name: String,
    // Not PascalCase's `TailscaleIps`: the command spells it `TailscaleIPs` (null when stopped).
    #[serde(rename = "TailscaleIPs", default)]
    tailscale_ips: Option<Vec<IpAddr>>,
}

/// Which address the Mac would reach the tailnet from (no packet is sent): its Tailscale
/// address while Tailscale is up. For when the `tailscale` command isn't there.
fn routed_address() -> Option<IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("100.100.100.100:53").ok()?;
    Some(socket.local_addr().ok()?.ip()).filter(|ip| on_tailnet(*ip))
}

/// Whether phones can reach this Mac over Tailscale, and at which address.
pub async fn tailnet() -> Tailnet {
    if let Ok(address) = std::env::var(ADDRESS_ENV) {
        return Tailnet { address: Some(address), name: None, problem: None };
    }
    let Some(cli) = tailscale_cli() else {
        return match routed_address() {
            Some(ip) => Tailnet { address: Some(ip.to_string()), name: None, problem: None },
            None => Tailnet {
                problem: Some("Tailscale isn't on this Mac: install it, sign in, and turn it on".into()),
                ..Tailnet::default()
            },
        };
    };
    let out = tokio::time::timeout(
        Duration::from_secs(4),
        tokio::process::Command::new(cli).args(["status", "--json", "--peers=false"]).kill_on_drop(true).output(),
    )
    .await;
    let status = match out {
        Ok(Ok(out)) => serde_json::from_slice::<CliStatus>(&out.stdout).ok(),
        _ => None,
    };
    let Some(status) = status else {
        // The command is there but didn't answer (the app isn't running): ask the routes.
        return match routed_address() {
            Some(ip) => Tailnet { address: Some(ip.to_string()), name: None, problem: None },
            None => {
                Tailnet { problem: Some("Tailscale isn't running on this Mac: open it".into()), ..Tailnet::default() }
            }
        };
    };
    from_status(status)
}

/// What `tailscale status --json` says, as where phones reach this Mac or why they can't.
fn from_status(status: CliStatus) -> Tailnet {
    let problem = match status.backend_state.as_str() {
        "Running" => None,
        "Stopped" => Some("Tailscale is off on this Mac: turn it on"),
        "NeedsLogin" | "NoState" => Some("Tailscale on this Mac needs you to sign in"),
        "NeedsMachineAuth" => Some("This Mac is waiting for approval in Tailscale's admin console"),
        "Starting" => Some("Tailscale is still starting on this Mac"),
        _ => Some("Tailscale isn't connected on this Mac"),
    };
    if let Some(problem) = problem {
        return Tailnet { problem: Some(problem.into()), ..Tailnet::default() };
    }
    let me = status.me.unwrap_or(CliSelf { dns_name: String::new(), tailscale_ips: None });
    let ips = me.tailscale_ips.unwrap_or_default();
    let address = ips.iter().find(|ip| ip.is_ipv4()).or(ips.first()).copied();
    let name = Some(me.dns_name.trim_end_matches('.').to_string()).filter(|n| !n.is_empty());
    match address {
        Some(ip) => Tailnet { address: Some(ip.to_string()), name, problem: None },
        None => Tailnet { problem: Some("Tailscale has no address for this Mac yet".into()), ..Tailnet::default() },
    }
}

/// This Mac's name ("Oleks's MacBook Pro"), as a phone shows it.
pub fn mac_name() -> String {
    #[cfg(target_os = "macos")]
    if let Ok(out) = std::process::Command::new("scutil").args(["--get", "ComputerName"]).output() {
        let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.status.success() && !name.is_empty() {
            return name;
        }
    }
    std::env::var("HOSTNAME").ok().filter(|h| !h.is_empty()).unwrap_or_else(|| "Mac".into())
}

/// `pico://link?…`: what the code says. Hosts in the order to try: the address, then the name.
pub fn link_url(tailnet: &Tailnet, port: u16, code: &str, mac: &str) -> Option<String> {
    let mut url = String::from("pico://link?v=1");
    let hosts: Vec<&String> = tailnet.address.iter().chain(tailnet.name.iter()).collect();
    if hosts.is_empty() {
        return None;
    }
    for h in hosts {
        url.push_str("&host=");
        url.push_str(&encode(h));
    }
    url.push_str(&format!("&port={port}&code={}&mac={}", encode(code), encode(mac)));
    Some(url)
}

/// Percent-encode everything but unreserved characters (RFC 3986).
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The code as an SVG picture: dark on light, with its quiet zone, so any camera reads it.
pub fn qr_svg(text: &str) -> Option<String> {
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M).ok()?;
    Some(
        code.render::<qrcode::render::svg::Color<'_>>()
            .min_dimensions(220, 220)
            .dark_color(qrcode::render::svg::Color("#000000"))
            .light_color(qrcode::render::svg::Color("#ffffff"))
            .quiet_zone(true)
            .build(),
    )
}

// ---------- The tailnet listener ----------

/// Only tailnet peers get an answer here (and everyone, when [`ADDRESS_ENV`] moved it).
pub(crate) async fn tailnet_only(
    State(open): State<bool>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut req: Request,
    next: Next,
) -> Response {
    if !open && !on_tailnet(peer.ip()) {
        tracing::warn!(%peer, "refused a connection from outside the tailnet");
        return (StatusCode::FORBIDDEN, "only devices on your tailnet").into_response();
    }
    req.extensions_mut().insert(ViaTailnet);
    next.run(req).await
}

/// Listen for linked phones on the tailnet while there's one to listen for, on `port`; follows
/// Tailscale going on and off, and the address changing. Ends when the daemon shuts down.
pub async fn run(state: Arc<AppState>, port: u16) {
    let mut closing = state.closing.subscribe();
    let mut changed = state.links.changed.subscribe();
    let open = std::env::var(ADDRESS_ENV).is_ok();
    loop {
        if *closing.borrow() {
            return;
        }
        let address = if state.links.wanted(state.clock.now()) {
            tailnet().await.address.and_then(|a| a.parse::<IpAddr>().ok())
        } else {
            None
        };
        if let Some(ip) = address {
            match tokio::net::TcpListener::bind((ip, port)).await {
                Ok(listener) => {
                    tracing::info!(%ip, port, "listening for linked phones on the tailnet");
                    serve_until_moved(&state, listener, ip, open).await;
                    tracing::info!(%ip, port, "stopped listening on the tailnet");
                    continue;
                }
                Err(e) => tracing::warn!(%ip, port, error = %e, "couldn't listen on the tailnet"),
            }
        }
        tokio::select! {
            () = tokio::time::sleep(Duration::from_secs(15)) => {}
            _ = changed.changed() => {}
            _ = closing.changed() => {}
        }
    }
}

/// Serve phones on `listener` until no phone is left to serve, the address moves, or the daemon
/// shuts down.
async fn serve_until_moved(state: &Arc<AppState>, listener: tokio::net::TcpListener, ip: IpAddr, open: bool) {
    let app = crate::tailnet_router(state.clone(), open).into_make_service_with_connect_info::<SocketAddr>();
    let (stop_tx, mut stop_rx) = watch::channel(false);
    let mut server = tokio::spawn(
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = stop_rx.changed().await;
            })
            .into_future(),
    );
    let mut closing = state.closing.subscribe();
    let mut changed = state.links.changed.subscribe();
    loop {
        let check = tokio::select! {
            r = &mut server => {
                if let Ok(Err(e)) = r {
                    tracing::warn!(error = %e, "the tailnet listener stopped");
                }
                return;
            }
            _ = closing.changed() => false,
            _ = changed.changed() => true,
            () = tokio::time::sleep(Duration::from_secs(30)) => true,
        };
        let still = check
            && !*closing.borrow()
            && state.links.wanted(state.clock.now())
            && (open || tailnet().await.address.and_then(|a| a.parse::<IpAddr>().ok()) == Some(ip));
        if !still {
            break;
        }
    }
    let _ = stop_tx.send(true);
    // Open streams end on their own when the daemon closes; otherwise don't wait on them.
    if tokio::time::timeout(Duration::from_secs(2), &mut server).await.is_err() {
        server.abort();
    }
}

/// What `POST /v1/link` answers.
pub(crate) fn linked(device: &Device, token: String) -> LinkResponse {
    LinkResponse { device_id: device.id.clone(), token, mac: mac_name() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn a_code_links_one_phone_once_and_only_in_time() {
        let links = Links::default();
        let now = Utc::now();
        assert!(!links.wanted(now), "nothing to listen for yet");
        let (code, expires) = links.offer(now);
        assert!(links.wanted(now));
        assert_eq!(links.redeem("nope", "Phone", None, now), Err(LinkError::Unknown));
        let (device, token) = links.redeem(&code, "  Oleks's iPhone ", Some("iPhone"), now).unwrap();
        assert_eq!(device.name, "Oleks's iPhone");
        assert_eq!(links.check(&token, now), Some(device.id.clone()));
        assert_eq!(links.redeem(&code, "Again", None, now), Err(LinkError::Unknown), "a code works once");

        let (late, _) = links.offer(now);
        assert_eq!(links.redeem(&late, "Late", None, expires + chrono::TimeDelta::seconds(1)), Err(LinkError::Expired));

        assert!(links.unlink(&device.id));
        assert_eq!(links.check(&token, now), None, "unlinked: the token stops working");
        assert!(!links.wanted(now));
    }

    #[test]
    fn a_new_code_replaces_the_old_and_guessing_withdraws_it() {
        let links = Links::default();
        let now = Utc::now();
        let (first, _) = links.offer(now);
        let (second, _) = links.offer(now);
        assert_eq!(links.redeem(&first, "A", None, now), Err(LinkError::Unknown));
        for _ in 0..MAX_FAILURES {
            let _ = links.redeem("guess", "A", None, now);
        }
        assert_eq!(links.redeem(&second, "A", None, now), Err(LinkError::Unknown), "too many guesses: withdrawn");
    }

    #[test]
    fn a_phone_says_where_its_notifications_go_and_a_dead_token_is_let_go() {
        let links = Links::default();
        let now = Utc::now();
        let (code, _) = links.offer(now);
        let (a, _) = links.redeem(&code, "A", None, now).unwrap();
        let (code, _) = links.offer(now);
        let (b, _) = links.redeem(&code, "B", None, now).unwrap();
        let target = |token: &str| PushTarget { token: token.into(), env: PushEnv::Production, topic: None };
        assert!(!links.set_push("p-nobody", Some(&target("aa"))));
        assert!(links.set_push(&a.id, Some(&target("aa"))));
        assert_eq!(links.devices()[0].push, Some(PushEnv::Production));
        // The same phone, linked again: the token goes with the newer link only.
        assert!(links.set_push(&b.id, Some(&target("aa"))));
        assert_eq!(links.push_targets(), vec![(b.id, target("aa"))]);
        links.drop_push("aa");
        assert!(links.push_targets().is_empty());
        assert_eq!(links.devices()[1].push, None);
    }

    #[test]
    fn phones_are_kept_with_their_tokens_hashed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("devices.json");
        let links = Links::default();
        links.open(path.clone()).unwrap();
        let now = Utc::now();
        let (code, _) = links.offer(now);
        let (device, token) = links.redeem(&code, "Phone", None, now).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains(&token), "the token itself is never written");
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&path).unwrap().permissions()) & 0o777,
            0o600
        );

        let again = Links::default();
        again.open(path).unwrap();
        assert_eq!(again.check(&token, now), Some(device.id));
    }

    #[test]
    fn only_tailscale_addresses_are_on_the_tailnet() {
        for (ip, on) in [
            ("100.101.129.30", true),
            ("100.64.0.1", true),
            ("100.127.255.255", true),
            ("100.128.0.1", false),
            ("192.168.1.20", false),
            ("127.0.0.1", false),
            ("fd7a:115c:a1e0::1f37:8120", true),
            ("::ffff:100.101.1.2", true),
            ("fe80::1", false),
        ] {
            assert_eq!(on_tailnet(ip.parse().unwrap()), on, "{ip}");
        }
    }

    #[test]
    fn the_tailscale_command_says_where_this_mac_is() {
        // Shaped like `tailscale status --json --peers=false` (trimmed).
        let running = r#"{
            "Version": "1.90.0", "BackendState": "Running", "TUN": true,
            "Self": {
                "ID": "n1", "HostName": "mac", "DNSName": "mac.example-tailnet.ts.net.", "OS": "macOS",
                "TailscaleIPs": ["100.101.1.2", "fd7a:115c:a1e0::1"], "Online": true
            },
            "MagicDNSSuffix": "example-tailnet.ts.net"
        }"#;
        let t = from_status(serde_json::from_str(running).unwrap());
        assert_eq!(t.address.as_deref(), Some("100.101.1.2"));
        assert_eq!(t.name.as_deref(), Some("mac.example-tailnet.ts.net"));
        assert_eq!(t.problem, None);

        let stopped = r#"{"BackendState": "Stopped", "Self": {"DNSName": "", "TailscaleIPs": null}}"#;
        let t = from_status(serde_json::from_str(stopped).unwrap());
        assert_eq!((t.address, t.problem.as_deref()), (None, Some("Tailscale is off on this Mac: turn it on")));

        let no_ip = r#"{"BackendState": "Running", "Self": {"DNSName": "mac.example-tailnet.ts.net."}}"#;
        let t = from_status(serde_json::from_str(no_ip).unwrap());
        assert_eq!(t.problem.as_deref(), Some("Tailscale has no address for this Mac yet"));
    }

    #[test]
    fn the_code_says_where_to_go_and_draws() {
        let t = Tailnet { address: Some("100.101.1.2".into()), name: Some("mac.example.ts.net".into()), problem: None };
        let url = link_url(&t, 7517, "abc123", "Oleks's Mac").unwrap();
        assert_eq!(
            url,
            "pico://link?v=1&host=100.101.1.2&host=mac.example.ts.net&port=7517&code=abc123&mac=Oleks%27s%20Mac"
        );
        assert!(link_url(&Tailnet::default(), 7517, "x", "Mac").is_none());
        assert!(qr_svg(&url).unwrap().starts_with("<?xml"));
    }
}
