//! Slack's message markup (`<@U1>`, `<#C1|name>`, `<!here>`, `<url|label>`, `&lt;`) to plain text.
//!
//! Two steps so the cleaning stays pure: [`refs`] lists the ids that need a lookup, the caller
//! resolves them (users.info, conversations.info), and [`clean`] rewrites the text with the names.

use std::collections::HashMap;

/// Ids a text refers to that need a name from Slack.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Refs {
    /// From `<@U…>` / `<@U…|label>`.
    pub users: Vec<String>,
    /// From `<#C…>` without a label.
    pub channels: Vec<String>,
    /// From `<!subteam^S…>` without a label: a user group (`@infrastructure-team`).
    pub groups: Vec<String>,
}

/// The user and channel ids in `text` that [`clean`] would like names for.
pub(crate) fn refs(text: &str) -> Refs {
    let mut refs = Refs::default();
    for piece in pieces(text) {
        let Piece::Tag(inner) = piece else { continue };
        let (target, label) = split_label(inner);
        if let Some(id) = target.strip_prefix('@') {
            if !id.is_empty() && !refs.users.iter().any(|u| u == id) {
                refs.users.push(id.to_string());
            }
        } else if let Some(id) = target.strip_prefix('#')
            && label.is_none()
            && !id.is_empty()
            && !refs.channels.iter().any(|c| c == id)
        {
            refs.channels.push(id.to_string());
        } else if let Some(id) = target.strip_prefix("!subteam^")
            && label.is_none()
            && !id.is_empty()
            && !refs.groups.iter().any(|g| g == id)
        {
            refs.groups.push(id.to_string());
        }
    }
    refs
}

/// `text` with Slack's markup replaced:
/// `<@U1>`/`<@U1|x>` → `@Name`, `<#C1|name>` → `#name`, `<!here>` → `@here`,
/// `<!subteam^S1|@team>` → `@team`, `<https://x|label>` → `[label](https://x)`, `<https://x>` → `https://x`,
/// and `&lt;` `&gt;` `&amp;` unescaped. [`Names`] maps ids to names (without `@`/`#`); unknown
/// ids fall back to the tag's label, else the id.
pub(crate) fn clean(text: &str, names: &Names) -> String {
    let mut out = String::with_capacity(text.len());
    for piece in pieces(text) {
        match piece {
            Piece::Text(t) => out.push_str(&unescape(t)),
            Piece::Tag(inner) => tag(&mut out, inner, names),
        }
    }
    out
}

/// What the ids in a text are called: people, channels and user groups (their handles).
#[derive(Debug, Default)]
pub(crate) struct Names {
    pub users: HashMap<String, String>,
    pub channels: HashMap<String, String>,
    pub groups: HashMap<String, String>,
}

fn tag(out: &mut String, inner: &str, names: &Names) {
    let Names { users, channels, groups } = names;
    let (target, label) = split_label(inner);
    if let Some(id) = target.strip_prefix('@') {
        match (users.get(id), label) {
            (Some(name), _) => out.push_str(&format!("@{name}")),
            (None, Some(label)) => at(out, &unescape(label)),
            (None, None) => out.push_str(&format!("@{id}")),
        }
    } else if let Some(id) = target.strip_prefix('#') {
        match (label, channels.get(id)) {
            (Some(label), _) => out.push_str(&format!("#{}", unescape(label))),
            (None, Some(name)) => out.push_str(&format!("#{name}")),
            (None, None) => out.push_str(&format!("#{id}")),
        }
    } else if let Some(special) = target.strip_prefix('!') {
        match special {
            "here" | "channel" | "everyone" => out.push_str(&format!("@{special}")),
            _ => match label {
                // A user group we know: its handle (`<!subteam^S1>` is how Slack writes them).
                _ if special.strip_prefix("subteam^").is_some_and(|id| groups.contains_key(id)) => {
                    let id = special.trim_start_matches("subteam^");
                    at(out, &groups[id]);
                }
                // `<!subteam^S1|@team>`, `<!date^…|Feb 18>`: the label is what Slack shows.
                Some(label) if special.starts_with("subteam^") => at(out, &unescape(label)),
                Some(label) => out.push_str(&unescape(label)),
                None => {
                    let id = special.split('^').nth(1).unwrap_or(special);
                    out.push_str(&format!("@{id}"));
                }
            },
        }
    } else {
        let url = unescape(target);
        match label.map(unescape) {
            Some(label) if label != url => out.push_str(&format!("[{label}]({url})")),
            _ => out.push_str(&url),
        }
    }
}

/// `@label`, without doubling an `@` the label already has.
fn at(out: &mut String, label: &str) {
    if !label.starts_with('@') {
        out.push('@');
    }
    out.push_str(label);
}

