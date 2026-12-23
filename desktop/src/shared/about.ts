// What a card is about, as it shows it: its context, its project as a path (pico › desktop, a
// subproject under its project), its PRs and issues, each issue together with the PRs that close
// it (those the card names, and those it doesn't), and the people (those it names, and those whose
// messages it came from). Looked up in the view's entities by key; what isn't there is left out.

import type { Card, Entity, EntityOf, Message } from './protocol'
import type { Messages } from './i18n'

type Ref = EntityOf<'ref'>

/** An issue and the PRs that close it, or a PR that closes none. */
interface RefGroup {
  issue?: Ref
  pulls: Ref[]
}

export interface About {
  context?: EntityOf<'context'>
  /** Its project, from the outermost down. */
  project: EntityOf<'project'>[]
  /** Its PRs and issues, each issue with the PRs that close it, in the order the card names them. */
  refs: RefGroup[]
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
  return { context: of('context')[0], project, refs: grouped(of('ref'), entities), people, sources: card.sources ?? [] }
}

/** Each issue's PRs (those that say they close it), worked out once for each set of entities. */
const closersOf = new WeakMap<ReadonlyMap<string, Entity>, Map<string, Ref[]>>()

function closers(entities: ReadonlyMap<string, Entity>): Map<string, Ref[]> {
  let found = closersOf.get(entities)
  if (!found) {
    found = new Map()
    for (const e of entities.values()) {
      if (e.type !== 'ref') continue
      for (const issue of e.closes ?? []) found.set(issue, [...(found.get(issue) ?? []), e])
    }
    closersOf.set(entities, found)
  }
  return found
}

/** `refs` grouped: each issue (named, or closed by a PR named) with every PR that closes it; a PR
 * that closes nothing known on its own. */
function grouped(refs: Ref[], entities: ReadonlyMap<string, Entity>): RefGroup[] {
  const groups: RefGroup[] = []
  const seen = new Set<string>()
  const issueGroup = (issue: Ref) => {
    if (seen.has(issue.key)) return
    const pulls = closers(entities).get(issue.key) ?? []
    groups.push({ issue, pulls })
    for (const r of [issue, ...pulls]) seen.add(r.key)
  }
  for (const r of refs) {
    if (r.kind === 'issue') {
      issueGroup(r)
      continue
    }
    const issues = (r.closes ?? []).map((k) => entities.get(k)).filter((e): e is Ref => e?.type === 'ref')
    for (const issue of issues) issueGroup(issue)
    if (!seen.has(r.key)) {
      groups.push({ pulls: [r] })
      seen.add(r.key)
    }
  }
  return groups
}

/** A group's PRs and issues, the issue first. */
export const refsOf = (g: RefGroup): Ref[] => (g.issue ? [g.issue, ...g.pulls] : g.pulls)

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

/** A source as it's called: Slack, GitHub, or its own name (it comes from elsewhere, so only
 * the catalog's own names count). */
export const sourceName = (t: Messages, source: string): string =>
  Object.hasOwn(t.about.sources, source) ? t.about.sources[source] : source

/** The extensions there are: their fields are parts cards can show. */
export const extensionsOf = (entities: Entity[]): EntityOf<'extension'>[] =>
  entities.filter((e): e is EntityOf<'extension'> => e.type === 'extension')
