// The panel's state and everything you can do in it. Components only render this and forward
// events; the behavior lives here (and is what the tests drive).

import { AttentionClock, type Target } from './attention'
import { type Api, ApiError, Unreachable, describe } from './api/client'
import { forgetRepliesExcept, keepPrompt, keepSent, keptPrompt, keptReply, parsePrompt } from './drafts'
import type { Access } from './api/types/Access'
import type { Hold } from './api/types/Hold'
import type { HoldKind } from './api/types/HoldKind'
import type { AgentProjects } from './api/types/AgentProjects'
import type { AgentsUsage } from './api/types/AgentsUsage'
import type { Reserve } from './api/types/Reserve'
import type { Models } from './api/types/Models'
import type { ProjectSetup } from './api/types/ProjectSetup'
import type { ProjectLook } from './api/types/ProjectLook'
import type { CardFeedback } from './api/types/CardFeedback'
import type { Person } from './api/types/Person'
import { aliases, findPerson } from './people'
import { looks } from './looks.svelte'
import type { WorktreeInfo } from './api/types/WorktreeInfo'
import type { TaskId } from './api/types/TaskId'
import type { ModelChoice } from './api/types/ModelChoice'
import type { Brief } from './api/types/Brief'
import type { ActivityKind } from './api/types/ActivityKind'
import type { Card } from './api/types/Card'
import type { HistoryItem } from './api/types/HistoryItem'
import type { ThreadSummary } from './api/types/ThreadSummary'
import type { Check } from './api/types/Check'
import type { Fact } from './api/types/Fact'
import type { LeadActivity } from './api/types/LeadActivity'
import type { CardId } from './api/types/CardId'
import type { DecisionId } from './api/types/DecisionId'
import type { LeadMessage } from './api/types/LeadMessage'
import type { MessageId } from './api/types/MessageId'
import type { NeedsYouItem } from './api/types/NeedsYouItem'
import type { Priority } from './api/types/Priority'
import type { SignalId } from './api/types/SignalId'
import type { StreamEvent } from './api/types/StreamEvent'
import type { TaskLine } from './api/types/TaskLine'
import type { UiEvent } from './api/types/UiEvent'
import type { JsonValue } from './api/types/serde_json/JsonValue'
import { splitQuestion } from './format'
import type { LinkPreview } from './api/types/LinkPreview'
import { slackAppLink } from './slacklink'
import { dev } from './dev.svelte'
import type { Adversary } from './api/types/Adversary'
import type { AppIcon, Host, Look } from './host'
import { DEFAULT_ICON, DEVELOPER_ICON, ICON_ACCENTS, ICON_GRADIENTS, ICON_STYLES, iconColour, macIconSvg, type IconChoice, type IconStyle, type Pose } from './icons/art'
import { trayPose } from './icons/tray'
import {
  arrange,
  GROUP_BYS,
  involved,
  NO_FILTERS,
  passes,
  saveInbox,
  savedDisplay,
  savedFilters,
  type Display,
  type Facts,
  type FilterField,
  type Filters,
  type Grouped,
  type Kind,
} from './inbox'
import { savePriorities, savedPriorities, type Priorities } from './priorities'

export type Status = 'connecting' | 'live' | 'offline' | 'unauthorized'

/** Something you said (with the daemon's acknowledgement), or something the lead said. */
export type FeedItem =
  | {
      kind: 'said'
      id: number
      /** When you sent it (ms). */
      at: number
      text: string
      state: 'sending' | 'sent' | 'replied' | 'failed'
      signalId: SignalId | null
      ack: string | null
      error: string | null
      /** Done showing in flight: it has gone to tasks, a card, or faded. */
      settled?: boolean
      /** The card it replies to (its title), for a reply. */
      context?: string | null
      /** The names of the files sent with it. */
      files?: string[]
    }
  | { kind: 'lead'; id: number; message: LeadMessage }

/**
 * One exchange in the conversation: what you said (here, or elsewhere and known only by its
 * text) and the lead's replies to it. A lead message that answers nothing of yours stands alone.
 */
export type Exchange = {
  id: number
  said: Extract<FeedItem, { kind: 'said' }> | null
  /** What you said elsewhere (the CLI, before the panel opened) that the replies answer. */
  asked: string | null
  replies: Extract<FeedItem, { kind: 'lead' }>[]
}

/** A file attached to the next message: uploading to the daemon, ready (it has an id), or failed. */
export type Attached = {
  key: number
  name: string
  type: string
  size: number
  /** A thumbnail, for an image. */
  preview: string | null
  state: 'uploading' | 'ready' | 'failed'
  id: string | null
  error: string | null
  /** What the prompt calls it, when not its name ("Pasted text, 84 lines"). */
  label?: string
  /** The file itself, to preview before it's sent. */
  file?: File
}

/** The most a file can be (the daemon's limit too). */
export const MAX_ATTACHMENT = 100 * 1024 * 1024
/** Text pasted that's longer than this (lines, or characters) is attached as a file instead. */
export const LONG_PASTE = { lines: 20, chars: 2000 }

/** Whether pasting `text` attaches it as a file rather than putting it in the message. */
export function longPaste(text: string): boolean {
  return text.length > LONG_PASTE.chars || lineCount(text) > LONG_PASTE.lines
}

const lineCount = (text: string) => text.replace(/\n+$/, '').split('\n').length

export const EMPTY_BRIEF: Brief = {
  needs_you: [],
  cards: [],
  sending: [],
  held: [],
  in_progress: [],
  done: [],
  blocked: [],
  pending: [],
  answering: [],
  usage: [],
  later: [],
  opened: [],
  sources_down: [],
}

/** What the panel shows: the cards (the default), the task lists, or the whole conversation. */
/** Settings is a view too, opened from the gear (or ⌘,), not one Tab cycles through. */
/** Cards: what needs you, or is worth knowing, now. Tasks: the work, running and finished.
 * History: what you handled and how. Chat: what you said to Pico and its answers. */
export type View = 'cards' | 'tasks' | 'history' | 'chat' | 'threads' | 'settings'
/** How the views are laid out (Settings → Appearance, per device): the inbox, tasks, history and
 * chat each on its own (the default), or Now (the inbox, with the work going on) and Threads
 * (everything about one thing together). */
export type Layout = 'tabs' | 'threads'
/** Which threads Threads lists. */
export type ThreadFilter = 'all' | 'needs_you' | 'working' | 'done' | 'you' | 'others'
export type Group = Grouped<Item>
/** How long after a card opens in place of one you acted on that a click or key on it is taken as
 * meant for the one that went (a double click, a repeated key). */
const STEP_GUARD_MS = 450
/** How long a click on a card that opened by itself is taken as opening it, not closing it. */
const STEP_KEEP_MS = 2000
const ISLAND_OPENS_KEY = 'pico.island.opens'
const DICTATE_KEY = 'pico.dictateOnHotkey'
const USAGE_SHOWS_KEY = 'pico.usage.shows'
const LAYOUT_KEY = 'pico.layout'
/** What the usage beside the gear says: how much is used, or how much is left. */
export type UsageShows = 'used' | 'left'
const EDITOR_KEY = 'pico.editor'

/** An editor as people call it: "Visual Studio Code" is VS Code. */
export function editorName(app: string): string {
  return app === 'Visual Studio Code' ? 'VS Code' : app
}

/** How the island opens: the pointer resting on it, or a click on it. */
export type IslandOpens = 'hover' | 'click'

/** A preference kept on this machine: `fallback` until one of `allowed` is kept. */
function savedPref<T extends string>(key: string, allowed: readonly T[], fallback: T): T {
  try {
    const v = localStorage.getItem(key)
    return allowed.includes(v as T) ? (v as T) : fallback
  } catch {
    return fallback
  }
}

function keepPref(key: string, value: string): void {
  try {
    localStorage.setItem(key, value)
  } catch {
    // Not remembered; it still applies now.
  }
}
const THEME_KEY = 'pico.theme'
const OPENED_KEY = 'pico.opened'
const BRIEF_KEY = 'pico.brief'

/** The panel's look: dark (the default), light, or whatever macOS is set to. */
export type Theme = 'dark' | 'light' | 'system'
export const THEMES: Theme[] = ['dark', 'light', 'system']

/** The theme saved on this machine, or dark. */
export function savedTheme(): Theme {
  try {
    const t = localStorage.getItem(THEME_KEY)
    return t === 'light' || t === 'system' ? t : 'dark'
  } catch {
    return 'dark'
  }
}

/** Show the panel in `theme`. */
export function applyTheme(theme: Theme): void {
  document.documentElement.dataset.theme = theme
}

/** The accent colours to choose from (Settings), each with its shade for light and for dark. */
export const ACCENTS = {
  teal: { light: '#0e9682', dark: '#00f0c8' },
  blue: { light: '#2563d6', dark: '#4db8ff' },
  violet: { light: '#6d4fd8', dark: '#a78bfa' },
  pink: { light: '#c4258f', dark: '#ff5cc8' },
  orange: { light: '#c26a00', dark: '#ffa84d' },
  lime: { light: '#4d7c0f', dark: '#b8f548' },
} as const
export type Accent = keyof typeof ACCENTS
/** Where the accent you chose is kept. None: the build's own. */
export const ACCENT_KEY = 'pico.accent.chosen'
/** Where it was kept before a developer build's own was blue: teal there was only ever the default. */
const OLD_ACCENT_KEY = 'pico.accent'

const ICON_KEY = 'pico.icon'
const ICON_COLOURS: readonly string[] = ['accent', 'white', ...Object.keys(ICON_ACCENTS), ...Object.keys(ICON_GRADIENTS)]

/** The app icon chosen in Settings → Appearance, or null if none was: then it's the build's own. */
export function savedAppIcon(): IconChoice | null {
  try {
    const v = JSON.parse(localStorage.getItem(ICON_KEY) ?? 'null') as { style?: unknown; colour?: unknown } | null
    if (v && typeof v.style === 'string' && v.style in ICON_STYLES && typeof v.colour === 'string' && ICON_COLOURS.includes(v.colour))
      return { style: v.style as IconStyle, colour: v.colour as IconChoice['colour'] }
  } catch {
    // Nothing kept: the build's own.
  }
  return null
}

/** The icon a build has unless you choose another: Pico's (C31), or a developer build's blueprint (C36). */
export const ownIcon = (release: boolean): IconChoice => (release ? DEFAULT_ICON : DEVELOPER_ICON)

/** The Dock's icon for `choice` in `accent`, drawn on the Mac's grid. */
export function dockIcon(choice: IconChoice, accent: Accent): string {
  return macIconSvg(choice.style, iconColour(choice.style, choice.colour, accent))
}
const TRAY_PICO_KEY = 'pico.tray'

/** The accent chosen in Settings, or null: the build's own. */
export function savedAccentChoice(): Accent | null {
  try {
    const old = localStorage.getItem(OLD_ACCENT_KEY)
    if (old !== null) {
      // Teal then was the only default, picked or not: it isn't a choice. Any other colour was.
      if (old !== 'teal' && old in ACCENTS && localStorage.getItem(ACCENT_KEY) === null) localStorage.setItem(ACCENT_KEY, old)
      localStorage.removeItem(OLD_ACCENT_KEY)
    }
    const a = localStorage.getItem(ACCENT_KEY)
    return a && a in ACCENTS ? (a as Accent) : null
  } catch {
    return null
  }
}

/** The build's own accent: Pico's teal, or blue for a developer build (as the iPhone's Pico Dev). */
export const ownAccent = (release: boolean): Accent => (release ? 'teal' : 'blue')

/** The accent: the one chosen, or the build's own. */
export function savedAccent(release = true): Accent {
  return savedAccentChoice() ?? ownAccent(release)
}

/** Show the panel in `accent` (teal is the theme's own). */
export function applyAccent(accent: Accent): void {
  if (accent === 'teal') delete document.documentElement.dataset.accent
  else document.documentElement.dataset.accent = accent
}
export const VIEWS: View[] = ['cards', 'tasks', 'history', 'chat']
/** The views in the Now and Threads layout. */
export const THREAD_VIEWS: View[] = ['cards', 'threads']

/** One entry in the cards view: a decision waiting on you, or a card the lead or a rule put up. */
export type Item = { kind: 'decision'; decision: NeedsYouItem } | { kind: 'note'; note: Card }

/** How many feed entries the panel keeps. */
const FEED_LIMIT = 60

/** The daemon's plain acknowledgement; anything else it says on receipt is worth showing. */
export const PLAIN_ACK = 'Got it.'

/** Where a request stands, for its row above the prompt. */
export type RequestState =
  | { phase: 'working'; kind: ActivityKind | 'queued' | 'sending' | 'looking'; detail: string | null }
  | { phase: 'tasks'; tasks: TaskLine[] }
  | { phase: 'card'; cards: Card[] }
  | { phase: 'reply'; text: string }
  | { phase: 'failed'; error: string }
  | { phase: 'done' }

/** How long a finished request stays in its row before it settles, by how it ended (ms). */
export const SETTLE = { tasks: 1400, card: 900, reply: 7000, done: 1200 }

export type Options = {
  /** Waits between reconnection attempts, in ms; the last one repeats. */
  retryDelays?: number[]
  /** Who's asking, in the daemon's log. */
  client?: 'desktop' | 'browser'
  /** How long panel events wait to be sent together, in ms. */
  reportDelay?: number
  /** How long after a card opens in place of one you acted on that a click or key on it is taken
   * as meant for the one that went (default 450 ms). */
  stepGuard?: number
  /** Override how long finished requests stay in their row (tests). */
  settle?: Partial<typeof SETTLE>
  /** The clock your reading and writing time is measured on (tests). */
  now?: () => number
}

/** How you did something: a key, the mouse, or by typing. */
export type Via = 'key' | 'mouse' | 'text' | 'menu' | 'link'

