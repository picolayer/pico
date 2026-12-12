import { describe, expect, it } from 'vitest'
import { CARD_PARTS, arranged, linesOf, withLines } from '../src/shared/cards'

describe('the parts of a card, as Settings lists them', () => {
  it('lists those shown in their order, line by line, every other one after the part it follows by default', () => {
    expect(arranged([[...CARD_PARTS]])).toEqual(CARD_PARTS)
    expect(arranged([['age', 'title', 'priority']])).toEqual([
      'id',
      'unread',
      'age',
      'context',
      'project',
      'refs',
      'source',
      'people',
      'title',
      'summary',
      'priority',
      'type',
    ])
    expect(arranged([['title'], ['people', 'refs']])).toEqual([
      'id',
      'unread',
      'priority',
      'type',
      'title',
      'summary',
      'age',
      'context',
      'project',
      'line2',
      'people',
      'refs',
      'source',
    ])
  })

  it('makes lines of the parts shown; fewer lines join the last kept, more start empty at the end', () => {
    const slots = arranged([['title', 'age'], ['project'], ['people']])
    const on = (p: string) => ['title', 'age', 'project', 'people'].includes(p)
    expect(linesOf(slots, on)).toEqual([['title', 'age'], ['project'], ['people']])
    // A filler that's there shows, whatever the switches say.
    expect(linesOf(['title', 'spacer', 'age', 'line2', 'space'], (p) => p === 'title')).toEqual([
      ['title', 'spacer'],
      ['space'],
    ])
    expect(linesOf(withLines(slots, 2), on)).toEqual([
      ['title', 'age'],
      ['project', 'people'],
    ])
    expect(linesOf(withLines(slots, 1), on)).toEqual([['title', 'age', 'project', 'people']])
    expect(linesOf(withLines(withLines(slots, 1), 3), on)).toEqual([['title', 'age', 'project', 'people'], [], []])
  })
})
