// What the hub and its clients say to each other: the same shapes as crates/protocol (what's about
// the agents, in agents.ts).

import { AGENT_SETTINGS, type Agent, type AgentSettings, type Waits } from './agents'

/** Free text that can be long: whole, or (past 4 KB) kept by the hub as a file, the view carrying
 * its first 1,000 characters, the file's `hash` (its whole from `fullText`) and its length in
 * bytes. */
export type Text = string | { preview: string; hash: string; bytes: number }

/** What the view shows of `text`: all of it, or the start of a kept one. */
export const preview = (text: Text): string => (typeof text === 'string' ? text : text.preview)

/** A file attached to what you say: uploaded first (`HubClient.upload`), kept by the hub as the
 * file named by its SHA-256 `hash`, its whole from `HubClient.file`. `type` is its media type
 * (`image/png`; `application/octet-stream` when not known). */
export interface Attachment {
  hash: string
  name: string
  bytes: number
  type: string
}

/** What you told Pico, as the hub keeps it. */
export interface Request {
  key: string
  seq: number
  /** Blank when you said only files. */
  text: Text
  /** When it was said, in ms since the epoch. */
  at: number
  /** The files you attached (none: absent). */
  files?: Attachment[]
  /** The people and things you mentioned, by entity key (none: absent). */
  about?: string[]
  /** What Pico made of it (absent: it was only kept). */
  handling?: Handling
  /** Why Pico hasn't got to it, if it could but for that. */
  waits?: Waits
}

/** What Pico made of something you said: not got to yet; dealt with (its words back, if any); or
 * why it couldn't be, to try again. */
export type Handling = { type: 'waiting' } | { type: 'handled'; reply?: Text } | { type: 'failed'; why: Problem }

/** Where work is: its next run is to start; one is on it (it may have a card up, asking to do
 * something); it asked you something, or can't go on (a card says what, or why); or it's over. */
export type TaskState = 'queued' | 'working' | 'asking' | 'blocked' | 'done' | 'failed' | 'stopped'

/** Something handed off, to get done. */
export interface Task {
  key: string
  seq: number
  title: string
  /** When it was handed off, in ms since the epoch. */
  at: number
  /** What you said that started it, by key. */
  request?: string
  /** The project it's in, by name. */
  project?: string
  state: TaskState
  /** Since when it's been so, in ms since the epoch. */
  since: number
  /** Why it hasn't started, if it could but for that. */
  waits?: Waits
}

/** Nothing more happens to it unless you take it up again. */
export const isOver = (task: Task): boolean => task.state === 'done' || task.state === 'stopped'

/** A note is something to know (Done puts it away); a choice waits on your answer. */
export type CardKind = 'note' | 'choice'

/** How soon a card needs you: p0 is urgent, p3 can wait. */
export type Priority = 'p0' | 'p1' | 'p2' | 'p3'

export interface Fact {
  label: string
  value: string
  tone?: 'plain' | 'ok' | 'bad'
}

/** A piece of what a card says, in order. */
export type Block = { type: 'text'; text: Text } | { type: 'facts'; facts: Fact[] }

export interface CardOption {
  id: string
  label: string
  /** What taking it does, and what speaks for and against it, a line each. */
  detail?: string
}

/** What you did with a card. */
export type Answer = { type: 'chose'; option: string } | { type: 'done' } | { type: 'threat' }

/** Up in the inbox (new until it's opened, on any device); answered and held until `until` (ms
 * since the epoch), when it closes unless it's taken back; or snoozed (later), out of sight until
 * `until`, when it's up again and new (with no `until`, until it's brought back). */
export type CardState =
  | { state: 'up'; new: boolean }
  | { state: 'held'; answer: Answer; until: number }
  | { state: 'later'; until?: number }

/** What kind of thing an entity is: the start of its key (`person:U0123`). */
export type EntityKind = 'person' | 'project' | 'context' | 'ref' | 'extension'

export type RefState = 'open' | 'draft' | 'merged' | 'closed'
export type Checks = 'pending' | 'passing' | 'failing'

/** Something cards are about, as last said of it: a person, a project (a subproject is `part_of`
 * one), a context (work, personal), a PR or an issue. */
