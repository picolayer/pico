//! Free text that can be long (a message, a card's paragraph): whole while it's short, and past
//! [`INLINE_TEXT`] kept by the hub as a file, the view carrying its start and where the rest is.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// The longest text sent whole in events and views, in bytes: longer, the hub keeps it as a file.
pub const INLINE_TEXT: usize = 4_096;
/// The longest text the hub takes, in bytes.
pub const MAX_TEXT: usize = 1 << 20;
/// How much of a kept text the view carries, in characters.
pub const PREVIEW: usize = 1_000;

/// Free text: whole (a JSON string, as every text was before long ones were kept), or kept by the
/// hub as a file, `{preview, hash, bytes}`, its whole from `GET /v1/texts/{hash}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Text {
    Whole(Arc<str>),
    Kept {
        /// Its first [`PREVIEW`] characters.
        preview: Arc<str>,
        /// What names the file it's in: the SHA-256 of the whole text.
        hash: TextHash,
        /// How long the whole text is, in bytes of UTF-8.
        bytes: usize,
    },
}

impl Text {
    /// `whole`, kept as the file named `hash`: its start, and where the rest is.
    pub fn kept(whole: &str, hash: TextHash) -> Text {
        let end = whole.char_indices().nth(PREVIEW).map_or(whole.len(), |(i, _)| i);
        Text::Kept { preview: whole[..end].into(), hash, bytes: whole.len() }
    }

    /// What the view shows of it: the whole text, or the start of a kept one.
    pub fn preview(&self) -> &str {
        match self {
            Text::Whole(t) => t,
            Text::Kept { preview, .. } => preview,
        }
    }

    /// The text, if it's all here.
    pub fn whole(&self) -> Option<&str> {
        match self {
            Text::Whole(t) => Some(t),
            Text::Kept { .. } => None,
        }
    }
}

impl From<&str> for Text {
    fn from(t: &str) -> Text {
        Text::Whole(t.into())
    }
}

impl From<String> for Text {
    fn from(t: String) -> Text {
        Text::Whole(t.into())
    }
}

impl From<Arc<str>> for Text {
    fn from(t: Arc<str>) -> Text {
        Text::Whole(t)
    }
}

/// The SHA-256 of a kept text, in lowercase hex: the name of its file, and its path in the API.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextHash(Arc<str>);

/// A string that isn't a [`TextHash`] or a [`FileHash`](crate::FileHash).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAHash(pub String);

impl fmt::Display for NotAHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} isn't a hash: 64 lowercase hex digits", self.0)
    }
}

impl std::error::Error for NotAHash {}

impl FromStr for TextHash {
    type Err = NotAHash;

    fn from_str(s: &str) -> Result<TextHash, NotAHash> {
        if is_sha256(s) { Ok(TextHash(s.into())) } else { Err(NotAHash(s.into())) }
    }
}

/// A SHA-256 as the hub writes it: 64 lowercase hex digits. Nothing else, so a hash is safe as a
/// file's name and in a path.
pub(crate) fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl fmt::Display for TextHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for TextHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for TextHash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<TextHash, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    fn hash() -> TextHash {
        "ab".repeat(32).parse().unwrap()
    }

    #[test]
    fn a_text_reads_as_a_string_while_whole_and_as_its_preview_and_hash_when_kept() {
        let whole: Text = serde_json::from_str("\"hi\"").unwrap();
        assert_eq!(whole, Text::from("hi"));
        assert_eq!(serde_json::to_string(&whole).unwrap(), "\"hi\"");
        let kept = Text::kept("hello", hash());
        let json = serde_json::to_value(&kept).unwrap();
        assert_eq!(json, serde_json::json!({"preview": "hello", "hash": "ab".repeat(32), "bytes": 5}));
        assert_eq!(serde_json::from_value::<Text>(json).unwrap(), kept);
        assert_eq!((kept.preview(), kept.whole()), ("hello", None));
    }

    #[test]
    fn a_preview_is_the_first_characters_whatever_their_bytes() {
        let long = "é".repeat(PREVIEW + 10);
        let Text::Kept { preview, bytes, .. } = Text::kept(&long, hash()) else { panic!() };
        assert_eq!((preview.chars().count(), bytes), (PREVIEW, long.len()));
    }

    #[test]
    fn a_hash_is_64_lowercase_hex_digits_and_nothing_else() {
        for bad in ["", "ab", &"AB".repeat(32), &"zz".repeat(32), &format!("../{}", "a".repeat(61))] {
            assert!(bad.parse::<TextHash>().is_err(), "{bad}");
            assert!(
                serde_json::from_value::<Text>(serde_json::json!({"preview": "", "hash": bad, "bytes": 1})).is_err()
            );
        }
    }
}
