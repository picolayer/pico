//! Changing one setting in `config.toml`, keeping everything else as you wrote it: comments, order
//! and the other settings. Settings uses this; the file watcher then applies the change.

use crate::config::{Element, Mode, Radius};
use anyhow::{Context as _, Result};
use std::path::Path;
use toml_edit::{DocumentMut, Item, Table, Value};

/// One setting, with its new value.
#[derive(Clone, Debug, PartialEq)]
pub enum Setting {
    Hotkey(String),
    DockIcon(bool),
    MenuBarIcon(bool),
    Theme(String),
    Mode(Mode),
    /// A font family, or `system`.
    Font(String),
    FontSize(f32),
    /// Every element's radius (`None`: their defaults).
    Radius(Option<Radius>),
    /// One element's radius (`None`: the same as everyone's).
    ElementRadius(Element, Option<Radius>),
    AutomaticUpdates(bool),
}

/// Write `setting` into the file at `path` (made if it isn't there).
pub fn write(path: &Path, setting: &Setting) -> Result<()> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let mut doc: DocumentMut = text.parse().with_context(|| format!("{} isn't valid TOML", path.display()))?;
    set(&mut doc, setting);
    // Written whole, then moved into place, so the watcher never reads half a file.
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, doc.to_string()).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("replacing {}", path.display()))?;
    Ok(())
}

fn set(doc: &mut DocumentMut, setting: &Setting) {
    let (path, value): (Vec<&str>, Option<Value>) = match setting {
        Setting::Hotkey(k) => (vec!["app", "hotkey"], Some(Value::from(k.as_str()))),
        Setting::DockIcon(on) => (vec!["app", "dock_icon"], Some(Value::from(*on))),
        Setting::MenuBarIcon(on) => (vec!["app", "menu_bar_icon"], Some(Value::from(*on))),
        Setting::Theme(t) => (vec!["appearance", "theme"], Some(Value::from(t.as_str()))),
        Setting::Mode(m) => (vec!["appearance", "mode"], Some(Value::from(m.name()))),
        Setting::Font(f) => (vec!["appearance", "font"], Some(Value::from(f.as_str()))),
        Setting::FontSize(size) => (vec!["appearance", "font_size"], Some(number(*size))),
        Setting::Radius(r) => (vec!["appearance", "radius"], r.map(radius)),
        Setting::ElementRadius(el, r) => (vec!["appearance", "radii", el.key()], r.map(radius)),
        Setting::AutomaticUpdates(on) => (vec!["updates", "automatic"], Some(Value::from(*on))),
    };
    let Some((key, tables)) = path.split_last() else { return };
    // Down to the table that holds `key`, making any that aren't there (or aren't tables).
    let mut item: &mut Item = doc.as_item_mut();
    for name in tables {
        if !item.is_table_like() {
            *item = Item::Table(Table::new());
        }
        item = &mut item[*name];
    }
    if !item.is_table_like() {
        *item = Item::Table(Table::new());
    }
    match value {
        Some(mut v) => {
            // The comment above a setting stays with it.
            if let Some(old) = item.get(key).and_then(Item::as_value) {
                *v.decor_mut() = old.decor().clone();
            }
            item[*key] = Item::Value(v);
        }
        None => {
            if let Some(t) = item.as_table_like_mut() {
                t.remove(key);
            }
        }
    }
}

/// Whole numbers without a decimal point.
fn number(n: f32) -> Value {
    if n.fract() == 0.0 && (0.0..=1e6).contains(&n) {
        #[allow(clippy::cast_possible_truncation, reason = "a whole number, checked to be in range")]
        Value::from(n as i64)
    } else {
        Value::from(f64::from(n))
    }
}

fn radius(r: Radius) -> Value {
    match r {
        Radius::Points(p) => number(p),
        Radius::Full => Value::from("full"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{self, template};

    fn written(start: &str, settings: &[Setting]) -> String {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, start).unwrap();
        for s in settings {
            write(&path, s).unwrap();
        }
        std::fs::read_to_string(&path).unwrap()
    }

    #[test]
    fn a_setting_changes_and_everything_else_stays_as_written() {
        let start = template("alt+shift+space");
        let after = written(&start, &[Setting::DockIcon(false), Setting::Theme("indigo".into())]);
        assert!(after.contains("dock_icon = false"));
        assert!(after.contains("theme = \"indigo\""));
        assert!(after.contains("# Pico in the Dock."), "comments stay");
        assert_eq!(after.lines().count(), start.lines().count(), "nothing added or lost");
        let c = config::parse(&after).unwrap();
        assert_eq!((c.app.dock_icon, c.appearance.theme.as_str()), (false, "indigo"));
    }

    #[test]
    fn corners_are_written_as_numbers_or_full_and_can_be_cleared() {
        let after = written(
            "",
            &[
                Setting::Radius(Some(Radius::Points(6.))),
                Setting::ElementRadius(Element::Badge, Some(Radius::Full)),
                Setting::ElementRadius(Element::Row, Some(Radius::Points(0.))),
                Setting::FontSize(14.5),
            ],
        );
        let a = config::parse(&after).unwrap().appearance;
        assert_eq!(a.radius_of(Element::Window), Radius::Points(6.));
        assert_eq!(a.radius_of(Element::Badge), Radius::Full);
        assert_eq!(a.radius_of(Element::Row), Radius::Points(0.));
        assert_eq!(a.font_size, 14.5);
        assert!(after.contains("radius = 6\n"), "whole numbers stay whole: {after}");
        let cleared = written(&after, &[Setting::ElementRadius(Element::Row, None), Setting::Radius(None)]);
        let a = config::parse(&cleared).unwrap().appearance;
        assert_eq!(a.radius_of(Element::Row), Element::Row.default_radius());
    }

    #[test]
    fn a_file_that_isnt_there_is_made() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        write(&path, &Setting::Mode(Mode::Dark)).unwrap();
        assert_eq!(config::parse(&std::fs::read_to_string(&path).unwrap()).unwrap().appearance.mode, Mode::Dark);
    }
}
