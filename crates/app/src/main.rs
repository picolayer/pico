//! Pico on macOS: in the Dock and the menu bar, and a hotkey for the panel, each set in
//! `config.toml` (changes apply at once). The hub runs as its own process, started here if it
//! isn't running, so the panel only draws and sends.

use anyhow::{Context as _, Result};
use futures::StreamExt as _;
use futures::channel::mpsc;
use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::HotKey;
use gpui_kit::{
    ActivationPolicy, AnyWindowHandle, App, AppContext as _, Bounds, Entity, Global, KeyBinding, Menu, MenuItem,
    SharedString, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, point, px, size,
};
use pico_app::config::{self, Config};
use pico_app::spotlight::{Dismissed, Spotlight};
use pico_app::theme;
use pico_client::Client;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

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

/// What the panel should say about the config, kept for when the panel is there to say it.
#[derive(Default)]
struct Notice(Option<SharedString>);

impl Global for Notice {}

/// What the menu bar icon, the hotkey and the config file ask for, from their own callbacks.
enum Shell {
    Toggle,
    Open,
    Quit,
    /// `config.toml` changed: its settings, or why they can't be read.
    Config(Result<Config, String>),
}

/// The hotkey and the menu bar icon, as `config.toml` has them now.
struct Native {
    hotkeys: GlobalHotKeyManager,
    /// The hotkey registered, and how the config wrote it.
    hotkey: Option<(HotKey, String)>,
    /// Open and Quit, for the menu bar icon.
    menu: tray_icon::menu::Menu,
    tray: Option<tray_icon::TrayIcon>,
}

impl Global for Native {}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
    let dir = dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("pico-next");
    let config_path = dir.join("config.toml");
    // Today's Pico has ⌥Space, and macOS would open both: while it's installed, this one starts
    // on ⌥⇧Space.
    let first_hotkey = if Path::new("/Applications/Pico.app").exists() { "alt+shift+space" } else { "alt+space" };
    let config = config::load(&config_path, first_hotkey).map_err(|e| e.to_string());
    let client = hub(&dir).unwrap_or_else(|e| {
        tracing::error!("the hub didn't start: {e:#}");
        // The panel still opens, and says it can't reach the hub.
        Client::new("http://127.0.0.1:7610", "")
    });
    let app = gpui_kit::application().with_assets(gpui_kit::assets::Assets);
    // A click on the Dock icon opens the panel.
    app.on_reopen(show);
    app.run(move |cx: &mut App| {
        gpui_kit::init(cx);
        theme::apply(theme::is_dark(cx.window_appearance()), cx);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        cx.set_menus(vec![Menu {
            name: "Pico".into(),
            items: vec![MenuItem::action("Quit Pico", Quit)],
            disabled: false,
        }]);
        cx.set_global(Notice::default());
        let (tx, mut rx) = mpsc::unbounded();
        if let Err(e) = start_native(cx, &tx) {
            tracing::error!("no hotkey or menu bar icon: {e:#}");
        }
        open_panel(client, cx);
        apply(config, cx);
        watch(config_path, tx);
        cx.spawn(async move |cx| {
            while let Some(msg) = rx.next().await {
                cx.update(|cx| match msg {
                    Shell::Toggle => toggle(cx),
                    Shell::Open => show(cx),
                    Shell::Quit => cx.quit(),
                    Shell::Config(c) => apply(c, cx),
                });
            }
        })
        .detach();
    });
}

