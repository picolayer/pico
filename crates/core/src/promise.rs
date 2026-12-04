//! Promises you make in Slack ("will do today", "I'll check the aggregate", "let me look"):
//! monism keeps track of them, so nothing you said you'd do slips. This only spots what might be
//! one, cheaply, so the lead isn't asked about every message you write; the lead decides whether
//! it is, and when it's due.

/// Phrases that commit you to doing something, matched on whole words (lowercase, `’` as `'`).
const PHRASES: [&str; 22] = [
    "i'll",
    "ill check",
    "ill look",
    "i will",
    "will do",
    "will check",
    "will look",
    "will send",
    "will fix",
    "will get",
    "will take",
    "will share",
    "will update",
    "will follow up",
    "let me check",
    "let me look",
    "let me see",
    "let me find",
    "let me ask",
    "on it",
    "get back to you",
    "i can take",
];

/// Whether `text` (a message you wrote) may promise something.
pub fn looks_like(text: &str) -> bool {
    let words: Vec<String> = text
        .to_lowercase()
        .replace(['’', '‘'], "'")
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.trim_matches('\'').to_string())
        .collect();
    let text = format!(" {} ", words.join(" "));
    PHRASES.iter().any(|p| text.contains(&format!(" {p} ")))
}

#[cfg(test)]
mod tests {
    use super::looks_like;

    #[test]
    fn promises_are_spotted() {
        for said in [
            "will do today",
            "Will do!",
            "I'll check the Shock Score aggregate in prod",
            "ok, I’ll look tomorrow",
            "let me look into it",
            "On it.",
            "I will send it over after lunch",
            "I can take this one",
            "sure, will get back to you by EOD",
        ] {
            assert!(looks_like(said), "{said}");
        }
    }

    #[test]
    fn other_messages_are_not() {
        for said in ["thanks!", "lgtm", "can you check it?", "it's on it's way", "deployed", "will you do it?", "onit"]
        {
            assert!(!looks_like(said), "{said}");
        }
    }
}
