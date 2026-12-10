//! Pico, the desktop app: the spotlight panel and what it needs. `main.rs` is the macOS shell
//! around it (menu bar icon, hotkey, starting the hub); everything here is testable headless.

pub mod backend;
pub mod config;
pub mod spotlight;
pub mod theme;
pub mod time;
