// The Tauri desktop app (apps/desktop). Its Rust side knows where the daemon is and reads the
// token file, owns the tray and the global hotkey, and places the island over the notch.

import { invoke } from '@tauri-apps/api/core'
import type { EventCallback } from '@tauri-apps/api/event'
import { LogicalSize, getCurrentWindow } from '@tauri-apps/api/window'
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow'
import { openUrl } from '@tauri-apps/plugin-opener'
import type { Connection } from './api/client'
import type { Notification } from './api/types/Notification'
import { type AppIcon, type DaemonInfo, type Host, type IslandHost, Listeners, type Look, type Notch, type Rect } from './host'
import type { Pose } from './icons/art'
import { rasterize } from './icons/raster'

/** Listen for `event` sent to this window only (the panel and the island each get their own). */
function on<T>(event: string, f: EventCallback<T>): () => void {
  const unlisten = getCurrentWebviewWindow().listen<T>(event, f)
  return () => void unlisten.then((stop) => stop())
}

/** The island's window: the Rust side watches the pointer and says when it's over the island. */
class DesktopIsland implements IslandHost {
  readonly peeks = new Listeners<Notification>()
  readonly closes = new Listeners<void>()
  private last = ''

  notch(): Promise<Notch | null> {
    return invoke<Notch | null>('island_notch')
  }
  onNotch(f: (n: Notch) => void): () => void {
    return on<Notch>('pico://island-notch', (e) => f(e.payload))
  }
  onHover(f: (over: boolean) => void): () => void {
    return on<boolean>('pico://island-hover', (e) => f(e.payload))
  }
  onOpen(f: () => void): () => void {
    return on('pico://island-open', () => f())
  }
  onClose(f: () => void): () => void {
    const stop = on('pico://island-close', () => f())
    const unadd = this.closes.add(f)
    return () => {
      stop()
      unadd()
    }
  }
  onBlur(f: () => void): () => void {
    return on('pico://island-blur', () => f())
  }
  onPeek(f: (n: Notification) => void): () => void {
    return this.peeks.add(f)
  }
  onDesktops(f: (up: boolean) => void): () => void {
    return on<boolean>('pico://island-desktops', (e) => f(e.payload))
  }
  hot(rects: Rect[], open: boolean): void {
    const key = JSON.stringify([rects, open])
    if (key === this.last) return
    this.last = key
    void invoke('island_hot', { rects, open })
  }
  release(): void {
    void invoke('island_release')
  }
  take(): void {
    void invoke('island_take')
  }
  ready(): void {
    void invoke('island_ready')
  }
}

export class DesktopHost implements Host {
  readonly desktop = true
  readonly island?: DesktopIsland

  constructor(label = 'panel') {
    if (label === 'island') this.island = new DesktopIsland()
  }

  connection(): Promise<Connection | null> {
    return invoke<Connection | null>('connection')
  }

  /** The desktop app reads the daemon's token file itself. */
  saveToken(): void {}

  forgetToken(): void {}

  /** The panel hides; the island closes back into the notch. */
  hide(): void {
    if (this.island) this.island.closes.call()
    else void getCurrentWindow().hide()
  }

  needsYou(count: number): void {
    void invoke('set_needs_you', { count })
  }

  /** macOS draws the window's edge for its appearance: a dark one around a light panel looked
   * like a black outline. */
  setTheme(theme: 'dark' | 'light' | 'system'): void {
    // The app decides: both windows ask it, so neither undoes the other.
    void invoke('set_theme', { theme })
  }

  /** As a banner, or (the island) shown in the island for a moment. */
  notify(n: Notification): void {
    if (this.island) this.island.peeks.call(n)
    else void invoke('notify', { title: n.title, body: n.body })
  }

  openUrl(url: string): void {
    void openUrl(url)
  }

  onHotkey(f: () => void): () => void {
    return on('pico://hotkey', () => f())
  }

  dictate(): void {
    void invoke('dictate')
  }

  onSettings(f: () => void): () => void {
    return on('pico://settings', () => f())
  }

  onCheckUpdates(f: () => void): () => void {
    return on('pico://check-updates', () => f())
  }

  /** Grow or shrink the window to the panel, within the screen. (The island's window stays put:
   * the island grows inside it.) */
  fit(height: number): void {
    if (this.island) return
    const max = Math.min(680, Math.round(screen.availHeight * 0.75))
    // The panel lays out up to the window's largest height, not the window's height now: when a
    // card opens, nothing inside squeezes and jumps in the moment before the window grows to fit.
    document.documentElement.style.setProperty('--panel-max', `${max}px`)
    const h = Math.max(96, Math.min(Math.ceil(height), max))
    if (h !== window.innerHeight) void getCurrentWindow().setSize(new LogicalSize(window.innerWidth, h))
  }

  onShown(f: () => void): () => void {
    return on('pico://shown', () => f())
  }

  look(): Promise<Look> {
    return invoke<Look>('look')
  }

  setLook(look: Look): void {
    void invoke('set_look', { look })
  }

  icon(): Promise<AppIcon> {
    return invoke<AppIcon>('icon')
  }

  setIcon(icon: AppIcon): void {
    void invoke('set_icon', { icon })
  }

  async capture(video: boolean): Promise<File | null> {
    const bytes = await invoke<ArrayBuffer>('capture', { video })
    if (bytes.byteLength === 0) return null
    const at = new Date().toTimeString().slice(0, 8).replaceAll(':', '.')
    return video
      ? new File([bytes], `Recording ${at}.mov`, { type: 'video/quicktime' })
      : new File([bytes], `Screenshot ${at}.png`, { type: 'image/png' })
  }

  readWindow(cardId: number, index: number, title: string): void {
    void invoke('read_window', { card: cardId, index, title })
  }

  async editors(): Promise<string[]> {
    return invoke<string[]>('editors')
  }

  async daemon(): Promise<DaemonInfo | null> {
    return invoke<DaemonInfo | null>('daemon_status')
  }

  onDaemon(f: (d: DaemonInfo) => void): () => void {
    return on<DaemonInfo>('pico://daemon', (e) => f(e.payload))
  }

  async restartDaemon(): Promise<boolean> {
    return invoke<boolean>('daemon_restart')
  }

  showDaemonLogs(): void {
    void invoke('daemon_logs')
  }

  openLoginItems(): void {
    void invoke('open_login_items')
  }

  async installCli(): Promise<string> {
    return invoke<string>('install_cli')
  }

  async openInEditor(editor: string, path: string): Promise<void> {
    await invoke('open_in_editor', { editor, path })
  }

  async openApp(url: string): Promise<boolean> {
    try {
      await openUrl(url)
      return true
    } catch {
      return false
    }
  }

  setDockIcon(svg: string): void {
    // 512 px: as big as the Dock shows it, magnified, on a Retina screen.
    void rasterize(svg, 512)
      .then((png) => invoke('set_dock_icon', { png: Array.from(png) }))
      .catch(() => {})
  }

  release(): Promise<boolean> {
    return invoke<boolean>('release')
  }

  trayPose(pose: Pose | null): void {
    void invoke('set_tray_pose', { pose })
  }

  quit(): void {
    void invoke('quit')
  }
}
