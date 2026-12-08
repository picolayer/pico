//! The Pico desktop app: the Svelte panel (`ui/`) in a borderless window that a global hotkey
//! (⌥Space; `PICO_HOTKEY` to change it) shows and hides, plus a menu bar icon showing how many
//! cards need you. Or, as the island (Settings → Look), the same panel growing out of the notch
//! when the pointer comes over it (`island.rs`). It talks to the daemon over HTTP like every
//! other client; this side only tells the panel where the daemon is, and posts the daemon's
//! notifications as Pico (its name and icon) when the panel passes them on.

// No console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod daemon;
mod editors;
mod island;

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;

const PANEL: &str = "panel";
const TRAY: &str = "pico";

/// How Pico shows itself: a panel in the middle of the screen, or an island in the notch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Look {
    Panel,
    Island,
}

impl Look {
    /// The window that's Pico now.
    fn window(self) -> &'static str {
        match self {
            Look::Panel => PANEL,
            Look::Island => island::ISLAND,
        }
    }
}

/// The look, kept in a file of its own beside Pico's data: `panel` or `island`.
fn look_file() -> std::path::PathBuf {
    pico_home::home().join("look")
}

fn saved_look() -> Look {
    match std::fs::read_to_string(look_file()).unwrap_or_default().trim() {
        "island" => Look::Island,
        _ => Look::Panel,
    }
}

/// The look now.
struct Current(Mutex<Look>);

fn current(app: &AppHandle) -> Look {
    *app.state::<Current>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// How Pico shows itself.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn look(app: AppHandle) -> Look {
    current(&app)
}

/// Show Pico as the panel or the island from now on (and next time).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn set_look(app: AppHandle, look: Look) {
    *app.state::<Current>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = look;
    let word = match look {
        Look::Panel => "panel",
        Look::Island => "island",
    };
    if let Err(e) = std::fs::write(look_file(), word) {
        eprintln!("couldn't keep the look: {e}");
    }
    place_icons(&app);
    apply_theme(&app);
    match look {
        Look::Island => {
            if let Some(panel) = app.get_webview_window(PANEL) {
                let _ = panel.hide();
            }
            island::show(&app, true);
            island::open(&app);
            let _ = app.emit_to(island::ISLAND, "pico://settings", ());
        }
        Look::Panel => {
            island::show(&app, false);
            show_settings(&app);
        }
    }
}

/// The theme chosen in Settings (`dark`, `light` or `system`), kept so a change of look can apply it.
struct Theme(Mutex<String>);

/// Match the app (its windows, file pickers, tooltips) to the theme, or the system's. The island
/// too: it's black either way, but the panel in it (and a file picker opened from it) follows the theme.
fn apply_theme(app: &AppHandle) {
    let theme = app.state::<Theme>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let theme = match theme.as_str() {
        "dark" => Some(tauri::Theme::Dark),
        "light" => Some(tauri::Theme::Light),
        _ => None,
    };
    app.set_theme(theme);
}

/// The panel's theme changed (or it started): match the app to it.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
fn set_theme(app: AppHandle, theme: String) {
    *app.state::<Theme>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = theme;
    apply_theme(&app);
}

/// Where Pico's icon shows: the Dock, the menu bar, or both. The island is Pico's own place
/// in the menu bar, so with it there's no menu bar icon whatever this says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Icon {
    Both,
    Dock,
    MenuBar,
}

/// Kept in a file of its own: `both`, `dock` or `menubar` (the default: a menu bar app).
fn icon_file() -> std::path::PathBuf {
    pico_home::home().join("icon")
}

fn saved_icon() -> Icon {
    match std::fs::read_to_string(icon_file()).unwrap_or_default().trim() {
        "both" => Icon::Both,
        "dock" => Icon::Dock,
        _ => Icon::MenuBar,
    }
}

struct Icons(Mutex<Icon>);

