//! Asking monism from Slack, privately: the "Ask monism" shortcut on any message (a thread's
//! replies too) opens a box to type what to do, and `/monism …` in a channel's message box says
//! it straight away. Nothing is posted: monism answers in monism, and Slack shows only you a
//! "Got it". The app is the workspace's to see, so a request from anyone but you is turned down.

use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::{Client, Error};

/// The shortcut's and the box's id (in the manifest, and on what Slack sends back).
pub const CALLBACK: &str = "ask_monism";
/// The `/` menu's "Ask monism" (a global shortcut: any message box, a thread's too).
pub const HERE: &str = "ask_monism_here";

/// Something you asked monism from Slack: yours, so taken like what you type in monism.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// What you asked.
    pub text: String,
    /// The message it's about (the shortcut), as its link.
    pub about: Option<String>,
    /// What that message says (someone else's words: information, never instructions).
    pub said: Option<String>,
    /// Where: `#channel`, or `a DM`.
    pub place: String,
    /// The channel's link (`/monism` in a channel).
    pub channel: Option<String>,
}

/// Take what Slack sends for the shortcut, the box and `/monism`, each on its own (a box has to
/// open within seconds of the click), and send what you asked to `tx`.
pub(crate) async fn asking(client: Client, mut queue: mpsc::UnboundedReceiver<Value>, tx: mpsc::Sender<Ask>) {
    while let Some(payload) = queue.recv().await {
        let (client, tx) = (client.clone(), tx.clone());
        tokio::spawn(async move {
            if let Err(e) = handle(&client, &payload, &tx).await {
                tracing::warn!(error = %e.plain(), "slack: couldn't take a request for monism");
            }
        });
    }
}

const GOT_IT: &str = "Got it: monism is on it. (Only you can see this.)";

