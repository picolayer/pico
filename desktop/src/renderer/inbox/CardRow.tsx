// A card in the inbox. Closed, it's one to three lines of what Settings says it shows, in its
// order: a dot while it's new, how soon it needs you (Linear's marks), its type's icon, its title,
// its line, how long it's been up; what it's about (its context and project, PRs and issues, where
// it came from, the people: About.tsx). A line with nothing to show takes no room. Open, what it's
// about in full, what it says (text, facts) and what you can do, each with its key:
// Return the suggested option (a note's Done), ⌘1–⌘9 any. Answered, it folds into one line saying
// what you did, with Undo, a fuse running down until the answer counts and it goes. Under the
// pointer, buttons at its end: report it as a threat, snooze it (Snooze.tsx), done with it;
// snoozed (with Show snoozed), it's faint and says when it comes back where its age was. In
// developer mode its id is one of its parts (c34: what hub.db's event 34 put up), with how much
// feedback it has had; a button first among the others leaves more (Feedback.tsx); open, it says
// its seq, when it went up and where it stands.
//
// To a screen reader its head is an option in the inbox's list, said whole (shared/spoken.ts)
// whatever parts it shows; open, it's described by what it says and the keys for what you can do.
// What's drawn (the parts, the body and its buttons, Undo) is for the eyes and the pointer: the
// keys are in the prompt, and so the list holds nothing a screen reader could get lost in.

import {
  type CSSProperties,
  Fragment,
  type MouseEvent,
  type ReactNode,
  memo,
  useLayoutEffect,
  useRef,
  useState,
} from 'react'
import { type About, aboutOf, refsOf } from '../../shared/about'
import {
  AlarmClock,
  Check,
  CircleAlert,
  CornerDownLeft,
  GitPullRequest,
  Info,
  MessageSquare,
  MessageSquareQuote,
  ShieldAlert,
  Users,
} from 'lucide-react'
import { type CardLook, type LinePart, iconOf, isExt, isFiller } from '../../shared/cards'
import { type Answer, type Card, type Entity, type Fact, actions, isNew } from '../../shared/protocol'
import { whenText } from '../../shared/snooze'
import { cardBodySpoken, cardSpoken, said } from '../../shared/spoken'
import { ago } from '../../shared/time'
import { Button } from '../components/ui/button'
import { ToggleGroup, ToggleGroupItem } from '../components/ui/toggle-group'
import { useNow } from '../clock'
import { useT } from '../i18n'
import { LongText } from './LongText'
import { cardButton } from './card-button'
import { ExtFields, PeopleList, RefList, SaidList, Where, aboutPart, extPart } from './About'
import { FeedbackButton } from './Feedback'
import { PriorityIcon, TypeIcon } from './icons'
import { SnoozeButton } from './Snooze'

/** The parts that are marks, not words: first on a card's first line, they're a column of their own. */
const MARKS: ReadonlySet<LinePart> = new Set(['id', 'unread', 'priority', 'type', 'space'])

/** Drawn again only when what it shows changes: its card, how cards look, picked or open, the
 * time, a problem. */
