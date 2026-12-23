// The platform's own ways of saying numbers in a language (Intl): plural forms, and times like "4m"
// and "4 minutes ago". Each made once per language, as making one takes a while.

const cache = new Map<string, unknown>()
function once<T>(key: string, make: () => T): T {
  if (!cache.has(key)) cache.set(key, make())
  return cache.get(key) as T
}

/** The made-up test languages are spoken by the platform as the real ones they stand in for. */
const real = (language: string) => language.replace(/-X[AB]$/, '')

/** The form of a word for `n` in `language`'s ways (one, few, many…), `other` if it has no other. */
export function plural(
  language: string,
  n: number,
  forms: Partial<Record<Intl.LDMLPluralRule, string>> & { other: string },
): string {
  const rules = once(`plural ${language}`, () => new Intl.PluralRules(real(language)))
  return forms[rules.select(n)] ?? forms.other
}

type TimeUnit = 'second' | 'minute' | 'hour' | 'day'

/** `n` of `unit` as short as `language` says it: "4m", "2h". */
export function short(language: string, n: number, unit: TimeUnit): string {
  return once(
    `unit ${language} ${unit}`,
    () => new Intl.NumberFormat(real(language), { style: 'unit', unit, unitDisplay: 'narrow' }),
  ).format(n)
}

/** `n` of `unit` ago in words, as `language` says it: "4 minutes ago", "yesterday"; 0 is now. */
export function ago(language: string, n: number, unit: TimeUnit): string {
  return once(`relative ${language}`, () => new Intl.RelativeTimeFormat(real(language), { numeric: 'auto' })).format(
    -n,
    unit,
  )
}

const dates = (language: string, name: string, options: Intl.DateTimeFormatOptions) =>
  once(`date ${language} ${name}`, () => new Intl.DateTimeFormat(real(language), options))

/** A time of day, as `language` writes it: "11:24 AM". */
export function clock(language: string, at: number): string {
  return dates(language, 'clock', { hour: 'numeric', minute: '2-digit' }).format(at)
}

/** A weekday and time of day: "Mon 9:00 AM". */
export function dayClock(language: string, at: number): string {
  return dates(language, 'day clock', { weekday: 'short', hour: 'numeric', minute: '2-digit' }).format(at)
}

/** A date and time of day: "Dec 20, 9:00 AM". */
export function dateClock(language: string, at: number): string {
  return dates(language, 'date clock', { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' }).format(
    at,
  )
}

/** A date: "Dec 11, 2026". */
export function date(language: string, at: number): string {
  return dates(language, 'date', { dateStyle: 'medium' }).format(at)
}

/** A date in full, as a screen reader says a day in a calendar: "Friday, December 11, 2026". */
export function fullDate(language: string, at: number): string {
  return dates(language, 'full date', { dateStyle: 'full' }).format(at)
}

/** A month and its year, a calendar's heading: "December 2026". */
export function monthYear(language: string, at: number): string {
  return dates(language, 'month year', { month: 'long', year: 'numeric' }).format(at)
}

/** A weekday by its ISO number (1 Monday … 7 Sunday), `long` ("Friday") or `short` as a
 * calendar's heading has it. 2024-01-01 was a Monday. */
export function weekday(language: string, day: number, width: 'long' | 'short' = 'long'): string {
  const name = dates(language, `weekday ${width}`, { weekday: width }).format(new Date(2024, 0, day))
  return name.charAt(0).toLocaleUpperCase(real(language)) + name.slice(1)
}

/** The day `language`'s weeks start on: 1 Monday … 7 Sunday. */
export function firstDay(language: string): number {
  return once(`first day ${language}`, () => {
    try {
      const l = new Intl.Locale(real(language)) as Intl.Locale & {
        getWeekInfo?: () => { firstDay: number }
        weekInfo?: { firstDay: number }
      }
      return (l.getWeekInfo?.() ?? l.weekInfo)?.firstDay ?? 1
    } catch {
      return 1
    }
  })
}

/** A date and time to the second, short: "12/11/26, 12:12:58 PM". */
export function dateTime(language: string, at: number): string {
  return dates(language, 'date time', { dateStyle: 'short', timeStyle: 'medium' }).format(at)
}

const numbers = (language: string, name: string, options: Intl.NumberFormatOptions) =>
  once(`number ${language} ${name}`, () => new Intl.NumberFormat(real(language), options))

/** A whole number: "1,204". */
export const count = (language: string, n: number): string => numbers(language, 'count', {}).format(n)

/** A large number in a few characters: "1.2M". */
export const compact = (language: string, n: number): string =>
  numbers(language, 'compact', { notation: 'compact', maximumFractionDigits: 1 }).format(n)

/** `n` percent: "42%". */
export const percent = (language: string, n: number): string =>
  numbers(language, 'percent', { style: 'percent' }).format(n / 100)

/** An amount of dollars: "$1.20", "$1,204". */
export const dollars = (language: string, n: number): string =>
  numbers(language, n < 100 ? 'dollars' : 'whole dollars', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: n < 100 ? 2 : 0,
  }).format(n)
