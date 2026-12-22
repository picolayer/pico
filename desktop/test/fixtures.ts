// What tests build their views from.

import type { Card, Task } from '../src/shared/protocol'

/** A card as the hub sends it, new and up: an urgent decision unless `over` says otherwise. Its
 * key follows its `seq`. */
export const card = (over: Partial<Card> = {}): Card =>
  ({
    key: `c${over.seq ?? 1}`,
    seq: 1,
    at: 0,
    state: 'up',
    new: true,
    kind: 'choice',
    priority: 'p0',
    title: 'The deploy stopped',
    summary: 'Retry, or roll back?',
    blocks: [],
    options: [
      { id: 'r', label: 'Retry' },
      { id: 'b', label: 'Roll back' },
    ],
    ...over,
  }) as Card

/** Work as the hub sends it: under way, from what was said at `k1`, unless `over` says otherwise. */
export const task = (over: Partial<Task> = {}): Task => ({
  key: `t${over.seq ?? 1}`,
  seq: 1,
  title: 'Fix the test',
  at: 0,
  request: 'k1',
  state: 'working',
  since: 0,
  ...over,
})
