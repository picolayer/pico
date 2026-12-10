//! Your settings, in `config.toml` beside the hub's files. It's written with the defaults, each
//! explained, the first time Pico starts; edit it (or use Settings, which edits it for you) and
//! the change applies at once.

use serde::Deserialize;
use serde::de::{self, Deserializer, Visitor};
use std::fmt;
use std::path::Path;

/// Everything in `config.toml`. A setting left out keeps its default; a misspelt one is an error,
/// so a typo never silently does nothing.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
    pub appearance: AppearanceConfig,
    pub updates: UpdatesConfig,
}

impl gpui_kit::Global for Config {}

/// What Pico has to say about the settings now (a mistake in `config.toml`, a theme that isn't
/// there), shown in the panel and in Settings until it's fixed.
#[derive(Clone, Debug, Default)]
pub struct Notice(pub Option<gpui_kit::SharedString>);

impl gpui_kit::Global for Notice {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppConfig {
    /// The key that opens the panel: modifiers (`cmd`, `ctrl`, `alt`, `shift`) and a key, joined
    /// with `+`.
    pub hotkey: String,
    /// Pico in the Dock.
    pub dock_icon: bool,
    /// Pico in the menu bar.
    pub menu_bar_icon: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig { hotkey: "alt+space".into(), dock_icon: true, menu_bar_icon: true }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UpdatesConfig {
    /// Look for a new version every few hours and download it in the background; it's installed
    /// when you restart Pico.
    pub automatic: bool,
}

impl Default for UpdatesConfig {
    fn default() -> Self {
        UpdatesConfig { automatic: true }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppearanceConfig {
    /// A built-in theme (`pico`, `graphite`, `indigo`, `paper`) or one of yours in `themes/`.
    pub theme: String,
    pub mode: Mode,
    /// A font family installed on this Mac, or `system`.
    pub font: String,
    /// The size of ordinary text, in points; the prompt and small text follow from it.
    pub font_size: f32,
    /// Every element's corner radius, unless `radii` says otherwise for it.
    pub radius: Option<Radius>,
    pub radii: Radii,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        AppearanceConfig {
            theme: "pico".into(),
            mode: Mode::System,
            font: SYSTEM_FONT.into(),
            font_size: 13.5,
            radius: None,
            radii: Radii::default(),
        }
    }
}

/// What `font = "system"` means.
pub const SYSTEM_FONT: &str = "system";

/// The smallest and largest text, in points.
pub const FONT_SIZES: std::ops::RangeInclusive<f32> = 10.0..=24.0;

/// Light, dark, or as the system is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::System, Mode::Light, Mode::Dark];

    pub fn name(self) -> &'static str {
        match self {
            Mode::System => "system",
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }
}

/// The parts of the interface whose corners can be set apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    /// The panel.
    Window,
    /// A box of rows, or a card.
    Group,
    /// A line in a list.
    Row,
    /// Buttons, fields, switches.
    Control,
    /// Small labels: badges, chips, pills.
    Badge,
}

impl Element {
    pub const ALL: [Element; 5] = [Element::Window, Element::Group, Element::Row, Element::Control, Element::Badge];

    /// Its key under `[appearance.radii]`.
    pub fn key(self) -> &'static str {
        match self {
            Element::Window => "window",
            Element::Group => "group",
            Element::Row => "row",
            Element::Control => "control",
            Element::Badge => "badge",
        }
    }

    /// Its radius when nothing sets one.
    pub fn default_radius(self) -> Radius {
        match self {
            Element::Window => Radius::Points(14.),
            Element::Group => Radius::Points(10.),
            Element::Row | Element::Control => Radius::Points(8.),
            Element::Badge => Radius::Full,
        }
    }

    /// Whether it holds more than a line: a pill shape would bulge, so "full" rounds it only as
    /// far as [`ROUNDEST_BOX`].
    pub fn holds_lines(self) -> bool {
        matches!(self, Element::Window | Element::Group)
    }
}

/// How round "full" makes an element that holds more than a line, in points.
pub const ROUNDEST_BOX: f32 = 24.;

/// Corner radii for single elements, over `radius`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Radii {
    pub window: Option<Radius>,
    pub group: Option<Radius>,
    pub row: Option<Radius>,
    pub control: Option<Radius>,
    pub badge: Option<Radius>,
}

impl Radii {
    pub fn get(&self, el: Element) -> Option<Radius> {
        match el {
            Element::Window => self.window,
            Element::Group => self.group,
            Element::Row => self.row,
            Element::Control => self.control,
            Element::Badge => self.badge,
        }
    }
}

impl AppearanceConfig {
    /// `el`'s radius: its own, else everyone's, else its default.
    pub fn radius_of(&self, el: Element) -> Radius {
        self.radii.get(el).or(self.radius).unwrap_or_else(|| el.default_radius())
    }
}

