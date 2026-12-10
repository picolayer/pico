// What a window can ask the app for, and hear from it: the preload script gives each window this,
// as `window.pico`, so the hub's token and the file system stay in the main process.

import type { Config } from './config'
import type { Setting } from './edit'
import type { Patch, View } from './protocol'
import type { Theme } from './themes'
import type { UpdateStatus } from './updates'

/** The settings as they are now, with what's wrong with them (shown until it's fixed). */
export interface Settings {
  config: Config
  themes: Theme[]
  notice: string | null
  version: string
}

export type FromHub = { kind: 'loaded'; view: View } | { kind: 'patch'; patch: Patch } | { kind: 'away'; why: string }

export type Category = 'general' | 'appearance'

export interface PicoApi {
  settings(): Promise<Settings>
  onSettings(f: (s: Settings) => void): () => void
  /** Tell the hub `text`: its key, or why it couldn't. */
  say(text: string): Promise<{ key: string } | { error: string }>
  /** The hub's view, then every change, until the returned function is called. */
  follow(f: (m: FromHub) => void): () => void
  /** Put the panel away. */
  dismiss(): void
  /** The panel was shown: put the cursor in the prompt. */
  onShown(f: () => void): () => void
  /** Write `setting` into config.toml: null, or why it couldn't. */
  set(setting: Setting): Promise<string | null>
  updates(): Promise<UpdateStatus>
  onUpdates(f: (s: UpdateStatus) => void): () => void
  checkForUpdates(): void
  restartToUpdate(): void
  onCategory(f: (c: Category) => void): () => void
  /** The window has drawn itself in the theme: it can be shown without a flash. */
  painted(): void
  /** For measuring: a row from the hub was drawn `ms` after it was said. */
  trace(ms: number): void
}

declare global {
  interface Window {
    pico: PicoApi
  }
}
