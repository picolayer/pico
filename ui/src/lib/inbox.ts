// The inbox's view of the cards: which show (filters, unread only), in what order, and how
// they're grouped. Remembered on this device.

import type { Priority } from './api/types/Priority'
import { levelOf, type LevelCount, LEVEL_NAMES } from './priorities'
import type { Alias } from './people'

/** What a card is, for filtering and grouping. */
export type Kind = 'decision' | 'reply' | 'note' | 'finished' | 'quarantine'
export const KINDS: readonly { value: Kind; label: string }[] = [
  { value: 'decision', label: 'Decision' },
  { value: 'reply', label: 'Reply to send' },
  { value: 'note', label: 'Note' },
  { value: 'finished', label: 'Work finished' },
  { value: 'quarantine', label: 'Quarantine' },
]

export type Filters = {
  kind: Kind[]
  /** Who it's from (a Slack name), "" for cards from no one (Pico's own). */
  from: string[]
  /** Who's in it: who it's from, who else is in the group DM, who it mentions. */
  involved: string[]
  /** Its project, "" for cards with none. */
  project: string[]
  /** Priority levels (0, the most urgent), as shown. */
  priority: number[]
}
export type FilterField = keyof Filters
export const NO_FILTERS: Filters = { kind: [], from: [], involved: [], project: [], priority: [] }

export type GroupBy = 'none' | 'priority' | 'project' | 'kind'
export type Order = 'priority' | 'newest' | 'oldest'
export type Display = {
  groupBy: GroupBy
  order: Order
  /** What you haven't opened, first in each group. */
  unreadFirst: boolean
  /** Only what you haven't opened. */
  unreadOnly: boolean
  /** What you put off for later, under the cards. */
  showLater: boolean
  /** After you act on the open card (decide, send, Done, Later), the next one opens. */
  openNext: boolean
}
export const DEFAULT_DISPLAY: Display = {
  groupBy: 'none',
  order: 'priority',
  unreadFirst: false,
  unreadOnly: false,
  showLater: true,
  openNext: false,
}

export const GROUP_BYS: readonly { value: GroupBy; label: string }[] = [
  { value: 'none', label: 'No grouping' },
  { value: 'priority', label: 'Priority' },
  { value: 'project', label: 'Project' },
  { value: 'kind', label: 'Type' },
]
export const ORDERS: readonly { value: Order; label: string }[] = [
  { value: 'priority', label: 'Priority' },
  { value: 'newest', label: 'Newest' },
  { value: 'oldest', label: 'Oldest' },
]

/** What the inbox needs to know of a card. */
export type Facts = {
  kind: Kind
  priority: Priority
  from: string | null
  /** Everyone in it, who it's from too. */
  people: string[]
  project: string | null
  created: string
  unread: boolean
}

export type Grouped<T> = { key: string; label: string; level: number | null; items: T[] }

const RANK: Record<Priority, number> = { P0: 0, P1: 1, P2: 2, P3: 3 }
const KIND_RANK: Record<Kind, number> = { decision: 0, reply: 1, note: 2, finished: 3, quarantine: 4 }

export function filtered(f: Filters): boolean {
  return f.kind.length + f.from.length + f.involved.length + f.project.length + f.priority.length > 0
}

/** Whether a card passes the filters: in each field with any picked, it's one of them. */
export function passes(c: Facts, f: Filters, levels: LevelCount, unreadOnly: boolean): boolean {
  if (unreadOnly && !c.unread) return false
  if (f.kind.length && !f.kind.includes(c.kind)) return false
  if (f.from.length && !f.from.includes(c.from ?? '')) return false
  if (f.involved.length && !f.involved.some((p) => c.people.includes(p))) return false
  if (f.project.length && !f.project.includes(c.project ?? '')) return false
  if (f.priority.length && !f.priority.includes(levelOf(c.priority, levels))) return false
  return true
}

/** The cards in groups, in order. Quarantine is kept apart, last, whatever the grouping. Without
 * grouping, one group with no label. Ordered by priority, decisions come first in each level (they
 * wait on you); else by when they came. Unread first, when asked, comes before all of that. */