/// Make the app match `config` (or say why it can't be read, keeping what's set).
fn apply(config: Result<Config, String>, cx: &mut App) {
    let notice = match config {
        Err(e) => Some(format!("config.toml: {e}")),
        Ok(c) => {
            cx.set_activation_policy(if c.app.dock_icon {
                ActivationPolicy::Regular
            } else {
                ActivationPolicy::Accessory
            });
            let mut problems = vec![];
            if cx.has_global::<Native>() {
                let native = cx.global_mut::<Native>();
                if let Err(e) = native.set_hotkey(&c.app.hotkey) {
                    problems.push(e);
                }
                if let Err(e) = native.set_menu_bar_icon(c.app.menu_bar_icon) {
                    problems.push(format!("no menu bar icon: {e:#}"));
                }
            }
            (!problems.is_empty()).then(|| format!("config.toml: {}", problems.join(" · ")))
        }
    };
    if let Some(n) = &notice {
        tracing::warn!("{n}");
    }
    show_notice(notice.map(SharedString::from), cx);
}

/// Show `notice` in the panel, or keep it until the panel opens.
fn show_notice(notice: Option<SharedString>, cx: &mut App) {
    cx.global_mut::<Notice>().0.clone_from(&notice);
    if let Some(panel) = cx.try_global::<Panel>() {
        let view = panel.view.clone();
        view.update(cx, |v, cx| v.show_notice(notice, cx));
    }
}

/// Watch `config.toml`, and send its settings whenever it changes.
fn watch(path: PathBuf, tx: mpsc::UnboundedSender<Shell>) {
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let spawned = std::thread::Builder::new().name("pico-config".into()).spawn(move || {
        let mut last: Option<SystemTime> = modified(&path);
        while !tx.is_closed() {
            std::thread::sleep(Duration::from_secs(1));
            let now = modified(&path);
            if now == last {
                continue;
            }
            last = now;
            let config = std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| config::parse(&text).map_err(|e| e.to_string()));
            let _ = tx.unbounded_send(Shell::Config(config));
        }
    });
    if let Err(e) = spawned {
        tracing::error!("can't watch config.toml: {e}");
    }
}

/// The hotkey manager and the menu bar icon's menu, with their callbacks; [`apply`] sets which
/// hotkey and whether the icon shows.
fn start_native(cx: &mut App, tx: &mpsc::UnboundedSender<Shell>) -> Result<()> {
    use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};

    let to_shell = tx.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            let _ = to_shell.unbounded_send(Shell::Toggle);
        }
    }));
    let open = MenuItem::new("Open Pico", true, None);
    let quit = MenuItem::new("Quit Pico", true, None);
    let menu = Menu::new();
    menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit])?;
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    let to_shell = tx.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        let msg = if e.id == open_id {
            Shell::Open
        } else if e.id == quit_id {
            Shell::Quit
        } else {
            return;
        };
        let _ = to_shell.unbounded_send(msg);
    }));
    cx.set_global(Native { hotkeys: GlobalHotKeyManager::new()?, hotkey: None, menu, tray: None });
    Ok(())
}

impl Native {
    /// Make `written` (`"alt+shift+space"`) the hotkey. If it can't be read or registered, the one
    /// before stays, and the error says why.
    fn set_hotkey(&mut self, written: &str) -> Result<(), String> {
        if self.hotkey.as_ref().is_some_and(|(_, w)| w == written) {
            return Ok(());
        }
        let key: HotKey = written.parse().map_err(|e| format!("hotkey \"{written}\" isn't a key: {e}"))?;
        self.hotkeys.register(key).map_err(|e| format!("hotkey \"{written}\" can't be used: {e}"))?;
        if let Some((old, _)) = self.hotkey.replace((key, written.to_string())) {
            let _ = self.hotkeys.unregister(old);
        }
        let label = self.hotkey.as_ref().map_or(written, |(_, w)| w);
        tracing::info!("{label} opens the panel");
        Ok(())
    }

