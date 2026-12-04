import { describe, expect, test } from 'vitest'
import { placeholder, placeholders } from './placeholder'

describe("the empty prompt's line", () => {
  test('fits the time of day, and never names the app', () => {
    const at = (day: number, hour: number) => new Date(2026, 11, day, hour, 0)
    // 2026-12-07 is a Monday, 2026-12-11 a Friday.
    expect(placeholders(at(7, 9))[0]).toBe("New week. What's first?")
    expect(placeholders(at(8, 9))[0]).toMatch(/Morning|start|morning/)
    expect(placeholders(at(11, 15))[0]).toBe('Anything to wrap up before the weekend?')
    expect(placeholders(at(9, 23))).toContain('What can run overnight?')
    for (const hour of [3, 9, 14, 19, 23]) {
      for (const line of placeholders(at(9, hour))) expect(line.toLowerCase()).not.toContain('monism')
    }
  })

  test('changes each time it is shown, and stays put in between', () => {
    const now = new Date(2026, 11, 9, 14, 0)
    expect(placeholder(now, 3)).toBe(placeholder(now, 3))
    expect(placeholder(now, 3)).not.toBe(placeholder(now, 4))
  })
})
