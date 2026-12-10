//! How Pico looks: themes (built in, or yours in `themes/<name>.toml`), and the [`Look`] every
//! window draws with, worked out from the config, the theme and the system's light or dark.
//! Spacing stays fixed; colour, font, text size and corners come from your settings.

use crate::config::{AppearanceConfig, Config, Element, Mode, ROUNDEST_BOX, Radius, SYSTEM_FONT};
use gpui_kit::{App, Global, Hsla, Pixels, SharedString, WindowAppearance, px, rgb};
use serde::Deserialize;
use std::path::Path;

/// The colours, by what they're for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub bg: Hsla,
    pub panel: Hsla,
    pub raised: Hsla,
    pub selected: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub dim: Hsla,
    pub accent: Hsla,
    pub red: Hsla,
    pub selection: Hsla,
}

/// A theme: its colours in dark and in light.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub name: String,
    pub dark: Colors,
    pub light: Colors,
}

impl Theme {
    pub fn colors(&self, dark: bool) -> Colors {
        if dark { self.dark } else { self.light }
    }
}

/// Twelve colours as hex, in [`Colors`] order.
type Hex = [u32; 12];

fn colors(h: Hex) -> Colors {
    let c = |i: usize| -> Hsla { rgb(h[i]).into() };
    Colors {
        bg: c(0),
        panel: c(1),
        raised: c(2),
        selected: c(3),
        border: c(4),
        border_strong: c(5),
        text: c(6),
        muted: c(7),
        dim: c(8),
        accent: c(9),
        red: c(10),
        selection: c(11),
    }
}

/// The themes that come with Pico, the first the default.
pub fn built_in() -> Vec<Theme> {
    let theme =
        |name: &str, dark: Hex, light: Hex| Theme { name: name.into(), dark: colors(dark), light: colors(light) };
    vec![
        theme(
            "pico",
            [
                0x000000, 0x000000, 0x070709, 0x0e0e11, 0x141519, 0x1f2126, 0xf4f4f6, 0x9b9ca6, 0x5e5f69, 0x00f0c8,
                0xff4466, 0x0b4f46,
            ],
            [
                0xf4f5f7, 0xffffff, 0xf3f4f7, 0xe6e9ef, 0xe4e6eb, 0xd0d4dc, 0x1b1e23, 0x5a616d, 0x8a909b, 0x0e9682,
                0xcc3b3b, 0xcfe0ff,
            ],
        ),
        theme(
            "graphite",
            [
                0x111214, 0x16171a, 0x1c1d21, 0x24262b, 0x26282d, 0x33363c, 0xe8e9ec, 0xa1a4ab, 0x6b6f78, 0x7aa2ff,
                0xff6b6b, 0x2a3b66,
            ],
            [
                0xf5f5f7, 0xffffff, 0xf2f3f5, 0xe8eaee, 0xe3e5ea, 0xd3d6dc, 0x1c1d21, 0x5f636b, 0x8d9199, 0x3a6ff0,
                0xd93d3d, 0xcddcff,
            ],
        ),
        theme(
            "indigo",
            [
                0x0f1011, 0x151619, 0x1b1c20, 0x23252a, 0x23252a, 0x2e3036, 0xf7f8f8, 0x8a8f98, 0x62666d, 0x5e6ad2,
                0xeb5757, 0x2f3360,
            ],
            [
                0xf7f8f9, 0xffffff, 0xf4f5f8, 0xeceef3, 0xe6e8ee, 0xd8dbe3, 0x1b1c20, 0x6b6f7a, 0x9a9ea8, 0x5e6ad2,
                0xd64545, 0xdfe2fb,
            ],
        ),
        theme(
            "paper",
            [
                0x1a1814, 0x201d18, 0x262219, 0x2e2a21, 0x322d24, 0x3e382d, 0xefe9dc, 0xb3a98f, 0x7d745f, 0xe0a43a,
                0xe06a4f, 0x4a3d22,
            ],
            [
                0xf6f1e6, 0xfffcf5, 0xf3ecdd, 0xebe2cf, 0xe6dcc8, 0xd6c9ae, 0x2b2620, 0x6b6252, 0x998e78, 0xb5791b,
                0xc2452d, 0xf3dcae,
            ],
        ),
    ]
}