    fn set_menu_bar_icon(&mut self, on: bool) -> Result<()> {
        match (on, self.tray.is_some()) {
            (true, false) => {
                self.tray = Some(
                    tray_icon::TrayIconBuilder::new()
                        .with_icon(ring_icon())
                        .with_icon_as_template(true)
                        .with_menu(Box::new(self.menu.clone()))
                        .with_tooltip("Pico")
                        .build()?,
                );
            }
            (false, true) => self.tray = None,
            _ => {}
        }
        Ok(())
    }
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
fn open_panel(client: Client, cx: &mut App) {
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
        let view = cx.new(|cx| Spotlight::new(Arc::new(client.clone()), window, cx));
        if let Err(e) = pico_app::spotlight::follow(client, view.read(cx).feed()) {
            tracing::error!("can't follow the hub: {e}");
        }
        cx.subscribe(&view, |_, _: &Dismissed, cx| hide(cx)).detach();
        appkit::without_animation(window);
        let prompt = view.read(cx).prompt_focus(cx);
        prompt.focus(window, cx);
        view
    });
    cx.spawn(async move |cx| {
        let Ok((window, view)) = opening.await else { return };
        cx.update(|cx| {
            cx.set_global(Panel { window, view, shown: true });
            // What the config said before the panel was there to say it.
            let notice = cx.try_global::<Notice>().and_then(|n| n.0.clone());
            show_notice(notice, cx);
        });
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

fn hide(cx: &mut App) {
    let Some(panel) = cx.try_global::<Panel>() else { return };
    let handle = panel.window;
    let _ = handle.update(cx, |_, window, _| appkit::order_out(window));
    cx.global_mut::<Panel>().shown = false;
}

/// Pico's ring, for the menu bar: drawn as a template, so macOS tints it for the bar.
fn ring_icon() -> tray_icon::Icon {
    const N: u32 = 36;
    let (c, outer, inner) = (N as f32 / 2., 14.5_f32, 9.5_f32);
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            let coverage = (outer - d).clamp(0., 1.) * (d - inner).clamp(0., 1.);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "coverage is in 0..=1")]
            let a = (coverage * 255.).round() as u8;
            rgba.extend_from_slice(&[0, 0, 0, a]);
        }
    }
    tray_icon::Icon::from_rgba(rgba, N, N).expect("a 36×36 icon")
}

/// Showing and hiding the panel's window at once, without closing it: GPUI has no call for it,
/// so these send AppKit's own messages to the window behind GPUI's.
#[allow(unsafe_code, reason = "two AppKit messages GPUI doesn't wrap; see the SAFETY notes")]
mod appkit {
    use gpui_kit::Window;
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    fn ns_window(window: &Window) -> Option<*mut AnyObject> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(h) = handle.as_raw() else { return None };
        let view = h.ns_view.as_ptr().cast::<AnyObject>();
        // SAFETY: `view` is the live NSView GPUI made for this window (the handle borrows the
        // window), and `-[NSView window]` takes no arguments and returns its NSWindow or nil.
        let w: *mut AnyObject = unsafe { msg_send![view, window] };
        (!w.is_null()).then_some(w)
    }

    pub fn order_out(window: &Window) {
        if let Some(w) = ns_window(window) {
            // SAFETY: `w` is the window's live NSWindow; `-orderOut:` takes a sender, which may be nil.
            let _: () = unsafe { msg_send![w, orderOut: std::ptr::null_mut::<AnyObject>()] };
        }
    }

    /// No fade when it shows or goes: GPUI animates pop-ups like utility windows.
    pub fn without_animation(window: &Window) {
        /// `NSWindowAnimationBehaviorNone`.
        const NONE: isize = 2;
        if let Some(w) = ns_window(window) {
            // SAFETY: `w` is the window's live NSWindow; `-setAnimationBehavior:` takes an NSInteger.
            let _: () = unsafe { msg_send![w, setAnimationBehavior: NONE] };
        }
    }

    pub fn order_front(window: &Window) {
        if let Some(w) = ns_window(window) {
            // SAFETY: as above, for `-makeKeyAndOrderFront:`.
            let _: () = unsafe { msg_send![w, makeKeyAndOrderFront: std::ptr::null_mut::<AnyObject>()] };
        }
    }
}