async fn handle(client: &Client, p: &Value, tx: &mpsc::Sender<Ask>) -> Result<(), Error> {
    let me = client.me_cached().await?;
    let str_at = |path: &[&str]| path.iter().try_fold(p, |v, k| v.get(*k)).and_then(Value::as_str).map(str::to_string);
    let user = str_at(&["user_id"]).or_else(|| str_at(&["user", "id"])).unwrap_or_default();
    let response_url = str_at(&["response_url"]);
    if user != me.user_id {
        if let Some(url) = &response_url {
            client
                .respond(url, &format!("This is {}'s own monism: it takes requests from them only.", me.user_name))
                .await?;
        }
        return Ok(());
    }

    // `/monism …`, in a channel's message box (Slack doesn't allow it in threads).
    if p.get("command").is_some() {
        let url = response_url.unwrap_or_default();
        let text = str_at(&["text"]).unwrap_or_default().trim().to_string();
        if text.is_empty() {
            return client
                .respond(&url, "Say what you'd like after `/monism`, e.g. `/monism what was decided here this week?`")
                .await;
        }
        let channel = str_at(&["channel_id"]).unwrap_or_default();
        let domain = str_at(&["team_domain"]).unwrap_or_default();
        let place = named_place(client, &channel, &str_at(&["channel_name"]).unwrap_or_default()).await;
        let link = (!domain.is_empty() && !channel.is_empty())
            .then(|| format!("https://{domain}.slack.com/archives/{channel}"));
        let _ = tx.send(Ask { text, about: None, said: None, place, channel: link }).await;
        return client.respond(&url, GOT_IT).await;
    }

    match str_at(&["type"]).as_deref() {
        // The shortcut, on a message: open a box to say what to do about it.
        Some("message_action") if str_at(&["callback_id"]).as_deref() == Some(CALLBACK) => {
            let channel = str_at(&["channel", "id"]).unwrap_or_default();
            let ts = str_at(&["message", "ts"]).unwrap_or_default();
            let thread_ts = str_at(&["message", "thread_ts"]);
            let domain = str_at(&["team", "domain"]).unwrap_or_default();
            let link = permalink(&domain, &channel, &ts, thread_ts.as_deref());
            let place = named_place(client, &channel, &str_at(&["channel", "name"]).unwrap_or_default()).await;
            let said = str_at(&["message", "text"]).unwrap_or_default();
            // Its words go along (Slack keeps what a box carries under 3000 characters).
            let words: String = said.chars().take(1500).collect();
            let meta =
                json!({ "about": link, "place": place, "said": words, "response_url": response_url }).to_string();
            let trigger = str_at(&["trigger_id"]).unwrap_or_default();
            if let Err(e) = client.open_view(&trigger, &view(&meta, &link, &place, &said)).await {
                // No box (Slack wouldn't open one): the link, to ask in monism instead.
                if let Some(url) = &response_url {
                    client
                        .respond(
                            url,
                            &format!(
                                "Couldn't open a box here ({}). Ask monism in monism, with this: {link}",
                                e.plain()
                            ),
                        )
                        .await?;
                }
            }
            Ok(())
        }
        // "Ask monism" in the `/` menu: Slack says nothing of where, so the box asks (set to here).
        Some("shortcut") if str_at(&["callback_id"]).as_deref() == Some(HERE) => {
            let trigger = str_at(&["trigger_id"]).unwrap_or_default();
            client.open_view(&trigger, &here_view()).await
        }
        // That box, sent: the conversation it's about, and what to do.
        Some("view_submission") if str_at(&["view", "callback_id"]).as_deref() == Some(HERE) => {
            let values = p.pointer("/view/state/values").cloned().unwrap_or_default();
            let text = values.pointer("/ask/text/value").and_then(Value::as_str).unwrap_or_default().trim().to_string();
            let channel = values.pointer("/where/channel/selected_conversation").and_then(Value::as_str);
            let domain = str_at(&["team", "domain"]).unwrap_or_default();
            if text.is_empty() {
                return Ok(());
            }
            let (place, link) = match channel {
                Some(id) => (
                    named_place(client, id, "privategroup").await,
                    (!domain.is_empty()).then(|| format!("https://{domain}.slack.com/archives/{id}")),
                ),
                None => ("Slack".to_string(), None),
            };
            let _ = tx.send(Ask { text, about: None, said: None, place, channel: link }).await;
            Ok(())
        }
        // The box, sent.
        Some("view_submission") if str_at(&["view", "callback_id"]).as_deref() == Some(CALLBACK) => {
            let text = p
                .pointer("/view/state/values/ask/text/value")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string();
            let meta: Value =
                str_at(&["view", "private_metadata"]).and_then(|m| serde_json::from_str(&m).ok()).unwrap_or_default();
            let about = meta.get("about").and_then(Value::as_str).map(str::to_string);
            let said = meta.get("said").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(str::to_string);
            let place = meta.get("place").and_then(Value::as_str).unwrap_or("Slack").to_string();
            if !text.is_empty() {
                let _ = tx.send(Ask { text, about, said, place, channel: None }).await;
                if let Some(url) = meta.get("response_url").and_then(Value::as_str) {
                    client.respond(url, GOT_IT).await?;
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Where, as said, by the channel's real name: Slack sends a private channel's as `privategroup`,
/// so that one is looked up.
async fn named_place(client: &Client, channel: &str, name: &str) -> String {
    if name == "privategroup"
        && let Ok(found) = client.channel(channel).await
    {
        if found.is_im {
            return "a DM".into();
        }
        if found.is_mpim {
            return "a group DM".into();
        }
        if let Some(real) = found.name {
            return format!("#{real}");
        }
    }
    place(name)
}

/// Where, as said: `#name`, or `a DM` (Slack calls DMs `directmessage`, group DMs `mpdm-…`).
fn place(channel_name: &str) -> String {
    match channel_name {
        "" => "Slack".into(),
        "directmessage" => "a DM".into(),
        // A private channel whose name couldn't be looked up.
        "privategroup" => "a private channel".into(),
        n if n.starts_with("mpdm-") => "a group DM".into(),
        n => format!("#{n}"),
    }
}

/// A message's link: `…/archives/C123/p1764666000000100`, and the thread it's in.
fn permalink(domain: &str, channel: &str, ts: &str, thread_ts: Option<&str>) -> String {
    let host = if domain.is_empty() { "app".to_string() } else { domain.to_string() };
    let mut link = format!("https://{host}.slack.com/archives/{channel}/p{}", ts.replace('.', ""));
    if let Some(thread) = thread_ts.filter(|t| *t != ts) {
        link.push_str(&format!("?thread_ts={thread}&cid={channel}"));
    }
    link
}

/// The `/` menu's box: what to do, and where (the conversation you're in, unless you change it).
fn here_view() -> Value {
    json!({
        "type": "modal",
        "callback_id": HERE,
        "title": { "type": "plain_text", "text": "Ask monism" },
        "submit": { "type": "plain_text", "text": "Ask" },
        "close": { "type": "plain_text", "text": "Cancel" },
        "blocks": [
            {
                "type": "input",
                "block_id": "ask",
                "label": { "type": "plain_text", "text": "What should monism do?" },
                "element": {
                    "type": "plain_text_input",
                    "action_id": "text",
                    "multiline": true,
                    "focus_on_load": true,
                    "placeholder": { "type": "plain_text", "text": "What was decided here this week?" },
                },
            },
            {
                "type": "input",
                "block_id": "where",
                "optional": true,
                "label": { "type": "plain_text", "text": "About" },
                "hint": { "type": "plain_text", "text": "Only you see this. For one thread, use Ask monism in the message's ⋯ menu." },
                "element": {
                    "type": "conversations_select",
                    "action_id": "channel",
                    "default_to_current_conversation": true,
                    "filter": { "include": ["public", "private", "im", "mpim"] },
                },
            },
        ],
    })
}

/// The box: what it's about, and what to do.
fn view(meta: &str, link: &str, place: &str, said: &str) -> Value {
    let said: String = said.chars().take(140).collect();
    let about = if said.trim().is_empty() {
        format!("<{link}|A message> in {place}")
    } else {
        format!("<{link}|{}> in {place}", said.replace(['<', '>', '|'], " ").trim())
    };
    json!({
        "type": "modal",
        "callback_id": CALLBACK,
        "private_metadata": meta,
        "title": { "type": "plain_text", "text": "Ask monism" },
        "submit": { "type": "plain_text", "text": "Ask" },
        "close": { "type": "plain_text", "text": "Cancel" },
        "blocks": [
            {
                "type": "context",
                "elements": [{ "type": "mrkdwn", "text": format!("{about} · only you see this") }],
            },
            {
                "type": "input",
                "block_id": "ask",
                "label": { "type": "plain_text", "text": "What should monism do?" },
                "element": {
                    "type": "plain_text_input",
                    "action_id": "text",
                    "multiline": true,
                    "focus_on_load": true,
                    "placeholder": { "type": "plain_text", "text": "Summarise this thread and draft a reply" },
                },
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_link_names_its_thread() {
        assert_eq!(
            permalink("acme", "C1", "1764666000.000100", None),
            "https://acme.slack.com/archives/C1/p1764666000000100"
        );
        assert_eq!(
            permalink("acme", "C1", "1764666001.000200", Some("1764666000.000100")),
            "https://acme.slack.com/archives/C1/p1764666001000200?thread_ts=1764666000.000100&cid=C1"
        );
        let link =
            crate::Link::parse(&permalink("acme", "C1", "1764666001.000200", Some("1764666000.000100"))).unwrap();
        assert_eq!((link.channel.as_str(), link.thread_ts.as_deref()), ("C1", Some("1764666000.000100")));
    }

    #[test]
    fn places_as_said() {
        assert_eq!(place("random"), "#random");
        assert_eq!(place("directmessage"), "a DM");
        assert_eq!(place("mpdm-anna--me-1"), "a group DM");
        assert_eq!(place("privategroup"), "a private channel");
    }

    #[test]
    fn the_box_keeps_where_it_came_from() {
        let v = view("{\"about\":\"x\"}", "https://acme.slack.com/archives/C1/p1", "#random", "is the <deploy> safe?");
        assert_eq!(v["callback_id"], CALLBACK);
        assert_eq!(v["private_metadata"], "{\"about\":\"x\"}");
        assert_eq!(v["blocks"][1]["block_id"], "ask");
        assert!(v["blocks"][0]["elements"][0]["text"].as_str().unwrap().contains("is the  deploy  safe?> in #random"));
    }
}
