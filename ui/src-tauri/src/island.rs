//! The island: monism in the notch. A see-through window over the top middle of the screen (the
//! notch, or where one would be), above the menu bar, on every space and over full-screen apps.
//! It lets clicks through everywhere but over what it shows (the panel says where, in
//! `island_hot`); when the pointer comes over that, the panel hears so and opens.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewWindow};

pub const ISLAND: &str = "island";
/// The window: room for the open panel under the notch. What isn't island is see-through.
const WIDTH: f64 = 760.0;
const TALL: f64 = 720.0;
/// How often to look where the pointer is (about nothing, while it's idle).
const EVERY: Duration = Duration::from_millis(50);
/// How often (in looks) to check the screens haven't changed (a display plugged in).
const RECHECK: u32 = 40;
/// A notch for screens without one: a pill where it would be.
const PILL_WIDTH: f64 = 190.0;
const MENU_BAR: f64 = 24.0;

/// The notch the island grows out of, in points.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Notch {
    pub width: f64,
    pub height: f64,
    /// A real notch (a MacBook's), not a pill standing in for one.
    pub real: bool,
}

/// The notch on a screen `width` wide, from the areas left and right of it and how far the top
/// is inset; a pill the menu bar's height on a screen without one.
pub fn notch(width: f64, left: f64, right: f64, top_inset: f64, menu_bar: f64) -> Notch {
    if top_inset > 0.0 && left > 0.0 && right > 0.0 && left + right < width {
        Notch { width: width - left - right, height: top_inset, real: true }
    } else {
        Notch { width: PILL_WIDTH, height: if menu_bar > 0.0 { menu_bar } else { MENU_BAR }, real: false }
    }
}

/// A screen in points, its top left as Tauri places windows (from the top of the main screen).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub notch: Notch,
}

/// A rectangle in the window, in points from its top left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Where the window goes on `s`: centred, its top at the screen's top, as tall as fits.
pub fn frame(s: &Screen) -> Rect {
    let h = TALL.min((s.h * 0.85).round());
    Rect { x: s.x + ((s.w - WIDTH) / 2.0).round(), y: s.y, w: WIDTH, h }
}

/// What the island knows between calls.
#[derive(Default)]
pub struct State {
    /// Showing (the look is the island).
    on: AtomicBool,
    /// Where the panel shows something, in the window: the pointer over these opens it.
    hot: Mutex<Vec<Rect>>,
    /// The pointer is over the island now.
    over: AtomicBool,
    /// The screen it's on and where the window is (top-left points), once placed.
    placed: Mutex<Option<(Screen, Rect, f64)>>,
}

/// Where the panel shows something: the pointer over these opens it, and clicks there are
/// the island's (elsewhere they go through to what's under it).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
pub fn island_hot(state: tauri::State<'_, State>, rects: Vec<Rect>) {
    *state.hot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = rects;
}

/// The notch the island grows out of (None until it's placed).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
pub fn island_notch(state: tauri::State<'_, State>) -> Option<Notch> {
    state.placed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).map(|(s, _, _)| s.notch)
}

/// Done with the island (it closed): typing goes back to the app you were in.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
pub fn island_release(app: AppHandle) {
    main_thread(&app, mac::release);
}

/// Run `f` on the main thread (AppKit wants it there) and wait for what it returns.
fn main_thread<R: Send + 'static>(app: &AppHandle, f: impl FnOnce(&AppHandle) -> R + Send + 'static) -> Option<R> {
    if mac::on_main_thread() {
        return Some(f(app));
    }
    let (tx, rx) = mpsc::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(f(&handle));
    })
    .ok()?;
    rx.recv_timeout(Duration::from_secs(2)).ok()
}

/// Put the window over the notch of the screen that has one (else the main screen), above the
/// menu bar. Tells the panel the notch when it changes.
pub fn place(app: &AppHandle) {
    let Some(window) = app.get_webview_window(ISLAND) else { return };
    let Some(Some((screen, main_h))) = main_thread(app, mac::screen) else { return };
    let at = frame(&screen);
    let state = app.state::<State>();
    let mut placed = state.placed.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if placed.is_some_and(|(s, r, _)| s == screen && r == at) {
        return;
    }
    *placed = Some((screen, at, main_h));
    drop(placed);
    let _ = window.set_size(LogicalSize::new(at.w, at.h));
    let _ = window.set_position(LogicalPosition::new(at.x, at.y));
    let w = window.clone();
    main_thread(app, move |_| mac::raise(&w));
    let _ = window.emit_to(ISLAND, "monism://island-notch", screen.notch);
}

