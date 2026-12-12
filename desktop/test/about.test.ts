import { describe, expect, it } from 'vitest'
import { aboutOf, refsOf, sourceName } from '../src/shared/about'
import { messages } from '../src/shared/i18n'
import type { Card, Entity } from '../src/shared/protocol'

const ref = (n: number, kind: 'pull' | 'issue', closes?: number[]): Entity => ({
  key: `ref:${n}`,
  type: 'ref',
  kind,
  title: `${kind} ${n}`,
  state: 'open',
  number: n,
  closes: closes?.map((c) => `ref:${c}`),
})
const entities = new Map(
  [
    ref(512, 'issue'),
    ref(518, 'pull', [512]),
    ref(519, 'pull', [512]),
    ref(527, 'issue'),
    ref(530, 'pull', [527, 512]),
    ref(600, 'pull'),
  ].map((e) => [e.key, e]),
)
const about = (...refs: number[]) =>
  aboutOf({ key: 'c1', about: refs.map((n) => `ref:${n}`) } as Card, entities).refs.map((g) =>
    refsOf(g).map((r) => r.number),
  )

describe('the PRs and issues a card is about', () => {
  it('shows each issue with every PR that closes it, named on the card or not', () => {
    expect(about(512)).toEqual([[512, 518, 519, 530]])
    expect(about(518)).toEqual([[512, 518, 519, 530]])
    expect(about(518, 512, 519)).toEqual([[512, 518, 519, 530]])
  })

  it('shows a PR that closes two issues with each, and one that closes none on its own', () => {
    expect(about(530)).toEqual([
      [527, 530],
      [512, 518, 519, 530],
    ])
    expect(about(600, 527)).toEqual([[600], [527, 530]])
  })
})

describe('a source by name', () => {
  it("is the catalog's name for it, or its own, never an object's", () => {
    const t = messages('en')
    expect(sourceName(t, 'slack')).toBe('Slack')
    expect(sourceName(t, 'linear')).toBe('linear')
    expect(sourceName(t, 'constructor')).toBe('constructor')
  })
})
