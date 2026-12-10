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
    SharedString, SystemMenuType, TitlebarOptions, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
    point, px, size,
};
use pico_app::config::{self, Config, Notice};
use pico_app::settings::{Category, Settings, Wrote};
use pico_app::spotlight::{Dismissed, SHADOW_ROOM, Spotlight};
use pico_app::theme::{self, Themes};
use pico_app::updates::{self, Status, Updates};
use pico_client::Client;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

gpui_kit::actions!(pico, [Quit, OpenSettings, About, CheckForUpdates, RestartToUpdate, Hide, HideOthers, ShowAll]);

const PANEL_WIDTH: f32 = 680.;
const PANEL_HEIGHT: f32 = 440.;

/// The panel's window, its view, and whether it's on screen.
struct Panel {
    window: AnyWindowHandle,
    view: Entity<Spotlight>,
    shown: bool,
}

impl Global for Panel {}

/// Where the settings live.
struct Paths {
    config: PathBuf,
    themes: PathBuf,
}

impl Global for Paths {}

/// The Settings window, while it's open.
struct SettingsWindow {
    window: AnyWindowHandle,
    view: Entity<Settings>,
}

impl Global for SettingsWindow {}

/// What the menu bar icon, the hotkey and the config file ask for, from their own callbacks.
enum Shell {
    Toggle,
    Open,
    Settings,
    /// Restart into the update when one is ready; otherwise look for one.
    Update,
    Quit,
    /// `config.toml` changed: its settings, or why they can't be read.
    Config(Result<Config, String>),
}

/// The hotkey and the menu bar icon, as `config.toml` has them now.
struct Native {
    hotkeys: GlobalHotKeyManager,
    /// The hotkey registered, and how the config wrote it.
    hotkey: Option<(HotKey, String)>,
    /// The menu bar icon's menu, and the items in it that change: Open shows the hotkey, and
    /// the update item says what it will do.
    menu: tray_icon::menu::Menu,
    open: tray_icon::menu::MenuItem,
    update: tray_icon::menu::MenuItem,
    tray: Option<tray_icon::TrayIcon>,
}

impl Global for Native {}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
    // `PICO_DIR` runs it over other data, as script/compare does; the hub then starts on
    // `PICO_HUB_PORT` if it's set.
    let dir = std::env::var_os("PICO_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("pico-next"));
    let config_path = dir.join("config.toml");
    let themes_dir = dir.join("themes");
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
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &OpenSettings, cx| open_settings(cx));
        cx.on_action(|_: &About, cx| {
            cx.activate(true);
            appkit::about();
        });
        cx.on_action(|_: &CheckForUpdates, cx| check_for_updates(cx));
        cx.on_action(|_: &RestartToUpdate, cx| updates::restart(cx));
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-,", OpenSettings, None),
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("alt-cmd-h", HideOthers, None),
        ]);
        app_menu(cx);
        cx.observe_global::<Updates>(|cx| {
            app_menu(cx);
            let label = update_label(cx);
            if let Some(native) = cx.try_global::<Native>() {
                native.update.set_text(label);
            }
        })
        .detach();
        cx.set_global(Notice::default());
        cx.set_global(Paths { config: config_path.clone(), themes: themes_dir.clone() });
        let (tx, mut rx) = mpsc::unbounded();
        if let Err(e) = start_native(cx, &tx) {
            tracing::error!("no hotkey or menu bar icon: {e:#}");
        }
        open_panel(client, cx);
        apply(config, cx);
        watch(config_path, themes_dir, tx);
        updates::start(cx);
        // `open "Pico Next.app" --args --settings [appearance]` starts with Settings open.
        let mut args = std::env::args().skip_while(|a| a != "--settings");
        if args.next().is_some() {
            let category = args.next().filter(|c| c == "appearance").map(|_| Category::Appearance);
            open_settings(cx);
            if let Some(c) = category {
                show_category(c, cx);
            }
        }
        cx.spawn(async move |cx| {
            while let Some(msg) = rx.next().await {
                cx.update(|cx| match msg {
                    Shell::Toggle => toggle(cx),
                    Shell::Open => show(cx),
                    Shell::Settings => open_settings(cx),
                    Shell::Update if ready(cx) => updates::restart(cx),
                    Shell::Update => check_for_updates(cx),
                    Shell::Quit => cx.quit(),
                    Shell::Config(c) => apply(c, cx),
                });
            }
        })
        .detach();
    });
}