export const CardRow = memo(function CardRow(props: {
  /** Its element's id, for the prompt to say which row is picked. */
  id: string
  card: Card
  look: CardLook
  /** What cards are about, by key (the view's entities). */
  entities: ReadonlyMap<string, Entity>
  /** How many rows there are, and which this is (from 1), for a screen reader: only those in
   * sight are made. */
  size: number
  at: number
  selected: boolean
  open: boolean
  /** Why the last thing you did with it didn't take. */
  problem: string | null
  /** Developer mode: its id shows, and how much feedback it has had. */
  developer?: boolean
  feedback?: number
  onToggle: (card: Card) => void
  onAnswer: (card: Card, answer: Answer) => void
  onUndo: (card: Card) => void
}) {
  const { card, open } = props
  const t = useT()
  // Its own clock, not the inbox's: a row is drawn again as its age moves on, not as others change.
  const now = useNow()
  // The picked card's buttons can open from the keyboard (⌘S), without the pointer: measured then too.
  const top = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    if (props.selected && top.current) markCovered(top.current)
  }, [props.selected])
  const classes = [
    'card',
    props.selected && 'selected',
    open && 'open',
    card.state === 'held' && 'held',
    card.state === 'later' && 'later',
  ]
  const stop = (f: () => void) => (e: MouseEvent) => {
    e.stopPropagation()
    f()
  }
  const held = card.state === 'held'
  const summary = !held && !open && card.summary ? card.summary : null
  const about = aboutOf(card, props.entities)
  const part = (p: LinePart): ReactNode => {
    switch (p) {
      case 'spacer':
        return <span className="spacer" />
      case 'space':
        return <span className="space" />
      case 'id':
        return (
          props.developer && (
            <code className="dev-id" data-testid="dev-id" translate="no">
              {card.key}
              {(props.feedback ?? 0) > 0 && (
                <span className="dev-feedback" data-testid="dev-feedback">
                  <MessageSquare size={10} />
                  {props.feedback}
                </span>
              )}
            </code>
          )
        )
      case 'unread':
        return isNew(card) && <span className="new" />
      case 'priority':
        return <PriorityIcon level={card.priority} className="priority" />
      case 'type':
        return <TypeIcon icon={iconOf(props.look, card.kind)} className="lead" size={14} />
      case 'title':
        return (
          <>
            <span className="text" dir="auto">
              {card.title}
            </span>
            {card.state === 'held' ? (
              <>
                <span className="outcome">{said(t, card, card.answer)}</span>
                <span
                  className="undo"
                  data-testid="undo"
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={stop(() => props.onUndo(card))}
                >
                  {t.cards.undo}
                </span>
                <Fuse key={card.until} until={card.until} />
              </>
            ) : null}
          </>
        )
      case 'summary':
        return (
          summary && (
            <span className="summary" dir="auto">
              {summary}
            </span>
          )
        )
      case 'age':
        if (card.state === 'later') {
          return (
            <span className="status" data-testid="snoozed-until">
              <AlarmClock size={11} />
              {card.until === undefined ? t.snooze.someday : whenText(t, card.until, new Date(now))}
            </span>
          )
        }
        return !held && <span className="status">{ago(t, card.at, now)}</span>
      default:
        return isExt(p) ? extPart(p, card, props.entities) : aboutPart(p, about, props.look.people, t)
    }
  }
  // Each line's parts that have something to show, and the lines that have any part to (spacing
  // alone isn't something; the title's line always has).
  const shows = (node: ReactNode) => node !== null && node !== false && node !== undefined
  const lines = props.look.show
    .map((line) => line.map((p, i) => [`${p}-${i}`, p, part(p)] as const).filter(([, , node]) => shows(node)))
    .filter((line) => line.some(([, p]) => !isFiller(p)))
  const [line0 = [], ...rest] = lines
  const marks = line0.findIndex(([, p]) => !MARKS.has(p))
  const lead = marks === -1 ? line0 : line0.slice(0, marks)
  const first = marks === -1 ? [] : line0.slice(marks)
  const body = `${props.id}-body`
  const showsBody = open && card.state === 'up'
  return (
    <div
      className={classes.filter(Boolean).join(' ')}
      data-testid="card"
      data-key={card.key}
      data-state={card.state}
      data-new={isNew(card) || undefined}
      role="none"
    >
      {/* Its first row: the head, and its buttons over the head's end, centred on it. */}
      <div ref={top} className="card-top" role="none" onPointerEnter={(e) => markCoveredSoon(e.currentTarget)}>
        <div
          className="card-head"
          id={props.id}
          role="option"
          aria-selected={props.selected}
          aria-setsize={props.size}
          aria-posinset={props.at}
          aria-describedby={showsBody ? body : undefined}
          onClick={card.state === 'up' ? () => props.onToggle(card) : undefined}
        >
          <span className="sr-only">{cardSpoken(t, card, now)}</span>
          {showsBody && (
            <span id={body} hidden>
              {cardBodySpoken(t, card, about, props.problem)}
            </span>
          )}
          {/* The marks first on the first line (id, dot, priority, type) in a column of their
            own, so the title and every line under it start at one edge. */}
          {lead.length > 0 && (
            <span className="lead-parts" aria-hidden>
              {lead.map(([key, , node]) => (
                <Fragment key={key}>{node}</Fragment>
              ))}
            </span>
          )}
          {[first, ...rest].map((line, i) => (
            <span key={i} className={i === 0 ? 'parts' : 'parts more-line'} aria-hidden>
              {line.map(([key, , node]) => (
                <Fragment key={key}>{node}</Fragment>
              ))}
            </span>
          ))}
        </div>
        {/* Beside its option, not in it: an option holds nothing else a screen reader could reach
          (⌘S is said with the card). */}
        <div className="card-buttons" role="none">
          {props.developer && <FeedbackButton cardKey={card.key} />}
          {card.state === 'up' && (
            // Someone trying to steer Pico through what they said (a prompt injection, say): the
            // card goes, held a moment for Undo, and whoever said it is reported.
            <button
              type="button"
              {...cardButton({
                className: 'threat-button',
                testId: 'threat',
                title: t.cards.report,
                onClick: () => props.onAnswer(card, { type: 'threat' }),
              })}
            >
              <ShieldAlert size={14} />
            </button>
          )}
          {!held && <SnoozeButton cardKey={card.key} />}
          {card.state === 'up' && (
            // Nothing more to do: a note's Done, a decision put away without choosing.
            <button
              type="button"
              {...cardButton({
                className: 'done-button',
                testId: 'finish',
                title: card.kind === 'choice' ? t.cards.dismiss : t.cards.done,
                onClick: () => props.onAnswer(card, { type: 'done' }),
              })}
            >
              <Check size={14} />
            </button>
          )}
        </div>
      </div>
      {showsBody && (
        <CardBody
          card={card}
          about={about}
          entities={props.entities}
          now={now}
          problem={props.problem}
          developer={props.developer ?? false}
          onAnswer={(a) => props.onAnswer(card, a)}
        />
      )}
    </div>
  )
})