/// A corner radius: square (`0`), rounded by some points, or `"full"`, a pill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Radius {
    Points(f32),
    Full,
}

/// The radii a stepper goes through, square to pill.
pub const RADIUS_STEPS: [Radius; 12] = [
    Radius::Points(0.),
    Radius::Points(2.),
    Radius::Points(4.),
    Radius::Points(6.),
    Radius::Points(8.),
    Radius::Points(10.),
    Radius::Points(12.),
    Radius::Points(14.),
    Radius::Points(16.),
    Radius::Points(20.),
    Radius::Points(24.),
    Radius::Full,
];

impl Radius {
    /// The next step towards a pill (`up`) or towards square, from wherever this is.
    pub fn step(self, up: bool) -> Radius {
        let at = |r: &Radius| match (*r, self) {
            (Radius::Full, Radius::Full) => true,
            (Radius::Points(a), Radius::Points(b)) => a >= b,
            (Radius::Full, Radius::Points(_)) => true,
            (Radius::Points(_), Radius::Full) => false,
        };
        let i = RADIUS_STEPS.iter().position(at).unwrap_or(RADIUS_STEPS.len() - 1);
        let exact = RADIUS_STEPS[i] == self;
        let next = match (up, exact) {
            (true, true) => i + 1,
            (true, false) => i,
            (false, _) => i.saturating_sub(1),
        };
        RADIUS_STEPS[next.min(RADIUS_STEPS.len() - 1)]
    }
}

impl fmt::Display for Radius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Radius::Points(p) if *p == 0. => write!(f, "square"),
            Radius::Points(p) => write!(f, "{p}"),
            Radius::Full => write!(f, "full"),
        }
    }
}

impl<'de> Deserialize<'de> for Radius {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct RadiusVisitor;
        impl Visitor<'_> for RadiusVisitor {
            type Value = Radius;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "a number of points (0 is square) or \"full\"")
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Radius, E> {
                u16::try_from(v)
                    .map(|p| Radius::Points(f32::from(p)))
                    .map_err(|_| E::custom("a radius can't be negative"))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Radius, E> {
                u16::try_from(v)
                    .map(|p| Radius::Points(f32::from(p)))
                    .map_err(|_| E::custom("that radius is too large"))
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Radius, E> {
                #[allow(clippy::cast_possible_truncation, reason = "radii are small: checked just below")]
                let p = v as f32;
                if (0.0..=1000.0).contains(&p) {
                    Ok(Radius::Points(p))
                } else {
                    Err(E::custom("a radius is 0 to 1000 points"))
                }
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Radius, E> {
                match v {
                    "full" | "pill" => Ok(Radius::Full),
                    "none" | "square" => Ok(Radius::Points(0.)),
                    other => Err(E::custom(format!("\"{other}\" isn't a radius: use a number of points or \"full\""))),
                }
            }
        }
        d.deserialize_any(RadiusVisitor)
    }
}

/// Why `config.toml` couldn't be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("couldn't read {path}: {source}")]
    Read { path: String, source: std::io::Error },
    #[error("{0}")]
    Parse(#[from] toml::de::Error),
    #[error("{0}")]
    Invalid(String),
}

/// The settings in `text`.
pub fn parse(text: &str) -> Result<Config, ConfigError> {
    let c: Config = toml::from_str(text)?;
    if !FONT_SIZES.contains(&c.appearance.font_size) {
        return Err(ConfigError::Invalid(format!(
            "font_size is {}: it goes from {} to {}",
            c.appearance.font_size,
            FONT_SIZES.start(),
            FONT_SIZES.end()
        )));
    }
    Ok(c)
}

/// The settings at `path`. A file that isn't there is written first, from [`template`] with
/// `hotkey` as its hotkey.
pub fn load(path: &Path, hotkey: &str) -> Result<Config, ConfigError> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let t = template(hotkey);
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            std::fs::write(path, &t)
                .map_err(|source| ConfigError::Read { path: path.display().to_string(), source })?;
            t
        }
        Err(source) => return Err(ConfigError::Read { path: path.display().to_string(), source }),
    };
    parse(&text)
}

