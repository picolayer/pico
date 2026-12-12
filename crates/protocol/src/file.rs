//! Files you attach to what you say (a screenshot, a recording, a document, long pasted text):
//! uploaded to the hub first, kept as a file named by its SHA-256, then named by that hash in
//! what you say.

use crate::check;
use crate::text::{NotAHash, is_sha256};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// The largest file the hub takes, in bytes: 1 GiB, room for a screen recording.
pub const MAX_FILE: u64 = 1 << 30;
/// The longest file name, in characters.
pub const MAX_FILE_NAME: usize = 255;
/// The most files, and the most people and things mentioned, in one thing you say.
pub const MAX_FILES: usize = 20;
pub const MAX_MENTIONS: usize = 20;
/// The media type of a file whose type isn't known.
pub const OCTET_STREAM: &str = "application/octet-stream";
/// The longest media type, in bytes.
const MAX_MEDIA_TYPE: usize = 255;

/// The SHA-256 of a kept file, in lowercase hex: its name in the hub's `files/`, and its path in
/// the API.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileHash(Arc<str>);

impl FromStr for FileHash {
    type Err = NotAHash;

    fn from_str(s: &str) -> Result<FileHash, NotAHash> {
        if is_sha256(s) { Ok(FileHash(s.into())) } else { Err(NotAHash(s.into())) }
    }
}

impl fmt::Display for FileHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for FileHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for FileHash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<FileHash, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(serde::de::Error::custom)
    }
}

/// A file attached to what you say: which kept file, and what it was called and is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub hash: FileHash,
    /// Its name where it came from, without the folder: `screenshot.png`.
    pub name: Arc<str>,
    /// How long it is, in bytes.
    pub bytes: u64,
    /// Its media type, `image/png` ([`OCTET_STREAM`] when not known): what it is to show, not to
    /// trust (downloads are always sent as bytes).
    #[serde(rename = "type")]
    pub kind: Arc<str>,
}

impl Attachment {
    /// What's wrong with it, if anything (whether the file is kept is the hub's to say).
    pub fn problem(&self) -> Option<String> {
        self.check().err()
    }

    fn check(&self) -> Result<(), String> {
        check::file_name("a file's name", &self.name)?;
        if media_type(Some(&self.kind))? != self.kind {
            return Err(format!("{:?} isn't a media type as the hub writes it (lowercase, no parameters)", self.kind));
        }
        if self.bytes > MAX_FILE {
            return Err(format!("a file is at most {} GB", MAX_FILE >> 30));
        }
        Ok(())
    }
}

/// The media type `value` (a `Content-Type`) names, as the hub keeps it: `type/subtype` in
/// lowercase, its parameters (`; charset=…`) dropped; none or blank is [`OCTET_STREAM`]. Each part
/// is letters, digits and `+.-_`, so a type can't smuggle anything into a header.
pub fn media_type(value: Option<&str>) -> Result<Arc<str>, String> {
    let essence = value.and_then(|v| v.split(';').next()).map(str::trim).unwrap_or_default();
    if essence.is_empty() {
        return Ok(OCTET_STREAM.into());
    }
    let token = |s: &str| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-' | b'_'))
    };
    match essence.split_once('/') {
        Some((kind, sub)) if essence.len() <= MAX_MEDIA_TYPE && token(kind) && token(sub) => {
            Ok(essence.to_ascii_lowercase().into())
        }
        _ => Err(format!("{essence:?} isn't a media type (type/subtype)")),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    fn attachment() -> Attachment {
        Attachment {
            hash: "ab".repeat(32).parse().unwrap(),
            name: "shot.png".into(),
            bytes: 5,
            kind: "image/png".into(),
        }
    }

    #[test]
    fn an_attachment_reads_back_as_written_its_media_type_as_type() {
        let a = attachment();
        let json = serde_json::to_value(&a).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"hash": "ab".repeat(32), "name": "shot.png", "bytes": 5, "type": "image/png"})
        );
        assert_eq!(serde_json::from_value::<Attachment>(json).unwrap(), a);
        assert!(
            serde_json::from_value::<Attachment>(serde_json::json!({
                "hash": "../hub.db", "name": "a", "bytes": 1, "type": "text/plain"
            }))
            .is_err()
        );
    }

    #[test]
    fn a_media_type_is_type_slash_subtype_in_lowercase_without_parameters() {
        assert_eq!(&*media_type(None).unwrap(), OCTET_STREAM);
        assert_eq!(&*media_type(Some(" ")).unwrap(), OCTET_STREAM);
        assert_eq!(&*media_type(Some("Image/PNG")).unwrap(), "image/png");
        assert_eq!(&*media_type(Some("text/plain; charset=utf-8")).unwrap(), "text/plain");
        assert_eq!(&*media_type(Some("application/vnd.api+json")).unwrap(), "application/vnd.api+json");
        for bad in ["png", "image/", "/png", "image/png/x", "image/p ng", "text/html\r\nX: y", "a/b\"c"] {
            assert!(media_type(Some(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn an_attachment_says_what_is_wrong_with_it() {
        assert_eq!(attachment().problem(), None);
        for (name, why) in [
            ("a/b.png", "a file's name is a name, not a path"),
            ("a\\b.png", "a file's name is a name, not a path"),
            ("..", "a file's name is a name, not a path"),
            ("a\u{0}b", "a file's name holds a control or direction character"),
            ("pay\u{202E}gnp.exe", "a file's name holds a control or direction character"),
        ] {
            let a = Attachment { name: name.into(), ..attachment() };
            assert_eq!(a.problem().as_deref(), Some(why), "{name:?}");
        }
        assert_eq!(Attachment { name: ".env".into(), ..attachment() }.problem(), None, "a dotfile is a name");
        assert!(Attachment { kind: "Image/PNG".into(), ..attachment() }.problem().is_some());
        assert!(Attachment { bytes: MAX_FILE + 1, ..attachment() }.problem().is_some());
    }
}