/// The app menu, as Mac apps have it; the update item says what it will do.
fn app_menu(cx: &mut App) {
    let update = if ready(cx) {
        MenuItem::action("Restart to Update", RestartToUpdate)
    } else {
        MenuItem::action("Check for Updates…", CheckForUpdates)
    };
    cx.set_menus(vec![Menu {
        name: "Pico".into(),
        items: vec![
            MenuItem::action("About Pico", About),
            update,
            MenuItem::separator(),
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("Hide Pico", Hide),
            MenuItem::action("Hide Others", HideOthers),
            MenuItem::action("Show All", ShowAll),
            MenuItem::separator(),
            MenuItem::action("Quit Pico", Quit),
        ],
        disabled: false,
    }]);
}

/// Whether an update is downloaded, waiting for a restart.
fn ready(cx: &App) -> bool {
    cx.try_global::<Updates>().is_some_and(|u| matches!(u.status, Status::Ready(_)))
}

fn update_label(cx: &App) -> &'static str {
    if ready(cx) { "Restart to Update" } else { "Check for Updates…" }
}

/// Look for an update, with Settings open where it says how that goes.
fn check_for_updates(cx: &mut App) {
    open_settings(cx);
    show_category(Category::General, cx);
    updates::check(cx);
}

/// Make the app match `config` (or say why it can't be read, keeping what's set), with the themes
/// as they are now.
fn apply(config: Result<Config, String>, cx: &mut App) {
    let mut notice = match config {
        Err(e) => Some(format!("config.toml: {e}")),
        Ok(c) => {
            cx.set_global(c.clone());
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
    let (themes, theme_problems) = Themes::load(&cx.global::<Paths>().themes);
    cx.set_global(themes);
    let look_problems = theme::refresh(theme::is_dark(cx.window_appearance()), cx);
    let more: Vec<String> = theme_problems.into_iter().chain(look_problems).collect();
    if !more.is_empty() {
        let more = more.join(" · ");
        notice = Some(notice.map_or(more.clone(), |n| format!("{n} · {more}")));
    }
    if let Some(n) = &notice {
        tracing::warn!("{n}");
    }
    show_notice(notice.map(SharedString::from), cx);
}

/// Show `notice` in the panel and Settings, or keep it until the panel opens.
fn show_notice(notice: Option<SharedString>, cx: &mut App) {
    cx.global_mut::<Notice>().0.clone_from(&notice);
    cx.refresh_windows();
    if let Some(panel) = cx.try_global::<Panel>() {
        let view = panel.view.clone();
        view.update(cx, |v, cx| v.show_notice(notice, cx));
    }
}

/// Watch `config.toml` and the themes, and send the settings again whenever either changes.
fn watch(config: PathBuf, themes: PathBuf, tx: mpsc::UnboundedSender<Shell>) {
    let spawned = std::thread::Builder::new().name("pico-config".into()).spawn(move || {
        let mut last = stamp(&config, &themes);
        while !tx.is_closed() {
            std::thread::sleep(Duration::from_secs(1));
            let now = stamp(&config, &themes);
            if now == last {
                continue;
            }
            last = now;
            let _ = tx.unbounded_send(Shell::Config(read(&config)));
        }
    });
    if let Err(e) = spawned {
        tracing::error!("can't watch config.toml: {e}");
    }
}

/// When `config` and the newest theme file last changed.
fn stamp(config: &Path, themes: &Path) -> (Option<SystemTime>, Option<SystemTime>) {
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let newest_theme = std::fs::read_dir(themes)
        .ok()
        .and_then(|dir| dir.filter_map(Result::ok).filter_map(|e| modified(&e.path())).max());
    (modified(config), newest_theme.max(modified(themes)))
}

/// The settings in `config.toml`, or why they can't be read.
fn read(path: &Path) -> Result<Config, String> {
    std::fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|text| config::parse(&text).map_err(|e| e.to_string()))
}

/// Show `category` in Settings once it's open (it opens on a later turn).
fn show_category(category: Category, cx: &mut App) {
    cx.spawn(async move |cx| {
        for _ in 0..50 {
            let shown = cx.update(|cx| {
                let Some(view) = cx.try_global::<SettingsWindow>().map(|s| s.view.clone()) else { return false };
                view.update(cx, |v, cx| v.show(category, cx));
                true
            });
            if shown {
                return;
            }
            cx.background_executor().timer(Duration::from_millis(20)).await;
        }
    })
    .detach();
}

/// Open Settings, or bring it forward if it's open.
fn open_settings(cx: &mut App) {
    cx.activate(true);
    if let Some(open) = cx.try_global::<SettingsWindow>()
        && open.window.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return;
    }
    let path = cx.global::<Paths>().config.clone();
    let window_size = size(px(760.), px(560.));
    let bounds = cx.primary_display().map_or(Bounds { origin: point(px(200.), px(120.)), size: window_size }, |d| {
        Bounds::centered_at(d.bounds().center(), window_size)
    });
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("Pico Settings".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(14.), px(14.))),
        }),
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(620.), px(420.))),
        focus: true,
        show: true,
        ..Default::default()
    };
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        let view = cx.new(|cx| Settings::new(path.clone(), window, cx));
        // Written by Settings: apply it now, not when the watcher next looks.
        cx.subscribe(&view, move |_, _: &Wrote, cx| apply(read(&path), cx)).detach();
        view
    });
    cx.spawn(async move |cx| {
        if let Ok((window, view)) = opening.await {
            cx.update(|cx| cx.set_global(SettingsWindow { window, view }));
        }
    })
    .detach();
}

