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

export type TimeUnit = 'minute' | 'hour' | 'day'

/** `n` of `unit` as short as `language` says it: "4m", "2h". */
export function short(language: string, n: number, unit: TimeUnit): string {
  return once(
    `unit ${language} ${unit}`,
    () => new Intl.NumberFormat(real(language), { style: 'unit', unit, unitDisplay: 'narrow' }),
  ).format(n)
}

/** `n` of `unit` ago in words, as `language` says it: "4 minutes ago", "yesterday"; 0 is now. */
export function ago(language: string, n: number, unit: TimeUnit | 'second'): string {
  return once(`relative ${language}`, () => new Intl.RelativeTimeFormat(real(language), { numeric: 'auto' })).format(
    -n,
    unit,
  )
}