/// Every theme there is: the built-in ones, then yours (one of yours with a built-in name
/// replaces it).
#[derive(Clone, Debug)]
pub struct Themes(Vec<Theme>);

impl Global for Themes {}

impl Default for Themes {
    fn default() -> Self {
        Themes(built_in())
    }
}

impl Themes {
    /// The built-in themes and yours from `dir`, and what's wrong with any that couldn't be read.
    pub fn load(dir: &Path) -> (Themes, Vec<String>) {
        let mut themes = built_in();
        let mut problems = vec![];
        let Ok(entries) = std::fs::read_dir(dir) else { return (Themes(themes), problems) };
        let mut paths: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "toml"))
            .collect();
        paths.sort();
        for path in paths {
            let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let theme =
                std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| parse_theme(&name, &t, &themes));
            match theme {
                Ok(t) => match themes.iter_mut().find(|x| x.name == t.name) {
                    Some(existing) => *existing = t,
                    None => themes.push(t),
                },
                Err(e) => problems.push(format!("themes/{name}.toml: {e}")),
            }
        }
        (Themes(themes), problems)
    }

    pub fn get(&self, name: &str) -> Option<&Theme> {
        self.0.iter().find(|t| t.name == name)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Theme> {
        self.0.iter()
    }

    /// The first theme, Pico's own.
    fn fallback(&self) -> &Theme {
        &self.0[0]
    }
}

/// A theme file: the theme it starts from (Pico's own unless it says), and the colours it
/// changes, in dark and in light.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    base: Option<String>,
    #[serde(default)]
    dark: ColorChanges,
    #[serde(default)]
    light: ColorChanges,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ColorChanges {
    bg: Option<String>,
    panel: Option<String>,
    raised: Option<String>,
    selected: Option<String>,
    border: Option<String>,
    border_strong: Option<String>,
    text: Option<String>,
    muted: Option<String>,
    dim: Option<String>,
    accent: Option<String>,
    red: Option<String>,
    selection: Option<String>,
}

fn parse_theme(name: &str, text: &str, known: &[Theme]) -> Result<Theme, String> {
    let file: ThemeFile = toml::from_str(text).map_err(|e| e.to_string())?;
    let base_name = file.base.as_deref().unwrap_or("pico");
    let base =
        known.iter().find(|t| t.name == base_name).ok_or_else(|| format!("no theme \"{base_name}\" to start from"))?;
    Ok(Theme { name: name.into(), dark: changed(base.dark, &file.dark)?, light: changed(base.light, &file.light)? })
}

fn changed(mut c: Colors, ch: &ColorChanges) -> Result<Colors, String> {
    for (slot, value, key) in [
        (&mut c.bg, &ch.bg, "bg"),
        (&mut c.panel, &ch.panel, "panel"),
        (&mut c.raised, &ch.raised, "raised"),
        (&mut c.selected, &ch.selected, "selected"),
        (&mut c.border, &ch.border, "border"),
        (&mut c.border_strong, &ch.border_strong, "border_strong"),
        (&mut c.text, &ch.text, "text"),
        (&mut c.muted, &ch.muted, "muted"),
        (&mut c.dim, &ch.dim, "dim"),
        (&mut c.accent, &ch.accent, "accent"),
        (&mut c.red, &ch.red, "red"),
        (&mut c.selection, &ch.selection, "selection"),
    ] {
        if let Some(v) = value {
            *slot = hex(v).ok_or_else(|| format!("{key} = \"{v}\" isn't a colour: use #rrggbb or #rrggbbaa"))?;
        }
    }
    Ok(c)
}