fn icons(app: &AppHandle) -> Icon {
    *app.state::<Icons>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Put Pico's icon where it goes: in the Dock (and the app switcher) or not, in the menu bar or
/// not (never with the island).
fn place_icons(app: &AppHandle) {
    let icon = icons(app);
    if let Some(tray) = app.tray_by_id(TRAY) {
        let _ = tray.set_visible(icon != Icon::Dock && current(app) == Look::Panel);
    }
    #[cfg(target_os = "macos")]
    {
        let policy =
            if icon == Icon::MenuBar { tauri::ActivationPolicy::Accessory } else { tauri::ActivationPolicy::Regular };
        if let Err(e) = app.set_activation_policy(policy) {
            eprintln!("couldn't change the Dock icon: {e}");
        }
    }
}

/// Where Pico's icon shows.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn icon(app: AppHandle) -> Icon {
    icons(&app)
}

/// Show Pico's icon there from now on (and next time).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn set_icon(app: AppHandle, icon: Icon) {
    let docked = icons(&app) != Icon::MenuBar;
    *app.state::<Icons>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = icon;
    let word = match icon {
        Icon::Both => "both",
        Icon::Dock => "dock",
        Icon::MenuBar => "menubar",
    };
    if let Err(e) = std::fs::write(icon_file(), word) {
        eprintln!("couldn't keep where the icon goes: {e}");
    }
    place_icons(&app);
    // Coming into or leaving the Dock can take the focus away from Pico (macOS re-activates the
    // app); bring Settings back, where the choice was made.
    if docked != (icon != Icon::MenuBar) {
        show_settings(&app);
    }
}

/// Capture part of the screen for the prompt to attach: a screenshot, or (`video`) a recording,
/// with macOS's own tool (pick an area or a window; Escape cancels, giving nothing). Pico stays
/// put while you pick, and comes back in front when it's done.
#[tauri::command]
async fn capture(app: AppHandle, video: bool) -> tauri::ipc::Response {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let path = std::env::temp_dir().join(format!("pico-capture-{stamp}.{}", if video { "mov" } else { "png" }));
    app.state::<Capturing>().0.store(true, std::sync::atomic::Ordering::Relaxed);
    island::hold(&app, true);
    let mut cmd = std::process::Command::new("/usr/sbin/screencapture");
    if video {
        // The recording toolbar, in video mode, showing clicks.
        cmd.args(["-i", "-U", "-J", "video", "-k"]);
    } else {
        cmd.args(["-i", "-x"]);
    }
    cmd.arg(&path);
    if let Err(e) = tauri::async_runtime::spawn_blocking(move || cmd.status()).await {
        eprintln!("couldn't capture the screen: {e}");
    }
    app.state::<Capturing>().0.store(false, std::sync::atomic::Ordering::Relaxed);
    island::hold(&app, false);
    if current(&app) == Look::Panel {
        reveal(&app);
    }
    let bytes = std::fs::read(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    tauri::ipc::Response::new(bytes)
}

/// Open card `card`'s artifact `index` (what its work made to read) in a window of its own, to
/// keep beside your work; again, it brings that window to the front.
#[tauri::command]
async fn read_window(app: AppHandle, card: u64, index: u64, title: String) -> Result<(), String> {
    let label = format!("read-{card}-{index}");
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(());
    }
    let url = tauri::WebviewUrl::App(format!("index.html#read={card}.{index}").into());
    tauri::WebviewWindowBuilder::new(&app, label, url)
        .title(window_title(&title))
        .inner_size(760.0, 860.0)
        .min_inner_size(420.0, 320.0)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// A window title: one line, not too long.
fn window_title(title: &str) -> String {
    let line = title.lines().next().unwrap_or("pico").trim();
    let short: String = line.chars().take(80).collect();
    if short.is_empty() { "pico".into() } else { short }
}

/// Taking a screenshot for the prompt: the panel stays up while you pick an area.
struct Capturing(std::sync::atomic::AtomicBool);

/// The island's page is loaded and laid out: show it in the notch, if the island is the look (it
/// stays hidden until then, so a half-loaded frame never flashes).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn island_ready(app: AppHandle) {
    if current(&app) == Look::Island {
        island::show(&app, true);
    }
}

/// Quit pico: without a menu bar icon, there's nowhere else to quit from.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn quit(app: AppHandle) {
    app.exit(0);
}

#[derive(Serialize)]
struct Connection {
    url: String,
    token: String,
}

