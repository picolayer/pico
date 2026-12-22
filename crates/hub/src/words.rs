//! An agent's words, made fit for a card: a card refuses control and direction-changing
//! characters and texts past their limits, and a card must go up whatever an agent wrote.

/// `s` on one line, its runs of spaces and breaks one space, at most `max` characters (cut with an
/// ellipsis). `None` when nothing's left to say.
pub fn line(s: &str, max: usize) -> Option<String> {
    let mut out = String::new();
    for word in s.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()) {
        let word: String = word.chars().filter(|c| !turns(*c)).collect();
        if word.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&word);
    }
    (!out.is_empty()).then(|| cut(&out, max))
}

/// `s` in its own lines, without what a card refuses, at most `max` characters.
pub fn lines(s: &str, max: usize) -> Option<String> {
    let clean: String = s.chars().filter(|c| !turns(*c) && (!c.is_control() || matches!(c, '\n' | '\t'))).collect();
    let clean = clean.trim();
    (!clean.is_empty()).then(|| cut(clean, max))
}

/// At most `max` characters of `s`, an ellipsis the last of them when it was longer.
fn cut(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        None => s.to_string(),
        Some(_) => s.chars().take(max.saturating_sub(1)).chain(['…']).collect(),
    }
}

/// The characters that turn the direction of the text after them.
fn turns(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// `s` as part of a folder's or a branch's name: lower-case letters, digits and single dashes, at
/// most 40 characters (`Fix the flaky test!` is `fix-the-flaky-test`).
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().flat_map(char::to_lowercase) {
        if out.len() >= 40 {
            break;
        }
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    if out.is_empty() { "work".into() } else { out.into() }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    #[test]
    fn an_agent_s_words_fit_on_a_card_s_line() {
        assert_eq!(line("  Fixed\n\tthe   test\u{7} ", 100).unwrap(), "Fixed the test");
        assert_eq!(line("abc\u{202E}def", 100).unwrap(), "abcdef");
        assert_eq!(line(&"é".repeat(9), 5).unwrap(), "éééé…");
        assert_eq!(line(" \n\u{202E} ", 100), None);
        assert_eq!(lines("one\ntwo\u{0}\n", 100).unwrap(), "one\ntwo");
    }

    #[test]
    fn a_title_makes_a_folder_s_name() {
        assert_eq!(slug("Fix the flaky test!"), "fix-the-flaky-test");
        assert_eq!(slug("../../etc/passwd"), "etc-passwd");
        assert_eq!(slug("Исправить тест"), "work");
        assert!(slug(&"long word ".repeat(20)).len() <= 40);
    }
}
