// A person on a card, close up. Under the pointer for a moment, a popup says who they are: their
// avatar, name and role, who they are on each source, and a way to more. Clicked (or More about
// them), a card of its own: all Pico and its agents have learned of them, each fact with where it
// came from and when, and the cards in the inbox about them, any of which it opens.

import { type ReactNode, createContext, useContext, useRef, useState } from 'react'
import { PreviewCard } from '@base-ui/react/preview-card'
import { ChevronRight, ShieldAlert } from 'lucide-react'
import { initials, isWeb } from '../../shared/about'
import type { Messages } from '../../shared/i18n'
import type { Card, Entity, EntityOf } from '../../shared/protocol'
import { ago } from '../../shared/time'
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog'
import { useApi } from '../api'
import { useT } from '../i18n'

type Person = EntityOf<'person'>

/** A source as it's called: Slack, GitHub, or its own name. */
export const sourceName = (t: Messages, source: string): string => t.about.sources[source] ?? source

/** A person's avatar: their picture, or their initials while it loads or if there's none (or it
 * won't load); their name under the pointer. */
export function Initials(props: { person: Person }) {
  const { person } = props
  // The picture that wouldn't load: a new one is tried.
  const [broken, setBroken] = useState<string | null>(null)
  return (
    <span className={person.reported ? 'initials reported' : 'initials'} title={person.name}>
      {initials(person.name)}
      {isWeb(person.avatar) && person.avatar !== broken && (
        <img src={person.avatar} alt="" referrerPolicy="no-referrer" onError={() => setBroken(person.avatar ?? null)} />
      )}
    </span>
  )
}

/** The one popup every person on every card opens, told which person (by key). */
const personHandle = PreviewCard.createHandle<string>()

/** What a person on a card can do, where the inbox has given it: open their card. Without it (the
 * preview in Settings) a person is only drawn. */
export const PeopleContext = createContext<((key: string) => void) | null>(null)

/** `children`, a person on a card: their popup under the pointer, their card when clicked. */
export function PersonTrigger(props: { person: Person; children: ReactNode }) {
  const show = useContext(PeopleContext)
  if (!show) return props.children
  return (
    <PreviewCard.Trigger
      handle={personHandle}
      payload={props.person.key}
      delay={350}
      render={<span className="person-trigger" data-testid="person" data-person={props.person.key} />}
      onMouseDown={(e) => e.preventDefault()}
      onClick={(e) => {
        e.stopPropagation()
        show(props.person.key)
      }}
    >
      {props.children}
    </PreviewCard.Trigger>
  )
}

const firstName = (p: Person) => p.name.trim().split(/\s+/)[0]

/** Who they are on each source, each a link to their page there. */
function Accounts(props: { person: Person }) {
  const t = useT()
  const api = useApi()
  const accounts = props.person.accounts ?? []
  if (accounts.length === 0) return null
  return (
    <ul className="accounts">
      {accounts.map((a) => (
        <li key={`${a.source}:${a.handle}`}>
          <span className="dim">{sourceName(t, a.source)}</span>
          {isWeb(a.url) ? (
            <button
              type="button"
              className="link"
              tabIndex={-1}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => api.openLink(a.url as string)}
            >
              <bdi>@{a.handle}</bdi>
            </button>
          ) : (
            <bdi>@{a.handle}</bdi>
          )}
        </li>
      ))}
    </ul>
  )
}

/** That they've been reported as a threat, and how often. */
function Reported(props: { n: number }) {
  const t = useT()
  return (
    <div className="reported-note" data-testid="reported">
      <ShieldAlert size={12} />
      {t.person.reported(props.n)}
    </div>
  )
}

function Who(props: { person: Person; large?: boolean }) {
  const { person } = props
  return (
    <div className={props.large ? 'who large' : 'who'}>
      <Initials person={person} />
      <div>
        <div className="name">
          <bdi>{person.name}</bdi>
        </div>
        {person.title && (
          <div className="dim">
            <bdi>{person.title}</bdi>
          </div>
        )}
        {!!person.reported && <Reported n={person.reported} />}
      </div>
    </div>
  )
}

/** The popup over a person, under the pointer. */
export function PersonPreview(props: { entities: ReadonlyMap<string, Entity>; onMore: (key: string) => void }) {
  const t = useT()
  return (
    <PreviewCard.Root handle={personHandle}>
      {({ payload }) => {
        const person = payload ? props.entities.get(payload) : undefined
        if (person?.type !== 'person') return null
        return (
          <PreviewCard.Portal>
            <PreviewCard.Positioner side="bottom" align="start" sideOffset={6} className="isolate z-50">
              <PreviewCard.Popup
                className="person-preview"
                data-testid="person-preview"
                role="dialog"
                aria-label={person.name}
              >
                <Who person={person} />
                <Accounts person={person} />
                <button
                  type="button"
                  className="more-about"
                  data-testid="person-more"
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => props.onMore(person.key)}
                >
                  {t.person.more(firstName(person))}
                  <ChevronRight size={12} />
                </button>
              </PreviewCard.Popup>
            </PreviewCard.Positioner>
          </PreviewCard.Portal>
        )
      }}
    </PreviewCard.Root>
  )
}

/** A person's own card: all that's known of them, and the cards about them. */
export function PersonDialog(props: {
  person: Person | null
  cards: Card[]
  now: number
  onClose: () => void
  onOpenCard: (key: string) => void
  finalFocus: React.RefObject<HTMLInputElement | null>
}) {
  const t = useT()
  const { person } = props
  const facts = person?.facts ?? []
  // Opened, the keyboard is on the card itself, not its first link.
  const top = useRef<HTMLDivElement>(null)
  return (
    <Dialog open={person !== null} onOpenChange={(open) => !open && props.onClose()}>
      <DialogContent
        close={t.person.close}
        className="person-dialog"
        data-testid="person-dialog"
        initialFocus={top}
        finalFocus={props.finalFocus}
      >
        {person && (
          <>
            <DialogTitle className="sr-only">{person.name}</DialogTitle>
            <div ref={top} tabIndex={-1} className="outline-none">
              <Who person={person} large />
            </div>
            <Accounts person={person} />
            <section>
              <h3>{t.person.learned}</h3>
              {facts.length > 0 ? (
                <dl className="learned" data-testid="learned">
                  {facts.map((f, i) => (
                    <div key={i}>
                      <dt>
                        <bdi>{f.label}</bdi>
                      </dt>
                      <dd>
                        <bdi>{f.value}</bdi>
                        {(f.source || f.at !== undefined) && (
                          <span className="dim">
                            {[f.source && sourceName(t, f.source), f.at !== undefined && ago(t, f.at, props.now)]
                              .filter(Boolean)
                              .join(' · ')}
                          </span>
                        )}
                      </dd>
                    </div>
                  ))}
                </dl>
              ) : (
                <p className="dim">{t.person.nothingYet(firstName(person))}</p>
              )}
            </section>
            {props.cards.length > 0 && (
              <section>
                <h3>{t.person.cards}</h3>
                <ul className="person-cards">
                  {props.cards.map((c) => (
                    <li key={c.key}>
                      <button
                        type="button"
                        className="link"
                        data-testid="person-card"
                        onClick={() => props.onOpenCard(c.key)}
                      >
                        <bdi>{c.title}</bdi>
                      </button>
                    </li>
                  ))}
                </ul>
              </section>
            )}
          </>
        )}
      </DialogContent>
    </Dialog>
  )
}
