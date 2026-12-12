// What tests build their views from.

import type { Card } from '../src/shared/protocol'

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
