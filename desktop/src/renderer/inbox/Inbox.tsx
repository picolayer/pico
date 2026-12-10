// The inbox, as every view shows it: the prompt, and below it what you've told Pico, newest first,
// with how long ago. Enter sends (it shows at once); Esc clears what you typed, then puts Pico
// away where it goes away (`onDismiss`); ↑ and ↓ pick a row.

import { type KeyboardEvent, useEffect, useLayoutEffect, useReducer, useRef, useState } from 'react'
import { type Action, SLOW_MS, initial, label, reduce, rows } from '../../shared/panel'
import { useApi } from '../api'
import { Settings as Gear } from 'lucide-react'
import { Prompt } from './Prompt'

export function Inbox(props: { notice: string | null; onDismiss?: () => void; onSettings?: () => void }) {
  const api = useApi()
  const [state, dispatch] = useReducer(reduce, initial)
  const [text, setText] = useState('')
  const [now, setNow] = useState(() => Date.now())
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
  // The row picked stays in sight as ↑ and ↓ move past the edge of the list.
  useLayoutEffect(() => {
    if (state.selected !== null) list.current?.querySelector('.row.selected')?.scrollIntoView({ block: 'nearest' })
  }, [state.selected])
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

  const onKey = (e: KeyboardEvent) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return
    if (e.key === 'Escape') {
      e.preventDefault()
      if (state.selected !== null) dispatch({ type: 'unselect' })
      else if (text) setText('')
      else props.onDismiss?.()
    } else if (e.key === 'ArrowDown' && rows(state, now).length > 0) {
      e.preventDefault()
      dispatch({ type: 'down' })
    } else if (e.key === 'ArrowUp' && state.selected !== null) {
      e.preventDefault()
      dispatch({ type: 'up' })
    }
  }

  const all = rows(state, now)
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
        {all.map((r, i) => (
          <div key={r.id} className={`row${i === state.selected ? ' selected' : ''}`} data-testid="row">
            <span className={`dot${r.state.kind === 'kept' ? ' kept' : ''}`} />
            <span className={`text${r.state.kind === 'kept' ? '' : ' unconfirmed'}`}>{r.text}</span>
            <span className={`status${r.state.kind === 'failed' ? ' failed' : ''}`}>{label(r.state, now)}</span>
          </div>
        ))}
        {all.length === 0 && state.loaded && <div className="empty">What you tell Pico shows here.</div>}
      </div>
    </div>
  )
}
