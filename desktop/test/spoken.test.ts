import { describe, expect, it } from 'vitest'
import { type About, aboutOf } from '../src/shared/about'
import type { Outcome } from '../src/shared/panel'
import type { Card, Entity } from '../src/shared/protocol'
import { messages } from '../src/shared/i18n'
import { arrivalSpoken, cardBodySpoken, cardSpoken, requestSpoken } from '../src/shared/spoken'
import { agoSpoken } from '../src/shared/time'
import { card as aCard, task } from './fixtures'

const en = messages('en')

const NOW = 1_800_000_000_000
/** A card about nothing, from nothing. */
const NOTHING: About = { project: [], refs: [], people: [], sources: [] }

const card = (over: Partial<Card> = {}) => aCard({ at: NOW - 4 * 60_000, ...over })

describe('what a screen reader says for the inbox', () => {
  it('says how long ago in words', () => {
    expect(agoSpoken(en, NOW - 20_000, NOW)).toBe('now')
    expect(agoSpoken(en, NOW - 4 * 60_000, NOW)).toBe('4 minutes ago')
    expect(agoSpoken(en, NOW - 2 * 3_600_000, NOW)).toBe('2 hours ago')
    expect(agoSpoken(en, NOW - 86_400_000, NOW)).toBe('yesterday')
  })

  it('says a card whole: unread, how soon, its type, its title and line, how long ago', () => {
    expect(cardSpoken(en, card(), NOW)).toBe(
      'Unread, urgent decision: The deploy stopped. Retry, or roll back? 4 minutes ago',
    )
    expect(cardSpoken(en, card({ new: false, kind: 'note', priority: 'p2', summary: undefined }), NOW)).toBe(
      'Medium-priority note: The deploy stopped. 4 minutes ago',
    )
  })

  it('says a snoozed card as snoozed first, and until when', () => {
    const until = new Date(NOW + 3 * 3_600_000)
    const later = cardSpoken(en, card({ state: 'later', until: until.getTime() } as Partial<Card>), NOW)
    expect(later).toMatch(/^Snoozed until .*\d:\d\d.*\. Urgent decision: The deploy stopped\. /)
    expect(cardSpoken(en, card({ state: 'later' } as Partial<Card>), NOW)).toBe(
      'Snoozed until you bring it back. Urgent decision: The deploy stopped. Retry, or roll back? 4 minutes ago',
    )
  })

  it('says what you did with an answered card, and that ⌘Z takes it back', () => {
    const held = card({ state: 'held', answer: { type: 'chose', option: 'b' }, until: NOW + 5000 } as Partial<Card>)
    expect(cardSpoken(en, held, NOW)).toBe('The deploy stopped: Chose “Roll back”. Command Z undoes it.')
  })

  it("describes an open card: what it says, each fact's tone, then each action's key", () => {
    const open = card({
      suggested: 'r',
      why: 'The migration is idempotent',
      blocks: [
        { type: 'text', text: 'Step 3 failed on a lock' },
        {
          type: 'facts',
          facts: [
            { label: 'Step', value: '3 of 5', tone: 'bad' },
            { label: 'Tests', value: 'passed', tone: 'ok' },
          ],
        },
      ],
    })
    expect(cardBodySpoken(en, open, NOTHING, null)).toBe(
      'Retry, or roll back? Step 3 failed on a lock. Step: 3 of 5, a problem. Tests: passed, good. Retry: Return. ' +
        'Roll back: Command 2. Command S snoozes it. Suggested: Retry. The migration is idempotent.',
    )
    expect(
      cardBodySpoken(en, card({ kind: 'note', summary: undefined, options: [] }), NOTHING, 'The hub is away'),
    ).toBe('Done: Return. Command S snoozes it. The hub is away.')
  })

  it('says what an open card is about first: where, the messages it came from, its PRs and issues, the people', () => {
    const c = card({
      kind: 'note',
      summary: undefined,
      options: [],
      about: ['context:work', 'project:app/ingest', 'ref:518', 'person:sam'],
      sources: [
        {
          key: 'm3',
          source: 'slack',
          conversation: '#mobile',
          name: 'Sam Ortiz',
          person: 'person:sam',
          text: 'Can it wait?',
        },
      ],
    })
    const entities = new Map<string, Entity>(
      (
        [
          { key: 'context:work', type: 'context', name: 'Work' },
          { key: 'project:app', type: 'project', name: 'app' },
          { key: 'project:app/ingest', type: 'project', name: 'ingest', part_of: 'project:app' },
          { key: 'ref:518', type: 'ref', kind: 'pull', title: 'Retry jobs', state: 'merged', number: 518 },
          { key: 'person:sam', type: 'person', name: 'Sam Ortiz' },
        ] satisfies Entity[]
      ).map((e) => [e.key, e]),
    )
    expect(cardBodySpoken(en, c, aboutOf(c, entities), null)).toBe(
      'In Work, app › ingest. From Sam Ortiz in #mobile on Slack: “Can it wait?”. ' +
        'Pull request #518, Retry jobs: Merged. People: Sam Ortiz. Done: Return. Command S snoozes it.',
    )
  })

  it('says what you said, and where it stands', () => {
    expect(requestSpoken(en, 'fix the test', { kind: 'sending' }, null, NOW)).toBe('You said “fix the test”, sending')
    expect(
      requestSpoken(
        en,
        'fix the test',
        { kind: 'failed', why: { code: 'unreachable', message: 'fetch failed' } },
        null,
        NOW,
      ),
    ).toBe("You said “fix the test”, couldn't send: the hub isn't answering")
    expect(requestSpoken(en, 'fix the test', { kind: 'kept', at: NOW - 3_600_000 }, null, NOW)).toBe(
      'You said “fix the test”, 1 hour ago',
    )
  })

  it('says what came of it: where its work is, why it went wrong, and the key for what you can do', () => {
    const kept = { kind: 'kept', at: NOW } as const
    const say = (over: Partial<Outcome>) =>
      requestSpoken(en, 'fix the test', kept, { reply: null, failed: null, work: [], ...over }, NOW)
    expect(say({ reply: 'Which test?' })).toBe('You said “fix the test”, now. Pico: Which test?')
    expect(say({ work: [{ task: task(), card: null }] })).toBe(
      'You said “fix the test”, now. Fix the test: working. Command period stops it.',
    )
    // Going, but it asks to do something first.
    expect(say({ work: [{ task: task(), card: card() }] })).toBe(
      'You said “fix the test”, now. Fix the test: waiting for you. Return opens its card. Command period stops it.',
    )
    expect(say({ work: [{ task: task({ state: 'done' }), card: null }] })).toBe(
      'You said “fix the test”, now. Fix the test: done.',
    )
    expect(say({ failed: { code: 'signed_out', message: 'not logged in' } })).toBe(
      "You said “fix the test”, now. Couldn't do it: Claude Code isn't signed in: run claude in a terminal, " +
        'and sign in there. Return tries again.',
    )
    // What only the hub knows, such as when usage is back, in its own words.
    expect(say({ failed: { code: 'out_of_usage', message: 'Claude is out of usage until 2:10am' } })).toContain(
      'out of usage until 2:10am',
    )
  })

  it("says each option's detail after its key", () => {
    const c = card({ options: [{ id: 'q', label: 'The quick way', detail: 'Changes one line\n+ done today' }] })
    expect(cardBodySpoken(en, c, aboutOf(c, new Map()), null)).toContain(
      'The quick way: Command 1. Changes one line. + done today.',
    )
  })

  it('says a card arriving', () => {
    expect(arrivalSpoken(en, card({ priority: 'p1', kind: 'note' }))).toBe('New high-priority note: The deploy stopped')
  })
})
