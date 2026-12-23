// The inbox's state, apart from drawing it: what the hub has, what you've sent that it hasn't
// confirmed, how you're looking at it (found, filtered, ordered, grouped), which row is picked and
// which card is open. Rows are picked and opened by key, so a card arriving above never moves your
// pick, and Return only ever answers the card you opened.

import {
  type Card,
  EMPTY_VIEW,
  type Patch,
  type Priority,
  type Problem,
  type Request,
  type Task,
  type View,
  apply,
  isNew,
  isOver,
  preview,
} from './protocol'
import type { Waits } from './agents'
import type { Messages } from './i18n'
import { ago } from './time'

/** How long a message may wait for the hub before its row says "sending". */
export const SLOW_MS = 1000

/** Something you sent that the hub hasn't confirmed yet. */
interface Pending {
  id: number
  text: string
  /** The names of the files going with it. */
  files: string[]
  at: number
  /** The hub's key for it, once it answered. */
  key: string | null
  /** Why it couldn't be sent. */
  failed: Problem | null
}

/** What a row is: a card waiting on your answer, one to know, or something you said. */
export type RowType = 'choice' | 'note' | 'request'
/** How soon a row needs you: its card's priority, or none (what you said). */
export type Level = Priority | 'none'
export type Ordering = 'priority' | 'newest' | 'oldest'
export type Grouping = 'none' | 'priority' | 'type'

/** How you look at the inbox: what you're finding, what's filtered out, in what order and groups. */
export interface Lens {
  /** Words every row shown has (any case, in any order). */
  find: string
  /** Only cards you haven't opened. */
  unreadOnly: boolean
  /** Only these types, and only these levels (none picked: all). */
  types: RowType[]
  levels: Level[]
  ordering: Ordering
  grouping: Grouping
  unreadFirst: boolean
  /** Snoozed cards too (out of sight until their time otherwise). */
  showSnoozed: boolean
}

export const LENS: Lens = {
  find: '',
  unreadOnly: false,
  types: [],
  levels: [],
  ordering: 'priority',
  grouping: 'none',
  unreadFirst: false,
  showSnoozed: false,
}

export const LEVELS: Level[] = ['p0', 'p1', 'p2', 'p3', 'none']
export const TYPES: RowType[] = ['choice', 'note', 'request']

/** A group the inbox is shown in: a level of priority, or a type (Messages names each). */
export type Group = Level | RowType

export interface PanelState {
  view: View
  pending: Pending[]
  nextPending: number
  lens: Lens
  /** The row picked, by its id (see `ids`). */
  selected: string | null
  /** The card open, by key: what Return and ⌘1–⌘9 answer. */
  open: string | null
  /** The card last closed: no longer picked (nothing is), but ↑ or ↓ picks it again first, so
   * the keys go on from where you were. */
  last: string | null
  /** The card opened while it was new: until it's closed (or another opens) it keeps its place,
   * and shows with unread only, as if it were still new, so it doesn't move from under you. */
  stays: string | null
  /** Why the hub can't be reached, while it can't. */
  away: Problem | null
  loaded: boolean
}

export const initial: PanelState = {
  view: EMPTY_VIEW,
  pending: [],
  nextPending: 1,
  lens: LENS,
  selected: null,
  open: null,
  last: null,
  stays: null,
  away: null,
  loaded: false,
}

export type Action =
  | { type: 'loaded'; view: View }
  | { type: 'patch'; patch: Patch }
  | { type: 'away'; why: Problem }
  /** You sent `text` at `at`: it shows at once, as pending `state.nextPending`. */
  | { type: 'send'; text: string; files?: string[]; at: number }
  | { type: 'sent'; pending: number; result: { key: string } | { error: Problem } }
  | { type: 'down' }
  | { type: 'up' }
  | { type: 'unselect' }
  /** Pick the card at `key` and open it. */
  | { type: 'open'; key: string }
  /** Open the card at `key`, or close it if it's open (a click on it). */
  | { type: 'toggle'; key: string }
  | { type: 'close' }
  /** Look at the inbox another way. */
  | { type: 'lens'; lens: Partial<Lens> }

/** Where something you said is: on its way to the hub, not sent, with Pico (not dealt with yet,
 * `waits` saying why if an agent can't), or kept. */
export type RowState =
  | { kind: 'sending' }
  | { kind: 'failed'; why: Problem }
  | { kind: 'waiting'; waits?: Waits }
  | { kind: 'kept'; at: number }

/** A piece of work under what you said, and the card it has up, if any. */
export interface Work {
  task: Task
  card: Card | null
}

/** What came of something you said, shown under it. */
export interface Outcome {
  /** What Pico said back, unless the work says it all. */
  reply: string | null
  /** Why Pico couldn't deal with it: it can be tried again. */
  failed: Problem | null
  work: Work[]
}

