// Snoozing a card: out of sight until a time, when it's up again and new (the hub keeps it later
// until then, and brings it back). A snooze menu offers options, kept in config.toml as
// `[inbox.snooze] options` (Settings → Inbox → Snooze): each "in" an amount of time ("in 15
// minutes") or a day "at" a time of day ("tomorrow at 09:00", "monday at 09:00", a weekday being
// the next one after today). The menu lists them soonest first from now, each named as you'd say
// it (This evening, Tomorrow, Next week) with when that is; then Indefinitely and Custom….

import type { Messages } from './i18n'

export const SNOOZE_UNITS = ['minutes', 'hours', 'days', 'weeks'] as const
export type SnoozeUnit = (typeof SNOOZE_UNITS)[number]

export const WEEKDAYS = ['monday', 'tuesday', 'wednesday', 'thursday', 'friday', 'saturday', 'sunday'] as const
export type Weekday = (typeof WEEKDAYS)[number]

export const SNOOZE_DAYS = ['today', 'tomorrow', ...WEEKDAYS] as const
export type SnoozeDay = (typeof SNOOZE_DAYS)[number]

/** A time a snooze menu offers: in an amount of time, or a day at a time of day ("HH:MM", 24-hour,
 * in this Mac's time zone). */
export type SnoozeOption =
  | { kind: 'in'; amount: number; unit: SnoozeUnit }
  | { kind: 'at'; day: SnoozeDay; time: string }

/** The most of a unit an option can be in. */
export const MAX_AMOUNT = 999
/** The most options a menu offers, Indefinitely and Custom… aside. */
export const MAX_OPTIONS = 12

export function defaultSnoozeOptions(): SnoozeOption[] {
  return [
    { kind: 'in', amount: 15, unit: 'minutes' },
    { kind: 'in', amount: 1, unit: 'hours' },
    { kind: 'in', amount: 3, unit: 'hours' },
    { kind: 'at', day: 'today', time: '18:00' },
    { kind: 'at', day: 'tomorrow', time: '09:00' },
    { kind: 'at', day: 'monday', time: '09:00' },
  ]
}

/** The options before Settings have come: as they are at first. */
export const FIRST_SNOOZE: SnoozeOption[] = defaultSnoozeOptions()

const SINGULAR: Record<SnoozeUnit, string> = { minutes: 'minute', hours: 'hour', days: 'day', weeks: 'week' }

/** `o` as config.toml has it: "in 15 minutes", "in 1 hour", "tomorrow at 09:00". */
export function snoozeText(o: SnoozeOption): string {
  if (o.kind === 'in') return `in ${o.amount} ${o.amount === 1 ? SINGULAR[o.unit] : o.unit}`
  return `${o.day} at ${o.time}`
}

/** The option `s` says, as `snoozeText` writes it (any case), or null if it says none. */
export function parseSnooze(s: string): SnoozeOption | null {
  const text = s.trim().toLowerCase()
  const amount = /^in (\d{1,3}) (minute|hour|day|week)s?$/.exec(text)
  if (amount) {
    const n = Number(amount[1])
    const unit = SNOOZE_UNITS.find((u) => SINGULAR[u] === amount[2])
    return n >= 1 && unit ? { kind: 'in', amount: n, unit } : null
  }
  const at = /^([a-z]+) at (\d{2}:\d{2})$/.exec(text)
  const day = at && SNOOZE_DAYS.find((d) => d === at[1])
  return at && day && clockOf(at[2]) ? { kind: 'at', day, time: at[2] } : null
}

/** The hour and minute of "HH:MM" (24-hour), or null if it isn't one. */
export function clockOf(time: string): [number, number] | null {
  const m = /^(\d{2}):(\d{2})$/.exec(time)
  if (!m) return null
  const [h, min] = [Number(m[1]), Number(m[2])]
  return h < 24 && min < 60 ? [h, min] : null
}

/** How many days after `now`'s `day` is: today 0, tomorrow 1, a weekday the next one after today
 * (1 to 7). */
function daysAhead(day: SnoozeDay, now: Date): number {
  if (day === 'today') return 0
  if (day === 'tomorrow') return 1
  const want = WEEKDAYS.indexOf(day) + 1
  const is = now.getDay() === 0 ? 7 : now.getDay()
  return (want - is + 7) % 7 || 7
}

/** `n` of `unit` after `now`, in ms: minutes and hours as they pass, days and weeks on the calendar
 * (the same time of day, whatever the clocks did in between). */
export function after(now: Date, n: number, unit: SnoozeUnit): number {
  if (unit === 'minutes') return now.getTime() + n * 60_000
  if (unit === 'hours') return now.getTime() + n * 3_600_000
  const d = new Date(now)
  d.setDate(d.getDate() + n * (unit === 'weeks' ? 7 : 1))
  return d.getTime()
}

