import { describe, expect, it } from 'vitest'
import { CARD_PARTS, arranged } from '../src/shared/cards'

describe('the parts of a card, as Settings lists them', () => {
  it('lists those shown in their order, every other one after the part it follows by default', () => {
    expect(arranged([...CARD_PARTS])).toEqual(CARD_PARTS)
    expect(arranged(['age', 'title', 'priority'])).toEqual([
      'id',
      'unread',
      'age',
      'title',
      'summary',
      'priority',
      'type',
    ])
    expect(arranged(['title'])).toEqual(CARD_PARTS)
  })
})
