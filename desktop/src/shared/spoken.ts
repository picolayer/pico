// What a screen reader says for the inbox, in the language Pico speaks: each row whole (whatever
// parts the cards show), how long ago in words, and what you did with a card. Kept apart from
// what's drawn, so a row's look and what is said for it never depend on each other.

import { type About, refName, refsOf, sourceName } from './about'
import type { Messages } from './i18n'
import { type Outcome, type RowState, type Work, going, label, whyOf } from './panel'
import { type Answer, type Card, actions, isNew, preview } from './protocol'
import { whenText } from './snooze'
import { agoSpoken } from './time'

/** What you did, in a few words: Done, or Chose “Retry”. */
export function said(t: Messages, card: Card, answer: Answer): string {
  if (answer.type === 'done') return t.cards.done
  if (answer.type === 'threat') return t.cards.reported
  return t.cards.chose(card.options.find((o) => o.id === answer.option)?.label ?? answer.option)
}

const sentence = (s: string) => s.trim().replace(/[.!?。！？]?$/, (end) => end || '.')

/** A card, as its row is said: "Unread, urgent decision: The deploy stopped. Retry, or roll back?
 * 4 minutes ago". Answered: what you did, and that ⌘Z takes it back. */
export function cardSpoken(t: Messages, card: Card, now: number): string {
  if (card.state === 'held') return t.spoken.held(card.title, said(t, card, card.answer))
  const what = t.spoken.what(t.spoken.priority[card.priority], t.spoken.kind[card.kind])
  const head = isNew(card) ? t.spoken.unread(what) : what
  const row = t.spoken.card(head, card.title, card.summary ? sentence(card.summary) : null, agoSpoken(t, card.at, now))
  if (card.state !== 'later') return row
  const until =
    card.until === undefined ? t.snooze.spoken.someday : t.snooze.spoken.until(whenText(t, card.until, new Date(now)))
  return `${sentence(until)} ${row}`
}

/** An open card, as its description is said: what it says, each fact and its tone, then what
 * you can do, each with its key; why Pico suggests one; why the last answer didn't take. */
export function cardBodySpoken(t: Messages, card: Card, about: About, problem: string | null): string {
  const tones = { ok: t.spoken.good, bad: t.spoken.problem, plain: '' }
  const where = [about.context?.name, about.project.map((p) => p.name).join(' › ')].filter(Boolean).join(', ')
  const parts = [
    ...(where ? [t.about.spokenWhere(where)] : []),
    ...about.sources.map((m) =>
      t.about.spokenFrom(t.about.by(m.name, m.conversation), sourceName(t, m.source), preview(m.text)),
    ),
    ...about.refs
      .flatMap(refsOf)
      .map((r) => t.about.spokenRef(t.about.kinds[r.kind], refName(r), r.title, t.about.states[r.state])),
    ...(about.people.length ? [t.about.spokenPeople(about.people.map((p) => p.name).join(', '))] : []),
    ...(card.summary ? [card.summary] : []),
    ...card.blocks.flatMap((b) =>
      b.type === 'text'
        ? [preview(b.text)]
        : b.facts.map((f) => `${t.spoken.fact(f.label, f.value)}${tones[f.tone ?? 'plain']}`),
    ),
    ...actions(card, t.cards.done).map((a, i) =>
      [t.spoken.action(a.label, a.primary ? t.spoken.returnKey : t.spoken.commandKey(i + 1)), a.detail]
        .filter((s) => s !== undefined)
        .flatMap((s) => s.split('\n'))
        .map(sentence)
        .join(' '),
    ),
    t.snooze.spoken.key,
  ]
  const suggested = card.options.find((o) => o.id === card.suggested)
  if (suggested && card.why) parts.push(t.cards.suggested(suggested.label, card.why))
  if (problem) parts.push(problem)
  return parts.map(sentence).join(' ')
}

/** What you said, as its row is said: “fix the flaky test”, then sending, with Pico, kept (how long
 * ago) or why it couldn't be sent; then what came of it, and the key for what you can do. */
export function requestSpoken(
  t: Messages,
  text: string,
  state: RowState,
  outcome: Outcome | null,
  now: number,
): string {
  const how = state.kind === 'kept' ? agoSpoken(t, state.at, now) : label(t, state, now)
  const row = t.spoken.request(text, how)
  if (!outcome) return row
  const words = t.work.spoken
  const { reply, failed, work } = outcome
  const parts = [
    row,
    ...(reply ? [words.replied(reply)] : []),
    ...(failed ? [t.work.failed(whyOf(t, failed)), words.retryKey] : []),
    ...work.map((w) => words.task(w.task.title, workState(t, w))),
    ...(!failed && work.some((w) => w.card?.state === 'up') ? [words.openKey] : []),
    ...(going(outcome).length > 0 ? [words.stopKey] : []),
  ]
  return parts.map(sentence).join(' ')
}

/** Where a piece of work is, in a word or two: one going that asks to do something waits for you;
 * one that can't start, for what it needs. */
export function workState(t: Messages, w: Work): string {
  if (w.task.waits) return t.agents.waits[w.task.waits.for]
  const asks = w.task.state === 'working' && w.card?.state === 'up' && w.card.kind === 'choice'
  return t.work.states[asks ? 'asking' : w.task.state]
}

/** A card arriving, said as it comes. */
export function arrivalSpoken(t: Messages, card: Card): string {
  return t.spoken.arrived(t.spoken.what(t.spoken.priority[card.priority], t.spoken.kind[card.kind]), card.title)
}
