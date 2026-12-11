// A card in the inbox. Closed, it's one row of what Settings says it shows, in its order: a dot
// while it's new, how soon it needs you (Linear's marks), its type's icon, its title, its line,
// how long it's been up. Open, what it says (text, facts) and what you can do, each with its key:
// Return the suggested option (a note's Done), ⌘1–⌘9 any. Answered, it folds into one line saying
// what you did, with Undo, a fuse running down until the answer counts and it goes.

import { type CSSProperties, Fragment, type MouseEvent, type ReactNode, memo, useState } from 'react'
import { CornerDownLeft } from 'lucide-react'
import { type CardLook, type CardPart, iconOf } from '../../shared/cards'
import { type Answer, type Card, isNew, primary } from '../../shared/protocol'
import { ago } from '../../shared/time'
import { Button } from '../components/ui/button'
import { PriorityIcon, TypeIcon } from './icons'

/** What you can do with a card, in order, with what each answers: its options, then a note's Done. */
export function actions(card: Card): { label: string; answer: Answer; primary: boolean }[] {
  const main = primary(card)
  const options = card.options.map((o) => ({
    label: o.label,
    answer: { type: 'chose', option: o.id } satisfies Answer,
    primary: main?.type === 'chose' && main.option === o.id,
  }))
  return card.kind === 'note' ? [...options, { label: 'Done', answer: { type: 'done' }, primary: true }] : options
}

/** What you did, in a few words. */
function said(card: Card, answer: Answer): string {
  if (answer.type === 'done') return 'Done'
  return `Chose “${card.options.find((o) => o.id === answer.option)?.label ?? answer.option}”`
}

/** Drawn again only when what it shows changes: its card, how cards look, picked or open, the
 * time, a problem. */
export const CardRow = memo(function CardRow(props: {
  card: Card
  look: CardLook
  /** Kept in place while found out or filtered out, so it needn't be drawn anew. */
  hidden: boolean
  selected: boolean
  open: boolean
  now: number
  /** Why the last thing you did with it didn't take. */
  problem: string | null
  onToggle: (card: Card) => void
  onAnswer: (card: Card, answer: Answer) => void
  onUndo: (card: Card) => void
}) {
  const { card, open } = props
  const classes = [
    'card',
    `p-${card.priority}`,
    props.selected && 'selected',
    open && 'open',
    card.state === 'held' && 'held',
  ]
  const stop = (f: () => void) => (e: MouseEvent) => {
    e.stopPropagation()
    f()
  }
  const held = card.state === 'held'
  const summary = !held && !open && card.summary ? card.summary : null
  const part = (p: CardPart): ReactNode => {
    switch (p) {
      case 'unread':
        return isNew(card) && <span className="new" aria-label="new" />
      case 'priority':
        return <PriorityIcon level={card.priority} className="priority" />
      case 'type':
        return (
          <TypeIcon
            icon={iconOf(props.look, card.kind)}
            className="lead"
            size={14}
            aria-label={card.kind === 'choice' ? 'Decision' : 'Note'}
          />
        )
      case 'title':
        return (
          <>
            <span className="text">{card.title}</span>
            {card.state === 'held' ? (
              <>
                <span className="outcome">{said(card, card.answer)}</span>
                <button
                  type="button"
                  className="undo"
                  data-testid="undo"
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={stop(() => props.onUndo(card))}
                >
                  Undo
                </button>
                <Fuse key={card.until} until={card.until} />
              </>
            ) : (
              // With no line to take the room left, this does: what follows sits at the end.
              !summary && <span className="fill" />
            )}
          </>
        )
      case 'summary':
        return summary && <span className="summary">{summary}</span>
      case 'age':
        return !held && <span className="status">{ago(card.at, props.now)}</span>
    }
  }
  return (
    <div
      className={classes.filter(Boolean).join(' ')}
      data-testid="card"
      hidden={props.hidden}
      data-key={card.key}
      data-state={card.state}
      data-new={isNew(card) || undefined}
    >
      <div className="card-head" onClick={card.state === 'up' ? () => props.onToggle(card) : undefined}>
        {props.look.show.map((p) => (
          <Fragment key={p}>{part(p)}</Fragment>
        ))}
      </div>
      {open && card.state === 'up' && (
        <CardBody card={card} problem={props.problem} onAnswer={(a) => props.onAnswer(card, a)} />
      )}
    </div>
  )
})

/** Runs down to the moment an answer counts (`until`), drawn by the compositor alone. How long is
 * read once, as it starts: read again as the row is drawn again (a pick, a tick), it would jump. */
function Fuse(props: { until: number }) {
  const [ms] = useState(() => Math.max(0, props.until - Date.now()))
  return <span className="fuse" style={{ '--hold': `${ms}ms` } as CSSProperties} />
}

function CardBody(props: { card: Card; problem: string | null; onAnswer: (answer: Answer) => void }) {
  const { card } = props
  const suggested = card.options.find((o) => o.id === card.suggested)
  return (
    <div className="card-body" data-testid="card-body">
      {card.summary && <p className="card-summary">{card.summary}</p>}
      {card.blocks.map((b, i) =>
        b.type === 'text' ? (
          <p key={i} className="card-text">
            {b.text}
          </p>
        ) : (
          <dl key={i} className="facts">
            {b.facts.map((f, j) => (
              <Fragment key={j}>
                <dt>{f.label}</dt>
                <dd className={f.tone && f.tone !== 'plain' ? f.tone : undefined}>{f.value}</dd>
              </Fragment>
            ))}
          </dl>
        ),
      )}
      {/* Clicks here keep the cursor in the prompt, so the keys still work after. */}
      <div className="card-actions" onMouseDown={(e) => e.preventDefault()}>
        {actions(card).map((a, i) => (
          <Button
            key={i}
            size="sm"
            variant={a.primary ? 'default' : 'outline'}
            data-testid="action"
            onClick={() => props.onAnswer(a.answer)}
          >
            {a.label}
            {/* Return as a drawing: the system font has no ↵ in this weight, and finding a font
                that does took 40 ms the first time a card opened. */}
            <kbd aria-label={a.primary ? 'Return' : `Command ${i + 1}`}>
              {a.primary ? <CornerDownLeft size={11} /> : `⌘${i + 1}`}
            </kbd>
          </Button>
        ))}
      </div>
      {suggested && card.why && (
        <p className="why">
          Suggested: {suggested.label}. {card.why}
        </p>
      )}
      {props.problem && <p className="card-problem">{props.problem}</p>}
    </div>
  )
}