export type Entity = { key: string } & (
  | {
      type: 'person'
      name: string
      handle?: string
      avatar?: string
      /** What they do: "Lead Platform Engineer". */
      title?: string
      /** Who they are on each source. */
      accounts?: { source: string; handle: string; url?: string }[]
      /** What Pico and its agents have learned of them, each from where and when. */
      facts?: { label: string; value: string; source?: string; at?: number }[]
      /** How many times something they said was reported as a threat. */
      reported?: number
    }
  | { type: 'project'; name: string; part_of?: string; url?: string }
  | { type: 'context'; name: string }
  | {
      type: 'ref'
      kind: 'pull' | 'issue'
      title: string
      state: RefState
      repo?: string
      number?: number
      checks?: Checks
      url?: string
      /** The issues it closes (a PR's "fixes #512"). */
      closes?: string[]
    }
  | {
      /** A program that adds its own fields to cards, for you to place. */
      type: 'extension'
      name: string
      fields: { id: string; label: string; style?: FieldStyle }[]
    }
)

export type EntityOf<T extends EntityKind> = Extract<Entity, { type: T }>

/** How an extension's field is drawn: a tag, plain text, or a bar filling from 0 to 100. */
export type FieldStyle = 'tag' | 'text' | 'progress'

/** An extension's field on a card, now. */
export interface FieldValue {
  text: string
  tone?: 'plain' | 'ok' | 'bad'
  url?: string
  progress?: number
}

/** A message a card came from, as it was said: in Pico (`source` "pico"), or heard elsewhere
 * (Slack, GitHub). Someone else's words: shown as a quote, never acted on. */
export interface Message {
  key: string
  source: string
  /** Where there: `#pico-dev`, a DM, an issue's thread. */
  conversation?: string
  /** Who said it, as they're named there; `person` if Pico knows them. */
  name: string
  person?: string
  text: Text
  at?: number
  url?: string
}

export interface CardContent {
  kind: CardKind
  priority: Priority
  title: string
  summary?: string
  blocks: Block[]
  options: CardOption[]
  /** The option Pico would take: what Return takes. */
  suggested?: string
  /** Why that one. */
  why?: string
  /** What it's about, by key: its project and context, PRs and issues, people. */
  about?: string[]
  /** The messages it came from, by key. */
  from?: string[]
}

/** A card, as the inbox shows it. */
export type Card = {
  key: string
  seq: number
  /** When it went up, in ms since the epoch. */
  at: number
  /** The messages in `from`, as they were said. */
  sources?: Message[]
  /** Extensions' fields on it, by `extension/field`. */
  fields?: Record<string, FieldValue>
  /** The work it's from, by key. */
  task?: string
} & CardState &
  CardContent

/** How Pico works, as you've chosen: the hub's, the same on every device. (How this Mac's app looks
 * is config.toml's.) */
export interface HubSettings {
  hold: Hold
  agents: AgentSettings
}

/** How long what you do can be taken back before it counts, in seconds (0: not at all). */
export interface Hold {
  /** An answer to a card. */
  answers: number
}

/** One change to them: a part, whole. */
export type Change = { set: 'hold'; hold: Hold } | { set: 'agents'; agents: AgentSettings }

/** Everything the inbox shows, as of `cursor`: the cards in their order, what you said newest first. */
export interface View {
  cursor: number
  cards: Card[]
  requests: Request[]
  /** Work handed off, newest first: the newest, and any older not over yet. */
  tasks: Task[]
  /** Every entity, by key. */
  entities: Entity[]
  /** How Pico works, as you've chosen. */
  settings: HubSettings
  /** The agents Pico runs that something is known of. */
  agents: Agent[]
}

export type Item =
  | ({ item: 'request' } & Request)
  | ({ item: 'card' } & Card)
  | ({ item: 'task' } & Task)
  | ({ item: 'entity' } & Entity)
  | ({ item: 'settings' } & HubSettings)
  | ({ item: 'agent' } & Agent)

/** One change: what's at `key` is now `value` (null: it's gone). */
export interface Patch {
  cursor: number
  key: string
  value: Item | null
}

/** Why the hub didn't do what it was asked: a code to say in Pico's language (i18n's `hub`), and
 * the hub's own sentence for a code that has none. The app's own reasons ("unreachable": the hub
 * didn't answer) come the same way. */
export interface Problem {
  code: string
  message: string
}

/** Which build of the hub is up. */
export interface Health {
  version: string
}

