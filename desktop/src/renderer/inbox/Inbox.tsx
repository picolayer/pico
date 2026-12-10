// The inbox, as every view shows it: the prompt; below it the cards, most urgent first; then what
// you've told Pico, newest first, with how long ago.
//
// Keys, with the cursor in the prompt: Return sends what you typed. With nothing typed, ↑ and ↓
// pick a row, → or Return opens the card picked, Return again takes its suggestion (a note's
// Done), ⌘1–⌘9 take any of its options, ← closes it, and ⌘Z takes back the last answer while it's
// held. Esc closes the card, then lets the row go, then clears what you typed, then puts Pico away
// where it goes away (`onDismiss`).

import { type KeyboardEvent, memo, useCallback, useEffect, useLayoutEffect, useReducer, useRef, useState } from 'react'
import { Settings as Gear } from 'lucide-react'
import {
  type Action,
  type PanelState,
  type RowState,
  SLOW_MS,
  ids,
  initial,
  label,
  lastHeld,
  openCard,
  reduce,
  rows,
} from '../../shared/panel'
import { type Answer, type Card, isNew, primary } from '../../shared/protocol'
import { useApi } from '../api'
import { CardRow, actions } from './CardRow'
import { Prompt } from './Prompt'

export function Inbox(props: { notice: string | null; onDismiss?: () => void; onSettings?: () => void }) {
  const api = useApi()
  const [state, dispatch] = useReducer(reduce, initial)
  const [text, setText] = useState('')
  const [now, setNow] = useState(() => Date.now())
  /** Why the last thing done with a card didn't take, by its key. */
  const [problems, setProblems] = useState<Record<string, string>>({})
  const prompt = useRef<HTMLInputElement>(null)
  const list = useRef<HTMLDivElement>(null)
  const traced = useRef<string | null>(null)

  useEffect(
    () =>
      api.follow((m) => {
        const action: Action =
          m.kind === 'loaded'
            ? { type: 'loaded', view: m.view }
            : m.kind === 'patch'
              ? { type: 'patch', patch: m.patch }
              : { type: 'away', why: m.why }
        dispatch(action)
        setNow(Date.now())
      }),
    [api],
  )
  useEffect(() => api.onShown(() => prompt.current?.focus()), [api])
  // The row picked stays in sight as ↑ and ↓ move past the edge of the list, and an opened card
  // shows whole where it can.
  useLayoutEffect(() => {
    if (state.selected !== null) list.current?.querySelector('.selected')?.scrollIntoView({ block: 'nearest' })
  }, [state.selected, state.open])
  // Ages ("now", "2m") move on without anything happening.
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 30_000)
    return () => clearInterval(t)
  }, [])
  // For measuring (PICO_TRACE_FILE): how long after the hub kept a request its row was drawn. The
  // second frame starts once the first, with the row, has been drawn.
  const newest = state.view.requests[0]
  useEffect(() => {
    if (!state.loaded) return
    if (traced.current === null) {
      traced.current = newest?.key ?? ''
      return
    }
    if (!newest || traced.current === newest.key) return
    traced.current = newest.key
    requestAnimationFrame(() => requestAnimationFrame(() => api.trace(Date.now() - newest.at)))
  }, [api, newest, state.loaded])

  const send = () => {
    const said = text.trim()
    if (!said) return
    setText('')
    const pending = state.nextPending
    const at = Date.now()
    dispatch({ type: 'send', text: said, at })
    setNow(at)
    // If it's still not confirmed by then, the row says so.
    setTimeout(() => setNow(Date.now()), SLOW_MS + 50)
    void api.say(said).then((result) => dispatch({ type: 'sent', pending, result }))
  }

  // What the rows call: the same functions from one render to the next, so a row is drawn again
  // only when what it shows changes (typing in the prompt draws none of them).
  const problem = useCallback(
    (key: string, why: string | null) =>
      setProblems((all) => {
        const next = { ...all }
        if (why === null) delete next[key]
        else next[key] = why
        return next
      }),
    [],
  )
  const open = useCallback(
    (card: Card) => {
      dispatch({ type: 'open', key: card.key })
      if (isNew(card)) api.openCard(card.key)
    },
    [api],
  )
  const toggle = useCallback(
    (card: Card) => {
      dispatch({ type: 'toggle', key: card.key })
      if (isNew(card)) api.openCard(card.key)
      prompt.current?.focus()
    },
    [api],
  )
  const answer = useCallback(
    (card: Card, a: Answer) => {
      problem(card.key, null)
      void api.answer(card.key, a).then((why) => problem(card.key, why))
    },
    [api, problem],
  )
  const undo = useCallback(
    (card: Card) => void api.undo(card.key).then((why) => problem(card.key, why)),
    [api, problem],
  )

  const onKey = (e: KeyboardEvent) => {
    if (e.nativeEvent.isComposing) return
    const card = openCard(state)
    const picked = state.view.cards.find((c) => c.key === state.selected)
    const pickedCard = picked?.state === 'up' ? picked : null
    const typed = text !== ''
    if (e.metaKey && !e.ctrlKey && !e.altKey) {
      if (card && /^[1-9]$/.test(e.key)) {
        const a = actions(card)[Number(e.key) - 1]
        if (a) {
          e.preventDefault()
          answer(card, a.answer)
        }
      } else if (e.key === 'z' && !e.shiftKey && !typed) {
        const held = lastHeld(state)
        if (held) {
          e.preventDefault()
          undo(held)
        }
      }
      return
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return
    if (e.key === 'Escape') {
      e.preventDefault()
      if (state.open !== null) dispatch({ type: 'close' })
      else if (state.selected !== null) dispatch({ type: 'unselect' })
      else if (typed) setText('')
      else props.onDismiss?.()
    } else if (e.key === 'ArrowDown' && ids(state).length > 0) {
      e.preventDefault()
      dispatch({ type: 'close' })
      dispatch({ type: 'down' })
    } else if (e.key === 'ArrowUp' && state.selected !== null) {
      e.preventDefault()
      dispatch({ type: 'close' })
      dispatch({ type: 'up' })
    } else if (typed) {
      // Return sends what you typed (the prompt's own); ← and → move in it.
    } else if (e.key === 'ArrowRight' && pickedCard && !card) {
      e.preventDefault()
      open(pickedCard)
    } else if (e.key === 'ArrowLeft' && state.open !== null) {
      e.preventDefault()
      dispatch({ type: 'close' })
    } else if (e.key === 'Enter') {
      const main = card && primary(card)
      if (card && main) answer(card, main)
      else if (pickedCard && !card) open(pickedCard)
    }
  }

  return (
    <div className="inbox" onKeyDownCapture={onKey}>
      <div className="prompt-row">
        <Prompt
          ref={prompt}
          className="prompt"
          data-testid="prompt"
          aria-label="Tell Pico"
          placeholder="Tell Pico…"
          autoFocus
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => e.key === 'Enter' && send()}
        />
        {/* Settings, a click away where there may be no Dock or menu bar icon to reach it by. */}
        {props.onSettings && (
          <button
            type="button"
            className="icon settings-button"
            data-testid="open-settings"
            aria-label="Settings"
            title="Settings (⌘,)"
            onClick={props.onSettings}
          >
            <Gear size={15} />
          </button>
        )}
      </div>
      <div className="divider" />
      {props.notice && <div className="notice">{props.notice}</div>}
      {state.away && <div className="away">○ can't reach the hub, trying again ({state.away})</div>}
      <div ref={list} className="requests" data-testid="requests">
        <Rows state={state} now={now} problems={problems} onToggle={toggle} onAnswer={answer} onUndo={undo} />
      </div>
    </div>
  )
}