type Detail = { [key: string]: JsonValue | undefined }

export class Pico {
  /** What the daemon last said is going on. Until it says so again (a restart, a reconnect),
   * the one saved on this machine: the panel never starts blank. */
  brief = $state<Brief>(savedBrief() ?? EMPTY_BRIEF)
  status = $state<Status>('connecting')
  feed = $state<FeedItem[]>([])
  /** What's typed in the prompt. Kept on this machine as you type (`drafts.ts`). */
  #draft = $state('')
  get draft(): string {
    return this.#draft
  }
  set draft(text: string) {
    if (text && text !== this.#draft) this.attention.typed()
    this.#draft = text
    this.keepDraft()
  }
  /** Your time: reading cards and writing to Pico (`attention.ts`). */
  readonly attention: AttentionClock
  /** Files going with the next message. */
  attachments = $state<Attached[]>([])
  private uploads = new Map<number, Promise<void>>()
  /** Sending is waiting for the attachments to finish uploading. */
  private waiting = false
  /** Which view is showing. */
  view = $state<View>('cards')
  /** The open card, by identity: when it goes (acted on, answered, dismissed) the prompt is
   * selected again rather than whichever card slid into its place. */
  selectedKey = $state<string | null>(null)
  /** The card you chose "Reply…" on: Enter sends what you type to it. Kept with the draft. */
  #replyTarget = $state<Item | null>(null)
  get replyTarget(): Item | null {
    return this.#replyTarget
  }
  set replyTarget(item: Item | null) {
    this.#replyTarget = item
    this.keepDraft()
  }
  /** How far the next answer reaches. */
  /** Cards answered here whose answer the daemon hasn't confirmed in a brief yet. */
  answering = $state<DecisionId[]>([])
  /** Cards dismissed here that the daemon hasn't confirmed in a brief yet. */
  dismissing = $state<CardId[]>([])
  error = $state<string | null>(null)
  /** The error shown, when it's about a card's action: the card (it goes when the card does) and
   * how to try again. */
  private failure: { error: string; card: CardId; again: () => Promise<void> } | null = null

  /** Show what went wrong with `note`'s action, with a way to try it again. */
  private failedOn(note: Card, error: string, again: () => Promise<void>): void {
    this.error = error
    this.failure = { error, card: note.id, again }
  }

  /** "Try again" on the error: there's a way when it's a card's action that failed. */
  get canRetry(): boolean {
    return this.failure !== null && this.failure.error === this.error
  }

  /** Try the failed action again. */
  async retry(via: Via): Promise<void> {
    const failure = this.canRetry ? this.failure : null
    this.failure = null
    if (!failure) return
    this.track('retried', { card: failure.card, via })
    this.error = null
    await failure.again()
  }

  /** Put the error away. */
  dismissError(via: Via): void {
    this.track('error_dismissed', { via })
    this.error = null
    this.failure = null
  }

  /** What couldn't reach Pico (putting a card away or off): done again once it's back. */
  private whenBack: (() => Promise<void>)[] = []
  /** The error shown when it's only that Pico couldn't be reached: it goes once it's back. */
  private unreachableError: string | null = null
  confirmingStop = $state(false)
  /** What's open in the reader, the panel over everything for reading something in full. */
  reading = $state<Reading | null>(null)
  /** What the lead is doing right now (null when idle). */
  activity = $state<LeadActivity | null>(null)
  /** Next steps you've started from here (`c5:0`), shown as done on their card. */
  acted = $state<string[]>([])

  /** Open decision cards, minus the ones just answered. */
  cards = $derived(this.brief.needs_you.filter((c) => !this.answering.includes(c.decision_id)))
  /** The other cards, minus the ones just dismissed. */
  notes = $derived(this.brief.cards.filter((c) => !this.dismissing.includes(c.id)))
  /** The inbox's filters and how it shows the cards (remembered on this machine). */
  filters = $state<Filters>(savedFilters())
  display = $state<Display>(savedDisplay())
  /** Finding in the inbox (⌘F): the field shows, and only cards with every word typed show. */
  finding = $state(false)
  query = $state('')
  /** Bumped to put the cursor in the find field. */
  findFocus = $state(0)
  /** How many priority levels show, and their icons (remembered on this machine). */
  priorities = $state<Priorities>(savedPriorities())
  theme = $state<Theme>(savedTheme())
  /** The panel or the island (the desktop app; null until asked, or elsewhere). */
  look = $state<Look | null>(null)
  /** Where Pico's icon shows (the desktop app only). */
  icon = $state<AppIcon | null>(null)
  /** Everyone Pico knows (Slack's directory), with what it learned about them. */
  directory = $state<Person[]>([])
  /** Everyone the inbox's cards come from or have in them, by name. */
  people = $derived<string[]>([
    ...new Set(
      [
        ...this.cards.flatMap((d) => [d.source?.from, ...(d.source?.people ?? [])]),
        ...this.notes.flatMap((n) => [n.source?.from, n.reply && n.reply.to !== n.reply.place ? n.reply.to : null, ...(n.source?.people ?? [])]),
      ]
        .filter((p): p is string => !!p)
        .map((p) => this.personOf(p)?.name ?? p),
    ),
  ])
  /** How a card's text may name someone: everyone above, and everyone in Slack's directory. */
  aliases = $derived(aliases(this.directory, this.people))
  /** Every card in the inbox, filtered or not. */
  allItems = $derived<Item[]>([
    ...this.cards.map((decision) => ({ kind: 'decision' as const, decision })),
    ...this.notes.map((note) => ({ kind: 'note' as const, note })),
  ])
  /** The open card, when it was new as it opened: it's ordered as unread until it closes. */
  private fresh = $state<string | null>(null)
  /** The inbox's groups, as the display options say (by default one, most urgent first; in each
   * level, decisions first: they wait on you), of the cards the filters let through. */
  groups = $derived(
    arrange(
      // The open card stays while it's open, though opening it made it read.
      this.allItems.filter(
        (i) =>
          passes(this.facts(i), this.filters, this.priorities.count, this.display.unreadOnly && itemKey(i) !== this.selectedKey) &&
          matches(i, this.query),
      ),
      // The open card keeps its place while it's open: opening it made it read, but it moves (with
      // unread first) only once it closes or another card opens.
      (i) => {
        const f = this.facts(i)
        return this.fresh !== null && itemKey(i) === this.fresh && this.fresh === this.selectedKey ? { ...f, unread: true } : f
      },
      this.display,
      this.priorities.count,
    ),
  )
  /** Everything in the inbox, in the order shown. */
  items = $derived<Item[]>(this.groups.flatMap((g) => g.items))
  /** Cards the filters (or unread only) hide. */
  hidden = $derived(this.allItems.length - this.items.length)
  /** What needs you, for the island, the menu bar and the Dock: decisions and cards, not good news
   * (work finished), which is worth knowing but waits on nothing. Filters don't change it. */
  needing = $derived(this.allItems.filter((i) => i.kind === 'decision' || i.note.tone !== 'done').length)
  /** Of those, what you haven't opened on any device: only these light up (the island's colour,
   * Pico's pose); what you've seen still counts, quietly. */
  unseen = $derived(this.allItems.filter((i) => (i.kind === 'decision' || i.note.tone !== 'done') && this.isNew(i)).length)
  /** The inbox's count, as its filters and unread only have it (not what's typed in Find): how
   * many you haven't opened, of how many. */
  tally = $derived.by(() => {
    const shown = this.allItems.filter((i) => passes(this.facts(i), this.filters, this.priorities.count, this.display.unreadOnly))
    return { fresh: shown.filter((i) => this.isNew(i)).length, total: shown.length }
  })
  /** Index of the selected entry in `items`; -1 when the prompt is (no card open). */
  selected = $derived(this.selectedKey === null ? -1 : this.items.findIndex((i) => itemKey(i) === this.selectedKey))
  currentItem = $derived<Item | null>(this.selected < 0 ? null : (this.items[this.selected] ?? null))
  /** The selected entry, when it's a decision. */
  current = $derived<NeedsYouItem | null>(this.currentItem?.kind === 'decision' ? this.currentItem.decision : null)
  /** The selected card takes a typed answer (only the lead's own questions do). */
  takesText = $derived(this.current?.kind.type === 'lead_question')

  /** The conversation as exchanges, oldest first (history shows them newest first, under the
   * prompt). */
  exchanges = $derived.by(() => {
    const out: Exchange[] = []
    for (const item of this.feed) {
      if (item.kind === 'said') {
        out.push({ id: item.id, said: item, asked: null, replies: [] })
        continue
      }
      const signal = item.message.signal_id
      const same = signal === null ? undefined : out.find((x) => (x.said?.signalId ?? x.replies[0]?.message.signal_id) === signal)
      if (same) same.replies.push(item)
      else out.push({ id: item.id, said: null, asked: item.message.reply_to, replies: [item] })
    }
    return out
  })

  /** What you last said here, with its replies, shown above the prompt until you move on. */
  /** Your requests still showing above the prompt (in flight, or just finished), oldest first. */
  requests = $derived(this.feed.filter((f) => f.kind === 'said' && !f.settled).slice(-3) as Extract<FeedItem, { kind: 'said' }>[])

  /** Where request `r` stands: what the lead is doing for it, or how it ended. */
  stateOf(r: Extract<FeedItem, { kind: 'said' }>): RequestState {
    if (r.state === 'failed') return { phase: 'failed', error: r.error ?? 'failed' }
    if (r.state === 'sending' || r.signalId === null) return { phase: 'working', kind: 'sending', detail: null }
    const id = r.signalId
    // A quick question, answered beside the lead (never queued behind it).
    if (this.brief.answering?.includes(id)) return { phase: 'working', kind: 'looking', detail: null }
    if (this.activity?.signal_id === id) return { phase: 'working', kind: this.activity.kind, detail: this.activity.detail }
    if (this.brief.pending.includes(id)) {
      // The lead is out of usage: it reads this when usage is back.
      const out = (this.brief.usage ?? []).find((u) => u.agent === 'lead')
      if (out) {
        const back = out.resets_at ? `until ${clock(out.resets_at)}` : 'for now'
        return { phase: 'working', kind: 'queued', detail: `the lead is out of usage ${back}` }
      }
      return { phase: 'working', kind: this.activity ? 'queued' : 'thinking', detail: null }
    }
    const tasks = this.tasksFor(id)
    if (tasks.length > 0) return { phase: 'tasks', tasks }
    const cards = this.cardsFor(id)
    if (cards.length > 0) return { phase: 'card', cards }
    const reply = this.feed.find((f) => f.kind === 'lead' && f.message.signal_id === id)
    if (reply?.kind === 'lead') return { phase: 'reply', text: reply.message.text }
    return { phase: 'done' }
  }

  /** A finished request leaves the row (its tasks went to tasks, its card is up, its reply faded). */
  settle(id: number): void {
    const r = this.feed.find((f) => f.kind === 'said' && f.id === id)
    if (r?.kind === 'said') r.settled = true
  }

  readonly settleAfter: typeof SETTLE

  /** Task `id`, if the brief has it. */
  task(id: number): TaskLine | undefined {
    const { in_progress, done, blocked } = this.brief
    return [...in_progress, ...blocked, ...done].find((t) => t.task_id === id)
  }

  /** The thread `task` is in: the work in its situation (one started from another's card, a
   * follow-up), oldest first. */
  thread(task: TaskLine): TaskLine[] {
    const { in_progress, done, blocked } = this.brief
    return [...in_progress, ...blocked, ...done]
      .filter((t) => t.situation_id === task.situation_id)
      .sort((a, b) => a.task_id - b.task_id)
  }

  /** The tasks started because of signal `id` (your message, or a step you tapped). */
  tasksFor(id: SignalId | null): TaskLine[] {
    if (id === null) return []
    const { in_progress, done, blocked } = this.brief
    return [...in_progress, ...blocked, ...done].filter((t) => t.signal_id === id).sort((a, b) => a.task_id - b.task_id)
  }

  /** The cards answering signal `id` (your message). */
  cardsFor(id: SignalId | null): Card[] {
    if (id === null) return []
    return this.notes.filter((c) => c.signal_id === id)
  }

  /** The lead is still working on what you said in `item`. */
  thinking(item: FeedItem): boolean {
    return item.kind === 'said' && item.state === 'sent' && item.signalId !== null && this.brief.pending.includes(item.signalId)
  }

  private lastMessage: MessageId | null = null
  private nextId = 1
  private readonly retryDelays: number[]
  private readonly client: 'desktop' | 'browser'
  private readonly reportDelay: number
  private readonly stepGuard: number
  /** Panel events not sent yet. */
  private outbox: UiEvent[] = []
  private reportTimer: ReturnType<typeof setTimeout> | null = null
  /** Cards this panel has already shown. */
  private cardsSeen = new Set<CardId>()
  /** When each card first appeared here, to measure how long it waited for you. */
  private seenAt = new Map<DecisionId, number>()
  private readonly remembered = savedOpened()
  /** The cards you've opened (item keys); any other card is new. Remembered on this machine. */
  opened = $state<string[]>(this.remembered ?? [])
  /** Nothing remembered yet: the cards already up when the panel first runs aren't new. */
  private firstRun = this.remembered === null

  constructor(
    readonly api: Api,
    readonly host: Host,
    options: Options = {},
  ) {
    // The daemon is on this machine: look again soon, and never wait long.
    this.retryDelays = options.retryDelays ?? [250, 500, 1000, 2000]
    this.settleAfter = { ...SETTLE, ...options.settle }
    this.client = options.client ?? (host.desktop ? 'desktop' : 'browser')
    this.reportDelay = options.reportDelay ?? 2000
    this.stepGuard = options.stepGuard ?? STEP_GUARD_MS
    this.attention = new AttentionClock(
      (a) => void this.api.attention(a).catch(() => {}),
      host.desktop ? 'mac' : 'browser',
      options.now,
    )
    this.restoreDraft()
    void host.release?.().then((release) => {
      this.release = release
      // A developer build's own accent is blue.
      if (!this.chosenAccent) applyAccent(this.accent)
    })
    this.showTray()
  }

  /** The card the kept draft replies to, until the daemon says whether it's still up. */
  private replyingTo: string | null = null

  /** Back to what you'd typed and not sent (the app quit or died with it in the prompt). */
  restoreDraft(): void {
    const kept = keptPrompt()
    this.#draft = kept.text
    this.#replyTarget = kept.replyTo === null ? null : (this.items.find((i) => itemKey(i) === kept.replyTo) ?? null)
    this.replyingTo = this.#replyTarget ? null : kept.replyTo
  }

  /** Another window changed the kept draft (`was`: what was kept before). Follow it when this one
   * isn't in use, or when it showed the same as was kept (it was following, not being typed in):
   * a window that missed the prompt being sent would show, and keep, what was sent. */
  followDraft(was: string | null, focused: boolean): void {
    if (focused && parsePrompt(was).text !== this.#draft) return
    this.restoreDraft()
  }

  private keepDraft(): void {
    keepPrompt({ text: this.#draft, replyTo: this.#replyTarget ? itemKey(this.#replyTarget) : null })
  }

  /**
   * Record something you did, for the daemon's log (`pico log --kind ui`): how the panel is
   * used, and what went wrong. Sent in batches; never shown, and failures to send are dropped.
   */
  track(event: string, detail: Detail = {}): void {
    // The panel's own events are developer mode's; what went wrong is always sent.
    if (this.developer === false && !event.endsWith('error')) return
    const clean = Object.fromEntries(Object.entries(detail).filter(([, v]) => v !== undefined)) as JsonValue
    this.outbox.push({ at: new Date().toISOString(), event, detail: clean })
    this.reportTimer ??= setTimeout(() => void this.report(), this.reportDelay)
  }

  /** Send recorded events now. */
  async report(): Promise<void> {
    if (this.reportTimer) clearTimeout(this.reportTimer)
    this.reportTimer = null
    const events = this.outbox.splice(0, 200)
    if (events.length === 0) return
    try {
      await this.api.uiEvents({ client: this.client, events })
    } catch {
      // Losing a few panel events is fine; complaining about it would not be.
    }
  }

  /** The editors installed (the desktop app looks), and the one files open in (Settings). */
  editors = $state<string[]>([])
  editor = $state<string | null>(null)

  async loadEditors(): Promise<void> {
    try {
      this.editors = (await this.host.editors?.()) ?? []
    } catch {
      this.editors = []
    }
    let kept: string | null = null
    try {
      kept = localStorage.getItem(EDITOR_KEY)
    } catch {
      kept = null
    }
    this.editor = kept && this.editors.includes(kept) ? kept : (this.editors[0] ?? null)
  }

  setEditor(editor: string, via: Via): void {
    this.editor = editor
    keepPref(EDITOR_KEY, editor)
    this.track('editor', { editor, via })
  }

  /** Open a file (one a task made, say) in your editor. */
  async openInEditor(path: string, via: Via): Promise<void> {
    if (!this.editor || !this.host.openInEditor) return
    this.track('opened_in_editor', { editor: this.editor, via })
    try {
      await this.host.openInEditor(this.editor, path)
    } catch (e) {
      this.error = `Couldn't open it in ${editorName(this.editor)}: ${describe(e)}`
    }
  }

  /** Developer mode, as the daemon keeps it: null until asked. On, the panel shows ids and
   * sends its own events for the log. */
  developer = $state<boolean | null>(null)

  async loadSettings(): Promise<void> {
    try {
      const s = await this.api.settings()
      this.developer = s.developer
      this.access = s.access ?? 'ask'
      this.timeZone = s.time_zone ?? null
      this.macTimeZone = s.mac_time_zone ?? null
      this.hold = s.hold ?? null
      this.autoResume = s.auto_resume ?? null
      this.reserve = s.reserve ?? null
      this.agentProjects = s.agent_projects ?? null
      this.models = s.models ?? null
      this.modelsInUse = s.models_in_use ?? null
      this.projectSetups = s.project_setups ?? null
      this.projectLooks = s.project_looks ?? null
      looks.all = s.project_looks ?? []
      dev.on = this.developer
    } catch {
      // An older daemon, or not reachable yet: as it was.
    }
  }

  async setDeveloper(on: boolean, via: Via): Promise<void> {
    try {
      this.developer = (await this.api.setSettings({ developer: on, access: this.access })).developer
      dev.on = this.developer
      if (dev.on) void this.loadFeedback()
      this.track('developer', { on, via })
    } catch (e) {
      this.error = `Couldn't turn developer mode ${on ? 'on' : 'off'}: ${describe(e)}`
    }
  }

  /** The time zone Pico and its workers tell and read times in: '' follows the Mac; null, an
   * older daemon that doesn't keep one. */
  timeZone = $state<string | null>(null)
  /** The Mac's own zone, which '' follows. */
  macTimeZone = $state<string | null>(null)

  async setTimeZone(zone: string, via: Via): Promise<void> {
    const was = this.timeZone
    this.timeZone = zone
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, time_zone: zone })
      this.timeZone = s.time_zone ?? zone
      this.track('time_zone', { zone, via })
    } catch (e) {
      this.timeZone = was
      this.error = `Couldn't change the time zone: ${describe(e)}`
    }
  }

  /** How long what you send or decide waits on top before it counts, to take back, and for what;
   * null: an older daemon that doesn't hold anything but replies. */
  hold = $state<Hold | null>(null)

  async setHold(hold: Hold, via: Via): Promise<void> {
    const was = this.hold
    this.hold = hold
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, hold })
      this.hold = s.hold ?? hold
      this.track('hold', { secs: hold.secs, kinds: hold.kinds.join(','), via })
    } catch (e) {
      this.hold = was
      this.error = `Couldn't change what waits to be taken back: ${describe(e)}`
    }
  }

  /** Whether work that waited for usage resumes on its own when usage is back; null: an older
   * daemon, which always resumes it. */
  autoResume = $state<boolean | null>(null)

  async setAutoResume(on: boolean, via: Via): Promise<void> {
    const was = this.autoResume
    this.autoResume = on
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, auto_resume: on })
      this.autoResume = s.auto_resume ?? on
      this.track('auto_resume', { on, via })
    } catch (e) {
      this.autoResume = was
      this.error = `Couldn't turn resuming on its own ${on ? 'on' : 'off'}: ${describe(e)}`
    }
  }

  /** Usage kept back for critical work; null: an older daemon, which keeps none. */
  reserve = $state<Reserve | null>(null)

  async setReserve(reserve: Reserve, via: Via): Promise<void> {
    const was = this.reserve
    this.reserve = reserve
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, reserve })
      this.reserve = s.reserve ?? reserve
      this.track('reserve', {
        percent: reserve.percent,
        priority: reserve.priority,
        projects: reserve.projects.length,
        contexts: reserve.contexts.length,
        via,
      })
    } catch (e) {
      this.reserve = was
      this.error = `Couldn't change the reserved usage: ${describe(e)}`
    }
  }

  /** The agents kept to some projects (one not listed takes any); null: an older daemon. */
  agentProjects = $state<AgentProjects[] | null>(null)

  /** Keep `agent` to `projects` (none: any project). */
  async setAgentProjects(agent: string, projects: string[], via: Via): Promise<void> {
    const was = this.agentProjects
    const all = [...(was ?? []).filter((a) => a.agent !== agent), ...(projects.length > 0 ? [{ agent, projects }] : [])]
    this.agentProjects = all
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, agent_projects: all })
      this.agentProjects = s.agent_projects ?? all
      this.track('agent_projects', { projects: projects.length, via })
    } catch (e) {
      this.agentProjects = was
      this.error = `Couldn't keep ${agent} to those projects: ${describe(e)}`
    }
  }

  /** How each project's worktrees are made (setup script, files to copy, or none); null: an
   * older daemon. */
  projectSetups = $state<ProjectSetup[] | null>(null)

  /** Keep `setup` for its project (the others as they were). */
  async setProjectSetup(setup: ProjectSetup, via: Via): Promise<boolean> {
    const was = this.projectSetups
    const key = setup.project.trim().toLowerCase()
    const all = [...(was ?? []).filter((s) => s.project.trim().toLowerCase() !== key), setup]
    this.projectSetups = all
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, project_setups: all })
      this.projectSetups = s.project_setups ?? all
      this.track('project_setup', {
        worktrees: setup.worktrees,
        copy: setup.copy.length,
        script: setup.script.trim() !== '',
        via,
      })
      return true
    } catch (e) {
      this.projectSetups = was
      this.error = `Couldn't keep ${setup.project}'s setup: ${describe(e)}`
      return false
    }
  }

  private peopleAt = 0

  /** Each project's colour and icon and developer mode's ids, for the cards (the rest of Settings
   * loads with Settings). */
  async loadLooks(): Promise<void> {
    try {
      const s = await this.api.settings()
      this.projectLooks = s.project_looks ?? null
      looks.all = s.project_looks ?? []
      // Ids on everything in developer mode, from the start (not only once Settings opened).
      dev.on = s.developer
      if (dev.on) void this.loadFeedback()
    } catch {
      // An older daemon, or not reachable yet: the cards show each project's own colour.
    }
  }

  async loadPeople(): Promise<void> {
    this.peopleAt = Date.now()
    try {
      this.directory = await this.api.people()
    } catch {
      // An older daemon: people are only names.
    }
  }

  /** The person `name` is: by name, Slack handle or GitHub login, or a first name only one has. */
  personOf(name: string | null | undefined): Person | null {
    return name ? findPerson(this.directory, name) : null
  }

  /** Keep what you changed about someone. */
  async setPerson(person: Person, via: Via): Promise<boolean> {
    try {
      const saved = await this.api.setPerson(person)
      this.directory = this.directory.map((p) => (p.id === saved.id ? saved : p))
      this.track('person_set', { via })
      return true
    } catch (e) {
      this.error = `Couldn't keep what you changed about ${person.name}: ${describe(e)}`
      return false
    }
  }

  /** What you said about cards without putting them away (developer mode), newest first. */
  feedback = $state<CardFeedback[]>([])

  async loadFeedback(): Promise<void> {
    try {
      this.feedback = await this.api.feedback()
    } catch {
      // An older daemon: nothing said yet.
    }
  }

  /** What you said about the card `key` (`c5`, `d12`), newest first. */
  feedbackOn(key: string): CardFeedback[] {
    return this.feedback.filter((f) => f.about === key)
  }

  /** Say something about a card; it stays up. Kept to go over later. */
  async addFeedback(key: string, said: string, via: Via): Promise<boolean> {
    try {
      const saved = await this.api.addFeedback(key, said)
      this.feedback = [saved, ...this.feedback]
      this.track('feedback', { kind: key[0], via })
      return true
    } catch (e) {
      this.error = `Couldn't keep what you said: ${describe(e)}`
      return false
    }
  }

  /** A comment dealt with (saying how), or open again (null). */
  async addressFeedback(id: number, how: string | null, via: Via): Promise<void> {
    try {
      const saved = await this.api.addressFeedback(id, how)
      this.feedback = this.feedback.map((f) => (f.id === id ? saved : f))
      this.track('feedback_addressed', { open: how === null, via })
    } catch (e) {
      this.error = `Couldn't change that comment: ${describe(e)}`
    }
  }

  /** Each project's colour and icon; null: an older daemon, which doesn't keep them. */
  projectLooks = $state<ProjectLook[] | null>(null)

  /** Give `project` a colour or an icon (null: back to its own). */
  async setProjectLook(project: string, change: { color?: string | null; icon?: string | null }, via: Via): Promise<void> {
    const was = this.projectLooks
    const key = project.trim().toLowerCase()
    const before = (was ?? []).find((l) => l.project.trim().toLowerCase() === key)
    const look: ProjectLook = { project }
    const color = change.color === undefined ? before?.color : change.color
    const icon = change.icon === undefined ? before?.icon : change.icon
    if (color) look.color = color
    if (icon) look.icon = icon
    const all = [...(was ?? []).filter((l) => l.project.trim().toLowerCase() !== key), ...(color || icon ? [look] : [])]
    this.projectLooks = all
    looks.all = all
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, project_looks: all })
      this.projectLooks = s.project_looks ?? all
      looks.all = this.projectLooks
      this.track('project_look', { color: change.color !== undefined, icon: change.icon !== undefined, via })
    } catch (e) {
      this.projectLooks = was
      looks.all = was ?? []
      this.error = `Couldn't keep ${project}'s look: ${describe(e)}`
    }
  }

  /** Forget a project's setup: its work gets worktrees, with nothing to copy or run. */
  async removeProjectSetup(project: string, via: Via): Promise<void> {
    const was = this.projectSetups
    const all = (was ?? []).filter((s) => s.project !== project)
    this.projectSetups = all
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, project_setups: all })
      this.projectSetups = s.project_setups ?? all
      this.track('project_setup_removed', { via })
    } catch (e) {
      this.projectSetups = was
      this.error = `Couldn't remove ${project}'s setup: ${describe(e)}`
    }
  }

  /** The worktrees Pico made for work, as they are on disk; null until asked (or an older
   * daemon). */
  worktrees = $state<WorktreeInfo[] | null>(null)

  async loadWorktrees(): Promise<void> {
    try {
      this.worktrees = await this.api.worktrees()
    } catch {
      // An older daemon: none to show.
    }
  }

  /** Remove a task's worktree; `force` even with work not committed (it's lost). */
  async removeWorktree(id: TaskId, force: boolean, via: Via): Promise<boolean> {
    try {
      this.worktrees = await this.api.removeWorktree(id, force)
      this.track('worktree_removed', { force, via })
      return true
    } catch (e) {
      this.error = `Couldn't remove t${id}'s worktree: ${describe(e)}`
      return false
    }
  }

  /** What the lead and its workers run on (harness, model, effort); null: an older daemon. */
  models = $state<Models | null>(null)
  /** What they run on now, the defaults worked out; null: an older daemon, or not known. */
  modelsInUse = $state<Models | null>(null)

  /** Run the lead or the workers (`who`) on `choice`; anything left out is the default. */
  async setModels(who: 'lead' | 'workers', choice: ModelChoice, via: Via): Promise<void> {
    const was = this.models
    const models: Models = { lead: was?.lead ?? {}, workers: was?.workers ?? {}, [who]: choice }
    this.models = models
    try {
      const s = await this.api.setSettings({ developer: this.developer === true, access: this.access, models })
      this.models = s.models ?? models
      this.modelsInUse = s.models_in_use ?? this.modelsInUse
      this.track('models', {
        who,
        harness: choice.harness ?? 'default',
        model: choice.model ? 'set' : 'default',
        effort: choice.effort ?? 'default',
        via,
      })
    } catch (e) {
      this.models = was
      this.error = `Couldn't change what the ${who === 'lead' ? 'lead runs' : 'workers run'} on: ${describe(e)}`
    }
  }

  /** How much work may do without asking you (the shield by the prompt); reading is always fine. */
  access = $state<Access>('ask')

  async setAccess(access: Access, via: Via): Promise<void> {
    const was = this.access
    this.access = access
    try {
      this.access = (await this.api.setSettings({ developer: this.developer === true, access })).access
      this.track('access', { access, via })
    } catch (e) {
      this.access = was
      this.error = `Couldn't change what work may do: ${describe(e)}`
    }
  }

  /** What checking for updates found, to say in Settings (null: not checked). */
  updates = $state<string | null>(null)

  /** Check for Updates… (Settings, or the menu bar): not set up yet (picolayer/pico#40). */
  checkForUpdates(via: Via): void {
    this.updates = "Updates aren't set up yet: Pico can't look for a newer version. They're coming (picolayer/pico#40)."
    this.track('check_updates', { via })
  }

  /** Each agent's plan and what Pico used of it (Settings → Usage, and how much is left by the
   * gear); null until asked. */
  usage = $state<AgentsUsage | null>(null)

  async loadUsage(): Promise<void> {
    try {
      this.usage = await this.api.agentsUsage()
    } catch {
      // Not reachable right now: as it was.
    }
  }

  /** How the island opens: the pointer resting on it (the default), or a click. */
  islandOpens = $state<IslandOpens>(savedPref(ISLAND_OPENS_KEY, ['hover', 'click'], 'hover'))
  /** ⌥Space starts dictating into the prompt (off by default). */
  dictateOnHotkey = $state(savedPref(DICTATE_KEY, ['on', 'off'], 'off') === 'on')
  /** Beside the gear: how much usage is used (the default), or how much is left. */
  usageShows = $state<UsageShows>(savedPref(USAGE_SHOWS_KEY, ['used', 'left'], 'used'))

  setUsageShows(shows: UsageShows, via: Via): void {
    this.usageShows = shows
    keepPref(USAGE_SHOWS_KEY, shows)
    this.track('usage_shows', { shows, via })
  }

  setIslandOpens(how: IslandOpens, via: Via): void {
    this.islandOpens = how
    keepPref(ISLAND_OPENS_KEY, how)
    this.track('island_opens', { how, via })
  }

  setDictateOnHotkey(on: boolean, via: Via): void {
    this.dictateOnHotkey = on
    keepPref(DICTATE_KEY, on ? 'on' : 'off')
    this.track('dictate_on_hotkey', { on, via })
  }

  /** Start dictating into the prompt. */
  dictate(via: Via | 'hotkey'): void {
    if (!this.host.dictate) return
    this.track('dictate', { via })
    this.host.dictate()
  }

  /** ⌥Space brought it up: listening, if that's what you chose (the setting may have changed in
   * the other window, so it's read again). */
  hotkey(): boolean {
    this.dictateOnHotkey = savedPref(DICTATE_KEY, ['on', 'off'], 'off') === 'on'
    return this.dictateOnHotkey && !!this.host.dictate
  }

  /** How many times it's been brought up: the prompt's placeholder changes with it. */
  turn = $state(Math.floor(Math.random() * 1000))

  /** The panel was brought up (desktop hotkey or menu bar): ready to type, so not on Settings
   * (which has no prompt; the menu bar's Settings… opens it again right after). */
  shown(): void {
    this.turn++
    if (this.view === 'settings') this.view = 'cards'
    this.track('shown', { cards: this.cards.length, notes: this.notes.length, view: this.view })
  }

  /** Show another view: `delta` 1 for the next (Tab), -1 for the previous (shift-Tab). */
  cycleView(delta: number, via: Via = 'key'): void {
    const views = this.views
    const i = views.indexOf(this.view)
    this.showView(views[(i + delta + views.length) % views.length] ?? 'cards', via)
  }

  showView(view: View, via: Via = 'mouse'): void {
    if (view === this.view) return
    this.view = view
    this.track('view', { view, via })
    if (view === 'history') void this.loadHistory()
    if (view === 'threads') void this.loadThreads()
  }

  /** How the views are laid out, on this device. */
  layout = $state<Layout>(savedPref(LAYOUT_KEY, ['tabs', 'threads'], 'tabs'))
  /** The views along the bottom, in order (Tab goes through them). */
  get views(): View[] {
    return this.layout === 'threads' ? THREAD_VIEWS : VIEWS
  }

  setLayout(layout: Layout, via: Via): void {
    if (layout === this.layout) return
    this.layout = layout
    keepPref(LAYOUT_KEY, layout)
    this.track('layout', { layout, via })
    // A view the new layout doesn't have goes back to the cards.
    if (this.view !== 'settings' && !this.views.includes(this.view)) this.view = 'cards'
  }

  /** Threads, the one with the newest activity first (loaded when you look at them). */
  /** Null until they've first loaded. */
  threads = $state<ThreadSummary[] | null>(null)
  /** Which threads are listed. */
  threadFilter = $state<ThreadFilter>('all')

  async loadThreads(): Promise<void> {
    try {
      this.threads = await this.api.threads()
    } catch (e) {
      this.error = `Couldn't load threads: ${describe(e)}`
    }
  }

  /** Threads, filtered to `filter`. */
  showThreads(filter: ThreadFilter, via: Via): void {
    this.threadFilter = filter
    this.track('thread_filter', { filter, via })
    if (this.view !== 'threads') this.showView('threads', via)
  }

  /** Open something a thread names (`c5`, `d12`, `t9`): a card or decision that's up opens where
   * it is, among the cards; one put away opens from history; work opens in the reader. */
  openKey(key: string, title: string, via: Via): void {
    const id = Number(key.slice(1))
    if (key.startsWith('t')) return this.read({ kind: 'task', taskId: id, title }, via)
    const up = this.allItems.some((i) =>
      key.startsWith('d') ? i.kind === 'decision' && i.decision.decision_id === id : i.kind === 'note' && i.note.id === id,
    )
    if (!up) return this.read({ kind: 'history', key, title }, via)
    this.closeReader()
    if (this.view !== 'cards') this.showView('cards', via)
    // Shown, if a filter or find was hiding it.
    if (!this.items.some((i) => itemKey(i) === key)) {
      this.clearFilters(via)
      this.stopFinding(via)
    }
    if (key.startsWith('d')) this.selectCard(id, via)
    else this.selectNote(id, via)
  }

  /** What you handled and how, newest first (loaded when you look at it). */
  handled = $state<HistoryItem[]>([])

  async loadHistory(): Promise<void> {
    try {
      this.handled = await this.api.history()
    } catch (e) {
      this.error = `Couldn't load history: ${describe(e)}`
    }
  }

  private noteDetail(note: Card): Detail {
    return { card: note.id, task_id: note.task_id, tone: note.tone, by: note.by }
  }

  /** Start a card's next step `index`: open it when it's a link, else hand it to a worker. */
  async act(note: Card, index: number, via: Via): Promise<void> {
    const step = note.actions[index]
    if (!step || this.tooSoon(itemKey({ kind: 'note', note }))) return
    this.track('acted', { ...this.noteDetail(note), index, label: step.label, via })
    // `pico://renew/aws/<profile>`: sign in again (it opens the browser); the card goes after.
    const renew = step.url ? /^pico:\/\/renew\/([^/]+)\/(.+)$/.exec(step.url) : null
    if (renew) {
      this.acted = [...this.acted, `${note.id}:${index}`]
      try {
        await this.api.renewSignin(renew[1]!, decodeURIComponent(renew[2]!))
      } catch (e) {
        this.acted = this.acted.filter((k) => k !== `${note.id}:${index}`)
        this.error = `Couldn't start signing in: ${describe(e)}`
      }
      return
    }
    if (step.url && !step.instructions) {
      this.host.openUrl(step.url)
      return
    }
    const key = `${note.id}:${index}`
    if (this.acted.includes(key)) return
    this.acted = [...this.acted, key]
    // You've decided: the card goes (the daemon retires it too), unless the lead keeps it up.
    if (!note.keep) {
      this.leave(itemKey({ kind: 'note', note }))
      this.dismissing = [...this.dismissing, note.id]
      this.stepOn()
    }
    const said = this.push({ kind: 'said', id: this.nextId++, at: Date.now(), text: step.label, state: 'sending', signalId: null, ack: null, error: null })
    if (said.kind !== 'said') return
    try {
      const ack = await this.api.act(note.id, index)
      said.signalId = ack.signal_id
      said.ack = ack.text
      said.state = this.feed.some((f) => f.kind === 'lead' && f.message.signal_id === ack.signal_id) ? 'replied' : 'sent'
    } catch (e) {
      this.acted = this.acted.filter((k) => k !== key)
      this.dismissing = this.dismissing.filter((d) => d !== note.id)
      said.state = 'failed'
      said.error = describe(e)
    }
  }

  /** Send card `note`'s reply as `text` (the draft, maybe changed): it goes out as you a few
   * seconds later (Undo stops it until then), and the card goes. */
  async sendReply(note: Card, text: string, via: Via): Promise<void> {
    const body = text.trim()
    if (!body || !note.reply || this.tooSoon(itemKey({ kind: 'note', note }))) return
    this.track('reply_sent', { ...this.noteDetail(note), via, edited: body !== note.reply.draft.trim() })
    this.attention.wrote({ card_id: note.id })
    this.remember(itemKey({ kind: 'note', note }))
    this.leave(itemKey({ kind: 'note', note }))
    this.dismissing = [...this.dismissing, note.id]
    this.stepOn()
    this.error = null
    try {
      const going = await this.api.sendReply(note.id, body)
      // On its way: with Undo, until the daemon's next brief says the same.
      if (going.reply?.sends_at && !this.sending.some((c) => c.id === going.id)) {
        this.brief = { ...this.brief, sending: [...this.sending, going] }
      }
    } catch (e) {
      this.dismissing = this.dismissing.filter((d) => d !== note.id)
      this.failedOn(note, `Couldn't send your reply to ${note.reply!.to}: ${describe(e)}`, () =>
        this.sendReply(note, body, 'mouse'),
      )
    }
  }

  /** Replies you sent that haven't gone out yet, oldest first: Undo stops them. */
  get sending(): Card[] {
    return this.brief.sending ?? []
  }

  /** Undo sending `note`'s reply, before it goes out: the card is back, open, with what you
   * wrote in its box. */
  async undoSend(note: Card, via: Via): Promise<void> {
    if (!note.reply) return
    this.track('reply_undone', { ...this.noteDetail(note), via })
    const back: Card = { ...note, reply: { ...note.reply, sends_at: undefined } }
    this.brief = {
      ...this.brief,
      sending: this.sending.filter((c) => c.id !== note.id),
      cards: [back, ...this.brief.cards.filter((c) => c.id !== note.id)],
    }
    this.dismissing = this.dismissing.filter((d) => d !== note.id)
    this.error = null
    this.selectNote(note.id)
    try {
      await this.api.unsendReply(note.id)
    } catch (e) {
      // Too late (it went), or Pico couldn't be reached: the next brief says which.
      this.dismissing = [...this.dismissing, note.id]
      this.error = `Couldn't undo it: ${describe(e)}`
    }
  }

  /** Decisions you answered whose answer is held, oldest first: taking it back brings them back. */
  get held(): NeedsYouItem[] {
    return this.brief.held ?? []
  }

  /** Take back your answer to `card` before it counts: the decision is back, open. */
  async takeBack(card: NeedsYouItem, via: Via): Promise<void> {
    const id = card.decision_id
    this.track('answer_taken_back', { ...this.cardDetail(card), via })
    const back: NeedsYouItem = { ...card, held: undefined }
    this.brief = {
      ...this.brief,
      held: this.held.filter((d) => d.decision_id !== id),
      needs_you: [back, ...this.brief.needs_you.filter((d) => d.decision_id !== id)],
    }
    this.answering = this.answering.filter((a) => a !== id)
    this.error = null
    this.selectCard(id)
    try {
      await this.api.unanswer(id)
    } catch (e) {
      // Too late (it counted), or Pico couldn't be reached: the next brief says which.
      this.answering = [...this.answering, id]
      this.error = `Couldn't take it back: ${describe(e)}`
    }
  }

  /** What's on its way, to take back: replies you sent and answers you gave, each with when it
   * goes, in the order you sent them. */
  get going(): Going[] {
    const at = (t: string | null | undefined) => Date.parse(t ?? '') || 0
    return [
      ...this.sending.map((card) => ({ kind: 'reply' as const, card, at: at(card.reply?.sends_at) })),
      ...this.held.map((card) => ({ kind: 'answer' as const, card, at: at(card.held?.at) })),
    ].sort((a, b) => a.at - b.at)
  }

  /** Where each card you sent or decided was in the list, for its line while it's on its way:
   * the key of the card after it, or null when it was last. */
  places = $state<Record<string, string | null>>({})

  private remember(key: string): void {
    const i = this.items.findIndex((x) => itemKey(x) === key)
    if (i < 0) return
    const next = this.items[i + 1]
    // Only what's still on its way needs a place.
    const going = new Set(this.going.map(goingKey))
    const kept = Object.fromEntries(Object.entries(this.places).filter(([k]) => going.has(k)))
    this.places = { ...kept, [key]: next ? itemKey(next) : null }
  }

  /** What's on its way, by where its line shows: before the card with that key, at the end of
   * the list (`END`), or over the list (`TOP`) when where it was isn't shown (or isn't known). */
  get goingAt(): Map<string, Going[]> {
    const out = new Map<string, Going[]>()
    const going = new Set(this.going.map(goingKey))
    const shown = new Set(this.items.map(itemKey))
    for (const g of this.going) {
      let at: string | null | undefined = this.places[goingKey(g)]
      // After a card that's on its way too: where that one was.
      for (let n = 0; at && going.has(at) && n < 50; n++) at = this.places[at]
      const where = at === null ? (shown.size > 0 ? END : TOP) : at && shown.has(at) ? at : TOP
      out.set(where, [...(out.get(where) ?? []), g])
    }
    return out
  }

  /** Take back what you sent or decided last, while it's still on its way (⌘Z): what you just
   * sent from the prompt first, then the last reply or answer. */
  undoLastSend(via: Via): boolean {
    if (this.unsay(via)) return true
    const last = this.going.at(-1)
    if (last?.kind === 'reply') void this.undoSend(last.card, via)
    else if (last?.kind === 'answer') void this.takeBack(last.card, via)
    return !!last
  }

  /** Sources treated as adversarial (Settings lists them). */
  adversaries = $state<Adversary[]>([])

  async loadAdversaries(): Promise<void> {
    try {
      this.adversaries = await this.api.adversaries()
    } catch {
      // An older daemon: none.
    }
  }

  /** It's an attack: to quarantine. */
  async markDanger(note: Card, via: Via): Promise<void> {
    this.track('marked_danger', { ...this.noteDetail(note), via })
    try {
      await this.api.markDanger(note.id)
    } catch (e) {
      this.error = `Couldn't mark it: ${describe(e)}`
    }
  }

  /** Not an attack after all: back with the other cards. */
  async markSafe(note: Card, via: Via): Promise<void> {
    this.track('marked_safe', { ...this.noteDetail(note), via })
    try {
      await this.api.markSafe(note.id)
    } catch (e) {
      this.error = `Couldn't let it out of quarantine: ${describe(e)}`
    }
  }

  /** Treat who sent `note` as adversarial from now on. */
  async treatAsAdversarial(note: Card, via: Via): Promise<void> {
    const src = note.source
    if (!src?.from_id) return
    this.track('adversary_added', { via })
    const them: Adversary = { kind: 'slack_user', id: src.from_id, name: src.from ?? src.from_id, since: new Date().toISOString() }
    try {
      this.adversaries = await this.api.setAdversaries([...(await this.api.adversaries()), them])
    } catch (e) {
      this.error = `Couldn't treat ${them.name} as adversarial: ${describe(e)}`
    }
  }

  /** Stop treating `a` as adversarial. */
  async stopTreatingAsAdversarial(a: Adversary, via: Via): Promise<void> {
    this.track('adversary_removed', { via })
    try {
      this.adversaries = await this.api.setAdversaries(this.adversaries.filter((x) => !(x.kind === a.kind && x.id === a.id)))
    } catch (e) {
      this.error = `Couldn't change that: ${describe(e)}`
    }
  }

  /** Answer the card's message with a reaction (✅) instead of a reply; the card goes. */
  async react(note: Card, emoji: string, via: Via): Promise<void> {
    if (!note.reply || this.tooSoon(itemKey({ kind: 'note', note }))) return
    this.track('reacted', { ...this.noteDetail(note), via, emoji })
    this.leave(itemKey({ kind: 'note', note }))
    this.dismissing = [...this.dismissing, note.id]
    this.stepOn()
    this.error = null
    try {
      await this.api.react(note.id, emoji)
    } catch (e) {
      this.dismissing = this.dismissing.filter((d) => d !== note.id)
      this.failedOn(note, `Couldn't react to ${note.reply.to}'s message: ${describe(e)}`, () =>
        this.react(note, emoji, 'mouse'),
      )
    }
  }

  /** Put a card away; with `why`, Pico learns from what you said. */
  async dismiss(note: Card, via: Via, why?: string): Promise<void> {
    const said = why?.trim() || undefined
    this.track('dismissed', { ...this.noteDetail(note), via, why: !!said })
    await this.putAway(note, said)
  }

  private async putAway(note: Card, said: string | undefined): Promise<void> {
    if (this.tooSoon(itemKey({ kind: 'note', note }))) return
    this.leave(itemKey({ kind: 'note', note }))
    this.dismissing = [...this.dismissing, note.id]
    this.stepOn()
    this.error = null
    try {
      await this.api.dismissCard(note.id, said)
    } catch (e) {
      this.dismissing = this.dismissing.filter((d) => d !== note.id)
      this.failedUntilBack(`Couldn't dismiss ${note.title}`, e, () => this.putAway(note, said))
    }
  }

  /** Put a card off until `until`: it folds away and comes back then, with a notification. */
  async putOff(note: Card, until: Date, via: Via): Promise<void> {
    this.track('put_off', { ...this.noteDetail(note), via, minutes: Math.round((until.getTime() - Date.now()) / 60000) })
    await this.putOffUntil(note, until)
  }

  /** Put a decision off until `until`: it folds away and comes back then, with a notification. */
  async putOffDecision(card: NeedsYouItem, until: Date, via: Via): Promise<void> {
    if (this.tooSoon(itemKey({ kind: 'decision', decision: card }))) return
    this.leave(itemKey({ kind: 'decision', decision: card }))
    this.track('put_off', { ...this.cardDetail(card), via, minutes: Math.round((until.getTime() - Date.now()) / 60000) })
    this.error = null
    try {
      this.apply({ event: 'brief', data: await this.api.laterDecision(card.decision_id, until.toISOString()) })
    } catch (e) {
      this.failedUntilBack(`Couldn't put off ${card.question}`, e, () => this.putOffDecision(card, until, via))
    }
  }

  private async putOffUntil(note: Card, until: Date): Promise<void> {
    if (this.tooSoon(itemKey({ kind: 'note', note }))) return
    this.leave(itemKey({ kind: 'note', note }))
    this.dismissing = [...this.dismissing, note.id]
    this.stepOn()
    this.error = null
    try {
      this.apply({ event: 'brief', data: await this.api.later(note.id, until.toISOString()) })
    } catch (e) {
      this.failedUntilBack(`Couldn't put off ${note.title}`, e, () => this.putOffUntil(note, until))
    } finally {
      this.dismissing = this.dismissing.filter((d) => d !== note.id)
    }
  }

  /** `what` failed. When it's only that Pico couldn't be reached, it's done again once Pico
   * is back (and the error goes then). */
  private failedUntilBack(what: string, e: unknown, again: () => Promise<void>): void {
    if (!(e instanceof Unreachable)) {
      this.error = `${what}: ${describe(e)}`
      return
    }
    this.error = `${what}: ${describe(e)}. It's done once Pico is back.`
    this.unreachableError = this.error
    this.whenBack.push(again)
  }

  /** Pico answers again: what couldn't reach it is done now, and the error about it goes. */
  private back(): void {
    if (this.unreachableError !== null && this.error === this.unreachableError) this.error = null
    this.unreachableError = null
    const pending = this.whenBack
    this.whenBack = []
    for (const again of pending) void again()
  }

  /** Bring back something you put off, now; or cancel work scheduled for later. */
  async cancelLater(key: string, via: Via): Promise<void> {
    this.track('later_cancelled', { kind: key[0], via })
    try {
      this.apply({ event: 'brief', data: await this.api.cancelLater(key) })
    } catch (e) {
      this.error = `Couldn't change what's for later: ${describe(e)}`
    }
  }

  private cardDetail(card: NeedsYouItem): Detail {
    const seen = this.seenAt.get(card.decision_id)
    return {
      decision: card.decision_id,
      task_id: card.task_id,
      kind: card.kind.type,
      waited_ms: seen === undefined ? undefined : Date.now() - seen,
    }
  }

  /** Follow the daemon until `signal` aborts, reconnecting when the connection drops. */
  async follow(signal: AbortSignal): Promise<void> {
    let attempt = 0
    while (!signal.aborted) {
      try {
        for await (const ev of this.api.events(this.lastMessage, signal, !!this.host.notify)) {
          attempt = 0
          this.setStatus('live')
          this.apply(ev)
          if (this.whenBack.length > 0 || this.unreachableError !== null) this.back()
        }
      } catch (e) {
        if (signal.aborted) return
        if (e instanceof ApiError && e.status === 401) {
          this.setStatus('unauthorized')
          return
        }
      }
      if (signal.aborted) return
      this.setStatus('offline', attempt)
      const delay = this.retryDelays[Math.min(attempt, this.retryDelays.length - 1)] ?? 1000
      attempt += 1
      await sleep(delay, signal)
    }
  }

  private setStatus(status: Status, attempt?: number): void {
    if (this.status === status) return
    this.status = status
    this.track('connection', { status, attempt })
    this.showTray()
  }

  apply(ev: StreamEvent): void {
    if (ev.event === 'brief') {
      if (!this.loaded) {
        // How long the panel took to show what's going on (since the page started).
        this.loaded = true
        this.track('loaded', { ms: Math.round(performance.now()), had_saved: savedBrief() !== null })
        // What the cards show besides the brief: each project's look.
        void this.loadLooks()
      }
      // Who people are, now and then (Slack's directory changes slowly).
      if (Date.now() - this.peopleAt > PEOPLE_EVERY) void this.loadPeople()
      this.brief = ev.data
      this.saveBrief()
      // Something was put away or decided: history has it.
      if (this.view === 'history') void this.loadHistory()
      // Threads too, and ahead of time in the layout that has them, so they're there when you look.
      if (this.view === 'threads' || (this.layout === 'threads' && this.threads === null)) void this.loadThreads()
      this.rememberOpened(ev.data)
      const now = Date.now()
      for (const c of ev.data.needs_you) if (!this.seenAt.has(c.decision_id)) this.seenAt.set(c.decision_id, now)
      const open = new Set(ev.data.needs_you.map((c) => c.decision_id))
      for (const id of this.seenAt.keys()) if (!open.has(id)) this.seenAt.delete(id)
      this.answering = this.answering.filter((id) => open.has(id))
      const shown = new Set(ev.data.cards.map((c) => c.id))
      this.dismissing = this.dismissing.filter((id) => shown.has(id))
      // The card an error was about is gone (handled, or answered in Slack): so is the error.
      if (this.failure && !shown.has(this.failure.card)) {
        if (this.error === this.failure.error) this.error = null
        this.failure = null
      }
      // A card that went away and came back (the same alert, raised again) starts fresh: what
      // you tapped on it before was about what it said then.
      this.acted = this.acted.filter((k) => shown.has(Number(k.split(':')[0])))
      this.stepOn()
      if (this.selected < 0) this.selectedKey = null
      // Only what you do keeps the draft: catching up with the cards here never writes it, or a
      // window not in use (its cards not in yet) would take your reply's card from the one you
      // type in, which follows it.
      if (this.replyingTo !== null) {
        const key = this.replyingTo
        this.replyingTo = null
        this.#replyTarget = this.items.find((i) => itemKey(i) === key) ?? null
      }
      if (this.#replyTarget && !this.items.some((i) => sameItem(i, this.#replyTarget!))) this.#replyTarget = null
      // A reply on its way keeps what you wrote, for Undo.
      forgetRepliesExcept(new Set([...shown, ...(ev.data.sending ?? []).map((c) => c.id)]))
      // A card answering what you just said comes up selected, ready to read.
      const asked = this.requests.at(-1)?.signalId ?? this.exchanges.at(-1)?.said?.signalId ?? null
      const answer = ev.data.cards.find((c) => c.signal_id !== null && c.signal_id === asked && !this.cardsSeen.has(c.id))
      for (const c of ev.data.cards) this.cardsSeen.add(c.id)
      if (answer) this.selectNote(answer.id, 'text')
      this.host.needsYou(this.needing)
      this.showTray()
    } else if (ev.event === 'activity') {
      this.activity = ev.data
    } else if (ev.event === 'notification') {
      this.host.notify?.(ev.data)
    } else {
      this.receive(ev.data)
    }
  }

  private receive(message: LeadMessage): void {
    this.lastMessage = message.id
    if (this.feed.some((f) => f.kind === 'lead' && f.message.id === message.id)) return
    const said = this.feed.find((f) => f.kind === 'said' && f.signalId === message.signal_id)
    if (said?.kind === 'said') said.state = 'replied'
    this.push({ kind: 'lead', id: this.nextId++, message })
  }

  private push(item: FeedItem): FeedItem {
    this.feed.push(item)
    if (this.feed.length > FEED_LIMIT) this.feed.splice(0, this.feed.length - FEED_LIMIT)
    // The stored (reactive) copy: changes to it show up.
    return this.feed[this.feed.length - 1] as FeedItem
  }

  /** Attach `files` to the next message: each uploads to the daemon right away. */
  attach(files: Iterable<File>, via: Via | 'paste' | 'drop'): void {
    let n = 0
    for (const raw of files) {
      const file = named(raw)
      const image = file.type.startsWith('image/') && typeof URL.createObjectURL === 'function'
      this.attachments.push({
        key: this.nextId++,
        name: file.name,
        type: file.type,
        size: file.size,
        preview: image ? URL.createObjectURL(file) : null,
        file,
        state: 'uploading',
        id: null,
        error: null,
      })
      const a = this.attachments[this.attachments.length - 1]!
      n += 1
      if (file.size > MAX_ATTACHMENT) {
        a.state = 'failed'
        a.error = `too big (${size(file.size)}; at most ${size(MAX_ATTACHMENT)})`
        continue
      }
      const key = a.key
      this.uploads.set(
        key,
        this.api.attach(file).then(
          (stored) => {
            const now = this.attachments.find((x) => x.key === key)
            if (!now) return
            now.id = stored.id
            now.state = 'ready'
          },
          (e: unknown) => {
            const now = this.attachments.find((x) => x.key === key)
            if (!now) return
            now.state = 'failed'
            now.error = describe(e)
            this.track('attach_failed', { error: describe(e) })
          },
        ),
      )
    }
    if (n > 0) this.track('attached', { files: n, via })
  }

  /** Attach long pasted `text` as a text file, so the message stays short and the lead reads it there. */
  attachPasted(text: string): void {
    const file = new File([text], `pasted-${stamp()}.txt`, { type: 'text/plain' })
    this.attach([file], 'paste')
    const a = this.attachments[this.attachments.length - 1]
    if (a) a.label = `Pasted text, ${lineCount(text)} ${lineCount(text) === 1 ? 'line' : 'lines'}`
  }

  /** Put `item` in another project. Pico learns where things from its source belong. */
  async moveToProject(item: Item, project: string, via: Via): Promise<void> {
    const to = project.trim()
    if (!to || to === projectOf(item)) return
    this.track('moved_project', { ...(item.kind === 'note' ? this.noteDetail(item.note) : this.cardDetail(item.decision)), via })
    try {
      if (item.kind === 'note') await this.api.moveCard(item.note.id, to)
      else await this.api.moveDecision(item.decision.decision_id, to)
    } catch (e) {
      this.error = `Couldn't move it to ${to}: ${describe(e)}`
    }
  }

  /** Call project `from` `to` from now on, everywhere. */
  async renameProject(from: string, to: string, via: Via): Promise<void> {
    const name = to.trim()
    if (!name || name === from) return
    this.track('renamed_project', { via })
    try {
      await this.api.renameProject(from, name)
    } catch (e) {
      this.error = `Couldn't rename ${from}: ${describe(e)}`
    }
  }

  /** Put `project` in `space` (what it's part of: `Amplified`); empty takes it out. */
  async setSpace(project: string, space: string, via: Via): Promise<void> {
    this.track('set_space', { via })
    try {
      await this.api.setSpace(project, space.trim())
    } catch (e) {
      this.error = `Couldn't put ${project} in ${space.trim() || 'no space'}: ${describe(e)}`
    }
  }

  /** The spaces on what's showing. */
  get spaces(): string[] {
    const names = [...this.brief.needs_you.map((c) => c.space), ...this.brief.cards.map((c) => c.space)].filter(
      (p): p is string => !!p,
    )
    return [...new Set(names)].sort((a, b) => a.localeCompare(b))
  }

  /** The projects on what's showing, for moving things between them. */
  get projects(): string[] {
    const names = [
      ...this.brief.needs_you.map((c) => c.project),
      ...this.brief.cards.map((c) => c.project),
    ].filter((p): p is string => !!p)
    return [...new Set(names)].sort((a, b) => a.localeCompare(b))
  }

  /** Take attachment `key` off the next message. */
  unattach(key: number): void {
    const a = this.attachments.find((x) => x.key === key)
    if (!a) return
    if (a.preview) URL.revokeObjectURL(a.preview)
    this.attachments = this.attachments.filter((x) => x.key !== key)
    this.uploads.delete(key)
  }

  /** The attachments, once uploaded; null (and the error says which) if one couldn't be. */
  private async uploaded(): Promise<Attached[] | null> {
    const keys = this.attachments.map((a) => a.key)
    await Promise.all(keys.map((k) => this.uploads.get(k)))
    const files = this.attachments.filter((a) => keys.includes(a.key))
    const failed = files.filter((a) => a.state === 'failed')
    if (failed.length > 0) {
      this.error = `Couldn't attach ${failed.map((a) => `${a.name} (${a.error})`).join(', ')}. Remove it to send.`
      return null
    }
    return files
  }

  /** Send what's typed (and attached) to the lead: after a few seconds, when what you tell Pico
   * waits (Settings → Undo), so you can take it back (`unsay`). */
  async say(): Promise<void> {
    if (this.waiting) return
    const text = this.draft.trim()
    if (!text && this.attachments.length === 0) return
    this.waiting = true
    const files = await this.uploaded().finally(() => (this.waiting = false))
    if (files === null) return
    this.draft = ''
    this.attachments = []
    const secs = this.hold && this.hold.kinds.includes('prompt') ? this.hold.secs : 0
    if (secs <= 0) {
      await this.send(text, text, null, files)
      return
    }
    // One at a time: what was waiting goes now.
    await this.sayNow()
    const timer = setTimeout(() => void this.sayNow(), secs * 1000)
    this.saying = { text, files, at: Date.now() + secs * 1000, timer }
  }

  /** What you sent from the prompt that hasn't gone yet: when it goes (ms), to take back. */
  saying = $state<{ text: string; files: Attached[]; at: number; timer: ReturnType<typeof setTimeout> } | null>(null)

  /** Send what's waiting at once. */
  private async sayNow(): Promise<void> {
    const s = this.saying
    if (!s) return
    clearTimeout(s.timer)
    this.saying = null
    await this.send(s.text, s.text, null, s.files)
  }

  /** Take back what you sent from the prompt, before it goes: it's back in the prompt (before
   * anything typed since), with its files. */
  unsay(via: Via): boolean {
    const s = this.saying
    if (!s) return false
    clearTimeout(s.timer)
    this.saying = null
    this.draft = this.draft.trim() ? `${s.text} ${this.draft}` : s.text
    this.attachments = [...s.files, ...this.attachments]
    this.track('said_taken_back', { chars: s.text.length, files: s.files.length, via })
    return true
  }

  /** Send `message` to the lead, shown as `text` (about the card titled `context`, if any),
   * with `files`. */
  private async send(
    message: string,
    text: string,
    context: string | null,
    files: Attached[] = [],
    about: Target = {},
  ): Promise<boolean> {
    const said = this.push({
      kind: 'said',
      id: this.nextId++,
      at: Date.now(),
      text,
      context,
      state: 'sending',
      signalId: null,
      ack: null,
      error: null,
      ...(files.length > 0 ? { files: files.map((f) => f.name) } : {}),
    })
    if (said.kind !== 'said') return false
    try {
      const ack = await this.api.say(
        message,
        files.map((f) => f.id!),
      )
      for (const f of files) if (f.preview) URL.revokeObjectURL(f.preview)
      for (const f of files) this.uploads.delete(f.key)
      this.track('said', { signal: ack.signal_id, chars: text.length, reply: context !== null, files: files.length })
      this.attention.wrote({ signal_id: ack.signal_id, ...about })
      keepSent(text)
      said.signalId = ack.signal_id
      said.ack = ack.text
      // The reply may have arrived before the acknowledgement.
      const replied = this.feed.some((f) => f.kind === 'lead' && f.message.signal_id === ack.signal_id)
      said.state = replied ? 'replied' : 'sent'
      return true
    } catch (e) {
      said.state = 'failed'
      said.error = describe(e)
      this.track('say_failed', { error: said.error })
      if (!this.draft) this.draft = text // give it back to retry
      if (this.attachments.length === 0) this.attachments = files
      return false
    }
  }

  /** Act on the selected entry: its option `n` (1-based) as shown, recommended first. */
  choose(n: number, via: Via = 'key'): Promise<void> {
    const item = this.currentItem
    if (item?.kind === 'note') {
      const index = shownSteps(item.note)[n - 1]
      return index === undefined ? Promise.resolve() : this.act(item.note, index, via)
    }
    const card = this.current
    const option = card ? orderedOptions(card)[n - 1] : undefined
    if (!card || option === undefined) return Promise.resolve()
    return this.answer(card, option, via, n)
  }

  /** "Reply…" on a card: what you type next goes to it. */
  startReply(item: Item): void {
    this.replyTarget = item
    this.track('reply_started', item.kind === 'note' ? this.noteDetail(item.note) : this.cardDetail(item.decision))
  }

  /** A free-form answer to `item` (the selected card if not given). A worker's or the lead's
   * question takes it as the answer, a permission request as "no, and do this instead"; for
   * anything else it goes to the lead with the card as context. */
  async reply(item: Item | null = this.replyTarget ?? this.currentItem): Promise<void> {
    const text = this.draft.trim()
    if (!item || !text) return
    this.draft = ''
    this.replyTarget = null
    if (item.kind === 'decision' && item.decision.kind.type !== 'silent_worker') {
      // A question about it isn't the answer: it goes to the decision's chat, and the card stays.
      if (isQuestion(text)) {
        if (await this.ask(item.decision, text, 'text')) this.openChat(item.decision, 'text')
        else this.draft = text
        return
      }
      await this.answer(item.decision, text, 'text')
      return
    }
    const [ref, title] =
      item.kind === 'note' ? [`c${item.note.id}`, item.note.title] : [`d${item.decision.decision_id}`, item.decision.question]
    const files = await this.uploaded()
    if (files === null) {
      this.draft = text
      return
    }
    this.attachments = []
    const about: Target =
      item.kind === 'note' ? { card_id: item.note.id } : { decision_id: item.decision.decision_id, task_id: item.decision.task_id ?? undefined }
    const sent = await this.send(`Re ${ref} "${title}": ${text}`, text, title, files, about)
    // Replying is acting on it: the card goes, unless the lead keeps it up.
    if (sent && item.kind === 'note' && !item.note.keep) await this.dismiss(item.note, 'text')
  }

  /** Ask about decision `card` before deciding. The answer comes with the card, in the brief;
   * false if the question couldn't be sent (and the error says why). */
  async ask(card: NeedsYouItem, question: string, via: Via): Promise<boolean> {
    const text = question.trim()
    if (!text) return false
    this.track('asked', { ...this.cardDetail(card), via, asked: card.asked.length + 1 })
    this.attention.wrote(this.about(card))
    this.error = null
    try {
      await this.api.ask(card.decision_id, text)
      return true
    } catch (e) {
      this.error = `Couldn't ask about ${splitQuestion(card.question).title}: ${describe(e)}`
      this.track('ask_failed', { ...this.cardDetail(card), error: describe(e) })
      return false
    }
  }

  /** Artifact `index` of card `cardId`, as text. */
  artifact(cardId: CardId, index: number) {
    return this.api.artifact(cardId, index)
  }

  /** Open decision `card`'s chat, over the panel. */
  openChat(card: NeedsYouItem, via: Via): void {
    this.read({ kind: 'chat', decisionId: card.decision_id }, via)
  }

  async answer(card: NeedsYouItem, answer: string, via: Via, option?: number): Promise<void> {
    const id = card.decision_id
    if (this.tooSoon(itemKey({ kind: 'decision', decision: card }))) return
    this.track('answered', { ...this.cardDetail(card), via, option })
    if (via === 'text') this.attention.wrote(this.about(card))
    this.remember(itemKey({ kind: 'decision', decision: card }))
    this.leave(itemKey({ kind: 'decision', decision: card }))
    this.answering = [...this.answering, id]
    this.stepOn()
    this.error = null
    try {
      const r = await this.api.answer(id, { answer })
      // Held, to take back: on its way, at the top, until the daemon's next brief says the same.
      if (r.held_until && !this.held.some((d) => d.decision_id === id)) {
        this.brief = { ...this.brief, held: [...this.held, { ...card, held: { answer: r.answer, at: r.held_until } }] }
      }
    } catch (e) {
      // Already answered elsewhere (the CLI, the phone): it's gone either way.
      if (e instanceof ApiError && e.status === 409) return
      this.answering = this.answering.filter((a) => a !== id)
      this.error = `Couldn't answer ${card.question}: ${describe(e)}`
      this.track('answer_failed', { ...this.cardDetail(card), error: describe(e) })
    }
  }

  /** ↑/↓: the cards sit under the prompt, so ↓ from the prompt opens the first (most urgent) card
   * and ↑ past it goes back to the prompt (nothing open). */
  select(delta: number): void {
    const n = this.items.length
    if (n === 0) return
    if (this.selected < 0) {
      if (delta < 0) return
      this.open(itemKey(this.items[0]!))
    } else {
      const next = this.selected + delta
      if (next < 0) this.selectedKey = null
      else this.open(itemKey(this.items[Math.min(n - 1, next)]!))
    }
    this.trackSelected('key')
  }

  /** What the inbox needs to know of a card: what it is, who it's from, where, how urgent. */
  facts(item: Item): Facts {
    const common = { priority: priorityOf(item), project: projectOf(item), unread: this.isNew(item) }
    if (item.kind === 'decision') {
      const d = item.decision
      const from = d.source?.from ?? null
      const text = [d.question, d.context, d.task_title].filter(Boolean).join('\n')
      return { ...common, kind: 'decision', from, people: involved([from, ...(d.source?.people ?? [])].map((p) => this.canon(p)), text, this.aliases), created: d.created_at }
    }
    const n = item.note
    const reply = n.reply && n.reply.to !== n.reply.place ? n.reply.to : null
    const kind: Kind = n.danger ? 'quarantine' : n.reply ? 'reply' : n.tone === 'done' ? 'finished' : 'note'
    const from = n.source?.from ?? reply
    const text = [n.title, n.body, n.reply?.said].filter(Boolean).join('\n')
    return { ...common, kind, from, people: involved([from, reply, ...(n.source?.people ?? [])].map((p) => this.canon(p)), text, this.aliases), created: n.created_at }
  }

  /** A DM with someone in Slack (by their user id), in the workspace the cards come from. */
  slackPersonUrl(id: string | null | undefined): string | null {
    if (!id) return null
    const url = [...this.cards.map((d) => d.source?.url), ...this.notes.map((n) => n.source?.url)].find((u) => u?.includes('.slack.com'))
    if (!url) return null
    try {
      return `https://${new URL(url).hostname}/team/${id}`
    } catch {
      return null
    }
  }

  /** A name as the directory has it ("Ken" → "Ken Lee"), else as it is. */
  canon(name: string | null | undefined): string | null {
    return name ? (this.personOf(name)?.name ?? name) : null
  }

  /** Find in the inbox: the field shows (on the inbox), with the cursor in it. */
  find(via: Via): void {
    if (this.view !== 'cards') this.showView('cards', via)
    if (!this.finding) this.track('find', { via })
    this.finding = true
    this.findFocus += 1
  }

  /** Stop finding: the field goes, and every card is back. */
  stopFinding(via: Via): void {
    if (!this.finding) return
    this.finding = false
    this.query = ''
    this.track('find_closed', { via })
  }

  /** Change how the inbox shows its cards. */
  setDisplay(change: Partial<Display>, via: Via): void {
    this.display = { ...this.display, ...change }
    saveInbox(this.filters, this.display)
    this.track('inbox_display', { ...change, via } as Record<string, string | number | boolean | null>)
  }

  /** Show only cards with `value` in `field` (one of several picked), or stop. */
  toggleFilter(field: FilterField, value: string | number, via: Via): void {
    const now = this.filters[field] as (string | number)[]
    const next = now.includes(value) ? now.filter((v) => v !== value) : [...now, value]
    this.filters = { ...this.filters, [field]: next }
    saveInbox(this.filters, this.display)
    this.track('inbox_filter', { field, via })
  }

  /** Drop the filters in `field`, or all of them. */
  clearFilters(via: Via, field?: FilterField): void {
    this.filters = field ? { ...this.filters, [field]: [] } : { ...NO_FILTERS }
    saveInbox(this.filters, this.display)
    this.track('inbox_filter_cleared', { field: field ?? 'all', via })
  }

  /** How many priority levels show, and their icons. A different count drops a priority filter. */
  setPriorities(p: Priorities, via: Via): void {
    if (p.count !== this.priorities.count && this.filters.priority.length) this.clearFilters(via, 'priority')
    this.priorities = p
    savePriorities(p)
    this.track('priorities', { count: p.count, via })
  }

  /** Ask the desktop app whether Pico is the panel or the island. */
  async loadLook(): Promise<void> {
    this.look = (await this.host.look?.()) ?? null
    this.icon = (await this.host.icon?.()) ?? null
  }

  /** The panel or the island, from now on. */
  setLook(look: Look, via: Via): void {
    this.look = look
    this.host.setLook?.(look)
    this.track('look', { look, via })
  }

  /** Show Pico's icon in the Dock (and the app switcher), the menu bar, or both. */
  setIcon(icon: AppIcon, via: Via): void {
    this.icon = icon
    this.host.setIcon?.(icon)
    this.track('icon', { icon, via })
  }

  /** Whether Pico has an icon in the menu bar: never with the island, which is its place there. */
  get inMenuBar(): boolean {
    return this.look !== 'island' && this.icon !== 'dock'
  }

  private slackTeam: Promise<string | null> | null = null

  /** Open a link: a Slack one in the Slack app when it's there (a browser opens Slack's web app
   * in a new tab), anything else, and Slack without the app, in the browser. */
  async openLink(url: string): Promise<void> {
    if (this.host.openApp && /^https:\/\/[\w-]+\.slack\.com\/(archives|team)\//.test(url)) {
      this.slackTeam ??= this.api.slack().then(
        (s) => s.team_id ?? null,
        () => null,
      )
      const team = await this.slackTeam
      const app = team ? slackAppLink(url, team) : null
      if (app && (await this.host.openApp(app))) return
    }
    this.host.openUrl(url)
  }

  private previews = new Map<string, Promise<LinkPreview | null>>()

  /** What a link is, to show it as a mention: asked once per link (and kept). */
  preview(url: string): Promise<LinkPreview | null> {
    let p = this.previews.get(url)
    if (!p) {
      p = this.api.preview(url).catch(() => null)
      this.previews.set(url, p)
    }
    return p
  }

  /** Capture part of the screen (or record it) and attach it to the prompt. */
  async capture(video: boolean, via: Via): Promise<void> {
    if (!this.host.capture) return
    this.track('capture', { video, via })
    const file = await this.host.capture(video)
    if (file) this.attach([file], 'mouse')
  }

  /** Quit the desktop app. */
  quit(via: Via): void {
    this.track('quit', { via })
    this.host.quit?.()
  }

  /** Switch to the next theme: dark → light → system → dark. Remembered on this machine. */
  cycleTheme(via: Via): void {
    this.setTheme(THEMES[(THEMES.indexOf(this.theme) + 1) % THEMES.length]!, via)
  }

  /** The accent chosen, kept on this machine; null: the build's own (`ownAccent`). */
  private chosenAccent = $state<Accent | null>(savedAccentChoice())

  /** The accent colour: the one chosen, or the build's own. */
  get accent(): Accent {
    return this.chosenAccent ?? ownAccent(this.release)
  }

  /** Whether this is a release (installed from GitHub): a developer build's own icon is the blueprint. */
  release = $state(true)
  /** The app icon chosen, or null: the build's own. */
  private chosenIcon = $state<IconChoice | null>(savedAppIcon())

  /** The app icon (the Dock's, while the desktop app runs): the one chosen, or the build's own. */
  get appIcon(): IconChoice {
    return this.chosenIcon ?? ownIcon(this.release)
  }

  setAppIcon(choice: IconChoice, via: Via): void {
    this.chosenIcon = choice
    this.host.setDockIcon?.(dockIcon(choice, this.accent))
    this.track('app_icon', { style: choice.style, colour: choice.colour, via })
    try {
      localStorage.setItem(ICON_KEY, JSON.stringify(choice))
    } catch {
      // Not remembered; it still applies now.
    }
  }

  /** Pico in the menu bar, showing what's going on (Settings); off, the plain ring. */
  trayPico = $state(savedPref(TRAY_PICO_KEY, ['pico', 'ring'], 'pico') === 'pico')
  private trayShown: Pose | null | undefined = undefined
  private trayTimer: ReturnType<typeof setTimeout> | null = null

  setTrayPico(on: boolean, via: Via): void {
    this.trayPico = on
    keepPref(TRAY_PICO_KEY, on ? 'pico' : 'ring')
    this.track('tray_pico', { on, via })
    this.showTray()
  }

  /** Pico's pose, as the brief and the connection call for (`trayPose`): in the menu bar, and in
   * the island. */
  pose = $state<Pose>('idle')

  /** Pico's pose in the menu bar and the island, as the brief and the connection call for. */
  showTray(): void {
    const { pose, until } = trayPose({ status: this.status, needsYou: this.unseen, ...this.brief })
    this.pose = pose
    if (this.trayTimer) clearTimeout(this.trayTimer)
    this.trayTimer = until === null ? null : setTimeout(() => this.showTray(), Math.max(1000, until - Date.now()))
    if (!this.host.trayPose) return
    const shown = this.trayPico ? pose : null
    if (shown === this.trayShown) return
    this.trayShown = shown
    this.host.trayPose(shown)
  }

  /** Pick `accent`. The build's own isn't kept as a choice: it stays the build's own. */
  setAccent(accent: Accent, via: Via): void {
    const own = accent === ownAccent(this.release)
    this.chosenAccent = own ? null : accent
    applyAccent(accent)
    if (this.appIcon.colour === 'accent') this.host.setDockIcon?.(dockIcon(this.appIcon, accent))
    this.track('accent', { accent, via })
    try {
      if (own) localStorage.removeItem(ACCENT_KEY)
      else localStorage.setItem(ACCENT_KEY, accent)
    } catch {
      // Not remembered; it still applies now.
    }
  }

  /** The accent was picked in the other window (the panel and the island are two): follow it. */
  followAccent(): void {
    this.chosenAccent = savedAccentChoice()
  }

  setTheme(theme: Theme, via: Via): void {
    this.theme = theme
    applyTheme(theme)
    this.host.setTheme?.(theme)
    this.track('theme', { theme, via })
    try {
      localStorage.setItem(THEME_KEY, theme)
    } catch {
      // Not remembered; it still applies now.
    }
  }

  /** What a decision's time goes to. */
  private about(card: NeedsYouItem): Target {
    return { decision_id: card.decision_id, task_id: card.task_id ?? undefined }
  }

  /** The card open now, as your reading time goes to it. */
  get lookingAt(): Target | null {
    const item = this.currentItem
    if (item?.kind === 'decision') return this.about(item.decision)
    if (item?.kind === 'note') return { card_id: item.note.id }
    return null
  }

  /** Back to the prompt: no card open. */
  deselect(): void {
    this.selectedKey = null
  }

  /** The open card you just acted on, and where it was in the list: when it goes, the card that
   * takes its place opens, so a row of cards is handled one after another. */
  #leaving: { key: string; at: number } | null = null
  /** The card that opened in place of one you acted on, and when. */
  #stepped: { key: string; at: number } | null = null

  /** You're acting on `key` (call it before the card goes): if it's the open card, the next one
   * opens once it has gone (`stepOn`). */
  private leave(key: string): void {
    if (this.selectedKey === key && this.selected >= 0) this.#leaving = { key, at: this.selected }
  }

  /** The card you acted on has gone: open the one now in its place (the one before it when it
   * was last). */
  private stepOn(): void {
    const l = this.#leaving
    if (!l) return
    // Off unless you turn it on (the display options): what you acted on just goes.
    if (!this.display.openNext) {
      this.#leaving = null
      return
    }
    if (this.selectedKey !== l.key) {
      this.#leaving = null
      return
    }
    if (this.selected >= 0) return // still up: kept by the lead, or not gone yet
    this.#leaving = null
    const next = this.items[Math.min(l.at, this.items.length - 1)]
    // None left: the key stays, so a card that comes back (its action failed) comes back open.
    if (!next) return
    this.open(itemKey(next))
    this.#stepped = { key: itemKey(next), at: Date.now() }
  }

  /** A click or key this soon after a card opened in place of another was meant for that one
   * (a double click, a repeated key): it doesn't act on the new card. */
  private tooSoon(key: string): boolean {
    return this.#stepped?.key === key && Date.now() - this.#stepped.at < this.stepGuard
  }

  selectCard(id: DecisionId, via: Via = 'mouse'): void {
    this.selectIndex(this.items.findIndex((i) => i.kind === 'decision' && i.decision.decision_id === id), via)
  }

  selectNote(id: CardId, via: Via = 'mouse'): void {
    this.selectIndex(this.items.findIndex((i) => i.kind === 'note' && i.note.id === id), via)
  }

  /** Open the first card shown (from the find field, ↓). */
  selectFirst(via: Via): void {
    if (this.items.length > 0) this.selectIndex(0, via)
  }

  private selectIndex(i: number, via: Via): void {
    if (i < 0 || i === this.selected) return
    this.open(itemKey(this.items[i]!))
    this.trackSelected(via)
  }

  /** Clicking a card: opens it, or closes it when it's the open one. */
  toggle(item: Item, via: Via = 'mouse'): void {
    // A card that just opened by itself, in place of one you acted on, stays open: the click you
    // were already making to open it doesn't close it.
    const key = itemKey(item)
    if (this.#stepped?.key === key && this.selectedKey === key && Date.now() - this.#stepped.at < STEP_KEEP_MS) {
      this.#stepped = null
      return
    }
    if (this.selectedKey === itemKey(item)) {
      this.deselect()
      this.track('closed_card', { via })
    } else this.selectIndex(this.items.findIndex((i) => sameItem(i, item)), via)
  }

  /** A card you haven't opened yet, here or on another device. */
  isNew(item: Item): boolean {
    const key = itemKey(item)
    return !this.opened.includes(key) && !(this.brief.opened ?? []).includes(key)
  }

  /** Open the card `key`: it's no longer new. */
  private open(key: string): void {
    this.fresh = this.opened.includes(key) || (this.brief.opened ?? []).includes(key) ? null : key
    this.selectedKey = key
    if (this.opened.includes(key)) return
    this.opened = [...this.opened, key]
    this.saveOpened()
    // Not new on your other devices either. Nothing said if it doesn't go: it's still opened here.
    if (!(this.brief.opened ?? []).includes(key)) this.api.markOpened(key).catch(() => {})
  }

  /** Forget cards that are gone; the first time, count the cards already up as opened. */
  private rememberOpened(brief: Brief): void {
    const keys = new Set([
      ...brief.needs_you.map((decision) => itemKey({ kind: 'decision', decision })),
      ...brief.cards.map((note) => itemKey({ kind: 'note', note })),
    ])
    const kept = this.firstRun ? [...keys] : this.opened.filter((k) => keys.has(k))
    this.firstRun = false
    if (kept.length === this.opened.length && kept.every((k, i) => this.opened[i] === k)) return
    this.opened = kept
    this.saveOpened()
  }

  private loaded = false
  private briefTimer: ReturnType<typeof setTimeout> | null = null

  /** Keep the latest brief on this machine (at most a few times a second). */
  private saveBrief(): void {
    this.briefTimer ??= setTimeout(() => {
      this.briefTimer = null
      try {
        localStorage.setItem(BRIEF_KEY, JSON.stringify(this.brief))
      } catch {
        // Not kept: the next start waits for the daemon.
      }
    }, 300)
  }

  private saveOpened(): void {
    try {
      localStorage.setItem(OPENED_KEY, JSON.stringify(this.opened))
    } catch {
      // Not remembered: cards may show as new again next time.
    }
  }

  private trackSelected(via: Via): void {
    const item = this.currentItem
    if (item?.kind === 'decision') this.track('selected', { ...this.cardDetail(item.decision), via })
    else if (item?.kind === 'note') this.track('selected', { ...this.noteDetail(item.note), via })
  }

  /** Ask before stopping everything. */
  askToStop(via: Via): void {
    if (this.brief.in_progress.length === 0) return // nothing to stop
    this.confirmingStop = true
    this.track('stop_dialog', { action: 'opened', via })
  }

  /** Open something in the reader. */
  read(reading: Reading, via: Via): void {
    this.reading = reading
    this.track('read', { kind: reading.kind, via })
  }

  closeReader(): void {
    this.reading = null
  }

  /** The stop dialog closed without stopping. */
  cancelStop(): void {
    if (!this.confirmingStop) return
    this.confirmingStop = false
    this.track('stop_dialog', { action: 'cancelled' })
  }

  async stopAll(): Promise<void> {
    this.confirmingStop = false
    this.track('stop_dialog', { action: 'confirmed', running: this.brief.in_progress.length })
    try {
      await this.api.stop()
    } catch (e) {
      this.error = `Couldn't stop the workers: ${describe(e)}`
    }
  }

  /**
   * The panel's keys. Returns whether the key was handled (the caller then prevents the
   * default). ⌘ on macOS and Ctrl elsewhere both count as the modifier.
   */
  key(e: Pick<KeyboardEvent, 'key' | 'metaKey' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'isComposing'>): boolean {
    if (e.isComposing || this.confirmingStop || this.reading) return false
    const mod = e.metaKey || e.ctrlKey
    if (e.key === 'Tab' && !mod && !e.altKey) {
      this.cycleView(e.shiftKey ? -1 : 1)
      return true
    }
    const onCards = this.view === 'cards'
    if (mod && /^[1-9]$/.test(e.key) && onCards) {
      void this.choose(Number(e.key))
      return true
    }
    if (mod && e.key === 'Backspace' && onCards && !this.draft) {
      const item = this.currentItem
      if (item?.kind === 'note') void this.dismiss(item.note, 'key')
      return item?.kind === 'note'
    }
    if (mod && e.key.toLowerCase() === 'f' && !e.shiftKey && !e.altKey) {
      this.find('key')
      return true
    }
    if (mod && e.key.toLowerCase() === 'g' && onCards) {
      const i = GROUP_BYS.findIndex((g) => g.value === this.display.groupBy)
      this.setDisplay({ groupBy: GROUP_BYS[(i + 1) % GROUP_BYS.length]!.value }, 'key')
      return true
    }
    if (mod && e.key === '.') {
      this.askToStop('key')
      return true
    }
    // ⌘Z, with nothing typed to undo: what you just sent from the prompt comes back, the reply
    // you just sent doesn't go, the answer you just gave doesn't count.
    if (mod && e.key.toLowerCase() === 'z' && !e.shiftKey && !this.draft && (this.saying || this.going.length > 0)) {
      return this.undoLastSend('key')
    }
    if (e.key === 'Enter' && !e.shiftKey && !e.altKey) {
      // ↵ with nothing typed, on an open decision with a suggestion: take the suggestion.
      const card = this.current
      if (!mod && !this.replyTarget && onCards && !this.draft.trim() && this.attachments.length === 0 && card?.recommendation && card.options.includes(card.recommendation)) {
        void this.choose(1)
        return true
      }
      // ⌘↵ with nothing typed, on an open card with a drafted reply: send it (as edited), as the
      // Send option's hint says, without going into the reply first.
      const open = this.currentItem
      if (mod && onCards && !this.draft.trim() && open?.kind === 'note' && open.note.reply && !open.note.reply.sent_at) {
        const text = keptReply(open.note.id) ?? open.note.reply.draft
        if (text.trim()) void this.sendReply(open.note, text, 'key')
        return true
      }
      // ⌘↵ replies to the open card; ↵ replies to the card you chose "Reply…" on, else asks.
      if (mod || this.replyTarget) void this.reply(mod ? (this.currentItem ?? this.replyTarget) : this.replyTarget)
      else void this.say()
      return true
    }
    if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && !mod && !e.altKey) {
      if (!onCards || this.items.length === 0) return false
      this.select(e.key === 'ArrowDown' ? 1 : -1)
      return true
    }
    if (e.key === 'Escape') {
      if (this.error) this.error = null
      else if (this.replyTarget) this.replyTarget = null
      else if (this.draft) this.draft = ''
      else if (this.attachments.length > 0) for (const a of [...this.attachments]) this.unattach(a.key)
      else if (this.selected >= 0) this.deselect()
      else if (this.view !== 'cards') this.showView('cards', 'key')
      else if (this.requests.some((r) => ['reply', 'failed', 'done'].includes(this.stateOf(r).phase))) {
        for (const r of this.requests) if (this.stateOf(r).phase !== 'working') this.settle(r.id)
      } else {
        this.track('hidden', { via: 'esc' })
        void this.report()
        this.host.hide()
      }
      return true
    }
    return false
  }
}