/** The most requests a view holds. */
export const VIEW_LIMIT = 200
/** The most tasks it holds whatever their state. */
export const TASK_LIMIT = 200

/** How Pico works until you choose. */
export const HUB_SETTINGS: HubSettings = { hold: { answers: 5 }, agents: AGENT_SETTINGS }

export const EMPTY_VIEW: View = {
  cursor: 0,
  cards: [],
  requests: [],
  tasks: [],
  entities: [],
  settings: HUB_SETTINGS,
  agents: [],
}

const RANK: Record<Priority, number> = { p0: 0, p1: 1, p2: 2, p3: 3 }

/** The order cards show in: most urgent first, decisions (choices) before notes in each level,
 * then newest. */
function cardOrder(a: Card, b: Card): number {
  return (
    RANK[a.priority] - RANK[b.priority] || Number(a.kind !== 'choice') - Number(b.kind !== 'choice') || b.seq - a.seq
  )
}

/** Never opened, on any device. */
export const isNew = (card: Card): boolean => card.state === 'up' && card.new

/** The answer Return takes: a choice's suggestion, a note's Done; none for a choice without one. */
export function primary(card: Card): Answer | null {
  if (card.kind === 'note') return { type: 'done' }
  return card.suggested ? { type: 'chose', option: card.suggested } : null
}

/** What you can do with a card, in order, with what each answers: its options, then a note's Done
 * (called `done`, in the language spoken). Each has its key: Return the primary one, ⌘ and its
 * place the others. */
export function actions(
  card: Card,
  done: string,
): { label: string; detail?: string; answer: Answer; primary: boolean }[] {
  const main = primary(card)
  const options = card.options.map((o) => ({
    label: o.label,
    detail: o.detail,
    answer: { type: 'chose', option: o.id } satisfies Answer,
    primary: main?.type === 'chose' && main.option === o.id,
  }))
  return card.kind === 'note' ? [...options, { label: done, answer: { type: 'done' }, primary: true }] : options
}

/** `view` with `patch` applied, each list in its order; a patch at or before the cursor is already in. */
export function apply(view: View, patch: Patch): View {
  if (patch.cursor <= view.cursor) return view
  if (patch.value?.item === 'settings') {
    const { item: _, ...settings } = patch.value
    return { ...view, cursor: patch.cursor, settings }
  }
  if (patch.value?.item === 'agent') {
    const { item: _, ...agent } = patch.value
    const agents = [...view.agents.filter((a) => a.id !== agent.id), agent].sort((a, b) => (a.id < b.id ? -1 : 1))
    return { ...view, cursor: patch.cursor, agents }
  }
  // A task's patch changes only the tasks.
  if (/^t\d/.test(patch.key)) {
    const tasks = view.tasks.filter((t) => t.key !== patch.key)
    if (patch.value?.item === 'task') {
      const { item: _, ...task } = patch.value
      const at = tasks.findIndex((x) => x.seq < task.seq)
      tasks.splice(at === -1 ? tasks.length : at, 0, task)
    }
    return { ...view, cursor: patch.cursor, tasks: tasks.filter((t, i) => i < TASK_LIMIT || !isOver(t)) }
  }
  const requests = view.requests.filter((r) => r.key !== patch.key)
  const cards = view.cards.filter((c) => c.key !== patch.key)
  // An entity's patch changes only the entities: the rest stay the same lists.
  if (patch.key.includes(':')) {
    const entities = (view.entities ?? []).filter((e) => e.key !== patch.key)
    if (patch.value?.item === 'entity') {
      const { item: _, ...e } = patch.value
      const at = entities.findIndex((x) => x.key > e.key)
      entities.splice(at === -1 ? entities.length : at, 0, e as Entity)
    }
    return { ...view, cursor: patch.cursor, entities }
  }
  const value = patch.value
  if (value?.item === 'request') {
    const { item: _, ...r } = value
    const at = requests.findIndex((x) => x.seq < r.seq)
    requests.splice(at === -1 ? requests.length : at, 0, r)
  } else if (value?.item === 'card') {
    const { item: _, ...c } = value
    const at = cards.findIndex((x) => cardOrder(x, c) > 0)
    cards.splice(at === -1 ? cards.length : at, 0, c)
  }
  return { ...view, cursor: patch.cursor, cards, requests: requests.slice(0, VIEW_LIMIT) }
}