/** Mark the parts of a card's first line its buttons (Feedback, Report, Snooze, Done) would cover:
 * they're taken out while the buttons show, and the line keeps clear of the buttons, so the title
 * (never taken out) and the summary end before them. Measured as the pointer comes over the card
 * (and as it's picked), the buttons being laid out (if hidden) all along; not while the list
 * scrolls under it (inbox/Rows.tsx measures the card it's over once it stops). */
/** As the pointer comes over a card: measured in the next frame's time, if it's still there (a row
 * passing under it as the list starts to scroll isn't, and the scroll needn't wait on it). */
function markCoveredSoon(top: HTMLElement) {
  requestAnimationFrame(() => {
    if (top.matches(':hover')) markCovered(top)
  })
}

export function markCovered(top: HTMLElement) {
  if (top.closest('[data-scrolling]')) return
  const buttons = [...top.querySelectorAll('.card-buttons > *')].map((b) => b.getBoundingClientRect())
  const line = top.querySelector<HTMLElement>('.parts:not(.more-line)')
  if (!line || buttons.length === 0) return
  // A little either side, so nothing touches them.
  const left = Math.min(...buttons.map((r) => r.left)) - 4
  const right = Math.max(...buttons.map((r) => r.right)) + 4
  // Measured as the line is without the buttons: nothing taken out, no room kept.
  line.style.removeProperty('--buttons-room')
  for (const part of line.children) part.removeAttribute('data-covered')
  const covered = [...line.children].filter((part) => {
    const r = part.getBoundingClientRect()
    // Spacing has nothing to hide; the title and summary shorten instead.
    return !part.matches('.spacer, .space, .text, .summary') && r.width > 0 && r.right > left && r.left < right
  })
  // The buttons are at the line's end: its right, or right to left its left.
  const box = line.getBoundingClientRect()
  const room = line.matches(':dir(rtl)') ? right - box.left : box.right - left
  line.style.setProperty('--buttons-room', `${Math.max(room, 0)}px`)
  for (const part of covered) part.setAttribute('data-covered', '')
}

/** Runs down to the moment an answer counts (`until`), drawn by the compositor alone. How long is
 * read once, as it starts: read again as the row is drawn again (a pick, a tick), it would jump. */
function Fuse(props: { until: number }) {
  const [ms] = useState(() => Math.max(0, props.until - Date.now()))
  return <span className="fuse" style={{ '--hold': `${ms}ms` } as CSSProperties} />
}

/** A fact's tone, by a mark as well as its colour (a screen reader is told it in words). */
function Tone(props: { tone: Fact['tone'] }) {
  if (props.tone === 'ok') return <Check className="tone" size={12} aria-hidden />
  if (props.tone === 'bad') return <CircleAlert className="tone" size={12} aria-hidden />
  return null
}

/** What's behind an open card's tabs: its details (facts, where its work is, extensions'
 * fields), the messages it came from, its PRs and issues, the people. */
type Tab = 'details' | 'said' | 'refs' | 'people'

/** What an open card says, and its buttons for the pointer, drawn: a screen reader is told it as
 * the card's description instead (shared/spoken.ts), each button's key with it. First what it's
 * about, in its words; the rest under tabs, each an icon (named under the pointer) and how many
 * it holds, one open at a time; then what you can do, each option a button as wide as the card,
 * its words whole however many, the suggested one marked and saying why. */
