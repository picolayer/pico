// The island: the inbox in a black shape that grows out of the notch, the prompt just below it,
// and shrinks back into it when put away (Esc, a click elsewhere, or the hotkey); a click on the
// notch opens it. It's as tall as what it shows. Black and light on dark whatever the mode, like
// the notch it comes out of. Its window is always there, see-through: this page tells the app
// where the island is, and the pointer goes through everywhere else.

import { type CSSProperties, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { flushSync } from 'react-dom'
import { ISLAND, type IslandShape } from '../../shared/surfaces'
import { useApi } from '../api'
import { Inbox } from '../inbox/Inbox'
import { usePainted, useSettings } from '../look'

/** At rest it's the notch; open it's the inbox; closing, it's going back into the notch. */
type Phase = 'rest' | 'open' | 'closing'

/** How long it takes to go back into the notch (styles.css, .island). */
const CLOSING_MS = 200

/** Where there's no notch it rests as a sliver of nothing at the top edge's middle. */
const NO_NOTCH = { width: 160, height: 0 }

/** The pointer resting on the notch this long opens it; off the island this long, it closes (as
 * the previous Pico did). */
const HOVER_OPEN_MS = 70
const HOVER_CLOSE_MS = 90

/** How far its sides curve out into the top edge (styles.css, .island-shape's room for them). */
const EAR = 10

/** The island's outline in its shape's box (`EAR` wider each side than the island): the top edge,
 * flush with the screen's; the curve where each side meets it (`ear`); the sides `side` in from
 * the island's edges, down to `height`; the bottom corners `radius` round. Always the same steps,
 * so one outline moves smoothly into another. */
function outline(side: number, height: number, radius: number, ear: number): string {
  const left = EAR + side
  const right = EAR + ISLAND.width - side
  const r = Math.min(radius, height / 2, (right - left) / 2)
  const e = Math.min(ear, height)
  return [
    `M ${left - e} 0 H ${right + e}`,
    `A ${e} ${e} 0 0 0 ${right} ${e}`,
    `V ${height - r} A ${r} ${r} 0 0 1 ${right - r} ${height}`,
    `H ${left + r} A ${r} ${r} 0 0 1 ${left} ${height - r}`,
    `V ${e} A ${e} ${e} 0 0 0 ${left - e} 0 Z`,
  ].join(' ')
}

export function Island() {
  const api = useApi()
  const shown = useSettings({ dark: true })
  usePainted(shown !== null)
  const [shape, setShape] = useState<IslandShape>({ notch: null })
  const [phase, setPhase] = useState<Phase>('rest')
  /** Open and done growing: its height follows what it shows at once, never cut off on the way. */
  const [settled, setSettled] = useState(false)
  /** Counts opens and closes, so an open that a close overtook doesn't finish. */
  const turn = useRef(0)
  const body = useRef<HTMLDivElement>(null)
  const [bodyHeight, setBodyHeight] = useState(0)

  useEffect(() => {
    void api.islandShape().then(setShape)
    return api.onIslandShape(setShape)
  }, [api])
  /** Where it is now, for what the app says next. */
  const opens = shown?.settings.config.app.island_opens ?? 'hover'
  const now = useRef({ shape, phase, opens })
  now.current = { shape, phase, opens }
  // Opening on hover: the pointer resting on the notch opens it; leaving the island closes it,
  // unless you've started typing in it.
  const hovering = useRef<number | undefined>(undefined)
  useEffect(
    () =>
      api.onIslandPointer((inside) => {
        clearTimeout(hovering.current)
        const { phase: at, opens: how } = now.current
        if (how !== 'hover') return
        const typing = (document.querySelector<HTMLInputElement>('[data-testid=prompt]')?.value ?? '').trim() !== ''
        if (inside && at !== 'open') hovering.current = window.setTimeout(() => api.openIsland('hover'), HOVER_OPEN_MS)
        else if (!inside && at === 'open' && !typing) {
          hovering.current = window.setTimeout(() => api.dismiss(), HOVER_CLOSE_MS)
        }
      }),
    [api],
  )
  const island = useRef<HTMLDivElement>(null)
  useEffect(
    () =>
      api.onIslandOpen((s) => {
        turn.current++
        setSettled(false)
        // Out of the notch it rests in (or back out, if it was going in), from the next frame.
        if (JSON.stringify(s) === JSON.stringify(now.current.shape) && now.current.phase !== 'open') {
          setPhase('open')
          return
        }
        // Another notch: at rest in it first (drawn so at once, its style worked out now), then out.
        flushSync(() => {
          setShape(s)
          setPhase('rest')
        })
        void island.current?.getBoundingClientRect()
        setPhase('open')
      }),
    [api],
  )
  // Back in the notch once it has shrunk into it (or at once, with Reduce Motion): typing goes
  // back to the app you were in.
  const rested = () => {
    setPhase('rest')
    api.closed()
  }
  useEffect(
    () =>
      api.onIslandClose(() => {
        const mine = ++turn.current
        setSettled(false)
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

  // Where the island is, for the app: the pointer goes through everywhere else. At rest, the
  // notch (a click there opens it), or nowhere without one.
  const centred = (width: number, height: number) => ({ x: (innerWidth - width) / 2, y: 0, width, height })
  const hot = open
    ? centred(ISLAND.width + EAR * 2, bodyHeight)
    : shape.notch && centred(rest.width + EAR * 2, rest.height)
  const hotKey = JSON.stringify(hot)
  useEffect(() => api.islandHot(JSON.parse(hotKey)), [api, hotKey])

  // The island is drawn at its open size all along, still; what shows of it is clipped to its
  // outline now (the notch, or open), and the outline moves. The compositor animates a clip by
  // itself, frame after frame, whatever the page is doing; the curves into the top edge are part
  // of the outline, so they move with its sides exactly; and what's in it never moves, so it
  // can't wobble.
  const full = top + ISLAND.maxHeight
  const width = open ? ISLAND.width : rest.width
  const height = open ? bodyHeight : rest.height
  const radius = open ? ISLAND.radius : Math.min(10, rest.height / 2)
  const side = (ISLAND.width - width) / 2
  // Without a notch there's nothing at rest, curves included.
  const ear = open || shape.notch ? EAR : 0
  const style = {
    '--top': `${top}px`,
    '--island-width': `${ISLAND.width}px`,
    '--ear': `${EAR}px`,
    '--full': `${full}px`,
    '--clip': `path('${outline(side, height, radius, ear)}')`,
  } as CSSProperties

  return (
    // A click beside the island, in the room for its top corners' curves, puts it away like a
    // click anywhere else.
    <div className="island-room" onMouseDown={(e) => e.target === e.currentTarget && api.dismiss()}>
      <div
        ref={island}
        className="island"
        data-testid="island"
        data-phase={phase}
        data-settled={settled || undefined}
        data-width={width}
        data-height={height}
        style={style}
        onMouseDown={() => !open && api.openIsland('click')}
      >
        <div
          className="island-shape"
          onTransitionEnd={(e) => {
            if (e.target !== e.currentTarget || e.propertyName !== 'clip-path') return
            if (phase === 'open') setSettled(true)
            else if (phase === 'closing') {
              turn.current++
              rested()
            }
          }}
        >
          <div className="island-body" ref={body}>
            <Inbox notice={shown?.notice ?? null} onDismiss={() => api.dismiss()} />
          </div>
        </div>
      </div>
    </div>
  )
}
