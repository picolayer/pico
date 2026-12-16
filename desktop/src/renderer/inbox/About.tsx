// What a card is about, drawn: on its row, compact parts (its context, its project as a path, its
// PRs and issues by number, where it came from, the people as initials), each a tag of the same
// look; open, each of them in full, as the card's tabs show them: where its work is; the messages
// it came from, quoted, each with a link to where it was said; each PR and issue with how it
// stands; the people by name. Someone else's words are only ever shown as text.

import type { ReactNode } from 'react'
import {
  Check,
  CircleCheck,
  CircleDashed,
  CircleDot,
  Briefcase,
  FolderGit2,
  GitMerge,
  GitPullRequest,
  GitPullRequestClosed,
  GitPullRequestDraft,
  MessageSquareQuote,
  X,
} from 'lucide-react'
import { type About, refName, refsOf, sourceName } from '../../shared/about'
import type { CardPart, ExtPart, PeopleStyle } from '../../shared/cards'
import type { Messages } from '../../shared/i18n'
import {
  type Card,
  type Entity,
  type EntityOf,
  type FieldStyle,
  type FieldValue,
  type Message,
} from '../../shared/protocol'
import { ago } from '../../shared/time'
import { useT } from '../i18n'
import { LinkOut } from './LinkOut'
import { LongText } from './LongText'
import { Initials, PersonTrigger } from './People'
import { PreviewTrigger } from './Preview'

/** How many PRs and issues, and people, a row shows before "+2". */
const ROW_MOST = 3

/** A PR or an issue's mark, by what it is and how it stands (its colour says it again). */
export function RefIcon(props: { r: EntityOf<'ref'>; size?: number }) {
  const { r } = props
  const size = props.size ?? 12
  if (r.kind === 'issue') return r.state === 'closed' ? <CircleCheck size={size} /> : <CircleDot size={size} />
  if (r.state === 'merged') return <GitMerge size={size} />
  if (r.state === 'closed') return <GitPullRequestClosed size={size} />
  if (r.state === 'draft') return <GitPullRequestDraft size={size} />
  return <GitPullRequest size={size} />
}

function ChecksIcon(props: { checks: EntityOf<'ref'>['checks'] }) {
  if (props.checks === 'passing') return <Check className="checks passing" size={11} />
  if (props.checks === 'failing') return <X className="checks failing" size={11} />
  if (props.checks === 'pending') return <CircleDashed className="checks pending" size={11} />
  return null
}

function More(props: { n: number }) {
  const t = useT()
  return props.n > 0 ? <span className="more">{t.about.more(props.n)}</span> : null
}

/** A person as `style` says: their avatar, or a tag with their username (their full name if they
 * have none), full name or first name, their avatar in it or not. */
function Person(props: { person: EntityOf<'person'>; style: PeopleStyle }) {
  const { person, style } = props
  if (style === 'avatar')
    return (
      <PersonTrigger person={person}>
        <Initials person={person} />
      </PersonTrigger>
    )
  const named = style.replace('avatar-', '')
  const text =
    named === 'username' && person.handle
      ? `@${person.handle}`
      : named === 'first-name'
        ? person.name.trim().split(/\s+/)[0]
        : person.name
  return (
    <PersonTrigger person={person}>
      <span className="tag person">
        {style.startsWith('avatar-') && <Initials person={person} />}
        <bdi>{text}</bdi>
      </span>
    </PersonTrigger>
  )
}

/** One of a row's parts about what the card is about, or nothing if the card has none of it. */
export function aboutPart(p: CardPart, about: About, people: PeopleStyle, t: Messages): ReactNode {
  switch (p) {
    case 'context':
      return (
        about.context && (
          <PreviewTrigger target={about.context.key}>
            <span className="tag context">
              <Briefcase size={10} />
              <bdi>{about.context.name}</bdi>
            </span>
          </PreviewTrigger>
        )
      )
    case 'project':
      return (
        about.project.length > 0 && (
          <PreviewTrigger target={about.project[about.project.length - 1].key} className="preview-trigger shrinks">
            <span className="tag project">
              <FolderGit2 size={10} />
              <bdi>{about.project.map((x) => x.name).join(' › ')}</bdi>
            </span>
          </PreviewTrigger>
        )
      )
    case 'refs':
      return (
        about.refs.length > 0 && (
          <span className="refs">
            {/* An issue and the PRs that close it, together in one tag. */}
            {about.refs.slice(0, ROW_MOST).map((g) => (
              <span key={refsOf(g)[0].key} className="tag ref-group">
                {refsOf(g).map((r) => (
                  <PreviewTrigger key={r.key} target={r.key}>
                    <span className={`ref ${r.state}`}>
                      <RefIcon r={r} size={10} />
                      <bdi>{refName(r)}</bdi>
                    </span>
                  </PreviewTrigger>
                ))}
              </span>
            ))}
            <More n={about.refs.length - ROW_MOST} />
          </span>
        )
      )
    case 'source': {
      const m = about.sources[0]
      if (!m) return null
      return (
        <PreviewTrigger target={m.key} className="preview-trigger shrinks">
          <span className="tag source">
            <MessageSquareQuote size={10} />
            <bdi>{m.conversation ?? sourceName(t, m.source)}</bdi>
          </span>
        </PreviewTrigger>
      )
    }
    case 'people':
      return (
        about.people.length > 0 && (
          <span className={`people ${people}`}>
            {about.people.slice(0, ROW_MOST).map((p) => (
              <Person key={p.key} person={p} style={people} />
            ))}
            <More n={about.people.length - ROW_MOST} />
          </span>
        )
      )
    default:
      return null
  }
}

