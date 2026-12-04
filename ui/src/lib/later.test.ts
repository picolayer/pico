import { expect, test } from 'vitest'
import { laterTimes } from './components/DismissChoices.svelte'
import { whenBack } from './components/LaterList.svelte'

test('later means in an hour, in three, tomorrow at 9, or next Monday at 9', () => {
  const thursday = new Date(2026, 11, 3, 15, 30)
  const [hour, three, tomorrow, monday] = laterTimes(thursday).map((t) => t.at)
  expect(hour!.getHours()).toBe(16)
  expect(three!.getHours()).toBe(18)
  expect([tomorrow!.getDate(), tomorrow!.getHours(), tomorrow!.getMinutes()]).toEqual([4, 9, 0])
  expect([monday!.getDay(), monday!.getDate()]).toEqual([1, 7])
  // On a Monday, "Monday" is next week's.
  expect(laterTimes(new Date(2026, 11, 7, 8, 0))[3]!.at.getDate()).toBe(14)
})

test('when it comes back, said the short way', () => {
  const now = new Date(2026, 11, 3, 15, 30)
  expect(whenBack(new Date(2026, 11, 3, 16, 30).toISOString(), now)).toMatch(/^at /)
  expect(whenBack(new Date(2026, 11, 4, 9, 0).toISOString(), now)).toMatch(/^tomorrow at /)
  expect(whenBack(new Date(2026, 11, 7, 9, 0).toISOString(), now)).toMatch(/^Mon at /)
})