/// `#rrggbb` or `#rrggbbaa`.
fn hex(s: &str) -> Option<Hsla> {
    let h = s.strip_prefix('#')?;
    let v = u32::from_str_radix(h, 16).ok()?;
    let rgba = match h.len() {
        6 => (v << 8) | 0xff,
        8 => v,
        _ => return None,
    };
    Some(gpui_kit::rgba(rgba).into())
}

/// What every window draws with, now.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub dark: bool,
    pub colors: Colors,
    pub font: SharedString,
    /// Ordinary text.
    pub body: Pixels,
    /// The prompt.
    pub prompt: Pixels,
    /// Times, hints, badges.
    pub small: Pixels,
    appearance: AppearanceConfig,
}

impl Global for Look {}

impl Default for Look {
    /// Pico's own look in dark, before the config is read.
    fn default() -> Self {
        Look::new(&AppearanceConfig::default(), &Themes::default(), true, |_| true).0
    }
}

/// What a `font = "system"` draws with.
pub const SYSTEM_FONT_FAMILY: &str = ".SystemUIFont";

impl Look {
    /// The look `a` asks for, with the system dark or not, and what of it couldn't be had (a theme
    /// that isn't there, a font that isn't installed): those fall back to Pico's own.
    pub fn new(
        a: &AppearanceConfig,
        themes: &Themes,
        system_dark: bool,
        installed: impl Fn(&str) -> bool,
    ) -> (Look, Vec<String>) {
        let mut problems = vec![];
        let theme = themes.get(&a.theme).unwrap_or_else(|| {
            problems.push(format!("no theme \"{}\": using pico", a.theme));
            themes.fallback()
        });
        let dark = match a.mode {
            Mode::System => system_dark,
            Mode::Light => false,
            Mode::Dark => true,
        };
        let font = if a.font == SYSTEM_FONT {
            SYSTEM_FONT_FAMILY.into()
        } else if installed(&a.font) {
            SharedString::from(a.font.clone())
        } else {
            problems.push(format!("the font \"{}\" isn't installed: using the system font", a.font));
            SYSTEM_FONT_FAMILY.into()
        };
        let body = a.font_size;
        let look = Look {
            dark,
            colors: theme.colors(dark),
            font,
            body: px(body),
            prompt: px((body * 1.2).round()),
            small: px(body * 0.88),
            appearance: a.clone(),
        };
        (look, problems)
    }

    /// `el`'s corner radius.
    pub fn radius(&self, el: Element) -> Pixels {
        match self.appearance.radius_of(el) {
            Radius::Points(p) => px(p),
            Radius::Full if el.holds_lines() => px(ROUNDEST_BOX),
            // Larger than any element: corners round to half the height, a pill.
            Radius::Full => px(9999.),
        }
    }
}