/// Show the island (the look is the island now) or put it away.
pub fn show(app: &AppHandle, on: bool) {
    let Some(window) = app.get_webview_window(ISLAND) else { return };
    app.state::<State>().on.store(on, Ordering::Relaxed);
    if on {
        place(app);
        let _ = window.set_ignore_cursor_events(true);
        app.state::<State>().over.store(false, Ordering::Relaxed);
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
}

/// The hotkey: open the island ready to type, or close it if it's open in front.
pub fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window(ISLAND) else { return };
    if window.is_focused().unwrap_or(false) {
        let _ = window.emit_to(ISLAND, "monism://island-close", ());
    } else {
        open(app);
    }
}

/// Open the island in front, ready to type.
pub fn open(app: &AppHandle) {
    let Some(window) = app.get_webview_window(ISLAND) else { return };
    let _ = window.set_ignore_cursor_events(false);
    let _ = window.set_focus();
    let _ = window.emit_to(ISLAND, "monism://island-open", ());
    let _ = window.emit_to(ISLAND, "monism://shown", ());
}

/// Watch the pointer until the app quits: over the island, it takes clicks and the panel hears
/// it's there; away, clicks go through again.
pub fn follow(app: AppHandle) {
    std::thread::spawn(move || {
        let mut looks: u32 = 0;
        loop {
            std::thread::sleep(EVERY);
            let state = app.state::<State>();
            if !state.on.load(Ordering::Relaxed) {
                std::thread::sleep(EVERY * 4);
                continue;
            }
            looks = looks.wrapping_add(1);
            if looks.is_multiple_of(RECHECK) {
                place(&app);
            }
            let Some(window) = app.get_webview_window(ISLAND) else { continue };
            let Some((_, at, main_h)) = *state.placed.lock().unwrap_or_else(std::sync::PoisonError::into_inner) else {
                continue;
            };
            let (x, y) = mac::pointer(main_h);
            let (x, y) = (x - at.x, y - at.y);
            let inside =
                state.hot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|r| r.contains(x, y));
            if state.over.swap(inside, Ordering::Relaxed) != inside {
                hover(&window, inside);
            }
        }
    });
}

fn hover(window: &WebviewWindow, inside: bool) {
    // Focused (you're typing in it), it keeps its clicks: the panel decides when it's done.
    if inside || !window.is_focused().unwrap_or(false) {
        let _ = window.set_ignore_cursor_events(!inside);
    }
    let _ = window.emit_to(ISLAND, "monism://island-hover", inside);
}