/** Whether `url` is the page of `ref` (its PR or issue, or a page under it like `/files`). */
function opens(ref: Card['refs'][number], url: string): boolean {
  const norm = (u: string) => u.trim().toLowerCase().replace(/^https?:\/\//, '').replace(/[?#].*$/, '').replace(/\/+$/, '')
  if (!ref.url) return false
  const [page, target] = [norm(url), norm(ref.url)]
  return page === target || page.startsWith(`${target}/`)
}

/** A card's links, minus the ones its PR and issue chips already open. */
export function shownLinks(note: Card): string[] {
  // The message a card is about opens from its own mark: no link just for that.
  const message = note.reply?.url ?? note.source?.url ?? null
  return note.links.filter(
    (url) => !(note.refs ?? []).some((r) => opens(r, url)) && !(message !== null && samePage(url, message)),
  )
}

/** The indexes of a card's next steps worth showing: a step that only opens a PR or issue whose
 * chip is right there is left out. ⌘1–9 count these. */
export function shownSteps(note: Card): number[] {
  // The message a card answers opens from its own mark: no step just for that.
  const message = note.reply?.url ?? note.source?.url ?? null
  return note.actions
    .map((step, i) => ({ step, i }))
    .filter(({ step }) => !(step.url && !step.instructions && (note.refs ?? []).some((r) => opens(r, step.url!))))
    .filter(({ step }) => !(step.url && !step.instructions && message !== null && samePage(step.url, message)))
    .map(({ i }) => i)
}

/** The same page, whatever its query says (a Slack message, with or without its thread). */
function samePage(a: string, b: string): boolean {
  try {
    const [x, y] = [new URL(a), new URL(b)]
    return x.origin === y.origin && x.pathname === y.pathname
  } catch {
    return a === b
  }
}

/** Something to read in full, in the reader: a next step's whole proposal (with a button to
 * start it), a long text, a card's facts, or its checks. */
export type Reading =
  | { kind: 'step'; cardId: CardId; index: number }
  /** A decision's chat: ask about it, read the answers, decide. */
  | { kind: 'chat'; decisionId: DecisionId }
  /** One option of a decision: what it does, its pros and cons; pick it from there. */
  | { kind: 'choice'; decisionId: DecisionId; option: string }
  /** What a card's work made for you to read (its write-up, a file). */
  | { kind: 'artifact'; cardId: CardId; index: number; title: string }
  /** A task, while it works or after: where it is, what it's doing, its steps so far, its thread. */
  | { kind: 'task'; taskId: number; title: string }
  /** Something you handled, from history: the card or decision as it went, and what the work did. */
  | { kind: 'history'; key: string; title: string }
  /** A thread: everything about one thing, in the order it happened (`key`: any of its items). */
  | { kind: 'thread'; key: string; title: string }
  | { kind: 'text'; title: string; text: string }
  /** A file attached to the next message, before it's sent (Space or right click → Preview). */
  | { kind: 'file'; key: number; title: string }
  /** Someone you work with: who they are in Slack and GitHub, and what Pico learned about them. */
  | { kind: 'person'; id: number; title: string }
  | { kind: 'facts'; title: string; facts: Fact[] }
  | { kind: 'checks'; title: string; checks: Check[] }

/** Words a question starts with, when it doesn't end in "?". (Not "do", "is" and the like:
 * "do the second one" is an answer.) */
const ASKING = /^(what|why|how|who|whose|when|where|which|explain|tell me)\b/i

/** Whether `text`, typed as a reply to a decision, asks about it rather than answering it. */
export function isQuestion(text: string): boolean {
  const t = text.trim()
  return t.endsWith('?') || ASKING.test(t)
}

/** "2:10 AM" today, "Dec 7, 5:00 PM" another day. */
function clock(iso: string): string {
  const at = new Date(iso)
  const time = at.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })
  return at.toDateString() === new Date().toDateString()
    ? time
    : `${at.toLocaleDateString([], { month: 'short', day: 'numeric' })}, ${time}`
}