/// The hotkey manager and the menu bar icon's menu, with their callbacks; [`apply`] sets which
/// hotkey and whether the icon shows.
fn start_native(cx: &mut App, tx: &mpsc::UnboundedSender<Shell>) -> Result<()> {
    use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
    use tray_icon::menu::accelerator::{Accelerator, Code, Modifiers};
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};

    let to_shell = tx.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            let _ = to_shell.unbounded_send(Shell::Toggle);
        }
    }));
    // Open shows the hotkey once [`apply`] sets it.
    let open = MenuItem::new("Open Pico", true, None);
    let update = MenuItem::new(update_label(cx), true, None);
    let settings = MenuItem::new("Settings…", true, Some(Accelerator::new(Some(Modifiers::SUPER), Code::Comma)));
    let quit = MenuItem::new("Quit Pico", true, Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyQ)));
    let menu = Menu::new();
    let separator = PredefinedMenuItem::separator();
    menu.append_items(&[&open, &separator, &update, &settings, &PredefinedMenuItem::separator(), &quit])?;
    let ids = (open.id().clone(), update.id().clone(), settings.id().clone(), quit.id().clone());
    let to_shell = tx.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        let (open_id, update_id, settings_id, quit_id) = &ids;
        let msg = if e.id == *open_id {
            Shell::Open
        } else if e.id == *update_id {
            Shell::Update
        } else if e.id == *settings_id {
            Shell::Settings
        } else if e.id == *quit_id {
            Shell::Quit
        } else {
            return;
        };
        let _ = to_shell.unbounded_send(msg);
    }));
    cx.set_global(Native { hotkeys: GlobalHotKeyManager::new()?, hotkey: None, menu, open, update, tray: None });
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
        // Shown beside Open in the menu bar icon's menu, as macOS writes it (⌥⇧Space).
        if let Err(e) = self.open.set_accelerator(written.parse().ok()) {
            tracing::warn!("the menu can't show {written}: {e}");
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
/// this app. It keeps running after the app quits; a hub of another version (the one running when
/// Pico updated) is stopped, and this version's started.
fn hub(dir: &Path) -> Result<Client> {
    if let Ok(c) = Client::from_dir(dir)
        && let Ok(health) = c.health()
    {
        if health.version == updates::version() {
            return Ok(c);
        }
        tracing::info!(running = %health.version, "replacing the hub with {}'s", updates::version());
        if let Err(e) = c.stop() {
            // A hub from before it could be asked to stop: better the old hub than none.
            tracing::warn!("keeping the hub of version {}, which can't be stopped: {e:#}", health.version);
            return Ok(c);
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while c.health().is_ok() {
            if Instant::now() > deadline {
                anyhow::bail!("the hub of version {} didn't stop", health.version);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    std::fs::create_dir_all(dir)?;
    let _ = std::fs::remove_file(dir.join("hub.json"));
    let exe: PathBuf = std::env::current_exe()?.with_file_name("pico-hub");
    let log = std::fs::File::create(dir.join("hub.log"))?;
    let mut serve = Command::new(&exe);
    serve.args(["serve", "--dir"]).arg(dir);
    if let Some(port) = std::env::var_os("PICO_HUB_PORT") {
        serve.arg("--port").arg(port);
    }
    serve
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
    // The window holds the panel and, around it, room for its shadow.
    let room = px(SHADOW_ROOM);
    let window_size = size(px(PANEL_WIDTH) + room * 2., px(PANEL_HEIGHT) + room * 2.);
    let origin = display.map_or(point(px(200.), px(160.)), |d| {
        point(d.origin.x + (d.size.width - window_size.width) / 2., d.origin.y + d.size.height * 0.18 - room)
    });
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size: window_size })),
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
        appkit::borderless(window);
        let prompt = view.read(cx).prompt_focus(cx);
        prompt.focus(window, cx);
        view
    });
    cx.spawn(async move |cx| {
        let Ok((window, view)) = opening.await else { return };
        cx.update(|cx| {
            let _ = window.update(cx, |_, window, cx| transparent_root(window, cx));
            cx.set_global(Panel { window, view, shown: true });
            // What the config said before the panel was there to say it.
            let notice = cx.try_global::<Notice>().and_then(|n| n.0.clone());
            show_notice(notice, cx);
        });
    })
    .detach();
}

