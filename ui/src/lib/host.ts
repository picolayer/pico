// What differs between the desktop app and a browser tab: where the daemon is, how the token
// arrives, and what "close" means.

import type { Connection } from './api/client'
import type { Notification } from './api/types/Notification'

export interface Host {
  readonly desktop: boolean
  /** The daemon's address and token, or `null` when there's no token yet. */
  connection(): Promise<Connection | null>
  saveToken(token: string): void
  forgetToken(): void
  /** Close the panel (desktop) — a browser tab has nothing to hide. */
  hide(): void
  /** How many cards need you, for the tray (desktop) or the tab title (browser). */
  needsYou(count: number): void
  /** Post a notification as monism. Only the desktop app can; elsewhere the daemon posts them. */
  notify?(n: Notification): void
  /** Match the window itself to the theme (the desktop app: macOS draws its edge to suit). */
  setTheme?(theme: 'dark' | 'light' | 'system'): void
  openUrl(url: string): void
  /** Call `f` when the panel is shown again (desktop hotkey). Returns a function that stops it. */
  onShown(f: () => void): () => void
  /** The panel's natural height: the desktop window takes it (a page doesn't need to). */
  fit(height: number): void
  /** Call `f` when Settings is asked for from outside the panel (the menu bar's Settings…). */
  onSettings?(f: () => void): () => void
}

const TOKEN_KEY = 'monism.token'

/** A browser tab, on the page the daemon serves (or the dev server, which forwards `/v1`). */
export class BrowserHost implements Host {
  readonly desktop = false

  constructor(private readonly win: Window = window) {}

  async connection(): Promise<Connection | null> {
    const url = (import.meta.env.VITE_MONISM_URL as string | undefined) ?? this.win.location.origin
    // `monism open` passes the token in the fragment, which never reaches a server.
    const fragment = new URLSearchParams(this.win.location.hash.slice(1))
    const fromUrl = fragment.get('token')
    if (fromUrl) {
      this.saveToken(fromUrl)
      const { pathname, search } = this.win.location
      this.win.history.replaceState(null, '', pathname + search)
    }
    const token = fromUrl ?? this.storage(() => this.win.localStorage.getItem(TOKEN_KEY))
    return token ? { url, token } : null
  }

  saveToken(token: string): void {
    this.storage(() => this.win.localStorage.setItem(TOKEN_KEY, token))
  }

  forgetToken(): void {
    this.storage(() => this.win.localStorage.removeItem(TOKEN_KEY))
  }

  hide(): void {}

  needsYou(count: number): void {
    this.win.document.title = count > 0 ? `(${count}) monism` : 'monism'
  }

  openUrl(url: string): void {
    this.win.open(url, '_blank', 'noopener')
  }

  onShown(): () => void {
    return () => {}
  }

  fit(): void {}

  /** Storage can be missing or throw (private windows, blocked site data). */
  private storage<T>(f: () => T): T | null {
    try {
      return f()
    } catch {
      return null
    }
  }
}

export async function detectHost(): Promise<Host> {
  if ('__TAURI_INTERNALS__' in window) {
    const { DesktopHost } = await import('./desktop')
    return new DesktopHost()
  }
  return new BrowserHost()
}
