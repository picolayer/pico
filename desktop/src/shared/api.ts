// What a window can ask the app for, and hear from it: the preload script gives each window this,
// as `window.pico`, so the hub's token and the file system stay in the main process.

import type { AgentId, Attended, Spending } from './agents'
import type { Config } from './config'
import type { DeveloperFile, Feedback } from './developer'
import type { Setting } from './edit'
import type { Language } from './i18n'
import type { Answer, Attachment, Change, Patch, Problem, View } from './protocol'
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

/** A file to attach: one on this Mac, by its path, or bytes made here (a picture pasted, a long
 * paste) with a name and media type. */
export type Upload = { path: string } | { name: string; type: string; bytes: Uint8Array }

/** What macOS's screenshot tool gave: the file; `denied` when macOS doesn't let Pico see the
 * screen; null when nothing was taken (Esc). */
export type Captured = { path: string } | { denied: true } | null

/** What macOS asks you to allow an app in System Settings → Privacy & Security. */
export type Privacy = 'screen' | 'microphone'
export const PRIVACIES: Privacy[] = ['screen', 'microphone']

/** What macOS says of one: allowed, not, or not asked yet. */
export type Access = 'granted' | 'denied' | 'not-determined'

/** A file on this Mac found by its name (`@` in the prompt). */
export interface FoundFile {
  path: string
  name: string
  bytes: number
  /** When it last changed, in ms since the epoch. */
  modified: number
}

/** What a page says of itself, for its link's chip in the prompt. */
export interface LinkPreview {
  url: string
  title: string
  site: string
  description: string | null
  /** Its icon, as a data URL. */
  icon: string | null
}

/** A way to turn speech into text: macOS's own, or one installed (main/dictation.ts). */
export interface Dictator {
  id: string
  name: string
}

export type Category = 'general' | 'appearance' | 'inbox' | 'agents' | 'usage' | 'permissions'
export const CATEGORIES: Category[] = ['general', 'appearance', 'inbox', 'agents', 'usage', 'permissions']

export interface PicoApi {
  settings(): Promise<Settings>
  onSettings(f: (s: Settings) => void): () => void
  /** Tell the hub `text`, with files attached, who or what you mentioned (entity keys) and how
   * long you wrote it: its key, or why it couldn't. */
  say(
    text: string,
    files?: Attachment[],
    about?: string[],
    wroteMs?: number,
  ): Promise<{ key: string } | { error: Problem }>
  /** Give the hub a file to attach to what you'll say: as the hub keeps it, or why it couldn't. */
  upload(file: Upload): Promise<{ file: Attachment } | { error: Problem }>
  /** Where a file dropped or pasted is on this Mac ('' for one that isn't a file there). */
  pathOf(file: File): string
  /** Pick files in macOS's file picker: their paths (none if cancelled). */
  pickFiles(): Promise<string[]>
  /** Take part of the screen with macOS's tool: the picture or recording's path, or null if you
   * didn't. */
  capture(kind: 'screenshot' | 'recording'): Promise<Captured>
  /** System Settings, at where macOS lets apps see the screen or hear the microphone. */
  openPrivacy(what: Privacy): void
  /** What macOS says of each it has to allow Pico. */
  permissions(): Promise<Record<Privacy, Access>>
  /** macOS asked to allow `what` (only the first time; then it's System Settings): what it says. */
  askPermission(what: Privacy): Promise<Access>
  /** Files in your home folder named with `query` in them (for `@`), newest first. */
  findFiles(query: string): Promise<FoundFile[]>
  /** A picture of a file as the Finder shows it, `size` points across (a data URL), or null. */
  thumbnail(path: string, size: number): Promise<string | null>
  /** What a link's page says of itself, or null if it can't be read. */
  linkPreview(url: string): Promise<LinkPreview | null>
  /** The font families installed on this Mac, sorted. */
  fonts(): Promise<string[]>
  /** Every way to dictate: macOS's, then those installed. */
  dictators(): Promise<Dictator[]>
  /** Start macOS's dictation in the field with the keyboard. */
  startDictation(): void
  /** What was said in `wav` (16 kHz mono WAV), by dictation `id`: its text, or why not. */
  transcribe(id: string, wav: Uint8Array): Promise<{ text: string } | { error: string }>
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
  /** Try again with what you said, at `key`, that Pico couldn't deal with: null, or why it couldn't. */
  retry(key: string): Promise<Problem | null>
  /** Stop the work at `key`: null, or why it couldn't. */
  stopTask(key: string): Promise<Problem | null>
  /** Change how Pico works, on every device (the view's `settings`): null, or why it couldn't. */
  change(change: Change): Promise<Problem | null>
  /** Have the hub ask each agent's program whose account it's signed in to and what's left of its
   * plan: the view says, once it has. */
  look(): void
  /** Open `agent`'s own sign-in, for you to finish: null, or why it couldn't. */
  signIn(agent: AgentId): Promise<Problem | null>
  /** Go on with what waits for `agent`'s usage, now: null, or why it couldn't. */
  resume(agent: AgentId): Promise<Problem | null>
  /** Have the work at `key` go on with what's kept for critical work: null, or why it couldn't. */
  runNow(key: string): Promise<Problem | null>
  /** You spent time on something, as this window saw it. */
  attend(spent: Attended): void
  /** Where usage and time went over the last `days` (1 to 30), or why it can't be said. */
  spending(days: number): Promise<{ spending: Spending } | { error: Problem }>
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
