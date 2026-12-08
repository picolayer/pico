//! The island: Pico in the notch. A see-through window over the top middle of the screen (the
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
const WIDTH: f64 = 860.0;
const TALL: f64 = 720.0;
/// How often to look where the pointer is (about nothing, while it's idle).
const EVERY: Duration = Duration::from_millis(25);
/// How often (in looks) to check the screens haven't changed (a display plugged in).
const RECHECK: u32 = 80;
/// A notch for screens without one: a pill where it would be.
const PILL_WIDTH: f64 = 190.0;
const MENU_BAR: f64 = 24.0;
/// How often (in looks) to check for Mission Control while the pointer is in the island's window,
/// the island is open, or Mission Control was up (as the pointer comes over, every time).
const DESKTOPS_EVERY: u32 = 8;
/// Mission Control's own windows, WindowManager's: a shield over the screen and the Spaces bar
/// along its top (your desktops), at these levels (macOS 27).
const SHIELD: isize = 19;
const SPACES_BAR: isize = 14;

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

/// A window on screen, as macOS's window list tells it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnScreen {
    pub owner: String,
    pub layer: isize,
    /// macOS keeps other apps' window names back unless Pico may record the screen.
    pub name: Option<String>,
    pub width: f64,
}

/// Mission Control is up (macOS showing your desktops along the top): its shield or its Spaces
/// bar is on screen. By name where macOS tells it, else by owner, level, and spanning a screen
/// `screen_w` wide.
pub fn mission_control(windows: &[OnScreen], screen_w: f64) -> bool {
    windows.iter().any(|w| {
        w.owner == "WindowManager"
            && (matches!(w.name.as_deref(), Some("ExposeShieldWindow" | "Spaces Bar"))
                || (matches!(w.layer, SHIELD | SPACES_BAR) && w.width >= screen_w - 1.0))
    })
}

/// Mission Control keeps the island shut: the pointer up there is picking a desktop, not asking
/// for Pico. Come over the island while it's up, the pointer doesn't count until it has left
/// (Mission Control may close under it).
#[derive(Default)]
struct Desktops {
    shut: bool,
}

impl Desktops {
    /// Does the pointer over the island (`inside`) count, with Mission Control `up` or not?
    fn counts(&mut self, inside: bool, up: bool) -> bool {
        if !inside {
            self.shut = false;
        } else if up {
            self.shut = true;
        }
        inside && !self.shut
    }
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
    /// The island is open (it says so with its hot rectangles).
    open: AtomicBool,
    /// Mission Control is up, as last seen: nothing of the island answers.
    desktops: AtomicBool,
    /// A screenshot or recording is being taken (by the prompt's button, or yours with ⌘⇧4): it
    /// stays as it is until it's done.
    holding: AtomicBool,
    /// The screen it's on and where the window is (top-left points), once placed.
    placed: Mutex<Option<(Screen, Rect, f64)>>,
}

/// Where the panel shows something: the pointer over these opens it, and clicks there are
/// the island's (elsewhere they go through to what's under it).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
pub fn island_hot(state: tauri::State<'_, State>, rects: Vec<Rect>, open: bool) {
    *state.hot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = rects;
    state.open.store(open, Ordering::Relaxed);
}

/// The notch the island grows out of (None until it's placed).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
pub fn island_notch(state: tauri::State<'_, State>) -> Option<Notch> {
    state.placed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).map(|(s, _, _)| s.notch)
}