/// Nothing behind the panel: gpui-component's root fills the window's rectangle with the theme's
/// background (rounded as macOS rounds windows, which a borderless one isn't), and that rectangle
/// would show at the panel's corners and in the room for its shadow.
fn transparent_root(window: &mut gpui_kit::Window, cx: &mut App) {
    if let Some(Some(root)) = window.root::<gpui_kit::base::Root>() {
        root.update(cx, |root, cx| {
            gpui_kit::Styled::style(root).background = Some(gpui_kit::transparent_black().into());
            cx.notify();
        });
    }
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

/// Showing and hiding the panel's window at once, without closing it, and the About panel: GPUI
/// has no calls for them, so these send AppKit's own messages.
#[allow(unsafe_code, reason = "AppKit messages GPUI doesn't wrap; see the SAFETY notes")]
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

    /// No macOS frame or shadow: the panel's shape (its corners), outline and shadow are only what
    /// Pico draws. GPUI makes pop-ups titled windows, which macOS rounds and outlines its own way,
    /// and macOS's shadow for a shaped window has a hard dark edge.
    pub fn borderless(window: &Window) {
        /// `NSWindowStyleMaskBorderless` (0) with `NSWindowStyleMaskNonactivatingPanel`.
        const STYLE: usize = 1 << 7;
        if let Some(w) = ns_window(window) {
            let color_class = objc2::class!(NSColor);
            // SAFETY: `w` is the window's live NSWindow; `-setStyleMask:` takes an NSUInteger,
            // `-setHasShadow:` a BOOL, and `-setBackgroundColor:` an NSColor (`+clearColor` takes
            // no arguments). GPUI's panel class can still become key when borderless.
            unsafe {
                let _: () = msg_send![w, setStyleMask: STYLE];
                let clear: *mut AnyObject = msg_send![color_class, clearColor];
                let _: () = msg_send![w, setBackgroundColor: clear];
                let _: () = msg_send![w, setHasShadow: objc2::runtime::Bool::NO];
            }
        }
    }

    /// The standard About panel: the app's icon, name and version, from its Info.plist.
    pub fn about() {
        let app_class = objc2::class!(NSApplication);
        // SAFETY: `+sharedApplication` takes no arguments and returns the app GPUI made (actions
        // run on the main thread, after it exists); `-orderFrontStandardAboutPanel:` takes a
        // sender, which may be nil.
        unsafe {
            let app: *mut AnyObject = msg_send![app_class, sharedApplication];
            let _: () = msg_send![app, orderFrontStandardAboutPanel: std::ptr::null_mut::<AnyObject>()];
        }
    }

    pub fn order_front(window: &Window) {
        if let Some(w) = ns_window(window) {
            // SAFETY: as above, for `-makeKeyAndOrderFront:`.
            let _: () = unsafe { msg_send![w, makeKeyAndOrderFront: std::ptr::null_mut::<AnyObject>()] };
        }
    }
}
