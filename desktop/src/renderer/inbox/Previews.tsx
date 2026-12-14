// The popup over something on a card (Preview.tsx's triggers open it), drawn by what it is: each
// kind has its own look, in peek(), to be made its own as each grows. A person: who they are. A PR or
// an issue: how it stands and what it closes (or what closes it). The message a card came from:
// who said it where, quoted. A project: its path and parts. A context: what's in it.

import type { ReactNode } from 'react'
import { useNow } from '../clock'
import { PreviewCard } from '@base-ui/react/preview-card'
import { Briefcase, FolderGit2, MessageSquareQuote } from 'lucide-react'
import { refName, sourceName } from '../../shared/about'
import type { Messages } from '../../shared/i18n'
import { type Card, type Entity, type EntityOf, type Message } from '../../shared/protocol'
import { ago } from '../../shared/time'
import { useT } from '../i18n'
import { LongText } from './LongText'
import { RefIcon } from './About'
import { LinkOut } from './LinkOut'
import { Initials, PersonPeek } from './People'
import { previewHandle } from './Preview'
import { LinkPeek, UploadPeek } from './composer/peeks'
import { attaching } from './composer/uploads'

/** What a popup has to go on. */
interface World {
  entities: ReadonlyMap<string, Entity>
  /** Every message a card in the inbox came from, by key. */
  messages: ReadonlyMap<string, Message>
  cards: Card[]
  now: number
  /** Open a person's card. */
  onPerson: (key: string) => void
}

const about = (cards: Card[], key: string) => cards.filter((c) => c.about?.includes(key)).length

/** A site's name for a link out: GitHub's, or the page's own host. */
function site(t: Messages, url: string | undefined): string {
  try {
    const host = new URL(url ?? '').hostname.replace(/^www\./, '')
    return host === 'github.com' ? sourceName(t, 'github') : host
  } catch {
    return ''
  }
}

function RefPeek(props: { r: EntityOf<'ref'>; world: World }) {
  const t = useT()
  const { r, world } = props
  const refs = (keys: string[]) =>
    keys.map((k) => world.entities.get(k)).filter((e): e is EntityOf<'ref'> => e?.type === 'ref')
  const closes = refs(r.closes ?? [])
  const closedBy = [...world.entities.values()].filter(
    (e): e is EntityOf<'ref'> => e.type === 'ref' && (e.closes ?? []).includes(r.key),
  )
  const line = (label: string, list: EntityOf<'ref'>[]) =>
    list.length > 0 && (
      <div className="peek-row">
        <span className="dim">{label}</span>
        {list.map((x) => (
          <span key={x.key} className={`ref ${x.state}`}>
            <RefIcon r={x} />
            <bdi>{refName(x)}</bdi>
          </span>
        ))}
      </div>
    )
  return (
    <>
      <div className={`peek-head ref ${r.state}`}>
        <RefIcon r={r} size={14} />
        <span className="name">
          <bdi>{r.title}</bdi>
        </span>
      </div>
      <div className="peek-row dim">
        <bdi>{[r.repo, refName(r)].filter(Boolean).join(' ')}</bdi>
        <span>{t.about.states[r.state]}</span>
        {r.checks && <span>{t.about.checks[r.checks]}</span>}
      </div>
      {line(t.preview.closes, closes)}
      {line(t.preview.closedBy, closedBy)}
      <LinkOut url={r.url} orNothing testId="preview-link">
        {t.preview.openOn(site(t, r.url))}
      </LinkOut>
    </>
  )
}