/// Opened by the pointer (or a click): in front, Pico the active app, the prompt ready to type,
/// as the hotkey opens it.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
pub fn island_take(app: AppHandle) {
    let Some(window) = app.get_webview_window(ISLAND) else { return };
    // Opened somehow over Mission Control: it doesn't take the keyboard, it closes.
    if showing_desktops(&app) {
        let _ = window.emit_to(ISLAND, "pico://island-close", ());
        return;
    }
    let _ = window.set_ignore_cursor_events(false);
    let _ = window.set_focus();
    let _ = window.emit_to(ISLAND, "pico://shown", ());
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
    let _ = window.emit_to(ISLAND, "pico://island-notch", screen.notch);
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

/// The hotkey (`hotkey`; else the menu bar's Open): open the island ready to type, or close it if
/// it's open (however it opened).
pub fn toggle(app: &AppHandle, hotkey: bool) {
    let Some(window) = app.get_webview_window(ISLAND) else { return };
    if window.is_focused().unwrap_or(false) || app.state::<State>().open.load(Ordering::Relaxed) {
        let _ = window.emit_to(ISLAND, "pico://island-close", ());
    } else if opened(app) && hotkey {
        let _ = window.emit_to(ISLAND, "pico://hotkey", ());
    }
}

/// Start macOS dictation into the field you're typing in (the prompt): what Edit → Start
/// Dictation does. Call on the main thread.
pub fn dictate() {
    mac::dictate();
}

/// The Dock's icon: a PNG (the style and colour chosen, drawn by the panel), or the app's own
/// (`None`). Call on the main thread.
pub fn dock_icon(png: Option<Vec<u8>>) {
    mac::dock_icon(png);
}

/// Open the island in front, ready to type.
pub fn open(app: &AppHandle) {
    opened(app);
}

/// Open the island in front, ready to type, if it may: not while macOS shows the desktops
/// (Mission Control), where it would start to open and close again (`follow` closes it there).
fn opened(app: &AppHandle) -> bool {
    let Some(window) = app.get_webview_window(ISLAND) else { return false };
    if showing_desktops(app) {
        return false;
    }
    let _ = window.set_ignore_cursor_events(false);
    let _ = window.set_focus();
    let _ = window.emit_to(ISLAND, "pico://island-open", ());
    let _ = window.emit_to(ISLAND, "pico://shown", ());
    true
}

/// Mission Control is up now, on the island's screen's terms.
fn showing_desktops(app: &AppHandle) -> bool {
    let placed = *app.state::<State>().placed.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(window) = app.get_webview_window(ISLAND) else { return false };
    placed.is_some_and(|(screen, _, _)| look_for_desktops(app, &window, screen.w))
}

/// Look whether Mission Control is up, and tell the panel when that changes. While it is,
/// nothing of the island answers: its window lets the pointer through to the desktops (even
/// with Pico in front), and the panel doesn't open, peek, or take the keyboard.
fn look_for_desktops(app: &AppHandle, window: &WebviewWindow, screen_w: f64) -> bool {
    let up = mission_control(&mac::windows(), screen_w);
    if app.state::<State>().desktops.swap(up, Ordering::Relaxed) != up {
        let _ = window.emit_to(ISLAND, "pico://island-desktops", up);
    }
    if up {
        let _ = window.set_ignore_cursor_events(true);
    }
    up
}

/// Taking a screenshot or recording with the prompt's button: the island stays as it is (it
/// would close as the pointer leaves to pick an area). Done, it's back in front, open.
pub fn hold(app: &AppHandle, on: bool) {
    app.state::<State>().holding.store(on, Ordering::Relaxed);
    if !on && app.state::<State>().on.load(Ordering::Relaxed) {
        stay_open(app);
    }
}

/// Back from a screenshot: in front and open, and it stays so until the pointer comes over it
/// and leaves again (it isn't over it now, so leaving isn't news).
fn stay_open(app: &AppHandle) {
    app.state::<State>().over.store(false, Ordering::Relaxed);
    open(app);
}

/// A screenshot is being taken: the prompt's button, or macOS's own tool in front (⌘⇧4, ⌘⇧5).
fn shooting(state: &State) -> bool {
    state.holding.load(Ordering::Relaxed) || mac::screenshotting()
}

/// Watch the pointer until the app quits: over the island, it takes clicks and the panel hears
/// it's there; away, clicks go through again. Not while macOS shows the desktops (Mission
/// Control): clicks go through to them.
pub fn follow(app: AppHandle) {
    std::thread::spawn(move || {
        let mut looks: u32 = 0;
        let mut desktops = Desktops::default();
        // Holding still for a screenshot, and whether it was open when that started.
        let mut held = false;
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
            let Some((screen, at, main_h)) = *state.placed.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
            else {
                continue;
            };
            let (x, y) = mac::pointer(main_h);
            let (x, y) = (x - at.x, y - at.y);
            let inside =
                state.hot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|r| r.contains(x, y));
            // Mission Control: looked at as the pointer comes over, and now and then while it's
            // in the island's window, the island is open, or Mission Control was up (to see it go).
            let now_and_then = looks.is_multiple_of(DESKTOPS_EVERY);
            let open = state.open.load(Ordering::Relaxed);
            let in_window = (0.0..at.w).contains(&x) && (0.0..at.h).contains(&y);
            let coming_over = inside && !state.over.load(Ordering::Relaxed) && !desktops.shut;
            let was_up = state.desktops.load(Ordering::Relaxed);
            let up = if coming_over || (now_and_then && (in_window || open || was_up)) {
                look_for_desktops(&app, &window, screen.w)
            } else {
                was_up
            };
            let inside = desktops.counts(inside, up);
            // Open, with the pointer gone to take a screenshot: stay until it's done, then come back
            // in front (to paste it, or carry on).
            if !inside && state.open.load(Ordering::Relaxed) && shooting(&state) {
                held = true;
                continue;
            }
            if std::mem::take(&mut held) && !state.holding.load(Ordering::Relaxed) {
                stay_open(&app);
                continue;
            }
            // Open (typing in it, say) when Mission Control comes up: it closes, as a menu would,
            // out of the way of the desktops. What's typed stays in it.
            if up && open && now_and_then {
                let _ = window.emit_to(ISLAND, "pico://island-close", ());
            }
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
    let _ = window.emit_to(ISLAND, "pico://island-hover", inside);
}

/// Focus left the island (you clicked elsewhere): clicks go through again where it's not.
pub fn blurred(window: &tauri::Window) {
    // Gone to the screenshot tool: not done with the island.
    if shooting(&window.state::<State>()) {
        return;
    }
    let over = window.state::<State>().over.load(Ordering::Relaxed);
    let _ = window.set_ignore_cursor_events(!over);
    let _ = window.emit_to(ISLAND, "pico://island-blur", ());
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{OnScreen, Screen, notch};
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{
        NSApplication, NSEvent, NSMainMenuWindowLevel, NSScreen, NSWindow, NSWindowCollectionBehavior, NSWorkspace,
    };
    use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, ns_string};
    use std::ffi::{c_char, c_int, c_void};
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use tauri::AppHandle;

    /// macOS's screenshot tool (⌘⇧4, ⌘⇧5, and `screencapture -i`) is in front.
    pub fn screenshotting() -> bool {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|a| a.bundleIdentifier())
            .is_some_and(|id| id.to_string() == "com.apple.screencaptureui")
    }

    #[expect(unsafe_code, reason = "the C library's dlopen and dlsym, to find SkyLight's calls")]
    unsafe extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    #[expect(unsafe_code, reason = "CoreGraphics' window list is a C call")]
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        /// The window list: a CFArray of CFDictionaries, ours to release.
        fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> *mut c_void;
    }

    /// `kCGWindowListOptionOnScreenOnly`.
    const ON_SCREEN: u32 = 1;

    /// What's on screen, front to back.
    #[expect(unsafe_code, reason = "the window list's CFArray, read as the NSArray it's bridged to")]
    pub fn windows() -> Vec<OnScreen> {
        type Dict = NSDictionary<NSString, AnyObject>;
        // SAFETY: the call returns a CFArray of CFDictionaries we own (+1), or null. They're
        // toll-free bridged to NSArray and NSDictionary; Retained releases the array once.
        let list = unsafe { Retained::<NSArray<Dict>>::from_raw(CGWindowListCopyWindowInfo(ON_SCREEN, 0).cast()) };
        let Some(list) = list else { return Vec::new() };
        let text = |d: &Dict, key: &NSString| {
            d.objectForKey(key).and_then(|v| v.downcast_ref::<NSString>().map(ToString::to_string))
        };
        let number = |d: &Dict, key: &NSString| {
            d.objectForKey(key).and_then(|v| v.downcast_ref::<NSNumber>().map(|n| (n.integerValue(), n.doubleValue())))
        };
        list.iter()
            .map(|w| {
                // SAFETY: a window's bounds are a CFDictionary of CFNumbers (CGRect's dictionary
                // form), which is an NSDictionary of NSStrings to NSNumbers.
                let bounds = w
                    .objectForKey(ns_string!("kCGWindowBounds"))
                    .map(|b| unsafe { Retained::cast_unchecked::<Dict>(b) });
                OnScreen {
                    owner: text(&w, ns_string!("kCGWindowOwnerName")).unwrap_or_default(),
                    layer: number(&w, ns_string!("kCGWindowLayer")).map_or(0, |(i, _)| i),
                    name: text(&w, ns_string!("kCGWindowName")),
                    width: bounds.and_then(|b| number(&b, ns_string!("Width"))).map_or(0.0, |(_, f)| f),
                }
            })
            .collect()
    }

    type Connection = c_int;
    type SpaceId = u64;

    /// SkyLight's calls for a space of the island's own, looked up when first needed. None
    /// where they aren't (a macOS without them): the island is on every space as before.
    struct Sky {
        connection: Connection,
        space: SpaceId,
        add: unsafe extern "C" fn(Connection, *const c_void, *const c_void),
    }

    #[expect(unsafe_code, reason = "SkyLight's space calls are private: looked up and called by hand")]
    fn sky() -> Option<&'static Sky> {
        static SKY: OnceLock<Option<Sky>> = OnceLock::new();
        SKY.get_or_init(|| {
            // SAFETY: dlopen and dlsym with NUL-terminated names; each symbol is cast to the
            // signature SkyLight has had for years (as notch apps declare it), and only called
            // if it was found.
            unsafe {
                let lib = dlopen(c"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight".as_ptr(), 1);
                if lib.is_null() {
                    return None;
                }
                let find = |name: &std::ffi::CStr| {
                    let f = dlsym(lib, name.as_ptr());
                    (!f.is_null()).then_some(f)
                };
                let connection: extern "C" fn() -> Connection = std::mem::transmute(find(c"CGSMainConnectionID")?);
                let create: extern "C" fn(Connection, isize, *const c_void) -> SpaceId =
                    std::mem::transmute(find(c"CGSSpaceCreate")?);
                let level: extern "C" fn(Connection, SpaceId, isize) =
                    std::mem::transmute(find(c"CGSSpaceSetAbsoluteLevel")?);
                let show: extern "C" fn(Connection, *const c_void) = std::mem::transmute(find(c"CGSShowSpaces")?);
                let add: unsafe extern "C" fn(Connection, *const c_void, *const c_void) =
                    std::mem::transmute(find(c"CGSAddWindowsToSpaces")?);
                let cid = connection();
                let space = create(cid, 1, std::ptr::null());
                if space == 0 {
                    return None;
                }
                // Above every other space: it doesn't slide when you switch desktops.
                level(cid, space, isize::try_from(i32::MAX).unwrap_or(isize::MAX));
                let spaces: Retained<NSArray<NSNumber>> =
                    NSArray::from_retained_slice(&[NSNumber::numberWithUnsignedLongLong(space)]);
                show(cid, Retained::as_ptr(&spaces).cast());
                Some(Sky { connection: cid, space, add })
            }
        })
        .as_ref()
    }

    /// Put the window in the island's own space, once: switching desktops slides them, not it,
    /// so it stays with the notch.
    #[expect(unsafe_code, reason = "SkyLight's space calls are private: called by hand")]
    fn pin(ns: &NSWindow) {
        static PINNED: AtomicIsize = AtomicIsize::new(0);
        let number = ns.windowNumber();
        if number <= 0 || PINNED.swap(number, Ordering::Relaxed) == number {
            return;
        }
        let Some(sky) = sky() else { return };
        let windows: Retained<NSArray<NSNumber>> = NSArray::from_retained_slice(&[NSNumber::numberWithInteger(number)]);
        let spaces: Retained<NSArray<NSNumber>> =
            NSArray::from_retained_slice(&[NSNumber::numberWithUnsignedLongLong(sky.space)]);
        // SAFETY: SkyLight takes CFArrays of CFNumbers, which these NSArrays are (toll-free
        // bridged), alive for the call.
        unsafe { (sky.add)(sky.connection, Retained::as_ptr(&windows).cast(), Retained::as_ptr(&spaces).cast()) };
    }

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
        if std::env::var_os("PICO_ISLAND_SPACE").is_none_or(|v| v != "0") {
            pin(ns);
        }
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

    /// The Dock's icon: `png`, or the app's own (`None`).
    #[expect(unsafe_code, reason = "AppKit's setter is marked unsafe for its nil case, which restores the app's icon")]
    pub fn dock_icon(png: Option<Vec<u8>>) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        use objc2::AllocAnyThread;
        let image = png.and_then(|bytes| {
            objc2_app_kit::NSImage::initWithData(
                objc2_app_kit::NSImage::alloc(),
                &objc2_foundation::NSData::with_bytes(&bytes),
            )
        });
        // SAFETY: `image` is a live NSImage, or nil, which AppKit documents as restoring the
        // application's own icon; on the main thread, as AppKit wants.
        unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(image.as_deref()) };
    }

    /// macOS dictation into the focused field: `startDictation:` up the responder chain, as the
    /// Edit menu's Start Dictation sends it (macOS asks to turn dictation on, the first time).
    #[expect(unsafe_code, reason = "sending an AppKit action by selector")]
    pub fn dictate() {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let app = NSApplication::sharedApplication(mtm);
        // SAFETY: `startDictation:` is the selector AppKit's own menu item sends, with no target
        // (the responder chain) and no sender, which it accepts.
        let _ = unsafe { app.sendAction_to_from(objc2::sel!(startDictation:), None, None) };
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
    pub fn dictate() {}
    pub fn dock_icon(_: Option<Vec<u8>>) {}
    pub fn screenshotting() -> bool {
        false
    }
    pub fn windows() -> Vec<super::OnScreen> {
        Vec::new()
    }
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
        assert_eq!(frame(&laptop), Rect { x: 326.0, y: 0.0, w: WIDTH, h: TALL });
        // A short screen to the right of it: as tall as fits, still at its top.
        let side = Screen { x: 1512.0, y: -200.0, w: 1280.0, h: 720.0, notch: notch(1280.0, 0.0, 0.0, 0.0, 24.0) };
        assert_eq!(frame(&side), Rect { x: 1722.0, y: -200.0, w: WIDTH, h: 612.0 });

        let collapsed = Rect { x: 288.0, y: 0.0, w: 184.0, h: 32.0 };
        assert!(collapsed.contains(380.0, 0.0), "the top edge, under the notch");
        assert!(!collapsed.contains(380.0, 32.0) && !collapsed.contains(287.0, 10.0), "just outside");
    }

    fn on(owner: &str, layer: isize, name: Option<&str>, width: f64) -> OnScreen {
        OnScreen { owner: owner.into(), layer, name: name.map(Into::into), width }
    }

    /// What a 16" MacBook Pro (1728 points wide) had on screen, macOS 27.
    fn desktop(dock_showing: bool, mission_control: bool) -> Vec<OnScreen> {
        let mut windows = vec![
            on("Pico", 27, Some("Pico island"), 860.0),
            on("Window Server", 24, Some("Menubar"), 1728.0),
            on("Rex", 0, Some("pico - pico"), 1688.0),
            on("Finder", -2_147_483_603, Some(""), 1728.0),
            on("WindowManager", -2_147_483_624, Some("Wallpaper"), 1728.0),
        ];
        if dock_showing || mission_control {
            // The Dock spans the screen showing either way: it can't tell them apart.
            windows.push(on("Dock", 20, Some("Dock"), 1728.0));
        }
        if mission_control {
            windows.extend([
                on("WindowManager", 19, Some("ExposeShieldWindow"), 1728.0),
                on("WindowManager", 14, Some("Spaces Bar"), 1728.0),
                on("WindowManager", 2, Some("Window Highlight Overlay"), 158.0),
            ]);
        }
        windows
    }

    #[test]
    fn mission_control_is_its_shield_and_spaces_bar_not_the_dock() {
        assert!(!mission_control(&desktop(false, false), 1728.0));
        assert!(!mission_control(&desktop(true, false), 1728.0), "the Dock showing isn't Mission Control");
        assert!(mission_control(&desktop(false, true), 1728.0));
        // Without screen recording macOS keeps the names back: owner, level and width tell it.
        let unnamed = |w: Vec<OnScreen>| w.into_iter().map(|w| OnScreen { name: None, ..w }).collect::<Vec<_>>();
        assert!(mission_control(&unnamed(desktop(false, true)), 1728.0));
        assert!(!mission_control(&unnamed(desktop(true, false)), 1728.0));
        // Something of WindowManager's at that level, but not across the screen: not it.
        assert!(!mission_control(&[on("WindowManager", 14, None, 300.0)], 1728.0));
    }

    /// The window list as macOS gives it, read: the menu bar's in it, and Mission Control is
    /// up or not as it is now (`PICO_MISSION_CONTROL=1` says it is).
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "needs a screen: cargo test -- --ignored"]
    fn the_window_list_is_read() {
        let windows = mac::windows();
        let menu_bar = windows.iter().find(|w| w.owner == "Window Server" && w.layer == 24);
        assert!(menu_bar.is_some_and(|m| m.width > 0.0), "{windows:#?}");
        let up = std::env::var_os("PICO_MISSION_CONTROL").is_some_and(|v| v == "1");
        assert_eq!(mission_control(&windows, menu_bar.map_or(0.0, |m| m.width)), up, "{windows:#?}");
    }

    #[test]
    fn over_mission_control_the_pointer_opens_nothing_until_it_has_left() {
        let mut d = Desktops::default();
        assert!(d.counts(true, false), "no Mission Control: it opens");
        assert!(!d.counts(true, true), "Mission Control came up: it shuts");
        assert!(!d.counts(true, false), "gone again, the pointer still there: still shut");
        assert!(!d.counts(false, false));
        assert!(d.counts(true, false), "left and back: it opens");

        let mut d = Desktops::default();
        assert!(!d.counts(true, true), "come over in Mission Control: shut");
        assert!(!d.counts(false, true) && !d.counts(true, true), "away and back, still up: shut");
    }
}