export function arrange<T>(items: T[], facts: (t: T) => Facts, d: Display, levels: LevelCount): Grouped<T>[] {
  const all = items.map((item, i) => ({ item, f: facts(item), i }))
  const byOrder = (a: (typeof all)[number], b: (typeof all)[number]) => {
    if (d.unreadFirst && a.f.unread !== b.f.unread) return a.f.unread ? -1 : 1
    if (d.order === 'priority') {
      return (
        RANK[a.f.priority] - RANK[b.f.priority] ||
        (a.f.kind === 'decision' ? 0 : 1) - (b.f.kind === 'decision' ? 0 : 1) ||
        a.i - b.i
      )
    }
    const t = a.f.created.localeCompare(b.f.created)
    return (d.order === 'newest' ? -t : t) || a.i - b.i
  }
  const groups = new Map<string, Grouped<(typeof all)[number]> & { rank: number }>()
  for (const e of all) {
    const quarantined = e.f.kind === 'quarantine'
    let key: string
    let label: string
    let level: number | null = null
    let rank: number
    if (quarantined && d.groupBy !== 'kind') {
      key = 'quarantine'
      label = 'Quarantine'
      rank = 1e6
    } else if (d.groupBy === 'priority') {
      level = levelOf(e.f.priority, levels)
      key = `p${level}`
      label = LEVEL_NAMES[levels][level]!
      rank = level
    } else if (d.groupBy === 'project') {
      key = e.f.project ?? ''
      label = e.f.project ?? 'No project'
      // The most urgent project first; cards with none after those with one.
      rank = (e.f.project === null ? 1000 : 0) + RANK[e.f.priority]
    } else if (d.groupBy === 'kind') {
      key = e.f.kind
      label = KINDS.find((k) => k.value === e.f.kind)!.label
      rank = KIND_RANK[e.f.kind]
    } else {
      key = ''
      label = ''
      rank = 0
    }
    const g = groups.get(key)
    if (g) {
      g.items.push(e)
      g.rank = Math.min(g.rank, rank)
    } else groups.set(key, { key, label, level, items: [e], rank })
  }
  return [...groups.values()]
    .sort((a, b) => a.rank - b.rank || a.items[0]!.i - b.items[0]!.i)
    .map(({ key, label, level, items }) => ({ key, label, level, items: items.sort(byOrder).map((e) => e.item) }))
}

const FILTERS_KEY = 'pico.inbox.filters'
const DISPLAY_KEY = 'pico.inbox.display'

const strings = (v: unknown): string[] => (Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : [])

export function savedFilters(): Filters {
  try {
    const v = JSON.parse(localStorage.getItem(FILTERS_KEY) ?? 'null') as Partial<Record<FilterField, unknown>> | null
    if (!v) return { ...NO_FILTERS }
    const kinds = new Set<string>(KINDS.map((k) => k.value))
    return {
      kind: strings(v.kind).filter((k): k is Kind => kinds.has(k)),
      from: strings(v.from),
      involved: strings(v.involved),
      project: strings(v.project),
      priority: Array.isArray(v.priority) ? v.priority.filter((n): n is number => Number.isInteger(n) && n >= 0 && n < 4) : [],
    }
  } catch {
    return { ...NO_FILTERS }
  }
}

export function savedDisplay(): Display {
  try {
    const v = JSON.parse(localStorage.getItem(DISPLAY_KEY) ?? 'null') as Partial<Display> | null
    // Before the inbox: grouped by project, if that's what you'd picked.
    const old = v ? null : localStorage.getItem('pico.groupBy')
    const d = { ...DEFAULT_DISPLAY, ...(old === 'project' ? { groupBy: 'project' as const } : {}) }
    if (!v) return d
    return {
      groupBy: GROUP_BYS.some((g) => g.value === v.groupBy) ? v.groupBy! : d.groupBy,
      order: ORDERS.some((o) => o.value === v.order) ? v.order! : d.order,
      unreadFirst: typeof v.unreadFirst === 'boolean' ? v.unreadFirst : d.unreadFirst,
      unreadOnly: typeof v.unreadOnly === 'boolean' ? v.unreadOnly : d.unreadOnly,
      showLater: typeof v.showLater === 'boolean' ? v.showLater : d.showLater,
      openNext: typeof v.openNext === 'boolean' ? v.openNext : d.openNext,
    }
  } catch {
    return { ...DEFAULT_DISPLAY }
  }
}

export function saveInbox(filters: Filters, display: Display): void {
  try {
    localStorage.setItem(FILTERS_KEY, JSON.stringify(filters))
    localStorage.setItem(DISPLAY_KEY, JSON.stringify(display))
  } catch {
    // Not remembered; it still applies now.
  }
}

const LETTER = /[\p{L}\p{N}]/u

/** Everyone in a card: `direct` (who it's from, who's in its conversation), and anyone `known`
 * says its text names ("@nadir", "Nadir Akhmetov", "Nadir" when only one has that name). */
export function involved(direct: (string | null | undefined)[], text: string, known: readonly Alias[]): string[] {
  const out = new Set(direct.filter((p): p is string => !!p))
  const hay = text.toLowerCase()
  for (const a of known) {
    if (out.has(a.name) || a.text.length < 2) continue
    if (named(a.exact ? text : hay, a.exact ? a.text : a.text.toLowerCase(), a.exact)) out.add(a.name)
  }
  return [...out]
}

/** Whether `hay` has `needle` as a whole word, not part of one ("Al" in "also"). `notFirst`: not
 * as the text's first word (a capitalised verb, "Mark PR ready"). */
function named(hay: string, needle: string, notFirst: boolean): boolean {
  for (let at = hay.indexOf(needle); at >= 0; at = hay.indexOf(needle, at + 1)) {
    const before = hay[at - 1]
    const after = hay[at + needle.length]
    const whole = (!before || !LETTER.test(before)) && (!after || !LETTER.test(after))
    if (whole && !(notFirst && hay.slice(0, at).trim() === '')) return true
  }
  return false
}