/// Whether the system is dark.
pub fn is_dark(a: WindowAppearance) -> bool {
    matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

/// Work out the look again from the config and themes in the app (after either changes, or the
/// system goes light or dark), apply it to every window, and say what couldn't be had.
pub fn refresh(system_dark: bool, cx: &mut App) -> Vec<String> {
    let appearance = cx.try_global::<Config>().map(|c| c.appearance.clone()).unwrap_or_default();
    let themes = cx.try_global::<Themes>().cloned().unwrap_or_default();
    let fonts = if appearance.font == SYSTEM_FONT { vec![] } else { cx.text_system().all_font_names() };
    let (look, problems) = Look::new(&appearance, &themes, system_dark, |f| fonts.iter().any(|x| x == f));
    apply_to_components(&look, cx);
    cx.set_global(look);
    cx.refresh_windows();
    problems
}

/// Make the component library draw with `look`.
fn apply_to_components(look: &Look, cx: &mut App) {
    let k = look.colors;
    let t = gpui_kit::component::Theme::global_mut(cx);
    t.font_family = look.font.clone();
    t.font_size = look.body;
    t.radius = look.radius(Element::Control);
    t.radius_lg = look.radius(Element::Window);
    t.background = k.panel;
    t.foreground = k.text;
    t.border = k.border;
    t.input = k.border;
    t.ring = k.accent;
    t.caret = k.accent;
    t.selection = k.selection;
    t.muted = k.raised;
    t.muted_foreground = k.dim;
    t.accent = k.selected;
    t.accent_foreground = k.text;
    t.popover = k.panel;
    t.popover_foreground = k.text;
}

/// The spacing scale, in points: every gap and padding is one of these.
pub mod space {
    pub const XS: f32 = 4.;
    pub const S: f32 = 8.;
    pub const M: f32 = 12.;
    pub const L: f32 = 16.;
    pub const XL: f32 = 24.;
    pub const XXL: f32 = 32.;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    fn appearance(toml: &str) -> AppearanceConfig {
        config::parse(toml).unwrap().appearance
    }

    #[test]
    fn full_makes_one_line_things_pills_and_stops_boxes_at_the_roundest_box() {
        let themes = Themes::default();
        let (look, _) = Look::new(&appearance("[appearance]\nradius = \"full\"\n"), &themes, true, |_| true);
        assert_eq!(look.radius(Element::Window), px(ROUNDEST_BOX));
        assert_eq!(look.radius(Element::Group), px(ROUNDEST_BOX));
        assert!(look.radius(Element::Row) > px(1000.), "a pill: half its height, however tall");
        let (square, _) = Look::new(&appearance("[appearance]\nradius = 0\n"), &themes, true, |_| true);
        assert_eq!(square.radius(Element::Window), px(0.));
    }

    #[test]
    fn the_theme_and_mode_decide_the_colours() {
        let themes = Themes::default();
        let (look, problems) =
            Look::new(&appearance("[appearance]\ntheme = \"indigo\"\nmode = \"light\"\n"), &themes, true, |_| true);
        assert!(problems.is_empty());
        assert!(!look.dark, "light, though the system is dark");
        assert_eq!(look.colors, themes.get("indigo").unwrap().light);
        let (system, _) = Look::new(&AppearanceConfig::default(), &themes, true, |_| true);
        assert!(system.dark, "system follows the system");
    }

    #[test]
    fn a_missing_theme_or_font_falls_back_and_says_so() {
        let (look, problems) = Look::new(
            &appearance("[appearance]\ntheme = \"nope\"\nfont = \"Comic Sans\"\n"),
            &Themes::default(),
            false,
            |_| false,
        );
        assert_eq!(look.colors, Themes::default().get("pico").unwrap().light);
        assert_eq!(look.font.as_ref(), SYSTEM_FONT_FAMILY);
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn text_sizes_follow_the_font_size() {
        let (look, _) = Look::new(&appearance("[appearance]\nfont_size = 15\n"), &Themes::default(), false, |_| true);
        assert_eq!((look.body, look.prompt), (px(15.), px(18.)));
        assert!(look.small < look.body);
    }

    #[test]
    fn corners_come_from_the_config_and_full_is_a_pill() {
        let (look, _) = Look::new(
            &appearance("[appearance]\nradius = 0\n[appearance.radii]\nbadge = \"full\"\n"),
            &Themes::default(),
            false,
            |_| true,
        );
        assert_eq!(look.radius(Element::Window), px(0.));
        assert!(look.radius(Element::Badge) > px(1000.));
    }

    #[test]
    fn a_theme_of_yours_changes_only_what_it_says_and_can_start_from_another() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("neon.toml"), "base = \"indigo\"\n[dark]\naccent = \"#ff3df0\"\n").unwrap();
        std::fs::write(dir.path().join("broken.toml"), "[dark]\naccent = \"pink\"\n").unwrap();
        let (themes, problems) = Themes::load(dir.path());
        let neon = themes.get("neon").unwrap();
        let indigo = themes.get("indigo").unwrap();
        assert_eq!(neon.dark.accent, hex("#ff3df0").unwrap());
        assert_eq!((neon.dark.panel, neon.light), (indigo.dark.panel, indigo.light), "the rest is indigo's");
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("broken.toml") && problems[0].contains("#rrggbb"), "{problems:?}");
        assert!(themes.get("broken").is_none());
    }
}