/** When `o` ends if it's picked at `now`, in ms; null if that's passed (today, at a time gone). */
export function snoozeUntil(o: SnoozeOption, now: Date): number | null {
  if (o.kind === 'in') return after(now, o.amount, o.unit)
  const [h, m] = clockOf(o.time) ?? [9, 0]
  const at = new Date(now.getFullYear(), now.getMonth(), now.getDate() + daysAhead(o.day, now), h, m).getTime()
  return at > now.getTime() ? at : null
}

/** What `o` is called in a menu, as you'd say it: "In 15 minutes", "This evening", "Tomorrow",
 * "Next week" (Monday), "This weekend" (Saturday), "Friday". */
export function snoozeName(t: Messages, o: SnoozeOption): string {
  if (o.kind === 'in') return t.snooze.in[o.unit](o.amount)
  const hour = clockOf(o.time)?.[0] ?? 9
  const part = hour < 12 ? 'morning' : hour < 17 ? 'afternoon' : 'evening'
  if (o.day === 'today') return t.snooze.today[part]
  if (o.day === 'tomorrow') return t.snooze.tomorrow[part]
  if (o.day === 'monday') return t.snooze.nextWeek
  if (o.day === 'saturday') return t.snooze.thisWeekend
  return t.snooze.weekday(WEEKDAYS.indexOf(o.day) + 1)
}

/** Calendar days from `a`'s to `b`'s. */
export function daysBetween(a: Date, b: Date): number {
  const day = (d: Date) => Date.UTC(d.getFullYear(), d.getMonth(), d.getDate())
  return Math.round((day(b) - day(a)) / 86_400_000)
}

/** When `until` is, as a menu says it beside a name: the time if it's today (or the name says the
 * day: "Tomorrow"), with the weekday within a week ("Mon 9:00 AM"), else with the date. */
export function whenText(t: Messages, until: number, now: Date, dayNamed = false): string {
  const days = daysBetween(now, new Date(until))
  if (days === 0 || (dayNamed && days === 1)) return t.snooze.clock(until)
  if (days > 0 && days <= 7) return t.snooze.dayClock(until)
  return t.snooze.dateClock(until)
}

/** One choice in a snooze menu: its option, when it ends, and how the menu says both. */
export interface SnoozeChoice {
  option: SnoozeOption
  until: number
  name: string
  when: string
}

/** What a snooze menu offers at `now`: each option that hasn't passed, soonest first, a time offered
 * twice only once. */
export function snoozeMenu(t: Messages, options: SnoozeOption[], now: Date): SnoozeChoice[] {
  const choices: SnoozeChoice[] = []
  for (const option of options) {
    const until = snoozeUntil(option, now)
    if (until === null || choices.some((c) => c.until === until)) continue
    const dayNamed = option.kind === 'at' && (option.day === 'today' || option.day === 'tomorrow')
    choices.push({ option, until, name: snoozeName(t, option), when: whenText(t, until, now, dayNamed) })
  }
  return choices.sort((a, b) => a.until - b.until)
}

/** `options` in the order a menu lists them at `now`, soonest first; any passed (today, at a time
 * gone) after the rest, in the order they were. */
export function sortedOptions<T>(items: T[], option: (item: T) => SnoozeOption, now: Date): T[] {
  const until = (item: T) => snoozeUntil(option(item), now) ?? Number.POSITIVE_INFINITY
  return items
    .map((item, i) => ({ item, i, at: until(item) }))
    .sort((a, b) => a.at - b.at || a.i - b.i)
    .map(({ item }) => item)
}

/** A date (`year`, `month` 0–11, `day`) at "HH:MM", in ms; null if the time isn't one. */
export function at(date: { year: number; month: number; day: number }, time: string): number | null {
  const clock = clockOf(time)
  return clock && new Date(date.year, date.month, date.day, clock[0], clock[1]).getTime()
}

/** A day on the calendar. */
export interface Day {
  year: number
  /** 0–11, as Date has it. */
  month: number
  day: number
}

export const dayOf = (d: Date): Day => ({ year: d.getFullYear(), month: d.getMonth(), day: d.getDate() })
export const dateOf = (d: Day): Date => new Date(d.year, d.month, d.day)
export const sameDay = (a: Day, b: Day) => a.year === b.year && a.month === b.month && a.day === b.day

/** The weeks a calendar shows for `month` of `year`, each 7 days from `firstDay` (1 Monday … 7
 * Sunday): from the week the month starts in to the week it ends in. */
export function monthWeeks(year: number, month: number, firstDay: number): Day[][] {
  const first = new Date(year, month, 1)
  const weekday = first.getDay() === 0 ? 7 : first.getDay()
  const start = new Date(year, month, 1 - ((weekday - firstDay + 7) % 7))
  const weeks: Day[][] = []
  for (let d = start; d.getMonth() === month || weeks.length === 0 || d < first;) {
    const week: Day[] = []
    for (let i = 0; i < 7; i++) {
      week.push(dayOf(d))
      d = new Date(d.getFullYear(), d.getMonth(), d.getDate() + 1)
    }
    weeks.push(week)
  }
  return weeks
}
