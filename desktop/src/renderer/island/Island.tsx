// The island: the inbox in a black shape that grows out of the notch, the prompt just below it,
// and shrinks back into the notch when put away (Esc, a click beside it, or the hotkey). It's as
// tall as what it shows. Black and light on dark whatever the mode, like the notch it comes out of.

import { type CSSProperties, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { flushSync } from 'react-dom'
import { ISLAND, type IslandShape } from '../../shared/surfaces'
import { useApi } from '../api'
import { Inbox } from '../inbox/Inbox'
import { usePainted, useSettings } from '../look'

/** At rest it's the notch; open it's the inbox; closing, it's going back into the notch. */
type Phase = 'rest' | 'open' | 'closing'

/** How long it takes to go back into the notch (styles.css, .island). */
const CLOSING_MS = 240

/** Where there's no notch it rests as a sliver of nothing at the top edge's middle. */
const NO_NOTCH = { width: 160, height: 0 }

export function Island() {
  const api = useApi()
  const shown = useSettings({ dark: true })
  usePainted(shown !== null)
  const [shape, setShape] = useState<IslandShape>({ notch: null })
  const [phase, setPhase] = useState<Phase>('rest')
  /** Counts opens and closes, so an open that a close overtook doesn't finish. */
  const turn = useRef(0)
  const body = useRef<HTMLDivElement>(null)
  const [bodyHeight, setBodyHeight] = useState(0)

  useEffect(
    () =>
      api.onIslandOpen((s) => {
        const mine = ++turn.current
        // At rest in this notch first, then open out of it.
        flushSync(() => {
          setShape(s)
          setPhase('rest')
        })
        requestAnimationFrame(() => requestAnimationFrame(() => turn.current === mine && setPhase('open')))
      }),
    [api],
  )
  // Back in the notch once it has shrunk into it (or at once, with Reduce Motion): its window can go.
  const rested = () => {
    setPhase('rest')
    api.closed()
  }
  useEffect(
    () =>
      api.onIslandClose(() => {
        const mine = ++turn.current
        if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
          rested()
          return
        }
        setPhase('closing')
        // Closed before it had grown, nothing moves and no transition ends: done after as long anyway.
        setTimeout(() => turn.current === mine && rested(), CLOSING_MS + 50)
      }),
    [api],
  )
  // As tall as what it shows: the shape follows the inbox as rows come and go.
  useLayoutEffect(() => {
    const el = body.current
    if (!el) return
    const observer = new ResizeObserver(() => setBodyHeight(el.offsetHeight))
    // Its whole box: the room for the notch above the prompt counts too.
    observer.observe(el, { box: 'border-box' })
    return () => observer.disconnect()
  }, [])

  const top = shape.notch?.height ?? 0
  const rest = shape.notch ?? NO_NOTCH
  const open = phase === 'open'
  const style = {
    '--top': `${top}px`,
    '--width': `${open ? ISLAND.width : rest.width}px`,
    '--height': `${open ? bodyHeight : rest.height}px`,
    '--radius': `${open ? ISLAND.radius : Math.min(10, rest.height / 2)}px`,
    // The corners where it meets the top edge curve out into it, once it's out of the notch.
    '--ear': `${open ? 14 : 0}px`,
    '--body-width': `${ISLAND.width}px`,
    '--body-max': `${top + ISLAND.maxHeight}px`,
  } as CSSProperties

  return (
    // A click beside the island, in the room for its shadow, puts it away like a click anywhere else.
    <div className="island-room" onMouseDown={(e) => e.target === e.currentTarget && api.dismiss()}>
      <div
        className="island"
        data-testid="island"
        data-phase={phase}
        style={style}
        onTransitionEnd={(e) => {
          if (e.target !== e.currentTarget || e.propertyName !== 'height' || phase !== 'closing') return
          turn.current++
          rested()
        }}
      >
        <span className="ear left" />
        <span className="ear right" />
        <div className="island-shape">
          <div className="island-body" ref={body}>
            <Inbox notice={shown?.notice ?? null} onDismiss={() => api.dismiss()} />
          </div>
        </div>
      </div>
    </div>
  )
}
