// The inbox's rows: cards and what you've told Pico, in the lens's order and groups, each row
// drawn again only when what it shows changes.

import { Fragment, memo } from 'react'
import { useNow } from '../clock'
import type { CardLook } from '../../shared/cards'
import type { Messages } from '../../shared/i18n'
import { type Group, type PanelState, type RowState, label, rows } from '../../shared/panel'
import type { Answer, Card, Entity } from '../../shared/protocol'
import { requestSpoken } from '../../shared/spoken'
import { useT } from '../i18n'
import { CardRow } from './CardRow'
import { KindIcon } from './composer/nodes'

/** A group's name: a level of priority, or a type. */
function groupName(t: Messages, g: Group): string {
  return g in t.levels ? t.levels[g as keyof Messages['levels']] : t.types[g as keyof Messages['types']]
}

/** Every row: drawn again only when the inbox's state, how cards look, the time or a card's
 * problem changes. */
export const Rows = memo(function Rows(props: {
  /** The list's id, and so each row's (with its key). */
  listId: string
  state: PanelState
  look: CardLook
  /** What cards are about, by key. */
  entities: ReadonlyMap<string, Entity>
  problems: Record<string, string>
  /** Developer mode: each row's id shows, and each card's feedback (how much, by key). */
  developer: boolean
  feedback: Record<string, number>
  onToggle: (card: Card) => void
  onAnswer: (card: Card, answer: Answer) => void
  onUndo: (card: Card) => void
}) {
  const { state } = props
  const now = useNow()
  const t = useT()
  const all = rows(state, now)
  const anything = all.length > 0
  return (
    <>
      <div className="rows" role="listbox" id={props.listId} aria-label={t.inbox.heading}>
        {all.map((r) => (
          <Fragment key={r.id}>
            {/* Hidden from screen readers: each row already says its priority and type. */}
            {r.heads !== null && (
              <div className="group-head" data-testid="group" aria-hidden>
                {groupName(t, r.heads)}
              </div>
            )}
            {r.kind === 'card' ? (
              <CardRow
                id={`${props.listId}-${r.id}`}
                card={r.card}
                look={props.look}
                entities={props.entities}
                hidden={!r.shows}
                selected={r.id === state.selected}
                open={r.id === state.open}
                problem={props.problems[r.id] ?? null}
                developer={props.developer}
                feedback={props.feedback[r.id] ?? 0}
                onToggle={props.onToggle}
                onAnswer={props.onAnswer}
                onUndo={props.onUndo}
              />
            ) : (
              <RequestRow
                id={`${props.listId}-${r.id}`}
                text={r.text}
                files={r.files}
                hidden={!r.shows}
                kind={r.state.kind}
                status={label(t, r.state, now)}
                spoken={requestSpoken(t, [r.text, ...r.files].filter(Boolean).join(', '), r.state, now)}
                selected={r.id === state.selected}
                devId={props.developer ? r.id : null}
              />
            )}
          </Fragment>
        ))}
      </div>
      {!all.some((r) => r.shows) && state.loaded && (
        <div className="empty">{anything ? t.inbox.nothingMatches : t.inbox.empty}</div>
      )}
    </>
  )
})

/** Something you told Pico: drawn again only when what it shows changes. */
const RequestRow = memo(function RequestRow(props: {
  id: string
  text: string
  /** The names of files that went with it. */
  files: string[]
  /** Kept in place while found out or filtered out, so it needn't be drawn anew. */
  hidden: boolean
  kind: RowState['kind']
  status: string
  /** What a screen reader says for it. */
  spoken: string
  selected: boolean
  /** Developer mode: its id, shown. */
  devId: string | null
}) {
  const kept = props.kind === 'kept'
  return (
    <div
      className={`row${props.selected ? ' selected' : ''}`}
      data-testid="row"
      hidden={props.hidden}
      id={props.id}
      role="option"
      aria-selected={props.selected}
    >
      <span className="sr-only">{props.spoken}</span>
      {props.devId && (
        <code className="dev-id" data-testid="dev-id" translate="no" aria-hidden>
          {props.devId}
        </code>
      )}
      {/* Where a card's priority is: what you said has none. */}
      <span className="no-priority" />
      <span className={`dot${kept ? ' kept' : ''}`} />
      <span className={`text${kept ? '' : ' unconfirmed'}`} dir="auto" aria-hidden>
        {props.text}
        {props.files.map((name, i) => (
          <span key={i} className="token upload sent" data-testid="sent-file">
            <KindIcon type="" name={name} size={12} />
            <span className="chip-name">{name}</span>
          </span>
        ))}
      </span>
      <span className={`status${props.kind === 'failed' ? ' failed' : ''}`} aria-hidden>
        {props.status}
      </span>
    </div>
  )
})
