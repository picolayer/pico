// How a card looks in the inbox (Settings → Inbox → Cards): the parts of its row, in order, left to
// right, and each type's icon, one of a set picked to read well at the size of a row. The title
// always shows; every other part can go. The card's id (c34) shows in developer mode only.

import type { CardKind } from './protocol'

export type CardPart = 'id' | 'unread' | 'priority' | 'type' | 'title' | 'summary' | 'age'
export const CARD_PARTS: CardPart[] = ['id', 'unread', 'priority', 'type', 'title', 'summary', 'age']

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

export interface CardLook {
  /** What a card shows, in order, left to right: the title always. */
  show: CardPart[]
  decision_icon: CardIcon
  note_icon: CardIcon
}

export const defaultCardLook = (): CardLook => ({
  show: [...CARD_PARTS],
  decision_icon: 'signpost',
  note_icon: 'scroll-text',
})

/** The look before the settings have come (a window's first frame). */
export const FIRST_LOOK: CardLook = defaultCardLook()

export function iconOf(look: CardLook, kind: CardKind): CardIcon {
  return kind === 'choice' ? look.decision_icon : look.note_icon
}

/** Every part, in the order Settings lists them: those shown as `show` has them, and each hidden one
 * back after the part it follows by default (first, if none does), so turned on again it's where
 * it was. */
export function arranged(show: CardPart[]): CardPart[] {
  const out = [...show]
  for (const part of CARD_PARTS) {
    if (out.includes(part)) continue
    const before = CARD_PARTS.slice(0, CARD_PARTS.indexOf(part)).findLast((p) => out.includes(p))
    out.splice(before === undefined ? 0 : out.indexOf(before) + 1, 0, part)
  }
  return out
}
