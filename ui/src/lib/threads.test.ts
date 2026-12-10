import { describe, expect, test } from 'vitest'
import type { Thread } from './api/types/Thread'
import type { ThreadSummary } from './api/types/ThreadSummary'
import { before, entryKey, listed } from './threads'

const at = '2026-12-02T09:00:00Z'
const summary = (more: Partial<ThreadSummary>): ThreadSummary => ({
  key: 'm1',
  title: 'Fix flaky test',
  project: 'ingest',
  state: 'done',
  from: 'you',
  with: null,
  latest: 'Fix flaky test: Done',
  started_at: at,
  updated_at: at,
  open: [],
  tasks: [],
  ...more,
})

describe('threads', () => {
  test('each filter lists its own: how it stands, or who started it', () => {
    const mine = summary({ state: 'needs_you' })
    const slack = summary({ from: 'slack', with: 'Nadir', state: 'working' })
    const pico = summary({ from: 'pico' })
    const all = [mine, slack, pico]
    expect(all.filter((t) => listed(t, 'all'))).toEqual(all)
    expect(all.filter((t) => listed(t, 'needs_you'))).toEqual([mine])
    expect(all.filter((t) => listed(t, 'working'))).toEqual([slack])
    expect(all.filter((t) => listed(t, 'done'))).toEqual([pico])
    expect(all.filter((t) => listed(t, 'you'))).toEqual([mine])
    expect(all.filter((t) => listed(t, 'others'))).toEqual([slack, pico])
  })

  test('find: every word, in its title, latest line, project or who it is with', () => {
    const t = summary({ with: 'Nadir' })
    expect(listed(t, 'all', ['flaky', 'ingest'])).toBe(true)
    expect(listed(t, 'all', ['nadir'])).toBe(true)
    expect(listed(t, 'all', ['flaky', 'deploy'])).toBe(false)
  })

  test('what came before an item, oldest first; nothing for the first or one not in it', () => {
    const thread: Thread = {
      summary: summary({}),
      entries: [
        { type: 'you', key: 'm1', at, text: 'fix it' },
        { type: 'task', at, task_id: 3, title: 'Fix it', status: 'done', summary: null },
        { type: 'card', key: 'd1', at, title: 'Retry?', outcome: 'Chose “retry”' },
        { type: 'card', key: 'c5', at, title: 'Fixed', outcome: null },
      ],
    }
    expect(before(thread, 'c5').map(entryKey)).toEqual(['m1', 't3', 'd1'])
    expect(before(thread, 'm1')).toEqual([])
    expect(before(thread, 'c99')).toEqual([])
  })
})
