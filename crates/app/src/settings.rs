//! Settings: categories on the left, their settings on the right. Every change is written into
//! `config.toml` (keeping your comments), which stays the one place settings live; Pico then
//! applies the file, so a change made here or in the file looks the same.

use crate::config::{Config, Element, FONT_SIZES, Mode, Notice, Radius, SYSTEM_FONT};
use crate::edit::{self, Setting};
use crate::theme::{Look, Themes, space};
use crate::ui;
use crate::updates::{self, Status, Updates};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px, relative,
};
use std::path::PathBuf;

/// How round the theme cards' colour strip can be: its end swatches are about 22 points wide.
const STRIP_ROUNDEST: f32 = 11.;

/// The settings, by what they're about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    General,
    Appearance,
}

impl Category {
    pub const ALL: [Category; 2] = [Category::General, Category::Appearance];

    fn name(self) -> &'static str {
        match self {
            Category::General => "General",
            Category::Appearance => "Appearance",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Category::General => IconName::Settings,
            Category::Appearance => IconName::Palette,
        }
    }
}

/// `config.toml` was written: apply it now.
pub struct Wrote;

pub struct Settings {
    path: PathBuf,
    category: Category,
    hotkey: Entity<InputState>,
    font: Entity<InputState>,
    /// Why the last change couldn't be written.
    error: Option<SharedString>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<Wrote> for Settings {}

impl Settings {
    /// Settings for the config at `path`.
    pub fn new(path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let config = cx.try_global::<Config>().cloned().unwrap_or_default();
        let hotkey = cx.new(|cx| InputState::new(window, cx).placeholder("alt+space").default_value(config.app.hotkey));
        let font = cx.new(|cx| {
            let state = InputState::new(window, cx).placeholder("System");
            if config.appearance.font == SYSTEM_FONT { state } else { state.default_value(config.appearance.font) }
        });
        let subscriptions = vec![
            cx.subscribe_in(&hotkey, window, |this: &mut Self, input, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    let value = input.read(cx).value().trim().to_string();
                    if !value.is_empty() && cx.try_global::<Config>().is_none_or(|c| c.app.hotkey != value) {
                        this.set(&Setting::Hotkey(value), cx);
                    }
                }
            }),
            cx.subscribe_in(&font, window, |this: &mut Self, input, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    let typed = input.read(cx).value().trim().to_string();
                    let value = if typed.is_empty() { SYSTEM_FONT.to_string() } else { typed };
                    if cx.try_global::<Config>().is_none_or(|c| c.appearance.font != value) {
                        this.set(&Setting::Font(value), cx);
                    }
                }
            }),
        ];
        Settings {
            path,
            category: Category::General,
            hotkey,
            font,
            error: None,
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// Show `category`'s settings.
    pub fn show(&mut self, category: Category, cx: &mut Context<Self>) {
        self.category = category;
        cx.notify();
    }

    /// Write `setting` into `config.toml`.
    pub fn set(&mut self, setting: &Setting, cx: &mut Context<Self>) {
        match edit::write(&self.path, setting) {
            Ok(()) => {
                self.error = None;
                cx.emit(Wrote);
            }
            Err(e) => self.error = Some(format!("{e:#}").into()),
        }
        cx.notify();
    }

    fn sidebar(&self, look: &Look, cx: &mut Context<Self>) -> AnyElement {
        let k = &look.colors;
        div()
            .w(px(200.))
            .flex_none()
            .h_full()
            .pt(px(44.))
            .px(px(space::S))
            .flex()
            .flex_col()
            .gap(px(2.))
            .bg(k.bg)
            .border_r_1()
            .border_color(k.border)
            .children(Category::ALL.into_iter().map(|c| {
                let selected = c == self.category;
                div()
                    .id(SharedString::from(format!("category-{}", c.name().to_lowercase())))
                    .test_support()
                    .flex()
                    .items_center()
                    .gap(px(space::S))
                    .h(px(28.))
                    .px(px(space::S))
                    .rounded(look.radius(Element::Row))
                    .text_size(look.body)
                    .cursor_pointer()
                    .when(selected, |el| el.bg(k.selected).text_color(k.text))
                    .when(!selected, |el| el.text_color(k.muted).hover(|s| s.bg(k.raised)))
                    .on_click(cx.listener(move |this, _, _, cx| this.show(c, cx)))
                    .child(Icon::new(c.icon()).size(px(14.)))
                    .child(c.name())
            }))
            .into_any_element()
    }

    fn general(&self, config: &Config, look: &Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let app = &config.app;
        let dock = app.dock_icon;
        let menu = app.menu_bar_icon;
        vec![
            group(
                look,
                None,
                vec![
                    row(
                        look,
                        "Hotkey",
                        "Opens the panel from anywhere: modifiers (cmd, ctrl, alt, shift) and a key, joined with +.",
                        div()
                            .w(px(200.))
                            .child(Input::new(&self.hotkey).id("hotkey").line_height(relative(ui::FIELD_LINE)))
                            .into_any_element(),
                    ),
                    row(
                        look,
                        "Dock icon",
                        "Pico in the Dock; a click opens the panel.",
                        ui::switch(
                            "dock-icon",
                            dock,
                            look,
                            cx.listener(move |this, _, _, cx| this.set(&Setting::DockIcon(!dock), cx)),
                        ),
                    ),
                    row(
                        look,
                        "Menu bar icon",
                        "Pico in the menu bar: open it, check for updates, Settings, quit.",
                        ui::switch(
                            "menu-bar-icon",
                            menu,
                            look,
                            cx.listener(move |this, _, _, cx| this.set(&Setting::MenuBarIcon(!menu), cx)),
                        ),
                    ),
                ],
            ),
            self.updates(config, look, cx),
        ]
    }

    fn updates(&self, config: &Config, look: &Look, cx: &mut Context<Self>) -> AnyElement {
        let automatic = config.updates.automatic;
        let status = cx.try_global::<Updates>().map(|u| u.status.clone()).unwrap_or_default();
        let ready = matches!(status, Status::Ready(_));
        let action = ui::button(
            "update",
            if ready { "Restart to Update" } else { "Check Now" },
            !status.busy(),
            look,
            move |_, _, cx| if ready { updates::restart(cx) } else { updates::check(cx) },
        );
        group(
            look,
            Some("Updates"),
            vec![
                row(look, format!("Pico {}", updates::version()), status.label(pico_protocol::now_ms()), action),
                row(
                    look,
                    "Check automatically",
                    "Every few hours, downloading in the background; it's installed when you restart.",
                    ui::switch(
                        "automatic-updates",
                        automatic,
                        look,
                        cx.listener(move |this, _, _, cx| this.set(&Setting::AutomaticUpdates(!automatic), cx)),
                    ),
                ),
            ],
        )
    }

    fn appearance(&self, config: &Config, look: &Look, themes: &Themes, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let a = &config.appearance;
        let k = &look.colors;
        let size = a.font_size;
        let mode_index = Mode::ALL.iter().position(|m| *m == a.mode).unwrap_or(0);
        // The colour strip's corners: the controls', but no rounder than its swatches allow, so the
        // swatches at each end can follow the curve (GPUI clips children to a rectangle).
        let strip = look.radius(Element::Control);
        let strip = if strip > px(STRIP_ROUNDEST) { px(STRIP_ROUNDEST) } else { strip };
        let cards = themes
            .iter()
            .map(|t| {
                let selected = t.name == a.theme;
                let c = t.colors(look.dark);
                let name = t.name.clone();
                div()
                    .id(SharedString::from(format!("theme-{}", t.name)))
                    .test_support()
                    .w(px(132.))
                    .p(px(space::S))
                    .flex()
                    .flex_col()
                    .gap(px(space::S))
                    .rounded(look.radius(Element::Group))
                    .border_1()
                    .border_color(if selected { k.accent } else { k.border })
                    .cursor_pointer()
                    .hover(|s| s.bg(k.raised))
                    .on_click(cx.listener(move |this, _, _, cx| this.set(&Setting::Theme(name.clone()), cx)))
                    .child(div().flex().h(px(28.)).rounded(strip).border_1().border_color(k.border).children(
                        [c.bg, c.panel, c.raised, c.text, c.accent].into_iter().enumerate().map(|(i, col)| {
                            let swatch = div().flex_1().bg(col);
                            match i {
                                0 => swatch.rounded_l(ui::inset(strip, 1.)),
                                4 => swatch.rounded_r(ui::inset(strip, 1.)),
                                _ => swatch,
                            }
                        }),
                    ))
                    .child(
                        div()
                            .text_size(look.small)
                            .text_color(if selected { k.text } else { k.muted })
                            .child(SharedString::from(t.name.clone())),
                    )
                    .into_any_element()
            })
            .collect::<Vec<_>>();
        let all = a.radius;
        let mut corners = vec![row(
            look,
            "Corners",
            "Every element: 0 is square, full is a pill.",
            // Unset, each element has its own default; a first step starts from the panel's.
            radius_control(
                "radius-all",
                all,
                Element::Window.default_radius(),
                "default".into(),
                look,
                cx,
                Setting::Radius,
            ),
        )];
        corners.extend(Element::ALL.into_iter().map(|el| {
            let own = a.radii.get(el);
            let (shown, from) = match all {
                Some(r) => (r, "all"),
                None => (el.default_radius(), "default"),
            };
            let unset = SharedString::from(format!("{shown} · {from}"));
            let (label, about) = match el {
                Element::Window => ("Panel", "The panel. (Settings is a Mac window: macOS draws its corners.)"),
                Element::Group => ("Boxes", "Groups of settings, and cards."),
                Element::Row => ("Rows", "Lines in a list."),
                Element::Control => ("Controls", "Buttons, fields, switches."),
                Element::Badge => ("Badges", "Small labels and chips."),
            };
            row(
                look,
                label,
                about,
                radius_control(
                    SharedString::from(format!("radius-{}", el.key())),
                    own,
                    shown,
                    unset,
                    look,
                    cx,
                    move |r| Setting::ElementRadius(el, r),
                ),
            )
        }));
        vec![
            group(
                look,
                Some("Theme"),
                vec![
                    div().p(px(space::M)).flex().flex_wrap().gap(px(space::S)).children(cards).into_any_element(),
                    row(
                        look,
                        "Mode",
                        "Light, dark, or as the system is.",
                        ui::segmented("mode", &["System", "Light", "Dark"], mode_index, look, {
                            let this = cx.entity().downgrade();
                            move |i, _, cx| {
                                let _ = this.update(cx, |this, cx| this.set(&Setting::Mode(Mode::ALL[i]), cx));
                            }
                        }),
                    ),
                ],
            ),
            group(
                look,
                Some("Text"),
                vec![
                    row(
                        look,
                        "Font",
                        "A font installed on this Mac; empty for the system font.",
                        div()
                            .w(px(200.))
                            .child(Input::new(&self.font).id("font").line_height(relative(ui::FIELD_LINE)))
                            .into_any_element(),
                    ),
                    row(
                        look,
                        "Size",
                        "Ordinary text, in points; the prompt and small text follow.",
                        ui::stepper("font-size", format!("{size}").into(), false, look, {
                            let this = cx.entity().downgrade();
                            move |up, _, cx| {
                                let next =
                                    (size + if up { 0.5 } else { -0.5 }).clamp(*FONT_SIZES.start(), *FONT_SIZES.end());
                                let _ = this.update(cx, |this, cx| this.set(&Setting::FontSize(next), cx));
                            }
                        }),
                    ),
                ],
            ),
            group(look, Some("Corners"), corners),
        ]
    }
}

