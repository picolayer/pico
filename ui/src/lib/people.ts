// Who people are: Slack's directory as the daemon keeps it (GET /v1/people), and how cards name
// them. The daemon's `people::find` does the same.

import type { Person } from './api/types/Person'

/** The person `who` names: their name, Slack handle or GitHub login (any case, `@` or not), or a
 * word of a name only one of them has ("Nadir" for Mohamed Nadir Rhazi). */
export function findPerson(all: readonly Person[], who: string): Person | null {
  const w = who.trim().replace(/^@/, '').toLowerCase()
  if (!w) return null
  const same = (s: string | null | undefined) => !!s && s.toLowerCase() === w
  const exact = all.find((p) => same(p.name) || same(p.display_name) || same(p.slack_handle) || same(p.github))
  if (exact) return exact
  // One word of a name only one has: a first name, or a middle name they go by.
  const with_ = all.filter((p) => words(p.name).includes(w))
  return with_.length === 1 && w.length >= 3 ? with_[0]! : null
}

const words = (name: string) => name.toLowerCase().split(/\s+/).filter(Boolean)

/** A way a card's text may name someone: `text` means `name`. `exact`: only as written (a first
 * name, capitalised, not opening the text), so "Mark PR ready" isn't Mark. */
export type Alias = { text: string; name: string; exact: boolean }

/** How text may name everyone: their whole name, @handle, and their first name when only one has
 * it; and `names` (from cards) as they are. */
export function aliases(directory: readonly Person[], names: readonly string[]): Alias[] {
  const out: Alias[] = []
  const count = new Map<string, number>()
  for (const p of directory) for (const w of new Set(words(p.name))) count.set(w, (count.get(w) ?? 0) + 1)
  for (const p of directory) {
    out.push({ text: p.name, name: p.name, exact: false })
    if (p.display_name) out.push({ text: p.display_name, name: p.name, exact: p.display_name.length < 3 || !/\s/.test(p.display_name) })
    if (p.slack_handle) out.push({ text: `@${p.slack_handle}`, name: p.name, exact: false })
    const parts = p.name.split(/\s+/).filter(Boolean)
    if (parts.length > 1) {
      for (const part of parts) {
        if (part.length >= 3 && count.get(part.toLowerCase()) === 1) out.push({ text: capitalised(part), name: p.name, exact: true })
      }
    }
  }
  const known = new Set(directory.map((p) => p.name))
  for (const n of names) if (!known.has(n)) out.push({ text: n, name: n, exact: false })
  return out
}

/** "RHAZI" → "Rhazi": how a name is written in a sentence. */
const capitalised = (w: string) => (w === w.toUpperCase() ? w.charAt(0) + w.slice(1).toLowerCase() : w)

/** Initials for a person with no photo: "NA" for Nadir Akhmetov. */
export function initials(name: string): string {
  const words = name.split(/\s+/).filter(Boolean)
  return ((words[0]?.[0] ?? '') + (words.length > 1 ? (words.at(-1)?.[0] ?? '') : '')).toUpperCase() || '?'
}
