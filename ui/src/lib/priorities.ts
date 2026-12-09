// How priorities are shown: how many levels, and each level's icon. Pico always weighs things on
// four (P0, the most urgent, to P3); with fewer levels the lower ones are shown together.
// Remembered on this device (Settings → Appearance → Priorities).

import type { Priority } from './api/types/Priority'

export type PriorityIcon =
  | 'urgent'
  | 'alert'
  | 'flame'
  | 'bars3'
  | 'bars2'
  | 'bars1'
  | 'arrow-up'
  | 'arrow-down'
  | 'dot'
  | 'dashes'
  | 'none'

export type LevelCount = 2 | 3 | 4
export type Priorities = { count: LevelCount; icons: PriorityIcon[] }

/** Each icon, with what it's called in Settings. */
export const PRIORITY_ICONS: readonly { value: PriorityIcon; label: string }[] = [
  { value: 'urgent', label: 'Exclamation' },
  { value: 'alert', label: 'Warning' },
  { value: 'flame', label: 'Flame' },
  { value: 'bars3', label: 'Three bars' },
  { value: 'bars2', label: 'Two bars' },
  { value: 'bars1', label: 'One bar' },
  { value: 'arrow-up', label: 'Arrow up' },
  { value: 'arrow-down', label: 'Arrow down' },
  { value: 'dot', label: 'Dot' },
  { value: 'dashes', label: 'Dashes' },
  { value: 'none', label: 'None' },
]

/** The levels' names, most urgent first. */
export const LEVEL_NAMES: Record<LevelCount, readonly string[]> = {
  4: ['Urgent', 'High', 'Medium', 'Low'],
  3: ['Urgent', 'Normal', 'Low'],
  2: ['Urgent', 'Normal'],
}

/** Each count's icons when you haven't picked any. */
export const DEFAULT_ICONS: Record<LevelCount, readonly PriorityIcon[]> = {
  4: ['urgent', 'bars3', 'bars2', 'bars1'],
  3: ['urgent', 'bars2', 'bars1'],
  2: ['urgent', 'none'],
}

export const DEFAULT_PRIORITIES: Priorities = { count: 4, icons: [...DEFAULT_ICONS[4]] }

const RANK: Record<Priority, number> = { P0: 0, P1: 1, P2: 2, P3: 3 }

/** The level (0, the most urgent) a priority is shown at. Three levels: P1 and P2 are Normal, P3
 * is Low. Two: P0 is Urgent, the rest Normal. */
export function levelOf(p: Priority, count: LevelCount): number {
  const r = RANK[p]
  if (count === 4) return r
  if (count === 3) return r === 0 ? 0 : r === 3 ? 2 : 1
  return r === 0 ? 0 : 1
}

/** A level's name and icon. */
export function level(p: Priority, set: Priorities): { index: number; name: string; icon: PriorityIcon } {
  const index = levelOf(p, set.count)
  return { index, name: LEVEL_NAMES[set.count][index]!, icon: set.icons[index] ?? DEFAULT_ICONS[set.count][index]! }
}

const KEY = 'pico.priorities'

export function savedPriorities(): Priorities {
  try {
    const raw = localStorage.getItem(KEY)
    const v = raw === null ? null : (JSON.parse(raw) as Partial<Priorities>)
    const count = v?.count === 2 || v?.count === 3 || v?.count === 4 ? v.count : 4
    const known = new Set(PRIORITY_ICONS.map((i) => i.value))
    const icons = DEFAULT_ICONS[count].map((d, i) => {
      const picked = v?.icons?.[i]
      return picked && known.has(picked) ? picked : d
    })
    return { count, icons }
  } catch {
    return { ...DEFAULT_PRIORITIES, icons: [...DEFAULT_PRIORITIES.icons] }
  }
}

export function savePriorities(p: Priorities): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(p))
  } catch {
    // No storage: it holds until Pico quits.
  }
}
