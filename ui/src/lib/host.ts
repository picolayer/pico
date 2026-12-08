// What differs between the desktop app and a browser tab: where the daemon is, how the token
// arrives, and what "close" means.

import type { Connection } from './api/client'
import type { Notification } from './api/types/Notification'

/** How Pico shows itself on the desktop: a panel in the middle of the screen, or an island in the notch. */
export type Look = 'panel' | 'island'
import type { Pose } from './icons/art'

/** What the desktop app did about the daemon it carries (`daemon.rs`). */
export interface DaemonInfo {
  /** launchd runs the app's own daemon. */
  managed: boolean
  /** macOS asks you to allow it first (Login Items). */
  needs_approval: boolean
  /** In a few words: what was done, or why not. */
  status: string
  program: string | null
  /** Where it logs. */
  logs: string
}

/** Where the app's icon shows: the Dock, the menu bar, or both. */
export type AppIcon = 'both' | 'dock' | 'menubar'

/** The notch the island grows out of, in points (a pill where a screen has none). */
export interface Notch {
  width: number
  height: number
  /** A MacBook's notch, not a pill standing in for one. */
  real: boolean
}

/** A rectangle in the window, from its top left. */
export interface Rect {
  x: number
  y: number
  w: number
  h: number
}

/** The island's window: over the notch, see-through and letting clicks through except where the
 * island is. The pointer coming over it, the hotkey and focus leaving all arrive here. */
export interface IslandHost {
  notch(): Promise<Notch | null>
  /** The screen changed (a display came or went): a new notch. */
  onNotch(f: (n: Notch) => void): () => void
  /** The pointer came over the island (`true`) or left it. */
  onHover(f: (over: boolean) => void): () => void
  /** The hotkey: open, ready to type. */
  onOpen(f: () => void): () => void
  /** The hotkey again (or Escape): close. */
  onClose(f: () => void): () => void
  /** You clicked somewhere else. */
  onBlur(f: () => void): () => void
  /** A notification: the island shows it for a moment instead of a banner. */
  onPeek(f: (n: Notification) => void): () => void
  /** macOS started showing the desktops (Mission Control, `true`) or stopped: while it does,
   * nothing of the island answers. */
  onDesktops?(f: (up: boolean) => void): () => void
  /** Where the island is now: clicks there are its own, and the pointer there opens it. */
  /** Where its clicks are its own, and whether it's open (the hotkey then closes it). */
  hot(rects: Rect[], open: boolean): void
  /** The island is laid out: it can be shown (the desktop app shows it only then). */
  ready?(): void
  /** Closed: typing goes back to the app you were in. */
  release(): void
  /** Opened by the pointer: Pico in front, ready to type, as the hotkey opens it. */
  take?(): void
}

export interface Host {
  readonly desktop: boolean
  /** The island, when this window is it. */
  readonly island?: IslandHost
  /** The daemon's address and token, or `null` when there's no token yet. */
  connection(): Promise<Connection | null>
  saveToken(token: string): void
  forgetToken(): void
  /** Close the panel (desktop) — a browser tab has nothing to hide. */
  hide(): void
  /** How many cards need you, for the tray (desktop) or the tab title (browser). */
  needsYou(count: number): void
  /** Post a notification as Pico. Only the desktop app can; elsewhere the daemon posts them. */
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
  /** The menu bar's Check for Updates…. */
  onCheckUpdates?(f: () => void): () => void
  /** Call `f` when ⌥Space brought it up (not the menu bar): it can start listening. */
  onHotkey?(f: () => void): () => void
  /** Start dictating into the field you're typing in (macOS dictation). The desktop app only. */
  dictate?(): void
  /** The panel or the island (the desktop app only). */
  look?(): Promise<Look>
  setLook?(look: Look): void
  /** Where the app's icon shows (the Dock also gives it a place in the app switcher). */
  icon?(): Promise<AppIcon>
  setIcon?(icon: AppIcon): void
  /** Capture part of the screen (`video`: record it) with the system's tool, for the prompt to
   * attach. `null` when it was cancelled. The desktop app only. */
  capture?(video: boolean): Promise<File | null>
  /** Open card `cardId`'s artifact `index` (what its work made to read) in a window of its own. */
  readWindow?(cardId: number, index: number, title: string): void
  /** Open `url` in the app that handles it (`slack://…`); false when none does. Desktop only. */
  openApp?(url: string): Promise<boolean>
  /** The editors installed, by their app's name ("Zed", "Visual Studio Code"). Desktop only. */
  editors?(): Promise<string[]>
  /** Open file (or folder) `path` in `editor`, one of `editors()`. */
  openInEditor?(editor: string, path: string): Promise<void>
  /** How the app runs its daemon (launchd, from the installed app); null while it's setting it up. Desktop only. */
  daemon?(): Promise<DaemonInfo | null>
  /** Hear when the app has set the daemon up. */
  onDaemon?(f: (d: DaemonInfo) => void): () => void
  /** Stop the daemon and start it again; false when launchd couldn't. */
  restartDaemon?(): Promise<boolean>
  /** The daemon's logs, in Finder. */
  showDaemonLogs?(): void
  /** System Settings → Login Items, where the daemon is allowed. */
  openLoginItems?(): void
  /** Link `pico` on the command line to the app's; says how it went. */
  installCli?(): Promise<string>
  /** The Dock's icon while the desktop app runs: the one chosen in Settings, as SVG on the Mac's grid. */
  setDockIcon?(svg: string): void
  /** Whether this is a release, installed from GitHub; a developer build's icon is the blueprint. */
  release?(): Promise<boolean>
  /** Pico in the menu bar, in a pose (`null`: the plain ring). */
  trayPose?(pose: Pose | null): void
  /** Quit the app (without a menu bar icon, there's nowhere else to). */
  quit?(): void
}

