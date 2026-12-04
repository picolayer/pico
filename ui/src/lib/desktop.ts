// The Tauri desktop app (apps/desktop). Its Rust side knows where the daemon is and reads the
// token file, owns the tray and the global hotkey.

import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { LogicalSize, getCurrentWindow } from '@tauri-apps/api/window'
import { openUrl } from '@tauri-apps/plugin-opener'
import type { Connection } from './api/client'
import type { Notification } from './api/types/Notification'
import type { Host } from './host'

export class DesktopHost implements Host {
  readonly desktop = true

  connection(): Promise<Connection | null> {
    return invoke<Connection | null>('connection')
  }

  /** The desktop app reads the daemon's token file itself. */
  saveToken(): void {}

  forgetToken(): void {}

  hide(): void {
    void getCurrentWindow().hide()
  }

  needsYou(count: number): void {
    void invoke('set_needs_you', { count })
  }

  /** macOS draws the window's edge for its appearance: a dark one around a light panel looked
   * like a black outline. */
  setTheme(theme: 'dark' | 'light' | 'system'): void {
    void getCurrentWindow().setTheme(theme === 'system' ? null : theme)
  }

  notify(n: Notification): void {
    void invoke('notify', { title: n.title, body: n.body })
  }

  openUrl(url: string): void {
    void openUrl(url)
  }

  onSettings(f: () => void): () => void {
    const unlisten = listen('monism://settings', f)
    return () => void unlisten.then((stop) => stop())
  }

  /** Grow or shrink the window to the panel, within the screen. */
  fit(height: number): void {
    const max = Math.min(680, Math.round(screen.availHeight * 0.75))
    // The panel lays out up to the window's largest height, not the window's height now: when a
    // card opens, nothing inside squeezes and jumps in the moment before the window grows to fit.
    document.documentElement.style.setProperty('--panel-max', `${max}px`)
    const h = Math.max(96, Math.min(Math.ceil(height), max))
    if (h !== window.innerHeight) void getCurrentWindow().setSize(new LogicalSize(window.innerWidth, h))
  }

  onShown(f: () => void): () => void {
    const unlisten = listen('monism://shown', f)
    return () => void unlisten.then((stop) => stop())
  }
}
