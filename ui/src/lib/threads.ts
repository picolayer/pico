// Threads: everything about one thing together (what started it, the work, what Pico said, the
// cards and how you answered them), as the daemon links them (`GET /v1/threads`).

import type { Thread } from './api/types/Thread'
import type { ThreadEntry } from './api/types/ThreadEntry'
import type { ThreadSummary } from './api/types/ThreadSummary'
import type { ThreadFilter } from './pico.svelte'

/** The filters over Threads, in order. */
export const THREAD_FILTERS: readonly { value: ThreadFilter; label: string; title: string }[] = [
  { value: 'all', label: 'All', title: 'Every thread' },
  { value: 'needs_you', label: 'Needs you', title: 'A card or decision in it is up' },
  { value: 'working', label: 'Working', title: 'Work in it is going' },
  { value: 'done', label: 'Done', title: 'Nothing in it is up or going' },
  { value: 'you', label: 'From me', title: 'Ones you started' },
  { value: 'others', label: 'From others', title: 'Ones Slack or Pico started' },
]

/** Whether `t` is one `filter` lists, with every word in `words` in its title, latest line,
 * project or who it's with. */
export function listed(t: ThreadSummary, filter: ThreadFilter, words: string[] = []): boolean {
  const kept =
    filter === 'all' ||
    (filter === 'you' ? t.from === 'you' : filter === 'others' ? t.from !== 'you' : t.state === filter)
  if (!kept) return false
  const text = [t.title, t.latest, t.project ?? '', t.with ?? ''].join(' ').toLowerCase()
  return words.every((w) => text.includes(w))
}

/** An entry's item key, when it has one (`c5`, `d12`, `t9`, `m871`). */
export function entryKey(e: ThreadEntry): string | null {
  if (e.type === 'task') return `t${e.task_id}`
  return 'key' in e ? e.key : null
}

/** What came before `key` in `thread`, oldest first: what you see above a card. */
export function before(thread: Thread, key: string): ThreadEntry[] {
  const i = thread.entries.findIndex((e) => entryKey(e) === key)
  return i < 0 ? [] : thread.entries.slice(0, i)
}