/// Focus left the island (you clicked elsewhere): clicks go through again where it's not.
pub fn blurred(window: &tauri::Window) {
    let over = window.state::<State>().over.load(Ordering::Relaxed);
    let _ = window.set_ignore_cursor_events(!over);
    let _ = window.emit_to(ISLAND, "monism://island-blur", ());
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{Screen, notch};
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSApplication, NSEvent, NSMainMenuWindowLevel, NSScreen, NSWindow, NSWindowCollectionBehavior,
    };
    use tauri::AppHandle;

    pub fn on_main_thread() -> bool {
        MainThreadMarker::new().is_some()
    }

    /// The screen with a notch, else the main one, and the main screen's height (to turn
    /// AppKit's bottom-up points into top-down ones).
    pub fn screen(_: &AppHandle) -> Option<(Screen, f64)> {
        let mtm = MainThreadMarker::new()?;
        let screens = NSScreen::screens(mtm);
        let main_h = screens.iter().next()?.frame().size.height;
        let chosen = screens.iter().find(|s| s.safeAreaInsets().top > 0.0).or_else(|| screens.iter().next())?;
        let f = chosen.frame();
        let v = chosen.visibleFrame();
        let menu_bar = (f.origin.y + f.size.height) - (v.origin.y + v.size.height);
        let n = notch(
            f.size.width,
            chosen.auxiliaryTopLeftArea().size.width,
            chosen.auxiliaryTopRightArea().size.width,
            chosen.safeAreaInsets().top,
            menu_bar,
        );
        let top = main_h - (f.origin.y + f.size.height);
        Some((Screen { x: f.origin.x, y: top, w: f.size.width, h: f.size.height, notch: n }, main_h))
    }

    /// Raise the window above the menu bar, on every space and over full-screen apps, with no
    /// shadow (the island draws its own edge).
    #[expect(unsafe_code, reason = "Tauri's NSWindow is a raw pointer; AppKit has no other way in")]
    pub fn raise(window: &tauri::WebviewWindow) {
        if MainThreadMarker::new().is_none() {
            return;
        }
        let Ok(ptr) = window.ns_window() else { return };
        if ptr.is_null() {
            return;
        }
        // SAFETY: `ns_window` is the live NSWindow behind `window` (we hold the window, so it
        // stays alive for this call), and we're on the main thread, where AppKit wants it used.
        let ns: &NSWindow = unsafe { &*ptr.cast::<NSWindow>() };
        ns.setLevel(NSMainMenuWindowLevel + 3);
        ns.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        ns.setHasShadow(false);
    }

    /// Where the pointer is, in top-down points.
    pub fn pointer(main_h: f64) -> (f64, f64) {
        let p = NSEvent::mouseLocation();
        (p.x, main_h - p.y)
    }

    /// Give the keyboard back to the app you were in.
    pub fn release(_: &AppHandle) {
        if let Some(mtm) = MainThreadMarker::new() {
            NSApplication::sharedApplication(mtm).deactivate();
        }
    }
}

/// Elsewhere there's no notch: the island is a pill at the top of the screen, placed by Tauri.
#[cfg(not(target_os = "macos"))]
mod mac {
    use super::Screen;
    use tauri::AppHandle;

    pub fn on_main_thread() -> bool {
        false
    }
    pub fn screen(app: &AppHandle) -> Option<(Screen, f64)> {
        let m = app.primary_monitor().ok()??;
        let size = m.size().to_logical::<f64>(m.scale_factor());
        let n = super::notch(size.width, 0.0, 0.0, 0.0, 0.0);
        Some((Screen { x: 0.0, y: 0.0, w: size.width, h: size.height, notch: n }, size.height))
    }
    pub fn raise(_: &tauri::WebviewWindow) {}
    pub fn pointer(_: f64) -> (f64, f64) {
        (-1.0, -1.0)
    }
    pub fn release(_: &AppHandle) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notch_is_what_the_menu_bar_leaves_out_and_a_pill_without_one() {
        // A 14" MacBook Pro: 1512 points wide, 32 high at the top, menu bar either side.
        assert_eq!(notch(1512.0, 664.0, 664.0, 32.0, 32.0), Notch { width: 184.0, height: 32.0, real: true });
        // An external display: no notch, a pill as tall as the menu bar.
        assert_eq!(notch(2560.0, 0.0, 0.0, 0.0, 25.0), Notch { width: PILL_WIDTH, height: 25.0, real: false });
        // The menu bar hidden (full screen): still a pill you can find.
        assert_eq!(notch(2560.0, 0.0, 0.0, 0.0, 0.0).height, MENU_BAR);
    }

    #[test]
    fn the_window_hangs_from_the_top_middle_and_the_pointer_opens_it_only_over_the_island() {
        let laptop = Screen { x: 0.0, y: 0.0, w: 1512.0, h: 982.0, notch: notch(1512.0, 664.0, 664.0, 32.0, 32.0) };
        assert_eq!(frame(&laptop), Rect { x: 376.0, y: 0.0, w: WIDTH, h: TALL });
        // A short screen to the right of it: as tall as fits, still at its top.
        let side = Screen { x: 1512.0, y: -200.0, w: 1280.0, h: 720.0, notch: notch(1280.0, 0.0, 0.0, 0.0, 24.0) };
        assert_eq!(frame(&side), Rect { x: 1772.0, y: -200.0, w: WIDTH, h: 612.0 });

        let collapsed = Rect { x: 288.0, y: 0.0, w: 184.0, h: 32.0 };
        assert!(collapsed.contains(380.0, 0.0), "the top edge, under the notch");
        assert!(!collapsed.contains(380.0, 32.0) && !collapsed.contains(287.0, 10.0), "just outside");
    }
}