function Said(props: { m: Message; now: number }) {
  const { m } = props
  const t = useT()
  const source = sourceName(t, m.source)
  return (
    <figure className="said" data-testid="said">
      <figcaption>
        <MessageSquareQuote size={12} />
        <bdi>{t.about.by(m.name, m.conversation)}</bdi>
        <span className="dim">
          {source}
          {m.at !== undefined && ` · ${ago(t, m.at, props.now)}`}
        </span>
      </figcaption>
      <blockquote dir="auto">
        <LongText text={m.text} />
      </blockquote>
      <LinkOut url={m.url} testId="said-link" orNothing>
        {t.about.openIn(source)}
      </LinkOut>
    </figure>
  )
}

/** Where an open card's work is: its context and project, the project a link to it. */
export function Where(props: { about: About }) {
  const { about } = props
  const where = [about.context?.name, about.project.map((p) => p.name).join(' › ')].filter(Boolean)
  const leaf = about.project.at(-1)
  if (!where.length) return null
  return (
    <p className="where">
      {leaf ? <FolderGit2 size={12} /> : <Briefcase size={12} />}
      <LinkOut url={leaf?.url}>
        <bdi>{where.join(' · ')}</bdi>
      </LinkOut>
    </p>
  )
}

/** The messages an open card came from, each quoted, with a link to where it was said. */
export function SaidList(props: { about: About; now: number }) {
  return (
    <div className="said-list">
      {props.about.sources.map((m) => (
        <Said key={m.key} m={m} now={props.now} />
      ))}
    </div>
  )
}

/** An open card's PRs and issues, each with how it stands: an issue, and under it the PRs that
 * close it. */
export function RefList(props: { about: About }) {
  const t = useT()
  return (
    <ul className="ref-list" aria-label={t.about.refs}>
      {props.about.refs.map((g) => (
        <li key={refsOf(g)[0].key} className="ref-group" data-testid="ref-group">
          {refsOf(g).map((r) => (
            <div key={r.key} className={`ref ${r.state}${g.issue && r !== g.issue ? ' closes' : ''}`} data-testid="ref">
              <RefIcon r={r} size={13} />
              <LinkOut url={r.url}>
                <bdi>{refName(r)}</bdi>
              </LinkOut>
              <bdi className="ref-title">{r.title}</bdi>
              <span className="state">{t.about.states[r.state]}</span>
              {r.checks && (
                <span className="dim" title={t.about.checks[r.checks]}>
                  <ChecksIcon checks={r.checks} />
                </span>
              )}
            </div>
          ))}
        </li>
      ))}
    </ul>
  )
}

/** The people an open card is about, by name. */
export function PeopleList(props: { about: About }) {
  const t = useT()
  return (
    <ul className="people-list" aria-label={t.about.people}>
      {props.about.people.map((p) => (
        <li key={p.key}>
          <PersonTrigger person={p}>
            <Initials person={p} />
            <bdi>{p.name}</bdi>
          </PersonTrigger>
        </li>
      ))}
    </ul>
  )
}

/** An extension's field on a card, as its extension says it's drawn: a tag, text, or a bar; a link
 * if it has one. Named, under the pointer, by its extension and field. */
function ExtField(props: { value: FieldValue; style: FieldStyle; name: string }) {
  const { value } = props
  const tone = value.tone && value.tone !== 'plain' ? value.tone : ''
  const drawn =
    props.style === 'progress' ? (
      <span className={`ext-progress ${tone}`} title={props.name}>
        <span className="bar">
          <span style={{ width: `${Math.min(Math.max(value.progress ?? 0, 0), 100)}%` }} />
        </span>
        <bdi>{value.text}</bdi>
      </span>
    ) : (
      <span className={`${props.style === 'tag' ? 'tag ext' : 'ext-text'} ${tone}`} title={props.name}>
        <bdi>{value.text}</bdi>
      </span>
    )
  return (
    <LinkOut url={value.url} span className="ext-link" testId="ext-link">
      {drawn}
    </LinkOut>
  )
}

/** What an extension calls its field `name` (`ci/status`), and how it draws it. */
function specOf(name: string, entities: ReadonlyMap<string, Entity>): { label: string; style: FieldStyle } {
  const [id, field] = name.split('/')
  const e = entities.get(`extension:${id}`)
  const spec = e?.type === 'extension' ? e.fields.find((f) => f.id === field) : undefined
  return { label: `${e?.type === 'extension' ? e.name : id} · ${spec?.label ?? field}`, style: spec?.style ?? 'tag' }
}

/** An extension's part on a card's row: its field there, if it has set one. */
export function extPart(p: ExtPart, card: Card, entities: ReadonlyMap<string, Entity>): ReactNode {
  const name = p.slice(4)
  const value = card.fields && Object.hasOwn(card.fields, name) ? card.fields[name] : undefined
  if (!value) return null
  const spec = specOf(name, entities)
  return <ExtField value={value} style={spec.style} name={spec.label} />
}

/** Every extension's field on an open card, each named. */
export function ExtFields(props: { card: Card; entities: ReadonlyMap<string, Entity> }) {
  const fields = Object.entries(props.card.fields ?? {})
  if (fields.length === 0) return null
  return (
    <dl className="ext-fields" data-testid="ext-fields">
      {fields.map(([name, value]) => {
        const spec = specOf(name, props.entities)
        return (
          <div key={name}>
            <dt>
              <bdi>{spec.label}</bdi>
            </dt>
            <dd>
              <ExtField value={value} style={spec.style} name={spec.label} />
            </dd>
          </div>
        )
      })}
    </dl>
  )
}