function ProjectPeek(props: { p: EntityOf<'project'>; world: World }) {
  const t = useT()
  const { p, world } = props
  const path: string[] = []
  for (let x: Entity | undefined = p; x?.type === 'project' && path.length < 8;) {
    path.unshift(x.name)
    x = x.part_of ? world.entities.get(x.part_of) : undefined
  }
  const parts = [...world.entities.values()].filter(
    (e): e is EntityOf<'project'> => e.type === 'project' && e.part_of === p.key,
  )
  return (
    <>
      <div className="peek-head">
        <FolderGit2 size={14} />
        <span className="name">
          <bdi>{path.join(' › ')}</bdi>
        </span>
      </div>
      {parts.length > 0 && (
        <div className="peek-row">
          <span className="dim">{t.preview.parts}</span>
          <bdi>{parts.map((x) => x.name).join(', ')}</bdi>
        </div>
      )}
      <div className="peek-row dim">{t.preview.cards(about(world.cards, p.key))}</div>
      <LinkOut url={p.url} orNothing testId="preview-link">
        {t.preview.openOn(site(t, p.url))}
      </LinkOut>
    </>
  )
}

function ContextPeek(props: { c: EntityOf<'context'>; world: World }) {
  const t = useT()
  return (
    <>
      <div className="peek-head">
        <Briefcase size={14} />
        <span className="name">
          <bdi>{props.c.name}</bdi>
        </span>
      </div>
      <div className="peek-row dim">{t.preview.cards(about(props.world.cards, props.c.key))}</div>
    </>
  )
}

function MessagePeek(props: { m: Message; world: World }) {
  const t = useT()
  const { m, world } = props
  const person = m.person ? world.entities.get(m.person) : undefined
  const source = sourceName(t, m.source)
  return (
    <>
      <div className="peek-head">
        {person?.type === 'person' ? <Initials person={person} /> : <MessageSquareQuote size={14} />}
        <span className="name">
          <bdi>{t.about.by(m.name, m.conversation)}</bdi>
        </span>
      </div>
      <div className="peek-row dim">
        {source}
        {m.at !== undefined && ` · ${ago(t, m.at, world.now)}`}
      </div>
      <blockquote className="peek-quote" dir="auto">
        <LongText text={m.text} />
      </blockquote>
      <LinkOut url={m.url} orNothing testId="preview-link">
        {t.about.openIn(source)}
      </LinkOut>
    </>
  )
}

/** Each kind's popup, by what it is, and what names it to a screen reader. */
function peek(key: string, world: World, t: Messages): { label: string; body: ReactNode } | null {
  // The prompt's own chips: a file attached, a link.
  if (key.startsWith('upload:')) {
    const a = attaching(key.slice('upload:'.length))
    return a ? { label: a.name, body: <UploadPeek id={a.id} /> } : null
  }
  if (key.startsWith('link:'))
    return { label: key.slice('link:'.length), body: <LinkPeek url={key.slice('link:'.length)} /> }
  const m = world.messages.get(key)
  if (m) return { label: t.about.by(m.name, m.conversation), body: <MessagePeek m={m} world={world} /> }
  const e = world.entities.get(key)
  switch (e?.type) {
    case 'person':
      return { label: e.name, body: <PersonPeek person={e} onMore={world.onPerson} /> }
    case 'ref':
      return { label: e.title, body: <RefPeek r={e} world={world} /> }
    case 'project':
      return { label: e.name, body: <ProjectPeek p={e} world={world} /> }
    case 'context':
      return { label: e.name, body: <ContextPeek c={e} world={world} /> }
    default:
      return null
  }
}

/** The popup, over whichever trigger the pointer rests on. */
export function Previews(props: Omit<World, 'now'> & { onOpenChange: (open: boolean) => void }) {
  const t = useT()
  // Read here, so only the popup draws again as the clock moves.
  const now = useNow()
  return (
    <PreviewCard.Root handle={previewHandle} onOpenChange={props.onOpenChange}>
      {({ payload }) => {
        const shown = payload ? peek(payload, { ...props, now }, t) : null
        if (!shown) return null
        return (
          <PreviewCard.Portal>
            <PreviewCard.Positioner side="bottom" align="start" sideOffset={6} className="isolate z-50">
              <PreviewCard.Popup className="preview" data-testid="preview" role="dialog" aria-label={shown.label}>
                {shown.body}
              </PreviewCard.Popup>
            </PreviewCard.Positioner>
          </PreviewCard.Portal>
        )
      }}
    </PreviewCard.Root>
  )
}
