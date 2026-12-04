import { expect, test } from 'vitest'
import { mentionAt, withMention } from './atmention'

test('the @name being typed is found, and the person taken goes in its place', () => {
  expect(mentionAt('@Sara', 5)).toEqual({ start: 0, end: 5, query: '@Sara' })
  expect(mentionAt('thanks @an', 10)).toEqual({ start: 7, end: 10, query: '@an' })
  expect(mentionAt('mail me at me@acme.co', 21)).toBeNull()
  expect(mentionAt('@Sara is here', 3), 'in the middle of a word: not asking').toBeNull()
  expect(mentionAt('no one', 6)).toBeNull()

  expect(withMention('@Sara', { start: 0, end: 5 }, 'Sara Lee')).toEqual({ value: '@Sara Lee ', caret: 10 })
  expect(withMention('ask @an about it', { start: 4, end: 7 }, 'Anna Smith')).toEqual({
    value: 'ask @Anna Smith about it',
    caret: 16,
  })
})
