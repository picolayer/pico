// Made-up languages for testing that every word is translatable: each of English's, every letter
// in an accented look-alike and a third longer, between ⟦ ⟧. Plain English left anywhere is a word
// that didn't come from a catalog; text cut short shows a missing ⟧; one written right to left
// (ar-XB) shows what doesn't turn around. What's passed in (a card's title) stays as it is.

import type { Messages } from './index'

const PLAIN = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'
const ACCENTED = 'åƀçðéƒĝĥîĵķļɱñöþǫŕšţûṽŵẋýžÅƁÇÐÉƑĜĤÎĴĶĻṀÑÖÞǪŔŠŢÛṼŴẊÝŽ'.split('')

/** Marks an argument's place while what's around it is made up, so it's left as it is. */
const OPEN = '\ue000'
const CLOSE = '\ue001'

function fake(s: string): string {
  let out = ''
  let inside = false
  for (const ch of s) {
    if (ch === OPEN) inside = true
    if (ch === CLOSE) inside = false
    const i = PLAIN.indexOf(ch)
    out += !inside && i !== -1 ? ACCENTED[i] : ch
  }
  const letters = s.replace(new RegExp(`${OPEN}\\d+${CLOSE}`, 'g'), '').length
  return `⟦${out}${' ·'.repeat(Math.ceil(letters / 6))}⟧`
}

function made(value: unknown): unknown {
  if (typeof value === 'string') return fake(value)
  if (typeof value === 'function') {
    return (...args: unknown[]) => {
      const marked = args.map((a, i) => (typeof a === 'string' ? `${OPEN}${i}${CLOSE}` : a))
      const said = fake(String((value as (...a: unknown[]) => unknown)(...marked)))
      return said.replace(new RegExp(`${OPEN}(\\d+)${CLOSE}`, 'g'), (_, i: string) => String(args[Number(i)]))
    }
  }
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, made(v)]))
  }
  return value
}

/** English, made up as `tag`. */
export function pseudo(en: Messages, tag: 'en-XA' | 'ar-XB'): Messages {
  return { ...(made(en) as Messages), tag, name: tag }
}
