//! What a link is, to show it as a mention, the way Slack and Notion do: its site's icon and
//! name, and the page's title (`GET /v1/preview?url=`). The daemon fetches it, never the panel,
//! and only from the public internet: links come from Slack messages and from workers, so a link
//! to your machine or your network (`localhost`, `192.168…`, the cloud metadata address) is never
//! fetched, nor anything a redirect points there. No cookies, a few seconds, the page's head only,
//! and the icon comes back as data (the panel loads nothing from the site).

use monism_protocol::api::LinkPreview;
use reqwest::Url;
use reqwest::header::{ACCEPT, CONTENT_TYPE, LOCATION};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long a preview is kept; a link that had none is tried again sooner.
const FRESH: Duration = Duration::from_secs(24 * 3600);
const RETRY: Duration = Duration::from_secs(3600);
/// At most this many kept; past it, they're all forgotten (and fetched again as needed).
const KEPT: usize = 2000;
/// How much of a page is read (its head is near the start), and of an icon.
const PAGE_BYTES: usize = 512 * 1024;
const ICON_BYTES: usize = 100 * 1024;
const TIMEOUT: Duration = Duration::from_secs(5);
const REDIRECTS: usize = 4;
/// Says what it is, and nothing about who's asking.
const AGENT: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) link preview";

/// Previews already fetched (or found to have none), by URL.
#[derive(Default)]
pub struct Previews {
    kept: Mutex<HashMap<String, (Instant, Option<LinkPreview>)>>,
}

impl Previews {
    /// What `url` is: kept, or fetched now.
    pub async fn get(&self, url: &str) -> Option<LinkPreview> {
        if let Some((at, p)) = self.kept.lock().unwrap_or_else(PoisonError::into_inner).get(url).cloned() {
            let fresh = if p.is_some() { FRESH } else { RETRY };
            if at.elapsed() < fresh {
                return p;
            }
        }
        let found = fetch(url).await;
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.len() >= KEPT {
            kept.clear();
        }
        kept.insert(url.to_string(), (Instant::now(), found.clone()));
        found
    }
}

async fn fetch(url: &str) -> Option<LinkPreview> {
    let mut start = Url::parse(url).ok()?;
    start.set_fragment(None);
    let (page, at, kind) = get(start, PAGE_BYTES, "text/html,application/xhtml+xml").await?;
    if !kind.contains("html") {
        return None;
    }
    let text = String::from_utf8_lossy(&page);
    let head = Head::read(&text);
    let host = at.host_str().unwrap_or_default().trim_start_matches("www.").to_string();
    let (title, site) = names(&head, &host);
    let mut icon = None;
    for href in head.icon_candidates() {
        let Ok(src) = at.join(&href) else { continue };
        if let Some(found) = icon_at(src).await {
            icon = Some(found);
            break;
        }
    }
    Some(LinkPreview { url: url.to_string(), title, site, icon })
}

/// The icon at `src`, as a `data:` URL, if it's an image of a sensible size.
async fn icon_at(src: Url) -> Option<String> {
    let (bytes, _, kind) = get(src, ICON_BYTES + 1, "image/*").await?;
    let kind = kind.split(';').next().unwrap_or_default().trim().to_string();
    let image = matches!(
        kind.as_str(),
        "image/png"
            | "image/x-icon"
            | "image/vnd.microsoft.icon"
            | "image/svg+xml"
            | "image/jpeg"
            | "image/gif"
            | "image/webp"
    );
    (image && !bytes.is_empty() && bytes.len() <= ICON_BYTES).then(|| format!("data:{kind};base64,{}", base64(&bytes)))
}

