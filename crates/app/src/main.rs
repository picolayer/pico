//! Pico on macOS: no Dock icon, a menu bar icon, ⌥Space for the panel. The hub runs as its own
//! process (started here if it isn't running), so the panel only draws and sends.

use anyhow::{Context as _, Result};
use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui_kit::{
    ActivationPolicy, AnyWindowHandle, App, AppContext as _, Bounds, Entity, Global, KeyBinding,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, point, px, size,
};
use pico_app::spotlight::Spotlight;
use pico_app::theme;
use pico_client::Client;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

gpui_kit::actions!(pico, [Quit]);

const PANEL_WIDTH: f32 = 680.;
const PANEL_HEIGHT: f32 = 440.;

/// The panel's window, its view, and whether it's on screen.
struct Panel {
    window: AnyWindowHandle,
    view: Entity<Spotlight>,
    shown: bool,
}

impl Global for Panel {}

/// What the menu bar icon and the hotkey ask for, from AppKit's callbacks.
enum Shell {
    Toggle,
    Open,
    Quit,
}

/// Keeps the menu bar icon and the hotkey registered for as long as the app runs.
struct Native {
    _tray: tray_icon::TrayIcon,
    _hotkeys: global_hotkey::GlobalHotKeyManager,
}

impl Global for Native {}

fn main() {
    let dir = dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("pico-next");
    let client = match hub(&dir) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("pico: the hub didn't start: {e:#}");
            // The panel still opens, and says it can't reach the hub.
            Client::new("http://127.0.0.1:7610", "")
        }
    };
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx: &mut App| {
        gpui_kit::init(cx);
        cx.set_activation_policy(ActivationPolicy::Accessory);
        theme::apply(theme::is_dark(cx.window_appearance()), cx);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        let (tx, mut rx) = mpsc::unbounded();
        let hotkey = match native(cx, tx) {
            Ok(label) => label,
            Err(e) => {
                eprintln!("pico: no menu bar icon or hotkey: {e:#}");
                String::new()
            }
        };
        if !hotkey.is_empty() {
            eprintln!("pico: {hotkey} opens the panel");
        }
        open_panel(Arc::new(client), cx);
        cx.spawn(async move |cx| {
            while let Some(msg) = rx.next().await {
                cx.update(|cx| match msg {
                    Shell::Toggle => toggle(cx),
                    Shell::Open => show(cx),
                    Shell::Quit => cx.quit(),
                });
            }
        })
        .detach();
    });
}

/// The hub that keeps everything: the one running, or one started now from the same folder as
/// this app. It keeps running after the app quits.
fn hub(dir: &Path) -> Result<Client> {
    if let Ok(c) = Client::from_dir(dir)
        && c.health().is_ok()
    {
        return Ok(c);
    }
    std::fs::create_dir_all(dir)?;
    let _ = std::fs::remove_file(dir.join("hub.json"));
    let exe: PathBuf = std::env::current_exe()?.with_file_name("pico-hub");
    let log = std::fs::File::create(dir.join("hub.log"))?;
    Command::new(&exe)
        .args(["serve", "--dir"])
        .arg(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .with_context(|| format!("starting {}", exe.display()))?;
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Ok(c) = Client::from_dir(dir)
            && c.health().is_ok()
        {
            return Ok(c);
        }
        if Instant::now() > deadline {
            anyhow::bail!("it didn't answer within 5 s (see {})", dir.join("hub.log").display());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// The panel: a floating window that doesn't take over the app, on every Space, centred near the
/// top of the main display like Spotlight.
fn open_panel(backend: Arc<dyn pico_app::backend::Backend>, cx: &mut App) {
    let display = cx.primary_display().map(|d| d.bounds());
    let origin = display.map_or(point(px(200.), px(160.)), |d| {
        point(d.origin.x + (d.size.width - px(PANEL_WIDTH)) / 2., d.origin.y + d.size.height * 0.18)
    });
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size: size(px(PANEL_WIDTH), px(PANEL_HEIGHT)) })),
        kind: WindowKind::PopUp,
        focus: true,
        show: true,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        let view = cx.new(|cx| Spotlight::new(backend.clone(), window, cx));
        pico_app::spotlight::follow(backend, view.read(cx).feed());
        view.update(cx, |v, cx| {
            v.on_hide(hidden);
            v.focus_prompt(window, cx);
        });
        view
    });
    cx.spawn(async move |cx| {
        let Ok((window, view)) = opening.await else { return };
        cx.update(|cx| cx.set_global(Panel { window, view, shown: true }));
    })
    .detach();
}

