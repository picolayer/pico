// What a screen reader says for the inbox: each row whole (whatever parts the cards show), how long
// ago in words, and what you did with a card. Pico's own words, kept apart so a row's look and what
// is said for it never depend on each other.

import type { RowState } from './panel'
import { type Answer, type Card, type CardKind, type Priority, actions, isNew } from './protocol'

const PRIORITY: Record<Priority, string> = {
  p0: 'Urgent',
  p1: 'High-priority',
  p2: 'Medium-priority',
  p3: 'Low-priority',
}

const KIND: Record<CardKind, string> = { choice: 'decision', note: 'note' }

/** Made once, when first needed: every row says how long ago, and making one takes a while. */
let made: Intl.RelativeTimeFormat | undefined
const words = () => (made ??= new Intl.RelativeTimeFormat('en', { numeric: 'auto' }))

/** How long ago, in words: "now", "4 minutes ago", "2 hours ago", "yesterday". */
export function agoSpoken(at: number, now: number): string {
  const s = Math.floor(Math.max(0, now - at) / 1000)
  if (s < 60) return words().format(0, 'second')
  if (s < 3600) return words().format(-Math.floor(s / 60), 'minute')
  if (s < 86_400) return words().format(-Math.floor(s / 3600), 'hour')
  return words().format(-Math.floor(s / 86_400), 'day')
}

/** What you did, in a few words: Done, or Chose “Retry”. */
export function said(card: Card, answer: Answer): string {
  if (answer.type === 'done') return 'Done'
  return `Chose “${card.options.find((o) => o.id === answer.option)?.label ?? answer.option}”`
}

/** A card, as its row is said: "Unread, urgent decision: The deploy stopped. Retry, or roll back?
 * 4 minutes ago". Answered: what you did, and that ⌘Z takes it back. */
export function cardSpoken(card: Card, now: number): string {
  if (card.state === 'held') return `${card.title}: ${said(card, card.answer)}. Command Z undoes it.`
  const what = `${PRIORITY[card.priority]} ${KIND[card.kind]}`
  const head = isNew(card) ? `Unread, ${what.toLowerCase()}` : what
  const summary = card.summary ? ` ${card.summary.replace(/[.!?]?$/, (end) => end || '.')}` : ''
  return `${head}: ${card.title}.${summary} ${agoSpoken(card.at, now)}`
}

/** An open card, as its description is said: what it says, each fact and its tone, then what
 * you can do, each with its key; why Pico suggests one; why the last answer didn't take. */
export function cardBodySpoken(card: Card, problem: string | null): string {
  const sentence = (t: string) => t.trim().replace(/[.!?]?$/, (end) => end || '.')
  const tones = { ok: ', good', bad: ', a problem', plain: '' }
  const said = [
    ...(card.summary ? [card.summary] : []),
    ...card.blocks.flatMap((b) =>
      b.type === 'text' ? [b.text] : b.facts.map((f) => `${f.label}: ${f.value}${tones[f.tone ?? 'plain']}`),
    ),
    ...actions(card).map((a, i) => `${a.label}: ${a.primary ? 'Return' : `Command ${i + 1}`}`),
  ]
  const suggested = card.options.find((o) => o.id === card.suggested)
  if (suggested && card.why) said.push(`Suggested: ${suggested.label}. ${card.why}`)
  if (problem) said.push(problem)
  return said.map(sentence).join(' ')
}

/** What you said, as its row is said: “fix the flaky test”, then sending, kept (how long ago) or
 * why it couldn't be sent. */
export function requestSpoken(text: string, state: RowState, now: number): string {
  const how =
    state.kind === 'sending'
      ? 'sending'
      : state.kind === 'failed'
        ? `couldn't send: ${state.why}`
        : agoSpoken(state.at, now)
  return `You said “${text}”, ${how}`
}

/** A card arriving, said as it comes. */
export function arrivalSpoken(card: Card): string {
  return `New ${PRIORITY[card.priority].toLowerCase()} ${KIND[card.kind]}: ${card.title}`
}