/** What the lead says when all it did was hand work off: the work, shown under it, says as much. */
const HANDED_OFF = 'On it.'

/** A row, whether it shows (it's found and not filtered out), and the group it starts, if it's the
 * first of one to show. */
export type Row = (
  | { kind: 'card'; id: string; card: Card }
  | {
      kind: 'request'
      id: string
      text: string
      files: string[]
      state: RowState
      /** Null while there's nothing to show under it. */
      outcome: Outcome | null
    }
) & {
  heads: Group | null
  shows: boolean
}

const pendingId = (p: Pending) => `pending-${p.id}`

/** Something the inbox could show, with what the lens looks at. */
interface Entry {
  id: string
  type: RowType
  level: Level
  at: number
  /** The hub's order of events, for what came in the same millisecond (a send not kept yet: last). */
  seq: number
  fresh: boolean
  /** A snoozed card: shown only when the lens asks. */
  snoozed: boolean
  /** Everything it says, in lower case, for finding. */
  words: string
  of: { card: Card } | { pending: Pending } | { request: Request; files: string[]; outcome: Outcome | null }
}

/** Each card's words, worked out once: a card changed is a new object. */
const wordsOf = new WeakMap<Card, string>()
function cardWords(c: Card): string {
  let words = wordsOf.get(c)
  if (words === undefined) {
    words = [
      c.title,
      c.summary ?? '',
      ...c.blocks.flatMap((b) => (b.type === 'text' ? [preview(b.text)] : b.facts.flatMap((f) => [f.label, f.value]))),
      ...c.options.map((o) => o.label),
    ]
      .join(' ')
      .toLowerCase()
    wordsOf.set(c, words)
  }
  return words
}

/** The work each thing you said started, the first first, by what you said: none for most. */
function workOf(view: View): Map<string, Work[]> {
  const cards = new Map(view.cards.flatMap((c) => (c.task ? [[c.task, c] as const] : [])))
  const all = new Map<string, Work[]>()
  for (const task of view.tasks.toReversed()) {
    if (!task.request) continue
    const work = { task, card: cards.get(task.key) ?? null }
    all.set(task.request, [...(all.get(task.request) ?? []), work])
  }
  return all
}

function outcomeOf(r: Request, work: Work[]): Outcome | null {
  const h = r.handling
  const said = h?.type === 'handled' && h.reply !== undefined ? preview(h.reply) : null
  const reply = work.length > 0 && said === HANDED_OFF ? null : said
  const failed = h?.type === 'failed' ? h.why : null
  return reply || failed || work.length > 0 ? { reply, failed, work } : null
}

const RANK: Record<Level, number> = { p0: 0, p1: 1, p2: 2, p3: 3, none: 4 }
const TYPE_RANK: Record<RowType, number> = { choice: 0, note: 1, request: 2 }

/** Everything in the inbox in the lens's order (in groups if asked, unread first if asked), each
 * with whether it shows: found, and not filtered out. What doesn't show stays in place, hidden, so
 * finding and filtering only show and hide rows; bringing 250 back was a fifth of a second's
 * worth of drawing them anew. */
function ordered(s: PanelState): { entry: Entry; shows: boolean }[] {
  // ↑ and ↓, and every draw, ask again of the same cards, requests and lens: the last answer.
  const was = lastOrder
  if (was && was.view === s.view && was.pending === s.pending && was.lens === s.lens && was.stays === s.stays)
    return was.out
  const out = orderOf(s)
  lastOrder = { view: s.view, pending: s.pending, lens: s.lens, stays: s.stays, out }
  return out
}
let lastOrder:
  | (Pick<PanelState, 'view' | 'pending' | 'lens' | 'stays'> & { out: { entry: Entry; shows: boolean }[] })
  | null = null

