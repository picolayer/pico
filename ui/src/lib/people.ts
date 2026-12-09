// Who people are: Slack's directory as the daemon keeps it (GET /v1/people), and how cards name
// them. The daemon's `people::find` does the same.

import type { Person } from './api/types/Person'

/** The person `who` names: their name, Slack handle or GitHub login (any case, `@` or not), or a
 * first name only one of them has. */
export function findPerson(all: readonly Person[], who: string): Person | null {
  const w = who.trim().replace(/^@/, '').toLowerCase()
  if (!w) return null
  const same = (s: string | null | undefined) => !!s && s.toLowerCase() === w
  const exact = all.find((p) => same(p.name) || same(p.slack_handle) || same(p.github))
  if (exact) return exact
  const firsts = all.filter((p) => p.name.split(/\s+/)[0]?.toLowerCase() === w)
  return firsts.length === 1 ? firsts[0]! : null
}

/** A way a card's text may name someone: `text` means `name`. `exact`: only as written (a first
 * name, capitalised, not opening the text), so "Mark PR ready" isn't Mark. */
export type Alias = { text: string; name: string; exact: boolean }

/** How text may name everyone: their whole name, @handle, and their first name when only one has
 * it; and `names` (from cards) as they are. */
export function aliases(directory: readonly Person[], names: readonly string[]): Alias[] {
  const out: Alias[] = []
  const firsts = new Map<string, number>()
  for (const p of directory) {
    const f = p.name.split(/\s+/)[0]?.toLowerCase()
    if (f) firsts.set(f, (firsts.get(f) ?? 0) + 1)
  }
  for (const p of directory) {
    out.push({ text: p.name, name: p.name, exact: false })
    if (p.slack_handle) out.push({ text: `@${p.slack_handle}`, name: p.name, exact: false })
    const first = p.name.split(/\s+/)[0]
    if (first && first !== p.name && firsts.get(first.toLowerCase()) === 1 && first.length >= 3) {
      out.push({ text: first, name: p.name, exact: true })
    }
  }
  const known = new Set(directory.map((p) => p.name))
  for (const n of names) if (!known.has(n)) out.push({ text: n, name: n, exact: false })
  return out
}

/** Initials for a person with no photo: "NA" for Nadir Akhmetov. */
export function initials(name: string): string {
  const words = name.split(/\s+/).filter(Boolean)
  return ((words[0]?.[0] ?? '') + (words.length > 1 ? (words.at(-1)?.[0] ?? '') : '')).toUpperCase() || '?'
}