/// A radius setting: its value (or what it follows, dimmed), steps towards square or pill, and a
/// reset when it's set.
fn radius_control(
    id: impl Into<SharedString>,
    own: Option<Radius>,
    otherwise: Radius,
    unset: SharedString,
    look: &Look,
    cx: &mut Context<Settings>,
    setting: impl Fn(Option<Radius>) -> Setting + Clone + 'static,
) -> AnyElement {
    let id: SharedString = id.into();
    let current = own.unwrap_or(otherwise);
    let label: SharedString = match own {
        Some(r) => r.to_string().into(),
        None => unset,
    };
    let this = cx.entity().downgrade();
    let step = {
        let (this, setting) = (this.clone(), setting.clone());
        move |up: bool, _: &mut Window, cx: &mut App| {
            let _ = this.update(cx, |this, cx| this.set(&setting(Some(current.step(up))), cx));
        }
    };
    // The reset sits left of the stepper, in a place kept for it when there's nothing to reset,
    // so the steps stay put as you press them and line up from row to row.
    let reset = if own.is_some() {
        ui::icon_button(SharedString::from(format!("{id}-reset")), IconName::Undo2, look, move |_, _, cx| {
            let _ = this.update(cx, |this, cx| this.set(&setting(None), cx));
        })
    } else {
        div().size(px(ui::CONTROL_HEIGHT)).into_any_element()
    };
    div()
        .flex()
        .items_center()
        .gap(px(space::S))
        .child(reset)
        .child(ui::stepper(SharedString::from(format!("{id}-step")), label, own.is_none(), look, step))
        .into_any_element()
}