/// Where the daemon is, and its token. `None` until the daemon has run once (it creates the
/// token); the panel then says to start it.
#[tauri::command]
fn connection() -> Option<Connection> {
    Some(Connection { url: pico_home::url(), token: pico_home::existing_token()? })
}

/// What the app did about the daemon (see `daemon.rs`): None while it's still at it.
struct DaemonState(Mutex<Option<daemon::Daemon>>);

#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn daemon_status(app: AppHandle) -> Option<daemon::Daemon> {
    app.state::<DaemonState>().0.lock().ok()?.clone()
}

/// Stop the daemon and start it again (launchd's, the app's own).
#[tauri::command]
fn daemon_restart() -> bool {
    daemon::restart()
}

/// The daemon's logs, in Finder.
#[tauri::command]
fn daemon_logs() {
    let logs = pico_home::home().join("logs");
    let _ = std::process::Command::new("/usr/bin/open").arg(logs).status();
}

/// System Settings → Login Items, where the daemon is allowed.
#[tauri::command]
fn open_login_items() {
    daemon::open_login_items();
}

/// `pico` on the command line, linked to the app's.
#[tauri::command]
fn install_cli() -> Result<String, String> {
    daemon::install_cli()
}

/// Set the daemon up, off the main thread; the panel hears when it's done.
fn start_daemon(app: AppHandle) {
    std::thread::spawn(move || {
        let done = daemon::ensure();
        eprintln!("pico daemon: {}", done.status);
        if let Ok(mut state) = app.state::<DaemonState>().0.lock() {
            *state = Some(done.clone());
        }
        let _ = app.emit("pico://daemon", done);
    });
}

/// The panel reports how many cards need you; the menu bar shows it.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn set_needs_you(app: AppHandle, count: u32) {
    if let Some(tray) = app.tray_by_id(TRAY) {
        let title = (count > 0).then(|| count.to_string());
        let _ = tray.set_title(title.as_deref());
        let tip = if count == 0 { "pico".to_string() } else { format!("pico: {count} need you") };
        let _ = tray.set_tooltip(Some(&tip));
    }
}

/// A notification from the daemon, posted as pico: from the window that's Pico now (both
/// follow the daemon), so it's posted once.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
fn notify(app: AppHandle, window: tauri::Window, title: String, body: String) {
    if window.label() != current(&app).window() {
        return;
    }
    if let Err(e) = app.notification().builder().title(title).body(body).show() {
        eprintln!("couldn't post a notification: {e}");
    }
}

/// Show the panel in front (centered, on the current space), or hide it if it's already there.
/// The island instead opens ready to type, or closes. `hotkey`: it was ⌥Space (which can start
/// dictation), not the menu bar.
fn toggle(app: &AppHandle, hotkey: bool) {
    if current(app) == Look::Island {
        island::toggle(app, hotkey);
        return;
    }
    let Some(panel) = app.get_webview_window(PANEL) else { return };
    if panel.is_visible().unwrap_or(false) && panel.is_focused().unwrap_or(false) {
        let _ = panel.hide();
    } else {
        reveal(app);
        if hotkey {
            let _ = panel.emit_to(PANEL, "pico://hotkey", ());
        }
    }
}

/// The Dock's icon while Pico runs: the style and colour chosen in Settings, drawn by the panel
/// (`ui/src/lib/icons/art.ts`) as a PNG. The bundle's own icon stays icon.icns.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
fn set_dock_icon(app: AppHandle, png: Vec<u8>) {
    let _ = app.run_on_main_thread(move || island::dock_icon(Some(png)));
}

/// Whether this is a release, built by `.github/workflows/release.yml` and installed from GitHub:
/// a developer build (any other) has an icon of its own, the blueprint.
#[tauri::command]
fn release() -> bool {
    option_env!("PICO_RELEASE").is_some()
}

