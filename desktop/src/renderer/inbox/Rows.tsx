// The inbox's rows: cards and what you've told Pico, in the lens's order and groups. Only those in
// sight are made (with a few either side, and the row picked and the card open wherever they are),
// so finding, filtering and new arrivals cost the same however long the inbox is; each row is drawn
// again only when what it shows changes.

import { type RefObject, memo, useEffect, useMemo, useState } from 'react'
import { type Range, defaultRangeExtractor, useVirtualizer } from '@tanstack/react-virtual'
import { useNow } from '../clock'
import type { CardLook } from '../../shared/cards'
import type { Messages } from '../../shared/i18n'
import { type Group, type PanelState, type RowState, label, rows } from '../../shared/panel'
import type { Answer, Card, Entity } from '../../shared/protocol'
import { requestSpoken } from '../../shared/spoken'
import { useT } from '../i18n'
import { CardRow, markCovered } from './CardRow'
import { KindIcon } from './composer/nodes'

/** A group's name: a level of priority, or a type. */
function groupName(t: Messages, g: Group): string {
  return g in t.levels ? t.levels[g as keyof Messages['levels']] : t.types[g as keyof Messages['types']]
}

/** Every row found and filtered in: drawn again only when the inbox's state, how cards look, the
 * time or a card's problem changes, or the list scrolls to more of them. */
export const Rows = memo(function Rows(props: {
  /** The list's id, and so each row's (with its key). */
  listId: string
  /** What scrolls the rows. */
  scroller: RefObject<HTMLDivElement | null>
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
  // Made again as the inbox or the time changes, not as the list scrolls.
  const all = useMemo(() => rows(state, now), [state, now])
  const shown = useMemo(() => all.filter((r) => r.shows), [all])
  // The list's padding, around the rows, and a row's height before it's measured (one line).
  const [rem] = useState(() => parseFloat(getComputedStyle(document.documentElement).fontSize))
  // Made wherever they are: the row picked, for the prompt to point at (and to scroll to), and the
  // card open, so it stays as it was while it's out of sight.
  const { selected, open } = state
  const kept = useMemo(
    () => [selected, open].map((id) => shown.findIndex((r) => r.id === id)).filter((i) => i >= 0),
    [shown, selected, open],
  )
  const list = useVirtualizer({
    count: shown.length,
    getScrollElement: () => props.scroller.current,
    getItemKey: (i) => shown[i].id,
    estimateSize: () => 2.1875 * rem,
    overscan: 6,
    // Rows coming into sight are made just after a scroll, not in it: the scroll goes on without
    // waiting, the rows past the edge covering for them.
    useFlushSync: false,
    paddingStart: 0.5 * rem,
    paddingEnd: 0.5 * rem,
    scrollPaddingStart: 0.5 * rem,
    scrollPaddingEnd: 0.5 * rem,
    rangeExtractor: (range: Range) => [...new Set([...defaultRangeExtractor(range), ...kept])].sort((a, b) => a - b),
  })
  // A card's buttons aren't measured as rows slide under the pointer (a scroll would wait on it),
  // only the card it's over and the card picked, once the list stops.
  const scrolling = list.isScrolling
  const { scroller } = props
  useEffect(() => {
    if (scrolling) return
    for (const top of scroller.current?.querySelectorAll<HTMLElement>('.card-top:hover, .card.selected > .card-top') ??
      [])
      markCovered(top)
  }, [scrolling, scroller])
  return (
    <>
      <div
        className="rows"
        data-scrolling={scrolling || undefined}
        role="listbox"
        id={props.listId}
        aria-label={t.inbox.heading}
        style={{ height: shown.length > 0 ? list.getTotalSize() : 0 }}
      >
        {list.getVirtualItems().map((v) => {
          const r = shown[v.index]
          return (
            <div
              key={v.key}
              className="row-slot"
              role="none"
              data-index={v.index}
              ref={list.measureElement}
              style={{ transform: `translateY(${v.start}px)` }}
            >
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
                  size={shown.length}
                  at={v.index + 1}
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
                  size={shown.length}
                  at={v.index + 1}
                  kind={r.state.kind}
                  status={label(t, r.state, now)}
                  spoken={requestSpoken(t, [r.text, ...r.files].filter(Boolean).join(', '), r.state, now)}
                  selected={r.id === state.selected}
                  devId={props.developer ? r.id : null}
                />
              )}
            </div>
          )
        })}
      </div>
      {shown.length === 0 && state.loaded && (
        <div className="empty">{all.length > 0 ? t.inbox.nothingMatches : t.inbox.empty}</div>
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
  /** How many rows there are, and which this is (from 1), for a screen reader: only those in
   * sight are made. */
  size: number
  at: number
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
      id={props.id}
      role="option"
      aria-selected={props.selected}
      aria-setsize={props.size}
      aria-posinset={props.at}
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