export function priorityOf(item: Item): Priority {
  return item.kind === 'note' ? item.note.priority : item.decision.priority
}

/** The project (or source) an entry is about, if it says. */
export function projectOf(item: Item): string | null {
  return (item.kind === 'note' ? item.note.project : item.decision.project) ?? null
}

/** What an item's project is part of (`Amplified`), or the Slack workspace's when it has none. */
export function spaceOf(item: Item): string | null {
  return (item.kind === 'note' ? item.note.space : item.decision.space) ?? null
}

/** The brief this machine last saw, or null. */
function savedBrief(): Brief | null {
  try {
    const raw = localStorage.getItem(BRIEF_KEY)
    const b = raw === null ? null : (JSON.parse(raw) as Partial<Brief>)
    return b && Array.isArray(b.needs_you) && Array.isArray(b.cards) ? { ...EMPTY_BRIEF, ...b } : null
  } catch {
    return null
  }
}

/** The cards opened on this machine (their item keys), or null the first time. */
function savedOpened(): string[] | null {
  try {
    const raw = localStorage.getItem(OPENED_KEY)
    const list: unknown = raw === null ? null : JSON.parse(raw)
    return Array.isArray(list) ? list.filter((k): k is string => typeof k === 'string') : null
  } catch {
    return null
  }
}