/// GET `url`, from the public internet only: each hop (redirects followed here, by hand) must be
/// http(s) without a password, to a name that resolves only to public addresses, and the
/// connection goes to exactly those addresses (a name can't resolve differently a moment later).
/// At most `limit` bytes of the body; with where it ended up and its content type.
async fn get(mut url: Url, limit: usize, accept: &str) -> Option<(Vec<u8>, Url, String)> {
    for _ in 0..=REDIRECTS {
        if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        let host = url.host_str()?.to_string();
        let port = url.port_or_known_default()?;
        let lookup = host.trim_start_matches('[').trim_end_matches(']').to_string();
        let addrs: Vec<SocketAddr> =
            tokio::time::timeout(TIMEOUT, tokio::net::lookup_host((lookup.as_str(), port))).await.ok()?.ok()?.collect();
        if addrs.is_empty() || !addrs.iter().all(|a| public(a.ip())) {
            return None;
        }
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(TIMEOUT)
            .resolve_to_addrs(&host, &addrs)
            .user_agent(AGENT)
            .build()
            .ok()?;
        let mut resp = client.get(url.clone()).header(ACCEPT, accept).send().await.ok()?;
        if resp.status().is_redirection() {
            let to = resp.headers().get(LOCATION)?.to_str().ok()?;
            url = url.join(to).ok()?;
            continue;
        }
        if !resp.status().is_success() {
            return None;
        }
        let kind = resp.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_lowercase();
        let mut body = Vec::new();
        while let Some(chunk) = resp.chunk().await.ok()? {
            body.extend_from_slice(&chunk);
            if body.len() >= limit {
                body.truncate(limit);
                break;
            }
        }
        return Some((body, url, kind));
    }
    None
}

/// An address on the public internet: not this machine, not a private or local network, not a
/// cloud's metadata address, not reserved.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.is_multicast()
                || o[0] == 0
                || (o[0] == 100 && (o[1] & 0xc0) == 64)
                || (o[0] == 192 && o[1] == 0 && o[2] == 0)
                || (o[0] == 198 && (o[1] & 0xfe) == 18)
                || o[0] >= 240)
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return public(IpAddr::V4(v4));
            }
            let s = v6.segments();
            // NAT64: an IPv4 address inside.
            if s[0] == 0x64 && s[1] == 0xff9b {
                let [a, b] = s[6].to_be_bytes();
                let [c, d] = s[7].to_be_bytes();
                return public(IpAddr::V4(std::net::Ipv4Addr::new(a, b, c, d)));
            }
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00
                || (s[0] & 0xffc0) == 0xfe80
                || (s[0] == 0x2001 && s[1] == 0x0db8))
        }
    }
}

/// What a page's head says about it.
#[derive(Debug, Default, PartialEq)]
struct Head {
    title: Option<String>,
    og_title: Option<String>,
    site_name: Option<String>,
    app_name: Option<String>,
    /// `(rel, href, sizes, type)` of each `<link>` that's an icon.
    icons: Vec<(String, String, String, String)>,
}

impl Head {
    fn read(html: &str) -> Head {
        let lower = html.to_ascii_lowercase();
        let end = lower.find("</head>").unwrap_or(html.len());
        let (html, lower) = (&html[..end], &lower[..end]);
        let mut head = Head::default();
        let mut at = 0;
        while let Some(i) = lower[at..].find('<') {
            let start = at + i + 1;
            let name_end = lower[start..]
                .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
                .map_or(lower.len(), |j| start + j);
            let name = &lower[start..name_end];
            let Some(close) = lower[name_end..].find('>').map(|j| name_end + j) else { break };
            let attrs = || attributes(&html[name_end..close]);
            match name {
                "title" if head.title.is_none() => {
                    let text_end = lower[close..].find("</title>").map_or(close, |j| close + j);
                    head.title = clean(&html[close + 1..text_end.max(close + 1)]);
                }
                "meta" => {
                    let a = attrs();
                    let key = a.get("property").or_else(|| a.get("name")).map(|k| k.to_ascii_lowercase());
                    let value = a.get("content").and_then(|c| clean(c));
                    match key.as_deref() {
                        Some("og:title") => head.og_title = head.og_title.take().or(value),
                        Some("og:site_name") => head.site_name = head.site_name.take().or(value),
                        Some("application-name") => head.app_name = head.app_name.take().or(value),
                        _ => {}
                    }
                }
                "link" => {
                    let a = attrs();
                    let rel = a.get("rel").map(|r| r.to_ascii_lowercase()).unwrap_or_default();
                    if rel.split_whitespace().any(|r| r == "icon" || r == "apple-touch-icon")
                        && let Some(href) = a.get("href").filter(|h| !h.trim().is_empty())
                    {
                        let get = |k: &str| a.get(k).cloned().unwrap_or_default().to_ascii_lowercase();
                        head.icons.push((rel.clone(), decode(href.trim()), get("sizes"), get("type")));
                    }
                }
                _ => {}
            }
            at = close + 1;
        }
        head
    }