/// The file Pico writes the first time: every setting at its default, with what it does.
pub fn template(hotkey: &str) -> String {
    let (d, a, u) = (AppConfig::default(), AppearanceConfig::default(), UpdatesConfig::default());
    format!(
        r#"# Pico's settings. Edit and save, or use Settings (⌘,): changes apply at once.

[app]
# The key that opens the panel: modifiers (cmd, ctrl, alt, shift) and a key, joined with +.
hotkey = "{hotkey}"
# Pico in the Dock.
dock_icon = {dock}
# Pico in the menu bar.
menu_bar_icon = {menu}

[appearance]
# pico, graphite, indigo or paper; or a theme of yours in themes/<name>.toml.
theme = "{theme}"
# system, light or dark.
mode = "{mode}"
# A font family installed on this Mac, or "system".
font = "{font}"
# Ordinary text, in points ({min} to {max}); the prompt and small text follow from it.
font_size = {size}
# Corners, in points: 0 is square, "full" is a pill (the panel and boxes stop at {roundest}).
# One radius for everything:
# radius = 8
# Or set elements apart (window, group, row, control, badge):
# [appearance.radii]
# window = 14
# badge = "full"

[updates]
# Look for a new version every few hours and download it in the background; it's installed
# when you restart Pico.
automatic = {automatic}
"#,
        automatic = u.automatic,
        roundest = ROUNDEST_BOX,
        dock = d.dock_icon,
        menu = d.menu_bar_icon,
        theme = a.theme,
        mode = a.mode.name(),
        font = a.font,
        size = a.font_size,
        min = FONT_SIZES.start(),
        max = FONT_SIZES.end(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_pico_writes_reads_back_as_the_defaults() {
        let c = parse(&template("alt+shift+space")).unwrap();
        assert_eq!(c.app, AppConfig { hotkey: "alt+shift+space".into(), ..AppConfig::default() });
        assert_eq!(c.appearance, AppearanceConfig::default());
    }

    #[test]
    fn a_setting_left_out_keeps_its_default() {
        let c = parse("[app]\ndock_icon = false\n").unwrap();
        assert_eq!(c.app, AppConfig { dock_icon: false, ..AppConfig::default() });
        assert_eq!(parse("").unwrap(), Config::default());
    }

    #[test]
    fn a_misspelt_setting_is_an_error_not_ignored() {
        let e = parse("[app]\ndock_ikon = false\n").unwrap_err().to_string();
        assert!(e.contains("dock_ikon"), "{e}");
        let e = parse("[appearance.radii]\nbuttons = 4\n").unwrap_err().to_string();
        assert!(e.contains("buttons"), "{e}");
    }

    #[test]
    fn a_missing_file_is_written_with_the_defaults_then_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let c = load(&path, "alt+shift+space").unwrap();
        assert_eq!(c.app.hotkey, "alt+shift+space");
        assert!(std::fs::read_to_string(&path).unwrap().contains("# The key that opens the panel"));
        std::fs::write(&path, "[app]\nhotkey = \"cmd+shift+p\"\n").unwrap();
        assert_eq!(
            load(&path, "alt+space").unwrap().app.hotkey,
            "cmd+shift+p",
            "an existing file is never overwritten"
        );
    }

    #[test]
    fn corners_are_points_square_or_a_pill() {
        let a = parse("[appearance]\nradius = 6\n[appearance.radii]\nrow = 0\nbadge = \"full\"\nwindow = 12.5\n")
            .unwrap()
            .appearance;
        assert_eq!(a.radius_of(Element::Control), Radius::Points(6.), "everyone's radius");
        assert_eq!(a.radius_of(Element::Row), Radius::Points(0.), "its own, over everyone's");
        assert_eq!(a.radius_of(Element::Badge), Radius::Full);
        assert_eq!(a.radius_of(Element::Window), Radius::Points(12.5));
        let plain = AppearanceConfig::default();
        assert_eq!(plain.radius_of(Element::Window), Radius::Points(14.), "nothing set: the defaults");
        assert_eq!(plain.radius_of(Element::Badge), Radius::Full);
        assert!(parse("[appearance]\nradius = -2\n").is_err());
        assert!(parse("[appearance]\nradius = \"round\"\n").unwrap_err().to_string().contains("\"full\""));
    }

    #[test]
    fn a_stepper_goes_from_square_to_pill_and_back() {
        assert_eq!(Radius::Points(0.).step(false), Radius::Points(0.));
        assert_eq!(Radius::Points(8.).step(true), Radius::Points(10.));
        assert_eq!(Radius::Points(24.).step(true), Radius::Full);
        assert_eq!(Radius::Full.step(true), Radius::Full);
        assert_eq!(Radius::Full.step(false), Radius::Points(24.));
        assert_eq!(Radius::Points(7.).step(true), Radius::Points(8.), "a value between steps goes to the next");
        assert_eq!(Radius::Points(7.).step(false), Radius::Points(6.));
    }

    #[test]
    fn text_too_small_or_too_large_is_refused() {
        assert!(parse("[appearance]\nfont_size = 8\n").unwrap_err().to_string().contains("10 to 24"));
        assert_eq!(parse("[appearance]\nfont_size = 15\n").unwrap().appearance.font_size, 15.);
    }
}