/** Every row: drawn again only when the inbox's state, the time or a card's problem changes. */
const Rows = memo(function Rows(props: {
  state: PanelState
  now: number
  problems: Record<string, string>
  onToggle: (card: Card) => void
  onAnswer: (card: Card, answer: Answer) => void
  onUndo: (card: Card) => void
}) {
  const { state, now } = props
  const all = rows(state, now)
  return (
    <>
      {all.map((r) =>
        r.kind === 'card' ? (
          <CardRow
            key={r.id}
            card={r.card}
            selected={r.id === state.selected}
            open={r.id === state.open}
            now={now}
            problem={props.problems[r.id] ?? null}
            onToggle={props.onToggle}
            onAnswer={props.onAnswer}
            onUndo={props.onUndo}
          />
        ) : (
          <RequestRow
            key={r.id}
            text={r.text}
            kind={r.state.kind}
            status={label(r.state, now)}
            selected={r.id === state.selected}
          />
        ),
      )}
      {all.length === 0 && state.loaded && <div className="empty">What you tell Pico shows here.</div>}
    </>
  )
})

/** Something you told Pico: drawn again only when what it shows changes. */
const RequestRow = memo(function RequestRow(props: {
  text: string
  kind: RowState['kind']
  status: string
  selected: boolean
}) {
  const kept = props.kind === 'kept'
  return (
    <div className={`row${props.selected ? ' selected' : ''}`} data-testid="row">
      <span className={`dot${kept ? ' kept' : ''}`} />
      <span className={`text${kept ? '' : ' unconfirmed'}`}>{props.text}</span>
      <span className={`status${props.kind === 'failed' ? ' failed' : ''}`}>{props.status}</span>
    </div>
  )
})