fn toggle(cx: &mut App) {
    let shown = cx.try_global::<Panel>().is_some_and(|p| p.shown);
    if shown { hide(cx) } else { show(cx) }
}

fn show(cx: &mut App) {
    let Some(panel) = cx.try_global::<Panel>() else { return };
    let (handle, view) = (panel.window, panel.view.clone());
    let _ = handle.update(cx, |_, window, cx| {
        appkit::order_front(window);
        let prompt = view.read(cx).prompt_focus(cx);
        prompt.focus(window, cx);
    });
    cx.global_mut::<Panel>().shown = true;
}

/// Hide the panel from inside its own window (Esc, clicking away): the window is already at
/// hand, and updating it again from here would fail.
fn hidden(window: &mut gpui_kit::Window, cx: &mut App) {
    appkit::order_out(window);
    if cx.has_global::<Panel>() {
        cx.global_mut::<Panel>().shown = false;
    }
}

fn hide(cx: &mut App) {
    let Some(panel) = cx.try_global::<Panel>() else { return };
    let handle = panel.window;
    let _ = handle.update(cx, |_, window, _| appkit::order_out(window));
    cx.global_mut::<Panel>().shown = false;
}

/// The menu bar icon (Open, Quit) and the global hotkey. ⌥Space, except while today's Pico is
/// installed: it has ⌥Space, and macOS would open both, so this one takes ⌥⇧Space until it
/// replaces it. Returns the hotkey's name.
fn native(cx: &mut App, tx: mpsc::UnboundedSender<Shell>) -> Result<String> {
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};

    let hotkeys = GlobalHotKeyManager::new()?;
    let mut keys = vec![
        (HotKey::new(Some(Modifiers::ALT), Code::Space), "⌥Space"),
        (HotKey::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::Space), "⌥⇧Space"),
    ];
    if Path::new("/Applications/Pico.app").exists() {
        keys.reverse();
    }
    let (key, label) = keys
        .into_iter()
        .find(|(k, _)| hotkeys.register(*k).is_ok())
        .context("neither ⌥Space nor ⌥⇧Space could be registered")?;
    let id = key.id();
    let to_shell = tx.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.id == id && e.state == HotKeyState::Pressed {
            let _ = to_shell.unbounded_send(Shell::Toggle);
        }
    }));

    let open = MenuItem::new(format!("Open Pico\t{label}"), true, None);
    let quit = MenuItem::new("Quit Pico", true, None);
    let menu = Menu::new();
    menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit])?;
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        let msg = if e.id == open_id {
            Shell::Open
        } else if e.id == quit_id {
            Shell::Quit
        } else {
            return;
        };
        let _ = tx.unbounded_send(msg);
    }));
    let tray = tray_icon::TrayIconBuilder::new()
        .with_icon(ring_icon())
        .with_icon_as_template(true)
        .with_menu(Box::new(menu))
        .with_tooltip("Pico")
        .build()?;
    cx.set_global(Native { _tray: tray, _hotkeys: hotkeys });
    Ok(label.to_string())
}

/// Pico's ring, for the menu bar: drawn as a template, so macOS tints it for the bar.
fn ring_icon() -> tray_icon::Icon {
    const N: u32 = 36;
    let (c, outer, inner) = (N as f32 / 2., 14.5_f32, 9.5_f32);
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            let a = ((outer - d).clamp(0., 1.) * (d - inner).clamp(0., 1.) * 255.) as u8;
            rgba.extend_from_slice(&[0, 0, 0, a]);
        }
    }
    tray_icon::Icon::from_rgba(rgba, N, N).expect("a 36×36 icon")
}

/// Showing and hiding the panel's window at once, without closing it.
mod appkit {
    use gpui_kit::Window;
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    fn ns_window(window: &Window) -> Option<*mut AnyObject> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(h) = handle.as_raw() else { return None };
        let view = h.ns_view.as_ptr() as *mut AnyObject;
        let w: *mut AnyObject = unsafe { msg_send![view, window] };
        (!w.is_null()).then_some(w)
    }

    pub fn order_out(window: &Window) {
        if let Some(w) = ns_window(window) {
            let _: () = unsafe { msg_send![w, orderOut: std::ptr::null_mut::<AnyObject>()] };
        }
    }

    pub fn order_front(window: &Window) {
        if let Some(w) = ns_window(window) {
            let _: () = unsafe { msg_send![w, makeKeyAndOrderFront: std::ptr::null_mut::<AnyObject>()] };
        }
    }
}
