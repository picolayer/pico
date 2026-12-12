// What a card is about, as it shows it: its context, its project as a path (pico › desktop, a
// subproject under its project), its PRs and issues, and the people (those it names, and those
// whose messages it came from). Looked up in the view's entities by key; what isn't there is left
// out.

import type { Card, Entity, EntityOf, Message } from './protocol'

export interface About {
  context?: EntityOf<'context'>
  /** Its project, from the outermost down. */
  project: EntityOf<'project'>[]
  refs: EntityOf<'ref'>[]
  people: EntityOf<'person'>[]
  sources: Message[]
}

/** How deep a path of projects goes before it stops (a loop in what was said would never end). */
const DEEPEST = 8

export function aboutOf(card: Card, entities: ReadonlyMap<string, Entity>): About {
  const of = <T extends Entity['type']>(type: T) =>
    (card.about ?? []).map((k) => entities.get(k)).filter((e): e is EntityOf<T> => e?.type === type)
  const leaf = of('project')[0]
  const project: EntityOf<'project'>[] = []
  for (let p: Entity | undefined = leaf; p?.type === 'project' && project.length < DEEPEST;) {
    project.unshift(p)
    p = p.part_of ? entities.get(p.part_of) : undefined
  }
  const people = of('person')
  for (const m of card.sources ?? []) {
    const person = m.person ? entities.get(m.person) : undefined
    if (person?.type === 'person' && !people.some((p) => p.key === person.key)) people.push(person)
  }
  return { context: of('context')[0], project, refs: of('ref'), people, sources: card.sources ?? [] }
}

/** A person's initials, for their mark: the first letters of their first and last names. */
export function initials(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean)
  const letters = words.length > 1 ? [words[0], words[words.length - 1]] : words
  return letters.map((w) => [...w][0]?.toUpperCase() ?? '').join('')
}

/** A PR or an issue, short: #518, or its title when it has no number. */
export const refName = (r: EntityOf<'ref'>): string => (r.number === undefined ? r.title : `#${r.number}`)

/** Only web pages open from a card. */
export const isWeb = (url: string | undefined): url is string => !!url && /^https?:\/\//i.test(url)