/// Pico in the menu bar, one template image a pose (`ui/scripts/app-icons.ts`): while it works, its
/// ring spins through eight frames. `None` is the plain ring.
const TRAY_POSES: [(&str, &[u8]); 5] = [
    ("idle", include_bytes!("../icons/tray/idle.png")),
    ("needs", include_bytes!("../icons/tray/needs.png")),
    ("blocked", include_bytes!("../icons/tray/blocked.png")),
    ("done", include_bytes!("../icons/tray/done.png")),
    ("asleep", include_bytes!("../icons/tray/asleep.png")),
];
const TRAY_WORKING: [&[u8]; 8] = [
    include_bytes!("../icons/tray/working-0.png"),
    include_bytes!("../icons/tray/working-1.png"),
    include_bytes!("../icons/tray/working-2.png"),
    include_bytes!("../icons/tray/working-3.png"),
    include_bytes!("../icons/tray/working-4.png"),
    include_bytes!("../icons/tray/working-5.png"),
    include_bytes!("../icons/tray/working-6.png"),
    include_bytes!("../icons/tray/working-7.png"),
];
const TRAY_RING: &[u8] = include_bytes!("../icons/tray.png");
/// Whether Pico is working, so the spinner turns (`spin_tray`).
static TRAY_SPINNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn tray_image(app: &AppHandle, png: &'static [u8]) {
    if let (Some(tray), Ok(image)) = (app.tray_by_id(TRAY), Image::from_bytes(png)) {
        let _ = tray.set_icon(Some(image));
        let _ = tray.set_icon_as_template(true);
    }
}

/// Pico's pose in the menu bar, as the panel works it out from the brief, or the plain ring
/// (`None`: Settings → Appearance → Pico in the menu bar, off).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
fn set_tray_pose(app: AppHandle, pose: Option<String>) {
    let working = pose.as_deref() == Some("working");
    TRAY_SPINNING.store(working, std::sync::atomic::Ordering::Relaxed);
    if working {
        return; // `spin_tray` draws it
    }
    let png =
        pose.and_then(|p| TRAY_POSES.iter().find(|(name, _)| *name == p).map(|(_, png)| *png)).unwrap_or(TRAY_RING);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || tray_image(&handle, png));
}

/// Turns Pico's working spinner in the menu bar: a frame every 120 ms while it works.
fn spin_tray(app: AppHandle) {
    std::thread::spawn(move || {
        let mut frame = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(120));
            if !TRAY_SPINNING.load(std::sync::atomic::Ordering::Relaxed) {
                continue;
            }
            frame = (frame + 1) % TRAY_WORKING.len();
            let png = TRAY_WORKING[frame];
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || tray_image(&handle, png));
        }
    });
}

/// Start dictating into the prompt (macOS dictation).
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn dictate(app: AppHandle) {
    let _ = app.run_on_main_thread(island::dictate);
}

/// Show Pico in front: the panel (centered, on the current space), or the island open.
fn reveal(app: &AppHandle) {
    if current(app) == Look::Island {
        island::open(app);
        return;
    }
    let Some(panel) = app.get_webview_window(PANEL) else { return };
    let _ = panel.center();
    let _ = panel.show();
    let _ = panel.set_focus();
    let _ = panel.emit_to(PANEL, "pico://shown", ());
}

/// Settings is a tab in the panel: show the panel (or open the island), on it.
/// The menu bar's menus while Pico is in front: Pico's own (About, Check for Updates…, Settings…,
/// Services, Hide, Quit), Edit (the text keys work through it) and Window.
fn app_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let about = AboutMetadata { name: Some("Pico".into()), ..AboutMetadata::default() };
    let pico = Submenu::with_items(
        app,
        "Pico",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("About Pico"), Some(about))?,
            &MenuItem::with_id(app, "check-updates", "Check for Updates…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "app-settings", "Settings…", true, Some("CmdOrCtrl+,"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some("Hide Pico"))?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, Some("Quit Pico"))?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[&PredefinedMenuItem::minimize(app, None)?, &PredefinedMenuItem::close_window(app, None)?],
    )?;
    Menu::with_items(app, &[&pico, &edit, &window])
}

fn show_settings(app: &AppHandle) {
    if current(app) == Look::Island {
        island::open(app);
        let _ = app.emit_to(island::ISLAND, "pico://settings", ());
        return;
    }
    let Some(panel) = app.get_webview_window(PANEL) else { return };
    if !panel.is_visible().unwrap_or(false) {
        let _ = panel.center();
    }
    let _ = panel.show();
    let _ = panel.set_focus();
    let _ = panel.emit_to(PANEL, "pico://shown", ());
    let _ = panel.emit_to(PANEL, "pico://settings", ());
}

