//! Each project's colour and icon (Settings → Projects), kept for every device.

use pico_protocol::ProjectLook;
use pico_store::Store;

const LOOKS: &str = "project_looks";

/// Each project's look, as you set it.
pub async fn looks(store: &Store) -> pico_store::Result<Vec<ProjectLook>> {
    Ok(store.meta(LOOKS).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `all`: names and values trimmed, a project named twice keeps the last, and one with
/// neither colour nor icon is dropped (it shows as the default).
pub async fn save(store: &Store, all: &[ProjectLook]) -> pico_store::Result<Vec<ProjectLook>> {
    let clean = tidy(all);
    store.set_meta(LOOKS, &serde_json::to_string(&clean).unwrap_or_else(|_| "[]".into())).await?;
    Ok(clean)
}

fn tidy(all: &[ProjectLook]) -> Vec<ProjectLook> {
    let value = |v: &Option<String>| v.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(str::to_string);
    let mut clean: Vec<ProjectLook> = vec![];
    for l in all {
        let project = l.project.trim().to_string();
        clean.retain(|c| !c.project.eq_ignore_ascii_case(&project));
        let (color, icon) = (value(&l.color), value(&l.icon));
        if !project.is_empty() && (color.is_some() || icon.is_some()) {
            clean.push(ProjectLook { project, color, icon });
        }
    }
    clean
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(p: &str, color: Option<&str>, icon: Option<&str>) -> ProjectLook {
        ProjectLook { project: p.into(), color: color.map(Into::into), icon: icon.map(Into::into) }
    }

    #[test]
    fn tidies() {
        let all = [
            look(" pico ", Some("blue"), None),
            look("lenstica", None, Some(" ")),
            look("PICO", Some("green"), Some("rocket")),
            look("", Some("red"), None),
        ];
        assert_eq!(tidy(&all), vec![look("PICO", Some("green"), Some("rocket"))]);
    }
}