/** A decision's options as shown: the recommended one first. */
export function orderedOptions(card: NeedsYouItem): string[] {
  const rec = card.recommendation
  return rec && card.options.includes(rec) ? [rec, ...card.options.filter((o) => o !== rec)] : card.options
}

/** Whether `item` has every word of `query` in what it says: its title, its text, where it is,
 * who it's from, the PRs and issues it's about. Any case; an empty query matches everything. */
/** How often who people are is asked again. */
const PEOPLE_EVERY = 10 * 60_000

export function matches(item: Item, query: string): boolean {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean)
  if (words.length === 0) return true
  const text =
    item.kind === 'decision'
      ? [
          item.decision.question,
          item.decision.context,
          item.decision.task_title,
          item.decision.project,
          item.decision.source?.from,
          item.decision.source?.place,
          ...item.decision.options,
          ...(item.decision.refs ?? []).map((r) => r.id),
        ]
      : [
          item.note.title,
          item.note.body,
          item.note.project,
          item.note.source?.from,
          item.note.source?.place,
          item.note.reply?.to,
          item.note.reply?.place,
          item.note.reply?.said,
          ...(item.note.refs ?? []).map((r) => r.id),
        ]
  const hay = text.filter(Boolean).join('\n').toLowerCase()
  return words.every((w) => hay.includes(w))
}