function orderOf(s: PanelState): { entry: Entry; shows: boolean }[] {
  const { lens } = s
  const work = workOf(s.view)
  const all: Entry[] = [
    ...s.view.cards.map((card): Entry => ({
      id: card.key,
      type: card.kind,
      level: card.priority,
      at: card.at,
      seq: card.seq,
      fresh: isNew(card) || card.key === s.stays,
      snoozed: card.state === 'later',
      words: cardWords(card),
      of: { card },
    })),
    ...s.pending.map((p): Entry => ({
      id: pendingId(p),
      type: 'request',
      level: 'none',
      at: p.at,
      seq: Number.MAX_SAFE_INTEGER,
      fresh: false,
      snoozed: false,
      words: [p.text, ...p.files].join(' ').toLowerCase(),
      of: { pending: p },
    })),
    ...s.view.requests.map((r): Entry => {
      const files = (r.files ?? []).map((f) => f.name)
      const outcome = outcomeOf(r, work.get(r.key) ?? [])
      const under = outcome ? [outcome.reply ?? '', ...outcome.work.map((w) => w.task.title)] : []
      return {
        id: r.key,
        type: 'request',
        level: 'none',
        at: r.at,
        seq: r.seq,
        fresh: false,
        snoozed: false,
        words: [preview(r.text), ...files, ...under].join(' ').toLowerCase(),
        of: { request: r, files, outcome },
      }
    }),
  ]
  const terms = lens.find.toLowerCase().split(/\s+/).filter(Boolean)
  const shows = (e: Entry) =>
    (!e.snoozed || lens.showSnoozed) &&
    (!lens.unreadOnly || e.fresh) &&
    (lens.types.length === 0 || lens.types.includes(e.type)) &&
    (lens.levels.length === 0 || lens.levels.includes(e.level)) &&
    terms.every((t) => e.words.includes(t))
  const group = (e: Entry) =>
    lens.grouping === 'priority' ? RANK[e.level] : lens.grouping === 'type' ? TYPE_RANK[e.type] : 0
  const newest = (a: Entry, b: Entry) => b.at - a.at || b.seq - a.seq
  const order = (a: Entry, b: Entry) =>
    lens.ordering === 'newest'
      ? newest(a, b)
      : lens.ordering === 'oldest'
        ? newest(b, a)
        : RANK[a.level] - RANK[b.level] || TYPE_RANK[a.type] - TYPE_RANK[b.type] || newest(a, b)
  return all
    .sort((a, b) => group(a) - group(b) || (lens.unreadFirst ? Number(b.fresh) - Number(a.fresh) : 0) || order(a, b))
    .map((entry) => ({ entry, shows: shows(entry) }))
}

/** The group `e` is in, by the lens's grouping. */
function groupOf(e: Entry, grouping: Grouping): Group | null {
  if (grouping === 'priority') return e.level
  if (grouping === 'type') return e.type
  return null
}

/** Every row that shows, by id, in order: what ↑ and ↓ move through. */
export function ids(s: PanelState): string[] {
  return ordered(s).flatMap(({ entry, shows }) => (shows ? [entry.id] : []))
}

/** Every row, in order, whether it shows, and the first that shows of each group saying so. */
export function rows(s: PanelState, now: number): Row[] {
  let last: Group | null = null
  return ordered(s).map(({ entry: e, shows }): Row => {
    const group = shows ? groupOf(e, s.lens.grouping) : null
    const heads = shows && group !== last ? group : null
    if (shows) last = group
    if ('card' in e.of) return { kind: 'card', id: e.id, card: e.of.card, heads, shows }
    if ('pending' in e.of) {
      const p = e.of.pending
      const state: RowState =
        p.failed !== null
          ? { kind: 'failed', why: p.failed }
          : now - p.at < SLOW_MS
            ? { kind: 'kept', at: p.at }
            : { kind: 'sending' }
      return { kind: 'request', id: e.id, text: p.text, files: p.files, state, outcome: null, heads, shows }
    }
    const { request, files, outcome } = e.of
    return {
      kind: 'request',
      id: e.id,
      text: preview(request.text),
      files,
      state:
        request.handling?.type === 'waiting'
          ? { kind: 'waiting', waits: request.waits }
          : { kind: 'kept', at: request.at },
      outcome,
      heads,
      shows,
    }
  })
}

/** A problem in `t`'s language: the hub's code said its way, or the hub's own words. */
export function whyOf(t: Messages, p: Problem): string {
  return (Object.hasOwn(t.hub, p.code) ? t.hub[p.code] : undefined) ?? p.message
}

/** What a request row's right side says. */
export function label(t: Messages, state: RowState, now: number): string {
  switch (state.kind) {
    case 'sending':
      return t.spoken.sending
    case 'failed':
      return t.spoken.couldntSend(whyOf(t, state.why))
    case 'waiting':
      return state.waits ? t.agents.waits[state.waits.for] : t.work.waiting
    case 'kept':
      return ago(t, state.at, now)
  }
}

/** The thing you said that's picked, with what came of it (the keys act on it), if one is. */
export function pickedRequest(s: PanelState): { request: Request; outcome: Outcome | null } | null {
  const of = ordered(s).find(({ entry }) => entry.id === s.selected)?.entry.of
  return of && 'request' in of ? of : null
}

/** The work of `outcome` that can still be stopped. */
export const going = (outcome: Outcome | null): Task[] =>
  (outcome?.work ?? []).map((w) => w.task).filter((task) => !isOver(task))

