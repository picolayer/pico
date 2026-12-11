import { describe, expect, it } from 'vitest'
import { parse, template } from '../src/shared/config'
import { set } from '../src/shared/edit'
import { messages } from '../src/shared/i18n'
import {
  type SnoozeOption,
  defaultSnoozeOptions,
  monthWeeks,
  parseSnooze,
  snoozeMenu,
  snoozeName,
  snoozeText,
  snoozeUntil,
  sortedOptions,
} from '../src/shared/snooze'

const en = messages('en')
/** Friday, December 11, 2026, 11:09 in the morning, here. */
const NOW = new Date(2026, 11, 11, 11, 9)
const local = (d: number, h: number, m = 0) => new Date(2026, 11, d, h, m).getTime()

describe('snooze options, as config.toml writes them', () => {
  it('reads back each as written, in any case, and nothing that isn’t one', () => {
    for (const o of defaultSnoozeOptions()) expect(parseSnooze(snoozeText(o))).toEqual(o)
    expect(snoozeText({ kind: 'in', amount: 1, unit: 'hours' })).toBe('in 1 hour')
    expect(parseSnooze('Friday at 16:30')).toEqual({ kind: 'at', day: 'friday', time: '16:30' })
    for (const bad of [
      'in 0 minutes',
      'in 1000 hours',
      'in 2 fortnights',
      'someday at 09:00',
      'today at 25:00',
      'today',
    ])
      expect(parseSnooze(bad)).toBeNull()
  })
})

describe('when a snooze ends', () => {
  it('counts minutes and hours as they pass, and days and weeks on the calendar', () => {
    const o = (amount: number, unit: 'minutes' | 'hours' | 'days' | 'weeks'): SnoozeOption => ({
      kind: 'in',
      amount,
      unit,
    })
    expect(snoozeUntil(o(15, 'minutes'), NOW)).toBe(local(11, 11, 24))
    expect(snoozeUntil(o(3, 'hours'), NOW)).toBe(local(11, 14, 9))
    expect(snoozeUntil(o(2, 'days'), NOW)).toBe(local(13, 11, 9))
    expect(snoozeUntil(o(1, 'weeks'), NOW)).toBe(local(18, 11, 9))
  })

  it('takes a weekday as the next one after today, and today at a time gone as passed', () => {
    const at = (day: string, time: string) => snoozeUntil({ kind: 'at', day, time } as SnoozeOption, NOW)
    expect(at('today', '18:00')).toBe(local(11, 18))
    expect(at('today', '09:00')).toBeNull()
    expect(at('tomorrow', '09:00')).toBe(local(12, 9))
    expect(at('monday', '09:00')).toBe(local(14, 9))
    // A week on: today is Friday.
    expect(at('friday', '09:00')).toBe(local(18, 9))
  })
})

describe('the snooze menu', () => {
  it('names each as you’d say it, lists them soonest first with when, and leaves out what’s passed', () => {
    const options: SnoozeOption[] = [
      { kind: 'at', day: 'monday', time: '09:00' },
      ...defaultSnoozeOptions(),
      { kind: 'at', day: 'today', time: '08:00' },
      { kind: 'in', amount: 60, unit: 'minutes' },
    ]
    const menu = snoozeMenu(en, options, NOW)
    expect(menu.map((c) => c.name)).toEqual([
      'In 15 minutes',
      'In 1 hour',
      'In 3 hours',
      'This evening',
      'Tomorrow',
      'Next week',
    ])
    expect(menu.map((c) => c.when.replace(/\s/g, ' '))).toEqual([
      '11:24 AM',
      '12:09 PM',
      '2:09 PM',
      '6:00 PM',
      '9:00 AM',
      'Mon 9:00 AM',
    ])
  })

  it('names the parts of a day, and the weekend', () => {
    const name = (day: string, time: string) => snoozeName(en, { kind: 'at', day, time } as SnoozeOption)
    expect(name('today', '09:00')).toBe('This morning')
    expect(name('today', '13:00')).toBe('This afternoon')
    expect(name('tomorrow', '19:00')).toBe('Tomorrow evening')
    expect(name('saturday', '10:00')).toBe('This weekend')
    expect(name('wednesday', '10:00')).toBe('Wednesday')
  })
})

describe('snooze options, in config.toml', () => {
  const start = template('alt+shift+space')

  it('has them as Settings offers them at first, and writes them back keeping the comments', () => {
    expect(parse(start).inbox.snooze.options).toEqual(defaultSnoozeOptions())
    const fewer: SnoozeOption[] = [{ kind: 'at', day: 'friday', time: '16:30' }]
    const after = set(start, { kind: 'snoozeOptions', value: fewer })
    expect(after).toContain('[inbox.snooze]\n')
    expect(after).toContain('options = ["friday at 16:30"]')
    expect(parse(after).inbox.snooze.options).toEqual(fewer)
    expect(set(after, { kind: 'snoozeOptions', value: defaultSnoozeOptions() })).toBe(start)
  })

  it('says what’s wrong with one, and refuses to write what isn’t one', () => {
    expect(() => parse('[inbox.snooze]\noptions = ["in 2 fortnights"]\n')).toThrow(/options\[0\] is "in 2 fortnights"/)
    expect(() => parse(`[inbox.snooze]\noptions = [${'"in 1 hour", '.repeat(13)}]\n`)).toThrow(/more than 12/)
    const sneaky = [{ kind: 'at', day: 'today"]\n[app]\nview = "window', time: '09:00' }] as unknown as SnoozeOption[]
    expect(() => set(start, { kind: 'snoozeOptions', value: sneaky })).toThrow(/inbox.snooze.options\[0\] is/)
  })
})

describe('a month, as a calendar shows it', () => {
  it('is whole weeks from the week it starts in, each from the first day of the week', () => {
    const weeks = monthWeeks(2026, 11, 1)
    expect(weeks).toHaveLength(5)
    expect(weeks[0][0]).toEqual({ year: 2026, month: 10, day: 30 })
    expect(weeks[4][6]).toEqual({ year: 2027, month: 0, day: 3 })
    const sundays = monthWeeks(2026, 11, 7)
    expect(sundays[0][0]).toEqual({ year: 2026, month: 10, day: 29 })
    expect(sundays.flat().filter((d) => d.month === 11)).toHaveLength(31)
  })
})

describe('snooze options, as Settings lists them', () => {
  it('lists them soonest first, as the menu does; one gone today after the rest', () => {
    const o = (s: string) => parseSnooze(s)!
    const list = [
      'monday at 09:00',
      'in 30 minutes',
      'today at 09:00',
      'tomorrow at 09:00',
      'in 15 minutes',
      'today at 18:00',
    ]
    const sorted = sortedOptions(list, o, NOW)
    expect(sorted).toEqual([
      'in 15 minutes',
      'in 30 minutes',
      'today at 18:00',
      'tomorrow at 09:00',
      'monday at 09:00',
      'today at 09:00',
    ])
  })
})