/// A box of rows, with a heading above it.
fn group(look: &Look, title: Option<&'static str>, rows: Vec<AnyElement>) -> AnyElement {
    let k = &look.colors;
    let count = rows.len();
    div()
        .flex()
        .flex_col()
        .gap(px(space::S))
        .when_some(title, |el, t| el.child(div().text_size(look.small).text_color(k.dim).child(t)))
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(look.radius(Element::Group))
                .border_1()
                .border_color(k.border)
                .bg(k.panel)
                .children(
                    rows.into_iter()
                        .enumerate()
                        .map(|(i, r)| div().when(i + 1 < count, |el| el.border_b_1().border_color(k.border)).child(r)),
                ),
        )
        .into_any_element()
}

/// A setting: what it is and what it does on the left, its control on the right.
fn row(look: &Look, label: impl Into<SharedString>, about: impl Into<SharedString>, control: AnyElement) -> AnyElement {
    let k = &look.colors;
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(space::L))
        .px(px(space::M))
        .py(px(space::S + 2.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .min_w_0()
                .child(div().text_size(look.body).text_color(k.text).child(label.into()))
                .child(div().text_size(look.small).text_color(k.dim).child(about.into())),
        )
        .child(div().flex_none().child(control))
        .into_any_element()
}

impl Focusable for Settings {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = cx.try_global::<Look>().cloned().unwrap_or_default();
        let config = cx.try_global::<Config>().cloned().unwrap_or_default();
        let themes = cx.try_global::<Themes>().cloned().unwrap_or_default();
        let notice = cx.try_global::<Notice>().and_then(|n| n.0.clone());
        let k = look.colors;
        let sidebar = self.sidebar(&look, cx);
        let sections = match self.category {
            Category::General => self.general(&config, &look, cx),
            Category::Appearance => self.appearance(&config, &look, &themes, cx),
        };
        div()
            .id("settings")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .bg(k.panel)
            .text_color(k.text)
            .font_family(look.font.clone())
            .child(sidebar)
            .child(
                div()
                    .id("settings-content")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .px(px(space::XXL))
                    .pt(px(44.))
                    .pb(px(space::XXL))
                    .flex()
                    .flex_col()
                    .gap(px(space::XL))
                    .child(div().text_size(look.prompt).child(self.category.name()))
                    .when_some(notice.or_else(|| self.error.clone()), |el, n| {
                        el.child(div().text_size(look.small).text_color(k.red).child(n))
                    })
                    .children(sections),
            )
    }
}
