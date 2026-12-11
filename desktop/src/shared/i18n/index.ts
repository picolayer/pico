// Pico in your language: every word it shows or says comes from a catalog, one per language, each
// the shape of English's (en.ts), so a missing or misshapen one doesn't compile. Plurals and times
// are the platform's own (Intl, format.ts), in the language's ways. The language is the one
// Settings names, or the first of macOS's preferred languages Pico has (English if none).

import { en } from './en'
import { pseudo } from './pseudo'

export { plural } from './format'

/** Every word Pico shows or says, in one language. */
export type Messages = typeof en

/** Something to say, in whichever language: an error found before the language was known (in the
 * settings themselves, say) says itself once it is. */
export type Said = (t: Messages) => string

/** An error that says itself in any language; its message, for logs, is English's. */
export class SaidError extends Error {
  constructor(readonly said: Said) {
    super(said(en))
  }
}

/** What `e` says in `t`'s language: its own words if it's a SaidError, its message if not. */
export const sayError =
  (e: unknown): Said =>
  (t) =>
    e instanceof SaidError ? e.said(t) : e instanceof Error ? e.message : String(e)

/** The languages Pico speaks, by their BCP 47 tags: English, and two made-up ones for testing that
 * every word is translatable (en-XA: accented and longer; ar-XB: the same, right to left). */
export const LANGUAGES = ['en'] as const
export const TEST_LANGUAGES = ['en-XA', 'ar-XB'] as const
export type Language = (typeof LANGUAGES)[number] | (typeof TEST_LANGUAGES)[number]

const CATALOGS: Record<Language, () => Messages> = {
  en: () => en,
  'en-XA': () => pseudo(en, 'en-XA'),
  'ar-XB': () => pseudo(en, 'ar-XB'),
}

const made = new Map<Language, Messages>()

/** The catalog for `language`, made once. */
export function messages(language: Language): Messages {
  let m = made.get(language)
  if (!m) {
    m = CATALOGS[language]()
    made.set(language, m)
  }
  return m
}

const isLanguage = (tag: string): tag is Language => Object.hasOwn(CATALOGS, tag)

/** The language to speak: `asked` (a tag, or "system"), else the first of `preferred` (macOS's,
 * most preferred first) Pico has, matched by the language alone if not by region too. */
export function resolve(asked: string, preferred: readonly string[]): Language {
  if (asked !== 'system' && isLanguage(asked)) return asked
  for (const tag of preferred) {
    if (isLanguage(tag)) return tag
    const base = tag.split('-')[0]
    const found = LANGUAGES.find((l) => l.split('-')[0] === base)
    if (found) return found
  }
  return 'en'
}

/** Which way `language` is written. */
export function direction(language: string): 'ltr' | 'rtl' {
  return ['ar', 'he', 'fa', 'ur'].includes(language.split('-')[0]) ? 'rtl' : 'ltr'
}
