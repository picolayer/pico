import { expect, test } from 'vitest'
import type { Attention } from './api/types/Attention'
import { AttentionClock, READ_MAX, TYPING_GAP } from './attention'

function clock() {
  let t = 1_000_000
  const said: Attention[] = []
  const c = new AttentionClock((a) => said.push(a), 'mac', () => t)
  return { c, said, wait: (ms: number) => (t += ms) }
}

test('a card open while the window is in front is read until it closes, the window goes, or another opens', () => {
  const { c, said, wait } = clock()
  c.look({ card_id: 4 })
  wait(20_000)
  c.look({ card_id: 4 }) // still the same card: nothing yet
  wait(10_000)
  c.look({ decision_id: 9, task_id: 2 })
  wait(5_000)
  c.look(null)
  expect(said).toEqual([
    { kind: 'read', ms: 30_000, card_id: 4, device: 'mac' },
    { kind: 'read', ms: 5_000, decision_id: 9, task_id: 2, device: 'mac' },
  ])
})

test('a card left open counts for at most READ_MAX, and a glance not at all', () => {
  const { c, said, wait } = clock()
  c.look({ card_id: 1 })
  wait(3 * READ_MAX)
  c.look({ card_id: 2 })
  wait(400)
  c.look(null)
  expect(said.map((a) => [a.card_id, a.ms])).toEqual([[1, READ_MAX]])
})

test('writing is the time between keystrokes, without long pauses, said when it goes out', () => {
  const { c, said, wait } = clock()
  for (let i = 0; i < 10; i++) {
    c.typed()
    wait(500)
  }
  wait(TYPING_GAP * 4) // went for coffee
  c.typed()
  wait(2_000)
  c.typed()
  c.wrote({ signal_id: 7 })
  expect(said).toEqual([{ kind: 'write', ms: 4_500 + 2_000, signal_id: 7, device: 'mac' }])
  c.wrote({ signal_id: 8 })
  expect(said).toHaveLength(1)
})