/** Listeners for something that happens, called in turn. */
export class Listeners<T> {
  private fs: ((v: T) => void)[] = []
  add(f: (v: T) => void): () => void {
    this.fs.push(f)
    return () => {
      this.fs = this.fs.filter((g) => g !== f)
    }
  }
  call(v: T): void {
    for (const f of [...this.fs]) f(v)
  }
}

/** The island in a browser tab (`#island`, to try it and test it): the page is the window, so
 * the pointer's comings and goings are the page's own, and there's no notch. */
export class PageIsland implements IslandHost {
  readonly peeks = new Listeners<Notification>()
  readonly closes = new Listeners<void>()
  rects: Rect[] = []

  async notch(): Promise<Notch> {
    return { width: 190, height: 32, real: false }
  }
  onNotch(): () => void {
    return () => {}
  }
  onHover(): () => void {
    return () => {}
  }
  onOpen(): () => void {
    return () => {}
  }
  onClose(f: () => void): () => void {
    return this.closes.add(f)
  }
  onBlur(): () => void {
    return () => {}
  }
  onPeek(f: (n: Notification) => void): () => void {
    return this.peeks.add(f)
  }
  hot(rects: Rect[]): void {
    this.rects = rects
  }
  release(): void {}
}

const TOKEN_KEY = 'pico.token'

/** A browser tab, on the page the daemon serves (or the dev server, which forwards `/v1`). */
export class BrowserHost implements Host {
  readonly desktop = false
  readonly island?: PageIsland

  /** Only the island, in a tab: a notification shows in it. */
  readonly notify?: (n: Notification) => void

  constructor(private readonly win: Window = window) {
    // `#island` (and `#island&token=…`): the island, in a tab.
    if (new URLSearchParams(win.location.hash.slice(1)).has('island')) {
      const island = new PageIsland()
      this.island = island
      this.notify = (n) => island.peeks.call(n)
    }
  }

  async connection(): Promise<Connection | null> {
    const url = (import.meta.env.VITE_PICO_URL as string | undefined) ?? this.win.location.origin
    // `pico open` passes the token in the fragment, which never reaches a server.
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

  hide(): void {
    this.island?.closes.call()
  }

  needsYou(count: number): void {
    this.win.document.title = count > 0 ? `(${count}) Pico` : 'Pico'
  }

  openUrl(url: string): void {
    this.win.open(url, '_blank', 'noopener')
  }

  /** A tab of its own, here. */
  readWindow(cardId: number, index: number): void {
    this.win.open(`${this.win.location.origin}/#read=${cardId}.${index}`, '_blank', 'noopener')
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

/** The artifact a window of its own shows (`#read=51.0`: card 51's first), if this is one. */
export function readingFromHash(hash: string): { cardId: number; index: number } | null {
  const m = /(?:^#|&)read=(\d+)\.(\d+)(?:&|$)/.exec(hash)
  return m ? { cardId: Number(m[1]), index: Number(m[2]) } : null
}

export async function detectHost(): Promise<Host> {
  if ('__TAURI_INTERNALS__' in window) {
    const { DesktopHost } = await import('./desktop')
    const { getCurrentWebviewWindow } = await import('@tauri-apps/api/webviewWindow')
    return new DesktopHost(getCurrentWebviewWindow().label)
  }
  return new BrowserHost()
}
