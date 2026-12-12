// What a window can ask the app for, and hear from it: the preload script gives each window this,
// as `window.pico`, so the hub's token and the file system stay in the main process.

import type { Config } from './config'
import type { DeveloperFile, Feedback } from './developer'
import type { Setting } from './edit'
import type { Language } from './i18n'
import type { Answer, Patch, Problem, View } from './protocol'
import type { IslandShape, Rect } from './surfaces'
import type { Theme } from './themes'
import type { UpdateStatus } from './updates'

/** The settings as they are now, with what's wrong with them (shown until it's fixed). */
export interface Settings {
  config: Config
  themes: Theme[]
  notice: string | null
  version: string
  /** The language Pico speaks: Settings', or the first of macOS's preferred ones Pico has. */
  language: Language
}

export type FromHub = { kind: 'loaded'; view: View } | { kind: 'patch'; patch: Patch } | { kind: 'away'; why: Problem }

export type Category = 'general' | 'appearance' | 'inbox'
export const CATEGORIES: Category[] = ['general', 'appearance', 'inbox']

export interface PicoApi {
  settings(): Promise<Settings>
  onSettings(f: (s: Settings) => void): () => void
  /** Tell the hub `text`: its key, or why it couldn't. */
  say(text: string): Promise<{ key: string } | { error: Problem }>
  /** The whole of a long text the view shows the start of (a `Text`'s `hash`), or why it couldn't. */
  fullText(hash: string): Promise<{ text: string } | { error: Problem }>
  /** You opened card `key`, so it's no longer new anywhere. */
  openCard(key: string): void
  /** Answer card `key` (held a few seconds, then it counts): null, or why it couldn't. */
  answer(key: string, answer: Answer): Promise<Problem | null>
  /** Take back the answer to card `key` while it's held: null, or why it couldn't. */
  undo(key: string): Promise<Problem | null>
  /** Snooze card `key` until `until` (ms since the epoch; null: until it's brought back): null, or
   * why it couldn't. */
  snooze(key: string, until: number | null): Promise<Problem | null>
  /** Bring snoozed card `key` back now: null, or why it couldn't. */
  unsnooze(key: string): Promise<Problem | null>
  /** The hub's view, then every change, until the returned function is called. */
  follow(f: (m: FromHub) => void): () => void
  /** Put Pico away (Esc in an empty prompt, a click beside it). */
  dismiss(): void
  /** Pico was brought up: put the cursor in the prompt. */
  onShown(f: () => void): () => void
  /** Open the island from the notch: a click on it, or the pointer resting on it. */
  openIsland(): void
  /** The pointer came onto the island (the notch, at rest) or left it. */
  onIslandPointer(f: (inside: boolean) => void): () => void
  /** Where the island opens out of, once the app knows; and whenever that changes. */
  islandShape(): Promise<IslandShape>
  onIslandShape(f: (shape: IslandShape) => void): () => void
  /** Where the island is in its window, in points (null: nowhere): the pointer goes through the
   * window everywhere else. */
  islandHot(rect: Rect | null): void
  /** The island is to open out of the notch, `shape`. */
  onIslandOpen(f: (shape: IslandShape) => void): () => void
  /** The island is to go back into the notch. */
  onIslandClose(f: () => void): () => void
  /** The island is back in the notch: its window can go. */
  closed(): void
  /** Open Settings: where it was, or at `category`, `section` in sight (its id). */
  openSettings(category?: Category, section?: string): void
  /** Write `setting` into config.toml: null, or why it couldn't. */
  set(setting: Setting): Promise<string | null>
  updates(): Promise<UpdateStatus>
  onUpdates(f: (s: UpdateStatus) => void): () => void
  checkForUpdates(): void
  restartToUpdate(): void
  onCategory(f: (c: Category, section?: string) => void): () => void
  /** The window has drawn itself in the theme: it can be shown without a flash. */
  painted(): void
  /** For measuring: a row from the hub was drawn `ms` after it was said. */
  trace(ms: number): void
  /** Developer mode: something that happened here (`event`, with what it's about), for the log. */
  telemetry(event: string, data: Record<string, unknown>): void
  /** Developer mode: the feedback left on cards, and whenever it changes. */
  feedback(): Promise<Feedback[]>
  onFeedback(f: (all: Feedback[]) => void): () => void
  /** Developer mode: leave `comment` on card `key`; null, or why it couldn't be kept. */
  addFeedback(key: string, comment: string): Promise<string | null>
  /** Developer mode: show its file in the Finder. */
  showDeveloperFile(file: DeveloperFile): void
  /** Open a web page a card links to (a PR, the message it came from) in your browser. */
  openLink(url: string): void
}

declare global {
  interface Window {
    pico: PicoApi
  }
}
