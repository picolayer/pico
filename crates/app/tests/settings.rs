//! End to end, headless: the real Settings window, driven by clicks and typing as you would, writing
//! a real `config.toml`. Each test is something you'd do in Settings.

#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, TestAppContext, WindowHandle, base::Root, px, size};
use pico_app::config::{self, Config, Element, Mode, Radius};
use pico_app::settings::{Settings, Wrote};
use pico_app::updates::{Status, Updates};
use std::path::PathBuf;

struct Open {
    window: WindowHandle<Root>,
    _view: Entity<Settings>,
    path: PathBuf,
    _dir: tempfile::TempDir,
}

/// Settings over a fresh `config.toml`, applied back into the app whenever Settings writes it (as
/// the app does).
fn open(cx: &mut TestAppContext) -> Open {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let c = config::load(&path, "alt+shift+space").unwrap();
    cx.update(|cx| cx.set_global(c));
    let mut view = None;
    let reread = path.clone();
    // Tall enough that every setting is on screen without scrolling.
    let window = cx.open_window(size(px(760.), px(1600.)), |window, cx| {
        let v = cx.new(|cx| Settings::new(reread.clone(), window, cx));
        cx.subscribe(&v, move |_, _, _: &Wrote, cx| {
            let c = config::parse(&std::fs::read_to_string(&reread).unwrap()).unwrap();
            cx.set_global(c);
        })
        .detach();
        view = Some(v.clone());
        Root::new(v, window, cx)
    });
    Open { window, _view: view.unwrap(), path, _dir: dir }
}

fn written(o: &Open) -> Config {
    config::parse(&std::fs::read_to_string(&o.path).unwrap()).unwrap()
}

fn click(cx: &mut TestAppContext, o: &Open, id: &'static str) {
    cx.update_window(o.window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(id, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui_kit::test]
fn switches_turn_the_dock_and_menu_bar_icons_off_and_on(cx: &mut TestAppContext) {
    let o = open(cx);
    click(cx, &o, "dock-icon");
    assert!(!written(&o).app.dock_icon);
    click(cx, &o, "menu-bar-icon");
    assert!(!written(&o).app.menu_bar_icon);
    click(cx, &o, "dock-icon");
    assert!(written(&o).app.dock_icon, "and back on");
    let text = std::fs::read_to_string(&o.path).unwrap();
    assert!(text.contains("# Pico in the Dock."), "your comments stay");
}

#[gpui_kit::test]
fn a_new_hotkey_is_typed_and_kept_with_return(cx: &mut TestAppContext) {
    let o = open(cx);
    cx.update_window(o.window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("hotkey", cx);
        window.press("cmd-a", cx);
        window.input("cmd+shift+p", cx);
        window.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(written(&o).app.hotkey, "cmd+shift+p");
}

#[gpui_kit::test]
fn appearance_picks_a_theme_a_mode_and_a_text_size(cx: &mut TestAppContext) {
    let o = open(cx);
    click(cx, &o, "category-appearance");
    click(cx, &o, "theme-indigo");
    click(cx, &o, "mode-2");
    click(cx, &o, "font-size-up");
    let a = written(&o).appearance;
    assert_eq!((a.theme.as_str(), a.mode, a.font_size), ("indigo", Mode::Dark, 14.));
}

#[gpui_kit::test]
fn corners_step_for_everything_or_one_element_and_reset(cx: &mut TestAppContext) {
    let o = open(cx);
    click(cx, &o, "category-appearance");
    click(cx, &o, "radius-all-step-down");
    assert_eq!(written(&o).appearance.radius, Some(Radius::Points(12.)), "one step towards square from the default 14");
    click(cx, &o, "radius-badge-step-down");
    assert_eq!(written(&o).appearance.radii.badge, Some(Radius::Points(10.)), "a step down from everyone's 12");
    click(cx, &o, "radius-badge-reset");
    let a = written(&o).appearance;
    assert_eq!(a.radii.badge, None);
    assert_eq!(a.radius_of(Element::Badge), Radius::Points(12.), "back to everyone's");
}

#[gpui_kit::test]
fn updates_turn_off_and_a_check_says_they_start_with_the_first_release(cx: &mut TestAppContext) {
    let o = open(cx);
    assert!(written(&o).updates.automatic, "on unless you turn them off");
    click(cx, &o, "automatic-updates");
    assert!(!written(&o).updates.automatic);
    click(cx, &o, "update");
    let status = cx.update(|cx| cx.try_global::<Updates>().map(|u| u.status.clone()));
    assert_eq!(status, Some(Status::NotPublished), "this build doesn't know where releases are yet");
}

#[gpui_kit::test]
fn steppers_stay_put_as_you_press_them_and_line_up_row_to_row(cx: &mut TestAppContext) {
    let o = open(cx);
    click(cx, &o, "category-appearance");
    let at = |cx: &mut TestAppContext, id: &'static str| {
        cx.update_window(o.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.find(id).bounds()
        })
        .unwrap()
    };
    let (up, down) = (at(cx, "radius-row-step-up"), at(cx, "radius-row-step-down"));
    click(cx, &o, "radius-row-step-up");
    assert_eq!(written(&o).appearance.radii.row, Some(Radius::Points(10.)));
    assert_eq!(at(cx, "radius-row-step-up"), up, "+ doesn't move when the value changes or reset shows");
    assert_eq!(at(cx, "radius-row-step-down"), down);
    assert_eq!(at(cx, "radius-badge-step-up").origin.x, up.origin.x, "every row's + is in one column");
    assert!(at(cx, "radius-row-reset").origin.x < down.origin.x, "reset is left of the stepper");
}