/** The card open now, if it's still in the inbox and up (an answered one folds away). */
export function openCard(s: PanelState): Card | null {
  const card = s.view.cards.find((c) => c.key === s.open)
  return card && card.state === 'up' ? card : null
}

/** The card answered last, while its answer can still be taken back (what ⌘Z takes back). */
export function lastHeld(s: PanelState): Card | null {
  let last: Card | null = null
  for (const c of s.view.cards)
    if (c.state === 'held' && (!last || (last.state === 'held' && c.until > last.until))) last = c
  return last
}

/** After rows changed from `before`: a pick that went keeps its place (the row now there, or the
 * last), and a card that went, was answered or isn't shown any more is no longer open. */
function settle(s: PanelState, before: string[]): PanelState {
  const now = ids(s)
  let { selected, open } = s
  if (selected !== null && !now.includes(selected)) {
    const at = before.indexOf(selected)
    selected = now.length === 0 ? null : (now[Math.min(Math.max(at, 0), now.length - 1)] ?? null)
  }
  if (open !== null && (!openCard(s) || !now.includes(open))) open = null
  const stays = open === null ? null : s.stays
  return selected === s.selected && open === s.open && stays === s.stays ? s : { ...s, selected, open, stays }
}

export function reduce(s: PanelState, a: Action): PanelState {
  switch (a.type) {
    case 'loaded': {
      // A send the hub kept is in the view now, or the hub lost it (restarted): pending no more.
      const kept = s.pending.find((p) => p.key !== null && s.selected === pendingId(p))
      const pending = s.pending.filter((p) => p.key === null)
      const selected = kept?.key ?? s.selected
      return settle({ ...s, view: a.view, loaded: true, away: null, pending, selected }, ids(s))
    }
    case 'patch': {
      // A send the hub has now kept: its row becomes the hub's, still picked if it was.
      const confirmed = s.pending.find((p) => p.key === a.patch.key)
      const selected = confirmed && s.selected === pendingId(confirmed) ? a.patch.key : s.selected
      return settle(
        {
          ...s,
          selected,
          pending: s.pending.filter((p) => p.key !== a.patch.key),
          view: apply(s.view, a.patch),
          away: null,
        },
        ids({ ...s, selected }),
      )
    }
    case 'away':
      return { ...s, away: a.why }
    case 'send':
      return {
        ...s,
        pending: [
          ...s.pending,
          { id: s.nextPending, text: a.text, files: a.files ?? [], at: a.at, key: null, failed: null },
        ],
        nextPending: s.nextPending + 1,
        selected: null,
      }
    case 'sent': {
      const { result } = a
      if ('error' in result) {
        return { ...s, pending: s.pending.map((p) => (p.id === a.pending ? { ...p, failed: result.error } : p)) }
      }
      // The hub's patch may have come first, and shown it already.
      if (s.view.requests.some((r) => r.key === result.key)) {
        return settle({ ...s, pending: s.pending.filter((p) => p.id !== a.pending) }, ids(s))
      }
      return { ...s, pending: s.pending.map((p) => (p.id === a.pending ? { ...p, key: result.key } : p)) }
    }
    // Moving on closes the card open, from where it was (not where it goes once it's read).
    case 'down': {
      const all = ids(s)
      if (all.length === 0) return s
      if (s.selected === null && s.last !== null && all.includes(s.last))
        return { ...s, selected: s.last, last: null, open: null, stays: null }
      const at = s.selected === null ? -1 : all.indexOf(s.selected)
      return { ...s, selected: all[Math.min(at + 1, all.length - 1)], last: null, open: null, stays: null }
    }
    case 'up': {
      if (s.selected === null && s.last !== null && ids(s).includes(s.last))
        return { ...s, selected: s.last, last: null, open: null, stays: null }
      if (s.selected === null) return s
      const all = ids(s)
      const at = all.indexOf(s.selected)
      return { ...s, selected: at <= 0 ? null : all[at - 1], open: null, stays: null }
    }
    // Nothing picked, nor to go on from.
    case 'unselect':
      return { ...s, selected: null, last: null }
    case 'open': {
      const card = s.view.cards.find((c) => c.key === a.key && c.state === 'up')
      if (!card) return s
      const stays = isNew(card) || s.stays === a.key ? a.key : null
      return { ...s, selected: a.key, open: a.key, last: null, stays }
    }
    // Closed, a card is no longer picked either: nothing stays shaded.
    case 'toggle':
      return s.open === a.key
        ? { ...s, selected: null, last: a.key, open: null, stays: null }
        : reduce(s, { type: 'open', key: a.key })
    case 'close':
      return s.open === null ? s : { ...s, selected: null, last: s.open, open: null, stays: null }
    case 'lens':
      return settle({ ...s, lens: { ...s.lens, ...a.lens } }, ids(s))
  }
}