fn hotkey() -> Shortcut {
    let default = Shortcut::new(Some(Modifiers::ALT), Code::Space);
    match std::env::var("PICO_HOTKEY") {
        Ok(s) => s.parse().unwrap_or_else(|e| {
            eprintln!("PICO_HOTKEY={s:?} isn't a shortcut ({e}); using Alt+Space");
            default
        }),
        Err(_) => default,
    }
}

fn main() {
    // Pico was monism: its folders move over the first time (see `pico_home`).
    pico_home::move_from_monism();
    let hotkey = hotkey();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle(app, true);
                    }
                })
                .build(),
        )
        .manage(Current(Mutex::new(saved_look())))
        .manage(Icons(Mutex::new(saved_icon())))
        .manage(Theme(Mutex::new("system".into())))
        .manage(Capturing(std::sync::atomic::AtomicBool::new(false)))
        .manage(island::State::default())
        .manage(DaemonState(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            connection,
            daemon_status,
            daemon_restart,
            daemon_logs,
            install_cli,
            open_login_items,
            set_needs_you,
            notify,
            look,
            set_look,
            set_theme,
            capture,
            dictate,
            set_dock_icon,
            release,
            set_tray_pose,
            read_window,
            icon,
            set_icon,
            quit,
            island::island_hot,
            island::island_notch,
            island::island_release,
            island::island_take,
            island_ready,
            editors::editors,
            editors::open_in_editor,
        ])
        .setup(move |app| {
            if let Err(e) = app.global_shortcut().register(hotkey) {
                eprintln!("couldn't register the hotkey {hotkey} ({e}); use the menu bar icon");
            }
            let open = MenuItem::with_id(app, "open", "Open Pico", true, Some(hotkey.to_string()))?;
            let settings = MenuItem::with_id(app, "settings", "Settings…", true, Some("Cmd+,"))?;
            let quit = MenuItem::with_id(app, "quit", "Quit Pico", true, None::<&str>)?;
            app.set_menu(app_menu(app.handle())?)?;
            app.on_menu_event(|app, event| match event.id.as_ref() {
                "app-settings" => show_settings(app),
                // Not set up yet (picolayer/pico#40): Settings says so.
                "check-updates" => {
                    show_settings(app);
                    let _ = app.emit("pico://check-updates", ());
                }
                _ => {}
            });
            TrayIconBuilder::with_id(TRAY)
                .icon(Image::from_bytes(TRAY_POSES[0].1)?)
                .icon_as_template(true)
                .tooltip("pico")
                .menu(&Menu::with_items(app, &[&open, &settings, &quit])?)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => toggle(app, false),
                    "settings" => show_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            spin_tray(app.handle().clone());
            // The daemon this app carries, run by launchd (daemon.rs).
            start_daemon(app.handle().clone());

            // Nothing pops up at launch: the panel, shown then, was hidden at once (the app wasn't
            // focused), which flickered. ⌥Space and the menu bar bring it; the island shows itself
            // in the notch once its page is ready (`island_ready`), so no half-loaded frame flashes.
            island::follow(app.handle().clone());
            // A menu bar app by default: no Dock icon, no app switcher entry (Settings → App icon).
            place_icons(app.handle());
            apply_theme(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == island::ISLAND {
                match event {
                    WindowEvent::Focused(false) => island::blurred(window),
                    WindowEvent::CloseRequested { api, .. } => api.prevent_close(),
                    _ => {}
                }
                return;
            }
            if window.label() != PANEL {
                return;
            }
            match event {
                // Like Spotlight: clicking elsewhere puts it away (not while taking a screenshot for it).
                WindowEvent::Focused(false) => {
                    if !window.state::<Capturing>().0.load(std::sync::atomic::Ordering::Relaxed) {
                        let _ = window.hide();
                    }
                }
                // ⌘W hides; quitting is in the menu bar.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = window.hide();
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("Pico failed to start")
        .run(|app, event| {
            // Its Dock icon (when it has one) opens it.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = event {
                reveal(app);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app, event);
        });
}