/** An entry's identity across briefs: `d3` for decision 3, `c7` for card 7. */
/** Something you sent or decided that's held before it counts, to take back. */
export type Going = { kind: 'reply'; card: Card; at: number } | { kind: 'answer'; card: NeedsYouItem; at: number }

/** Its key, as the card's (`c5`, `d12`). */
export function goingKey(g: Going): string {
  return g.kind === 'reply' ? `c${g.card.id}` : `d${g.card.decision_id}`
}

/** Where a line goes when its card was last, or where it was isn't shown (`Pico.goingAt`). */
export const END = '$end'
export const TOP = '$top'

export function itemKey(item: Item): string {
  return item.kind === 'note' ? `c${item.note.id}` : `d${item.decision.decision_id}`
}

function sameItem(a: Item, b: Item): boolean {
  return itemKey(a) === itemKey(b)
}

function sleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const t = setTimeout(done, ms)
    signal.addEventListener('abort', done, { once: true })
    function done() {
      clearTimeout(t)
      signal.removeEventListener('abort', done)
      resolve()
    }
  })
}

/** A pasted image arrives as `image.png`: name it for when it was pasted. */
/** Now, for a file's name: 20261208-101500. */
const stamp = () => new Date().toISOString().slice(0, 19).replace(/[-:]/g, '').replace('T', '-')

function named(file: File): File {
  if (file.name && !/^image\.\w+$/.test(file.name)) return file
  const ext = file.type.split('/')[1]?.replace('jpeg', 'jpg') ?? 'png'
  return new File([file], `pasted-${stamp()}.${ext}`, { type: file.type, lastModified: file.lastModified })
}

/** A file size, as people say it. */
export function size(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  return `${(bytes / 1024 / 1024).toFixed(1).replace(/\.0$/, '')} MB`
}
