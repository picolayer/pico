//! Files you attach to a message (pasted, dropped, chosen): kept on this machine
//! (`paths::attachments()`), one folder per file, so the lead and the tasks it starts can read
//! them by path. A message names them by id.

use monism_core::intake::Attached;
use monism_protocol::api::Attachment;
use std::path::Path;

/// The largest file you can attach.
pub const MAX: usize = 25 * 1024 * 1024;

/// Longest file name kept.
const NAME_MAX: usize = 120;

/// Keep `bytes`, sent as `name`, in `dir`. `mime` is what the client said it is; else it's
/// guessed from the name.
pub async fn keep(dir: &Path, name: &str, mime: Option<&str>, bytes: &[u8]) -> std::io::Result<Attachment> {
    let said = mime
        .map(|m| m.split(';').next().unwrap_or(m).trim().to_ascii_lowercase())
        .filter(|m| !m.is_empty() && m != "application/octet-stream");
    let mime = said.or_else(|| guess(name)).unwrap_or_else(|| "application/octet-stream".into());
    let name = with_extension(safe_name(name), &mime);
    let id = new_id();
    let folder = dir.join(&id);
    tokio::fs::create_dir_all(&folder).await?;
    make_private(dir);
    let path = folder.join(&name);
    tokio::fs::write(&path, bytes).await?;
    Ok(Attachment { id, name, path: path.display().to_string(), mime, size: bytes.len() as u64 })
}

/// The file attached as `id`, if there is one.
pub fn find(dir: &Path, id: &str) -> Option<Attached> {
    if id.len() != ID_LEN || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let entry = std::fs::read_dir(dir.join(id))
        .ok()?
        .filter_map(Result::ok)
        .find(|e| e.file_type().is_ok_and(|t| t.is_file()))?;
    let name = entry.file_name().to_string_lossy().into_owned();
    Some(Attached {
        mime: guess(&name).unwrap_or_else(|| "application/octet-stream".into()),
        size: entry.metadata().ok()?.len(),
        path: entry.path().display().to_string(),
        name,
    })
}

/// Only you can read what you attach (screenshots can hold anything).
pub fn make_private(dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
}

const ID_LEN: usize = 12;

fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..ID_LEN].to_string()
}

fn guess(name: &str) -> Option<String> {
    mime_guess::from_path(name).first().map(|m| m.essence_str().to_string())
}

/// A file name that stays in its folder: its last part only, no control characters or
/// separators, no leading dots, at most [`NAME_MAX`] characters (keeping the extension).
pub fn safe_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
    let cleaned: String =
        base.chars().map(|c| if c.is_control() || matches!(c, '/' | '\\' | ':') { '_' } else { c }).collect();
    let name = cleaned.trim().trim_start_matches('.').trim();
    if name.is_empty() {
        return "file".into();
    }
    if name.chars().count() <= NAME_MAX {
        return name.to_string();
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e).filter(|e| !e.is_empty() && e.chars().count() <= 10);
    match ext {
        Some(ext) => {
            let stem: String = name.chars().take(NAME_MAX - ext.chars().count() - 1).collect();
            format!("{stem}.{ext}")
        }
        None => name.chars().take(NAME_MAX).collect(),
    }
}

/// A pasted image often comes without an extension: give it the one its kind has.
fn with_extension(name: String, mime: &str) -> String {
    if name.contains('.') {
        return name;
    }
    let ext = match mime {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        "image/heic" => Some("heic"),
        "application/pdf" => Some("pdf"),
        "text/plain" => Some("txt"),
        "application/json" => Some("json"),
        other => mime_guess::get_mime_extensions_str(other).and_then(|e| e.first().copied()),
    };
    match ext {
        Some(ext) => format!("{name}.{ext}"),
        None => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_stay_in_their_folder() {
        assert_eq!(safe_name("../../etc/passwd"), "passwd");
        assert_eq!(safe_name("..\\..\\boot.ini"), "boot.ini");
        assert_eq!(safe_name(".."), "file");
        assert_eq!(safe_name(".hidden"), "hidden");
        assert_eq!(safe_name("  "), "file");
        assert_eq!(safe_name("a\nb:c.png"), "a_b_c.png");
        let long = format!("{}.png", "x".repeat(300));
        let kept = safe_name(&long);
        assert_eq!(kept.chars().count(), NAME_MAX);
        assert!(kept.ends_with(".png"), "{kept}");
    }

    #[test]
    fn a_pasted_image_gets_its_extension() {
        assert_eq!(with_extension("image".into(), "image/png"), "image.png");
        assert_eq!(with_extension("shot.jpeg".into(), "image/png"), "shot.jpeg");
        assert_eq!(with_extension("notes".into(), "text/plain"), "notes.txt");
    }

    #[test]
    fn only_ids_it_made_are_looked_up() {
        let dir = tempfile::tempdir().unwrap();
        assert!(find(dir.path(), "../../etc").is_none());
        assert!(find(dir.path(), "abcdef012345").is_none());
    }
}
