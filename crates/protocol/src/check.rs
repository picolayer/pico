//! What the hub checks of the text it's sent, in one place: each check names the field in the
//! sentence it gives back, so a refusal says what to fix.

use crate::{MAX_TEXT, Text};

/// The longest names (a person's, a project's, who said a message), in characters.
pub const MAX_NAME: usize = 200;
/// The longest ids and sources (`slack`, an option's id), in characters.
pub const MAX_ID: usize = 100;
/// The longest titles (a card's, a PR's, a person's job), in characters.
pub const MAX_TITLE: usize = 300;
/// The longest summary on a card's row, in characters.
pub const MAX_SUMMARY: usize = 500;
/// The longest short texts (why a suggestion, a fact's value), in characters.
pub const MAX_SHORT: usize = 2_000;
/// The longest link, in characters.
pub const MAX_URL: usize = 2_048;

/// One line of text: not blank, at most `max` characters, with no control characters and none
/// that turn the direction of what follows (U+202A–U+202E, U+2066–U+2069): those make a name or a
/// link read as something it isn't.
pub fn line(field: &str, value: &str, max: usize) -> Result<(), String> {
    short(field, value, max, |c| c.is_control())
}

/// A few lines of text: as [`line`], but line breaks and tabs are fine.
pub fn text(field: &str, value: &str, max: usize) -> Result<(), String> {
    short(field, value, max, |c| c.is_control() && !matches!(c, '\n' | '\t'))
}

/// A web page's address: `https://` or `http://`, one line of at most [`MAX_URL`]. Nothing else
/// opens from a card.
pub fn url(field: &str, value: &str) -> Result<(), String> {
    line(field, value, MAX_URL)?;
    if value.starts_with("https://") || value.starts_with("http://") {
        Ok(())
    } else {
        Err(format!("{field} isn't a web page"))
    }
}

/// A file's name, without its folder: one line of at most [`MAX_FILE_NAME`](crate::MAX_FILE_NAME)
/// characters, no `/` or `\`, and not `.` or `..`. A dotfile (`.env`) is a name like any other.
pub fn file_name(field: &str, value: &str) -> Result<(), String> {
    line(field, value, crate::MAX_FILE_NAME)?;
    if value.contains(['/', '\\']) || value.chars().all(|c| c == '.') {
        return Err(format!("{field} is a name, not a path"));
    }
    Ok(())
}

/// Free text of any length up to [`MAX_TEXT`] bytes, sent whole (the hub keeps what's long as a
/// file and sends a preview of it), and not blank. Kept as it was: quoted, so not checked for
/// what it holds.
pub fn body(field: &str, value: &Text) -> Result<(), String> {
    match value {
        Text::Whole(t) if t.trim().is_empty() => Err(format!("{field} is blank")),
        Text::Whole(t) if t.len() > MAX_TEXT => Err(format!("{field} is more than {} MB", MAX_TEXT >> 20)),
        Text::Whole(_) => Ok(()),
        Text::Kept { .. } => Err(format!("{field} is sent whole, not as a preview")),
    }
}

fn short(field: &str, value: &str, max: usize, bad: impl Fn(char) -> bool) -> Result<(), String> {
    if value.trim().is_empty() || value.chars().count() > max {
        return Err(format!("{field} is 1 to {max} characters"));
    }
    if value.chars().any(|c| bad(c) || is_direction(c)) {
        return Err(format!("{field} holds a control or direction character"));
    }
    Ok(())
}

/// The characters that override or isolate the direction of the text after them.
fn is_direction(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    #[test]
    fn a_line_is_refused_blank_too_long_or_holding_a_control_or_direction_character() {
        assert_eq!(line("a name", "Ana", 3), Ok(()));
        assert_eq!(line("a name", "Anna", 3), Err("a name is 1 to 3 characters".into()));
        assert_eq!(line("a name", "ééé", 3), Ok(()), "characters, not bytes");
        assert!(line("a name", "  ", 3).is_err());
        for bad in ["a\nb", "a\tb", "a\u{0}b", "a\u{7f}b", "pay\u{202E}gpj.exe", "a\u{2066}b\u{2069}"] {
            assert_eq!(
                line("a name", bad, 100),
                Err("a name holds a control or direction character".into()),
                "{bad:?}"
            );
        }
        assert_eq!(text("why", "one\ntwo\tthree", 100), Ok(()));
        assert!(text("why", "one\u{202E}two", 100).is_err());
        assert!(text("why", "one\rtwo", 100).is_err());
    }

    #[test]
    fn a_url_is_a_web_page_of_at_most_2048_characters() {
        assert_eq!(url("its url", "https://example.com"), Ok(()));
        assert_eq!(url("its url", "javascript:1"), Err("its url isn't a web page".into()));
        assert!(url("its url", &format!("https://e.com/{}", "a".repeat(MAX_URL))).is_err());
        assert!(url("its url", "https://e.com/\u{202E}").is_err());
    }

    #[test]
    fn a_body_is_sent_whole_and_not_blank() {
        assert_eq!(body("a message's text", &"hi".into()), Ok(()));
        assert!(body("a message's text", &" \n".into()).is_err());
        assert!(body("a message's text", &"a".repeat(MAX_TEXT + 1).into()).is_err());
        let preview = Text::kept("hi", "0".repeat(64).parse().unwrap());
        assert_eq!(body("a message's text", &preview), Err("a message's text is sent whole, not as a preview".into()));
    }
}