/// `target|label` → (target, Some(label)); an empty label counts as none.
fn split_label(inner: &str) -> (&str, Option<&str>) {
    match inner.split_once('|') {
        Some((target, label)) if !label.is_empty() => (target, Some(label)),
        Some((target, _)) => (target, None),
        None => (inner, None),
    }
}

enum Piece<'a> {
    Text(&'a str),
    /// The inside of `<…>`.
    Tag(&'a str),
}

/// Splits text into plain runs and `<…>` tags. Slack escapes literal `<` and `>` as `&lt;` `&gt;`,
/// so a `<` always opens a tag; one without a closing `>` stays text.
fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        let Some(len) = rest[open + 1..].find('>') else { break };
        if open > 0 {
            pieces.push(Piece::Text(&rest[..open]));
        }
        pieces.push(Piece::Tag(&rest[open + 1..open + 1 + len]));
        rest = &rest[open + 1 + len + 1..];
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest));
    }
    pieces
}

/// `&lt;` `&gt;` `&amp;` → `<` `>` `&`, in one pass (so `&amp;lt;` becomes `&lt;`).
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let (ch, len) = if rest.starts_with("&lt;") {
            ('<', 4)
        } else if rest.starts_with("&gt;") {
            ('>', 4)
        } else if rest.starts_with("&amp;") {
            ('&', 5)
        } else {
            ('&', 1)
        };
        out.push(ch);
        rest = &rest[len..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Names {
        let users =
            HashMap::from([("U1".to_string(), "Ada Lovelace".to_string()), ("U2".to_string(), "bob".to_string())]);
        let channels = HashMap::from([("C9".to_string(), "general".to_string())]);
        let groups = HashMap::from([("S4".to_string(), "infrastructure-team".to_string())]);
        Names { users, channels, groups }
    }

    fn c(text: &str) -> String {
        clean(text, &names())
    }

    #[test]
    fn users() {
        assert_eq!(c("hi <@U1>, ask <@U2|bobby>"), "hi @Ada Lovelace, ask @bob");
        assert_eq!(c("<@U404|ghost> and <@U405>"), "@ghost and @U405");
    }

    #[test]
    fn channels() {
        assert_eq!(c("see <#C1|incidents>"), "see #incidents");
        assert_eq!(c("see <#C9> and <#C9|>"), "see #general and #general");
        assert_eq!(c("see <#C404>"), "see #C404");
    }

    #[test]
    fn specials() {
        assert_eq!(c("<!here> <!channel> <!everyone|everyone>"), "@here @channel @everyone");
        assert_eq!(c("ping <!subteam^S1|@oncall> and <!subteam^S2|devs>"), "ping @oncall and @devs");
        assert_eq!(c("<!subteam^S3>"), "@S3");
        assert_eq!(c("<!subteam^S4> can you look?"), "@infrastructure-team can you look?", "a group we know");
        assert_eq!(c("due <!date^1392734382^{date}|Feb 18, 2014>"), "due Feb 18, 2014");
    }

    #[test]
    fn links() {
        assert_eq!(c("<https://x.io/a?b=1&amp;c=2|the doc>"), "[the doc](https://x.io/a?b=1&c=2)");
        assert_eq!(c("go to <https://x.io>"), "go to https://x.io");
        assert_eq!(c("<mailto:a@b.co|a@b.co>"), "[a@b.co](mailto:a@b.co)");
        assert_eq!(c("<https://x.io|https://x.io>"), "https://x.io");
    }

    #[test]
    fn unescapes_after_tags() {
        assert_eq!(c("a &lt;b&gt; &amp; c"), "a <b> & c");
        assert_eq!(c("&amp;lt; stays &amp;lt;"), "&lt; stays &lt;");
        assert_eq!(c("AT&T & co"), "AT&T & co");
        // A resolved name is taken as is, never unescaped.
        let users = HashMap::from([("U7".to_string(), "R&amp;D bot".to_string())]);
        assert_eq!(clean("<@U7>", &Names { users, ..Names::default() }), "@R&amp;D bot");
    }

    #[test]
    fn unclosed_tag_is_text() {
        assert_eq!(c("1 <@U1> < 2"), "1 @Ada Lovelace < 2");
        assert_eq!(c("trailing <"), "trailing <");
        assert_eq!(c(""), "");
        assert_eq!(c("üñí <@U1> ✓"), "üñí @Ada Lovelace ✓");
    }

    #[test]
    fn lists_refs_to_resolve() {
        let r = refs("<@U1> <@U2|b> <@U1> <#C1|named> <#C2> <#C2|> <!here> <!subteam^S4> <https://x>");
        assert_eq!(
            r,
            Refs { users: vec!["U1".into(), "U2".into()], channels: vec!["C2".into()], groups: vec!["S4".into()] }
        );
    }
}