    /// Where the icon may be, best first: a small PNG or SVG icon, any icon, the touch icon,
    /// then `/favicon.ico`.
    fn icon_candidates(&self) -> Vec<String> {
        let mut found: Vec<(u8, &str)> = self
            .icons
            .iter()
            .map(|(rel, href, sizes, kind)| {
                let small = ["16x16", "32x32", "48x48", "64x64", "96x96"].iter().any(|s| sizes.contains(s));
                let rank = if rel.contains("apple-touch-icon") {
                    3
                } else if kind.contains("svg") || href.ends_with(".svg") || small {
                    0
                } else if kind.contains("png") || href.ends_with(".png") {
                    1
                } else {
                    2
                };
                (rank, href.as_str())
            })
            .collect();
        found.sort_by_key(|(rank, _)| *rank);
        let mut out: Vec<String> = found.into_iter().map(|(_, h)| h.to_string()).collect();
        out.truncate(3);
        out.push("/favicon.ico".into());
        out
    }
}

/// A page's title and its site's name: the site's own name when it gives one, else the part of
/// its title after the last separator (`Terraform provider - Claude Docs`), else its host.
fn names(head: &Head, host: &str) -> (Option<String>, String) {
    let raw = head.og_title.clone().or_else(|| head.title.clone());
    let named = head.site_name.clone().or_else(|| head.app_name.clone());
    let mut title = raw.clone();
    let site = match named {
        Some(site) => {
            // "Page - Site": the site already says where it is.
            if let Some(t) = &raw {
                for sep in [" | ", " - ", " — ", " – ", " · ", " :: "] {
                    if let Some(page) = t.strip_suffix(&format!("{sep}{site}")) {
                        title = Some(page.trim().to_string());
                        break;
                    }
                }
            }
            site
        }
        None => match raw.as_deref().and_then(split_site) {
            Some((page, site)) => {
                title = Some(page);
                site
            }
            None => host.to_string(),
        },
    };
    let title = title.filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case(&site));
    (title, site)
}

/// `Page - Site` split at its last separator, when the site part is short.
fn split_site(title: &str) -> Option<(String, String)> {
    [" | ", " - ", " — ", " – ", " · "]
        .iter()
        .filter_map(|sep| title.rfind(sep).map(|i| (i, sep.len())))
        .max_by_key(|(i, _)| *i)
        .and_then(|(i, len)| {
            let (page, site) = (title[..i].trim(), title[i + len..].trim());
            (!page.is_empty() && !site.is_empty() && site.chars().count() <= 40)
                .then(|| (page.to_string(), site.to_string()))
        })
}

/// A tag's attributes (`name="value"`, `name='value'`, `name=value`, `name`), names lowercased.
fn attributes(s: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'/' {
            i += 1;
        }
        if start == i {
            i += 1;
            continue;
        }
        let name = s[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let vs = i + 1;
                let ve = s[vs..].find(q as char).map_or(s.len(), |j| vs + j);
                value = s[vs..ve].to_string();
                i = ve + 1;
            } else {
                let vs = i;
                while i < b.len() && !b[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = s[vs..i].to_string();
            }
        }
        out.entry(name).or_insert(value);
    }
    out
}