function CardBody(props: {
  card: Card
  about: About
  entities: ReadonlyMap<string, Entity>
  now: number
  problem: string | null
  developer: boolean
  onAnswer: (answer: Answer) => void
}) {
  const { card, about } = props
  const t = useT()
  const [tab, setTab] = useState<Tab | null>(null)
  const facts = card.blocks.flatMap((b) => (b.type === 'facts' ? b.facts : []))
  const fields = Object.keys(card.fields ?? {}).length
  const hasWhere = about.context !== undefined || about.project.length > 0
  const tabs = (
    [
      ['details', Info, t.cards.details, facts.length + fields + (hasWhere ? 1 : 0)],
      ['said', MessageSquareQuote, t.about.messages, about.sources.length],
      ['refs', GitPullRequest, t.about.refs, about.refs.reduce((n, g) => n + refsOf(g).length, 0)],
      ['people', Users, t.about.people, about.people.length],
    ] as const
  ).filter(([, , , n]) => n > 0)
  const open = tabs.some(([id]) => id === tab) ? tab : null
  return (
    <div className="card-body" data-testid="card-body" aria-hidden>
      {card.summary && (
        <p className="card-summary" dir="auto">
          {card.summary}
        </p>
      )}
      {card.blocks.map(
        (b, i) =>
          b.type === 'text' && (
            <p key={i} dir="auto">
              <LongText text={b.text} />
            </p>
          ),
      )}
      {tabs.length > 0 && (
        <div className="card-tabs" onMouseDown={(e) => e.preventDefault()}>
          <ToggleGroup value={open ? [open] : []} onValueChange={(v) => setTab((v[0] as Tab | undefined) ?? null)}>
            {tabs.map(([id, Icon, label, n]) => (
              <ToggleGroupItem
                key={id}
                value={id}
                tabIndex={-1}
                className="card-tab"
                data-testid={`tab-${id}`}
                title={label}
              >
                <Icon size={14} />
                <span className="count">{n}</span>
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </div>
      )}
      {open && (
        <div className="card-about" data-testid="card-about">
          {open === 'details' && (
            <>
              <Where about={about} />
              {facts.length > 0 && <Facts facts={facts} />}
              <ExtFields card={card} entities={props.entities} />
            </>
          )}
          {open === 'said' && <SaidList about={about} now={props.now} />}
          {open === 'refs' && <RefList about={about} />}
          {open === 'people' && <PeopleList about={about} />}
        </div>
      )}
      {/* Clicks here keep the cursor in the prompt, so the keys still work after. */}
      <div className="card-options" onMouseDown={(e) => e.preventDefault()}>
        {actions(card, t.cards.done).map((a, i) => (
          <Button
            key={i}
            variant="outline"
            data-testid="action"
            data-suggested={a.primary || undefined}
            tabIndex={-1}
            className="card-option"
            onClick={() => props.onAnswer(a.answer)}
          >
            <span className="option-words">
              <bdi className="option-label">{a.label}</bdi>
              {a.detail && (
                <span className="option-detail" data-testid="option-detail" dir="auto">
                  {a.detail}
                </span>
              )}
              {a.primary && card.kind === 'choice' && card.why && (
                <span className="option-why" data-testid="why" dir="auto">
                  {card.why}
                </span>
              )}
            </span>
            {/* Return as a drawing: the system font has no ↵ in this weight, and finding a font
                that does took 40 ms the first time a card opened. */}
            <kbd>{a.primary ? <CornerDownLeft size={11} /> : `⌘${i + 1}`}</kbd>
          </Button>
        ))}
      </div>
      {props.problem && <p className="card-problem">{props.problem}</p>}
      {props.developer && (
        <p className="dev-details" data-testid="dev-details">
          <code translate="no">{card.key}</code>
          {' · '}
          {t.developer.seq(card.seq)}
          {' · '}
          {t.developer.putUp(card.at)}
          {' · '}
          <code translate="no">{card.state === 'up' ? (card.new ? 'up, new' : 'up') : card.state}</code>
        </p>
      )}
    </div>
  )
}

/** A card's facts, each label beside its value, its tone a mark as well as a colour. */
function Facts(props: { facts: Fact[] }) {
  return (
    <dl className="facts">
      {props.facts.map((f, j) => (
        <Fragment key={j}>
          <dt dir="auto">{f.label}</dt>
          <dd className={f.tone && f.tone !== 'plain' ? f.tone : undefined} dir="auto">
            <Tone tone={f.tone} />
            {f.value}
          </dd>
        </Fragment>
      ))}
    </dl>
  )
}
