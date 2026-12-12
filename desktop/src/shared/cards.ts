// How a card looks in the inbox (Settings → Inbox → Cards): one to three lines, each of parts in
// order, left to right, as a shell prompt is arranged, and each type's icon, one of a set picked to
// read well at the size of a row. The title always shows; every other part can go. The card's id
// (c34) shows in developer mode only. A part with nothing to show for a card (no PRs, say) takes
// no room, and a line with nothing to show none either.

import type { CardKind } from './protocol'

export type CardPart =
  | 'id'
  | 'unread'
  | 'priority'
  | 'type'
  | 'title'
  | 'summary'
  | 'age'
  | 'context'
  | 'project'
  | 'refs'
  | 'source'
  | 'people'
export const CARD_PARTS: CardPart[] = [
  'id',
  'unread',
  'priority',
  'type',
  'title',
  'summary',
  'age',
  'context',
  'project',
  'refs',
  'source',
  'people',
]

/** What spaces a line's parts out, as many as you like of each: a spacer takes all the room left
 * (what follows it goes to the end of the line, shared with any other spacer on it); a space is
 * one cell wide. */
export type Filler = 'spacer' | 'space'
export const FILLERS: Filler[] = ['spacer', 'space']
export const isFiller = (p: string): p is Filler => p === 'spacer' || p === 'space'

/** An extension's field, as a part: `ext:` and the extension's id and the field's (`ext:ci/status`). */
export type ExtPart = `ext:${string}`
export const isExt = (p: string): p is ExtPart => p.startsWith('ext:')
/** What an extension part may be called. */
export const EXT_PART = /^ext:[A-Za-z0-9_-]+\/[A-Za-z0-9_-]+$/

/** One thing on a line: a part (Pico's or an extension's), or what spaces them out. */
export type LinePart = CardPart | ExtPart | Filler

/** The most lines a card has. */
export const MAX_LINES = 3

/** What a card shows: its lines, each the parts on it, in order. */
export type CardLines = LinePart[][]

/** The icons a type of card can have, by their names in Lucide. */
export const CARD_ICONS = [
  'signpost',
  'signpost-big',
  'split',
  'git-fork',
  'milestone',
  'route',
  'waypoints',
  'scale',
  'circle-question-mark',
  'message-circle-question-mark',
  'list-checks',
  'vote',
  'gavel',
  'hand',
  'target',
  'compass',
  'lightbulb',
  'shuffle',
  'square-check',
  'thumbs-up',
  'scroll-text',
  'info',
  'sticky-note',
  'file-text',
  'notepad-text',
  'notebook-pen',
  'newspaper',
  'book-open',
  'clipboard-list',
  'bell',
  'megaphone',
  'message-square',
  'mail',
  'bookmark',
  'pin',
  'flag',
  'eye',
  'sparkles',
  'star',
  'zap',
  'circle-alert',
  'circle-dot',
  'circle',
  'inbox',
  'flame',
  'rocket',
  'hourglass',
  'feather',
  'tag',
  'quote',
] as const
export type CardIcon = (typeof CARD_ICONS)[number]

/** How a card shows its people: each their avatar (their picture, or their initials), or a tag
 * with their username, full name or first name, their avatar in it or not. */
export type PeopleStyle =
  | 'avatar'
  | 'username'
  | 'name'
  | 'first-name'
  | 'avatar-username'
  | 'avatar-name'
  | 'avatar-first-name'
export const PEOPLE_STYLES: PeopleStyle[] = [
  'avatar',
  'username',
  'name',
  'first-name',
  'avatar-username',
  'avatar-name',
  'avatar-first-name',
]

export interface CardLook {
  /** What a card shows, line by line, each left to right: the title always. */
  show: CardLines
  decision_icon: CardIcon
  note_icon: CardIcon
  people: PeopleStyle
}

export const defaultCardLook = (): CardLook => ({
  show: [
    ['id', 'unread', 'priority', 'type', 'title', 'summary', 'spacer', 'age'],
    ['context', 'project', 'refs', 'source', 'people'],
  ],
  decision_icon: 'signpost',
  note_icon: 'scroll-text',
  people: 'avatar',
})

/** The look before the settings have come (a window's first frame). */
export const FIRST_LOOK: CardLook = defaultCardLook()

export function iconOf(look: CardLook, kind: CardKind): CardIcon {
  return kind === 'choice' ? look.decision_icon : look.note_icon
}

/** A row of Settings' list of parts: a part or a filler, or where a line after the first starts. */
export type Slot = LinePart | `line${2 | 3}`

export const isPart = (s: Slot): s is LinePart => !s.startsWith('line')

/** Every part, in the order Settings lists them, each line after the first marked where it starts:
 * those shown as `show` has them, and each hidden one back after the part it follows by default
 * (first, if none does), so turned on again it's where it was; then the extensions' parts not
 * shown (`offered`), at the end. */
export function arranged(show: CardLines, offered: ExtPart[] = []): Slot[] {
  const out: Slot[] = show.flatMap((line, i) => (i === 0 ? line : [`line${i + 1}` as Slot, ...line]))
  for (const p of offered) if (!out.includes(p)) out.push(p)
  for (const part of CARD_PARTS) {
    if (out.includes(part)) continue
    const before = CARD_PARTS.slice(0, CARD_PARTS.indexOf(part)).findLast((p) => out.includes(p))
    out.splice(before === undefined ? 0 : out.indexOf(before) + 1, 0, part)
  }
  return out
}

/** The lines `slots` make, of the parts `on` says are shown. */
/** The lines `slots` make, of the parts `on` says are shown (and every filler: one that's there
 * shows). */
export function linesOf(slots: Slot[], on: (p: CardPart | ExtPart) => boolean): CardLines {
  const lines: CardLines = [[]]
  for (const s of slots) {
    if (!isPart(s)) lines.push([])
    else if (isFiller(s) || on(s)) lines[lines.length - 1].push(s)
  }
  return lines
}

/** `slots` made `n` lines: lines past it join the last kept; new ones start, empty, at the end. */
export function withLines(slots: Slot[], n: number): Slot[] {
  const out = slots.filter((s) => isPart(s) || Number(s.slice(4)) <= n)
  for (let i = 2; i <= n; i++) if (!out.includes(`line${i}` as Slot)) out.push(`line${i}` as Slot)
  return out
}
