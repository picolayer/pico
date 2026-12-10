// The inbox's state, apart from drawing it: what the hub has, what you've sent that it hasn't
// confirmed, which row is picked and which card is open. Rows are picked and opened by key, so a
// card arriving above never moves your pick, and Return only ever answers the card you opened.

import { type Card, EMPTY_VIEW, type Patch, type View, apply } from './protocol'
import { ago } from './time'

/** How long a message may wait for the hub before its row says "sending". */
export const SLOW_MS = 1000

/** Something you sent that the hub hasn't confirmed yet. */
export interface Pending {
  id: number
  text: string
  at: number
  /** The hub's key for it, once it answered. */
  key: string | null
  /** Why it couldn't be sent. */
  failed: string | null
}

export interface PanelState {
  view: View
  pending: Pending[]
  nextPending: number
  /** The row picked, by its id (see `ids`). */
  selected: string | null
  /** The card open, by key: what Return and ⌘1–⌘9 answer. */
  open: string | null
  /** Why the hub can't be reached, while it can't. */
  away: string | null
  loaded: boolean
}

export const initial: PanelState = {
  view: EMPTY_VIEW,
  pending: [],
  nextPending: 1,
  selected: null,
  open: null,
  away: null,
  loaded: false,
}

export type Action =
  | { type: 'loaded'; view: View }
  | { type: 'patch'; patch: Patch }
  | { type: 'away'; why: string }
  /** You sent `text` at `at`: it shows at once, as pending `state.nextPending`. */
  | { type: 'send'; text: string; at: number }
  | { type: 'sent'; pending: number; result: { key: string } | { error: string } }
  | { type: 'down' }
  | { type: 'up' }
  | { type: 'unselect' }
  /** Pick the card at `key` and open it. */
  | { type: 'open'; key: string }
  /** Open the card at `key`, or close it if it's open (a click on it). */
  | { type: 'toggle'; key: string }
  | { type: 'close' }

export type RowState = { kind: 'sending' } | { kind: 'failed'; why: string } | { kind: 'kept'; at: number }

export type Row =
  | { kind: 'card'; id: string; card: Card }
  | { kind: 'request'; id: string; text: string; state: RowState }

const pendingId = (p: Pending) => `pending-${p.id}`

/** Every row's id, in order: the cards, what you sent that isn't confirmed yet, then what the hub kept. */
export function ids(s: PanelState): string[] {
  return [
    ...s.view.cards.map((c) => c.key),
    ...[...s.pending].reverse().map(pendingId),
    ...s.view.requests.map((r) => r.key),
  ]
}

/** Every row, in order: the cards, then what you've told Pico, newest first. */
export function rows(s: PanelState, now: number): Row[] {
  const cards = s.view.cards.map((card): Row => ({ kind: 'card', id: card.key, card }))
  const pending = [...s.pending].reverse().map((p): Row => ({
    kind: 'request',
    id: pendingId(p),
    text: p.text,
    state:
      p.failed !== null
        ? { kind: 'failed', why: p.failed }
        : now - p.at < SLOW_MS
          ? { kind: 'kept', at: p.at }
          : { kind: 'sending' },
  }))
  const kept = s.view.requests.map((r): Row => ({
    kind: 'request',
    id: r.key,
    text: r.text,
    state: { kind: 'kept', at: r.at },
  }))
  return [...cards, ...pending, ...kept]
}

/** What a request row's right side says. */
export function label(state: RowState, now: number): string {
  switch (state.kind) {
    case 'sending':
      return 'sending'
    case 'failed':
      return `couldn't send: ${state.why}`
    case 'kept':
      return ago(state.at, now)
  }
}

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
 * last), and a card that went or was answered is no longer open. */
function settle(s: PanelState, before: string[]): PanelState {
  const now = ids(s)
  let { selected, open } = s
  if (selected !== null && !now.includes(selected)) {
    const at = before.indexOf(selected)
    selected = now.length === 0 ? null : (now[Math.min(Math.max(at, 0), now.length - 1)] ?? null)
  }
  if (open !== null && !openCard(s)) open = null
  return selected === s.selected && open === s.open ? s : { ...s, selected, open }
}

export function reduce(s: PanelState, a: Action): PanelState {
  switch (a.type) {
    case 'loaded':
      return settle({ ...s, view: a.view, loaded: true, away: null }, ids(s))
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
        pending: [...s.pending, { id: s.nextPending, text: a.text, at: a.at, key: null, failed: null }],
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
    case 'down': {
      const all = ids(s)
      if (all.length === 0) return s
      const at = s.selected === null ? -1 : all.indexOf(s.selected)
      return { ...s, selected: all[Math.min(at + 1, all.length - 1)] }
    }
    case 'up': {
      if (s.selected === null) return s
      const at = ids(s).indexOf(s.selected)
      return { ...s, selected: at <= 0 ? null : ids(s)[at - 1] }
    }
    case 'unselect':
      return { ...s, selected: null }
    case 'open':
      return s.view.cards.some((c) => c.key === a.key && c.state === 'up') ? { ...s, selected: a.key, open: a.key } : s
    case 'toggle':
      return s.open === a.key ? { ...s, open: null } : reduce(s, { type: 'open', key: a.key })
    case 'close':
      return s.open === null ? s : { ...s, open: null }
  }
}
