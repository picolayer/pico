// The panel's state, apart from drawing it: what the hub has, what you've sent that it hasn't
// confirmed, which row is picked.

import { EMPTY_VIEW, type Patch, type View, apply } from './protocol'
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
  selected: number | null
  /** Why the hub can't be reached, while it can't. */
  away: string | null
  loaded: boolean
}

export const initial: PanelState = {
  view: EMPTY_VIEW,
  pending: [],
  nextPending: 1,
  selected: null,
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

export type RowState = { kind: 'sending' } | { kind: 'failed'; why: string } | { kind: 'kept'; at: number }

export interface Row {
  /** Stable across renders: the hub's key, or the pending send's. */
  id: string
  text: string
  state: RowState
}

/** Every row, newest first: what you sent that isn't confirmed yet, then what the hub kept. */
export function rows(s: PanelState, now: number): Row[] {
  const pending = [...s.pending].reverse().map((p): Row => ({
    id: `pending-${p.id}`,
    text: p.text,
    state:
      p.failed !== null
        ? { kind: 'failed', why: p.failed }
        : now - p.at < SLOW_MS
          ? { kind: 'kept', at: p.at }
          : { kind: 'sending' },
  }))
  const kept = s.view.requests.map((r): Row => ({ id: r.key, text: r.text, state: { kind: 'kept', at: r.at } }))
  return [...pending, ...kept]
}

/** What a row's right side says. */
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

const count = (s: PanelState) => s.pending.length + s.view.requests.length

function clamp(s: PanelState): PanelState {
  const n = count(s)
  const selected = s.selected === null || n === 0 ? null : Math.min(s.selected, n - 1)
  return selected === s.selected ? s : { ...s, selected }
}

export function reduce(s: PanelState, a: Action): PanelState {
  switch (a.type) {
    case 'loaded':
      return clamp({ ...s, view: a.view, loaded: true, away: null })
    case 'patch':
      return clamp({
        ...s,
        pending: s.pending.filter((p) => p.key !== a.patch.key),
        view: apply(s.view, a.patch),
        away: null,
      })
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
        return clamp({ ...s, pending: s.pending.filter((p) => p.id !== a.pending) })
      }
      return { ...s, pending: s.pending.map((p) => (p.id === a.pending ? { ...p, key: result.key } : p)) }
    }
    case 'down':
      return count(s) === 0 ? s : { ...s, selected: s.selected === null ? 0 : Math.min(s.selected + 1, count(s) - 1) }
    case 'up':
      return s.selected === null ? s : { ...s, selected: s.selected === 0 ? null : s.selected - 1 }
    case 'unselect':
      return { ...s, selected: null }
  }
}