/// Text from HTML: entities decoded, whitespace collapsed, empty as none.
fn clean(s: &str) -> Option<String> {
    let text = decode(s).split_whitespace().collect::<Vec<_>>().join(" ");
    let text: String = text.chars().take(200).collect();
    (!text.is_empty()).then_some(text)
}

/// HTML's common entities, and numeric ones.
fn decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest[..rest.len().min(12)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let ch = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            "middot" => Some('·'),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (k, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if k <= chunk.len() {
                out.push(ABC[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_public_internet() {
        for private in
            ["127.0.0.1", "10.1.2.3", "192.168.1.1", "172.16.0.9", "169.254.169.254", "100.64.0.1", "0.0.0.0"]
        {
            assert!(!public(private.parse().unwrap()), "{private}");
        }
        for private in ["::1", "fe80::1", "fd00::1", "::ffff:127.0.0.1", "::ffff:10.0.0.1", "64:ff9b::a9fe:a9fe"] {
            assert!(!public(private.parse().unwrap()), "{private}");
        }
        assert!(public("104.18.32.7".parse().unwrap()));
        assert!(public("2606:4700::6810:2007".parse().unwrap()));
    }

    #[tokio::test]
    async fn never_this_machine_or_a_password() {
        assert!(get(Url::parse("http://127.0.0.1:9/").unwrap(), 100, "*/*").await.is_none());
        assert!(get(Url::parse("http://localhost/").unwrap(), 100, "*/*").await.is_none());
        assert!(get(Url::parse("https://user:pw@example.com/").unwrap(), 100, "*/*").await.is_none());
        assert!(get(Url::parse("file:///etc/passwd").unwrap(), 100, "*/*").await.is_none());
    }

    #[test]
    fn a_page_says_what_it_is_in_its_head() {
        let html = r#"<!doctype html><html><head>
            <meta charset="utf-8">
            <title>Terraform provider - Claude Docs</title>
            <meta property="og:title" content="Terraform provider &amp; more" />
            <meta property='og:site_name' content='Claude Platform Docs'>
            <link rel="apple-touch-icon" href="/apple.png">
            <link rel="icon" type="image/svg+xml" href="/favicon.svg">
            <link rel="shortcut icon" href="/favicon.ico">
            </head><body><title>not this</title></body></html>"#;
        let head = Head::read(html);
        assert_eq!(head.title.as_deref(), Some("Terraform provider - Claude Docs"));
        assert_eq!(head.og_title.as_deref(), Some("Terraform provider & more"));
        assert_eq!(head.site_name.as_deref(), Some("Claude Platform Docs"));
        assert_eq!(head.icon_candidates(), ["/favicon.svg", "/favicon.ico", "/apple.png", "/favicon.ico"]);
        let (title, site) = names(&head, "platform.claude.com");
        assert_eq!((title.as_deref(), site.as_str()), (Some("Terraform provider & more"), "Claude Platform Docs"));
    }

    #[test]
    fn the_site_from_the_title_or_the_host() {
        let head = |t: &str| Head { title: Some(t.into()), ..Head::default() };
        assert_eq!(
            names(&head("Terraform provider - Claude Docs"), "x.com"),
            (Some("Terraform provider".into()), "Claude Docs".into())
        );
        assert_eq!(names(&head("Pricing | Vercel"), "x.com"), (Some("Pricing".into()), "Vercel".into()));
        assert_eq!(names(&head("Just a title"), "example.com"), (Some("Just a title".into()), "example.com".into()));
        let named = Head { title: Some("Docs — Rust".into()), site_name: Some("Rust".into()), ..Head::default() };
        assert_eq!(names(&named, "x"), (Some("Docs".into()), "Rust".into()));
    }

    #[test]
    fn base64_as_everyone_writes_it() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }
}
