//! Pico's design tokens: one place for colour, spacing, type and radii (docs/model.md → Design
//! language). Light and dark come from the same names.

use gpui_kit::{App, Hsla, WindowAppearance, px, rgb};

/// The colours, by what they're for.
#[derive(Clone, Copy, Debug)]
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

pub fn colors(dark: bool) -> Colors {
    let c = |hex: u32| -> Hsla { rgb(hex).into() };
    if dark {
        Colors {
            bg: c(0x000000),
            panel: c(0x000000),
            raised: c(0x070709),
            selected: c(0x0e0e11),
            border: c(0x141519),
            border_strong: c(0x1f2126),
            text: c(0xf4f4f6),
            muted: c(0x9b9ca6),
            dim: c(0x5e5f69),
            accent: c(0x00f0c8),
            red: c(0xff4466),
            selection: c(0x0b4f46),
        }
    } else {
        Colors {
            bg: c(0xf4f5f7),
            panel: c(0xffffff),
            raised: c(0xf3f4f7),
            selected: c(0xe6e9ef),
            border: c(0xe4e6eb),
            border_strong: c(0xd0d4dc),
            text: c(0x1b1e23),
            muted: c(0x5a616d),
            dim: c(0x8a909b),
            accent: c(0x0e9682),
            red: c(0xcc3b3b),
            selection: c(0xcfe0ff),
        }
    }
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

/// Type sizes, in points.
pub mod text {
    pub const PROMPT: f32 = 16.;
    pub const BODY: f32 = 13.5;
    pub const SMALL: f32 = 12.;
}

/// Corner radii, in points.
pub mod radius {
    pub const PANEL: f32 = 14.;
    pub const ROW: f32 = 8.;
}

/// Whether the system is dark.
pub fn is_dark(a: WindowAppearance) -> bool {
    matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

/// The system font.
pub const FONT: &str = ".SystemUIFont";

/// Make the component library draw with Pico's tokens.
pub fn apply(dark: bool, cx: &mut App) {
    let k = colors(dark);
    let t = gpui_kit::component::Theme::global_mut(cx);
    t.font_family = FONT.into();
    t.font_size = px(text::BODY);
    t.radius = px(radius::ROW);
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
