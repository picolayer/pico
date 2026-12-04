//! The monism desktop app: the Svelte panel (`ui/`) in a borderless window that a global hotkey
//! (⌥Space; `MONISM_HOTKEY` to change it) shows and hides, plus a menu bar icon showing how many
//! cards need you. Or, as the island (Settings → Look), the same panel growing out of the notch
//! when the pointer comes over it (`island.rs`). It talks to the daemon over HTTP like every
//! other client; this side only tells the panel where the daemon is, and posts the daemon's
//! notifications as monism (its name and icon) when the panel passes them on.

// No console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod island;

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;

const PANEL: &str = "panel";
const TRAY: &str = "monism";

/// How monism shows itself: a panel in the middle of the screen, or an island in the notch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Look {
    Panel,
    Island,
}

impl Look {
    /// The window that's monism now.
    fn window(self) -> &'static str {
        match self {
            Look::Panel => PANEL,
            Look::Island => island::ISLAND,
        }
    }
}

/// The look, kept in a file of its own beside monism's data: `panel` or `island`.
fn look_file() -> std::path::PathBuf {
    monism_home::home().join("look")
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

/// How monism shows itself.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn look(app: AppHandle) -> Look {
    current(&app)
}

/// Show monism as the panel or the island from now on (and next time).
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
    match look {
        Look::Island => {
            if let Some(panel) = app.get_webview_window(PANEL) {
                let _ = panel.hide();
            }
            island::show(&app, true);
            island::open(&app);
            let _ = app.emit_to(island::ISLAND, "monism://settings", ());
        }
        Look::Panel => {
            island::show(&app, false);
            show_settings(&app);
        }
    }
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
    Some(Connection { url: monism_home::url(), token: monism_home::existing_token()? })
}

/// The panel reports how many cards need you; the menu bar shows it.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands an owned AppHandle")]
fn set_needs_you(app: AppHandle, count: u32) {
    if let Some(tray) = app.tray_by_id(TRAY) {
        let title = (count > 0).then(|| count.to_string());
        let _ = tray.set_title(title.as_deref());
        let tip = if count == 0 { "monism".to_string() } else { format!("monism: {count} need you") };
        let _ = tray.set_tooltip(Some(&tip));
    }
}

/// A notification from the daemon, posted as monism: from the window that's monism now (both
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
/// The island instead opens ready to type, or closes.
fn toggle(app: &AppHandle) {
    if current(app) == Look::Island {
        island::toggle(app);
        return;
    }
    let Some(panel) = app.get_webview_window(PANEL) else { return };
    if panel.is_visible().unwrap_or(false) && panel.is_focused().unwrap_or(false) {
        let _ = panel.hide();
    } else {
        let _ = panel.center();
        let _ = panel.show();
        let _ = panel.set_focus();
        let _ = panel.emit_to(PANEL, "monism://shown", ());
    }
}

/// Settings is a tab in the panel: show the panel (or open the island), on it.
fn show_settings(app: &AppHandle) {
    if current(app) == Look::Island {
        island::open(app);
        let _ = app.emit_to(island::ISLAND, "monism://settings", ());
        return;
    }
    let Some(panel) = app.get_webview_window(PANEL) else { return };
    if !panel.is_visible().unwrap_or(false) {
        let _ = panel.center();
    }
    let _ = panel.show();
    let _ = panel.set_focus();
    let _ = panel.emit_to(PANEL, "monism://shown", ());
    let _ = panel.emit_to(PANEL, "monism://settings", ());
}

fn hotkey() -> Shortcut {
    let default = Shortcut::new(Some(Modifiers::ALT), Code::Space);
    match std::env::var("MONISM_HOTKEY") {
        Ok(s) => s.parse().unwrap_or_else(|e| {
            eprintln!("MONISM_HOTKEY={s:?} isn't a shortcut ({e}); using Alt+Space");
            default
        }),
        Err(_) => default,
    }
}

fn main() {
    let hotkey = hotkey();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle(app);
                    }
                })
                .build(),
        )
        .manage(Current(Mutex::new(saved_look())))
        .manage(island::State::default())
        .invoke_handler(tauri::generate_handler![
            connection,
            set_needs_you,
            notify,
            look,
            set_look,
            island::island_hot,
            island::island_notch,
            island::island_release,
        ])
        .setup(move |app| {
            // A menu bar app: no Dock icon, no app switcher entry.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            if let Err(e) = app.global_shortcut().register(hotkey) {
                eprintln!("couldn't register the hotkey {hotkey} ({e}); use the menu bar icon");
            }
            let open = MenuItem::with_id(app, "open", "Open monism", true, Some(hotkey.to_string()))?;
            let settings = MenuItem::with_id(app, "settings", "Settings…", true, Some("Cmd+,"))?;
            let quit = MenuItem::with_id(app, "quit", "Quit monism", true, None::<&str>)?;
            TrayIconBuilder::with_id(TRAY)
                .icon(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
                .icon_as_template(true)
                .tooltip("monism")
                .menu(&Menu::with_items(app, &[&open, &settings, &quit])?)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => toggle(app),
                    "settings" => show_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Show monism once at launch, so starting the app visibly does something: the panel,
            // or the island in the notch.
            island::follow(app.handle().clone());
            match current(app.handle()) {
                Look::Panel => toggle(app.handle()),
                Look::Island => island::show(app.handle(), true),
            }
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
                // Like Spotlight: clicking elsewhere puts it away.
                WindowEvent::Focused(false) => {
                    let _ = window.hide();
                }
                // ⌘W hides; quitting is in the menu bar.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = window.hide();
                }
                _ => {}
            }
        })
        .run(tauri::generate_context!())
        .expect("monism failed to start");
}
