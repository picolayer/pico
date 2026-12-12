// The island: the inbox in a black shape that grows out of the notch, the prompt just below it,
// and shrinks back into it when put away (Esc, a click elsewhere or on the notch again, or the
// hotkey); the pointer resting on the notch, or a click, opens it (Settings). It's as tall as what
// it shows. Black outside, like the notch it comes out of; inside, a panel in the theme's colours,
// light or dark.
// On a screen without a notch, a notch, a pill or nothing stands where it would be (Settings).
// Its window is always there, see-through: this page tells the app where the island is, and the
// pointer goes through everywhere else.

import { type CSSProperties, useCallback, useEffect, useEffectEvent, useLayoutEffect, useRef, useState } from 'react'
import { flushSync } from 'react-dom'
import { ISLAND, type IslandShape, type Rect, STAND_IN_WIDTH } from '../../shared/surfaces'
import { useApi } from '../api'
import { FIRST_LOOK } from '../../shared/cards'
import { FIRST_SNOOZE } from '../../shared/snooze'
import { Inbox } from '../inbox/Inbox'
import { usePainted, useSettings } from '../look'

/** At rest it's the notch; open it's the inbox; closing, it's going back into the notch. */
type Phase = 'rest' | 'open' | 'closing'

/** How long it takes to go back into the notch (styles.css, .island). */
const CLOSING_MS = 200

/** The pointer resting on the notch this long opens it; off the island this long, it closes. */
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
  const shown = useSettings()
  usePainted(shown !== null)
  const [shape, setShape] = useState<IslandShape>({ notch: null, menuBar: 24 })
  /** The pointer is on it (at rest: where the notch is, or would be). */
  const [pointerOn, setPointerOn] = useState(false)
  /** Something is open over the inbox (a menu, a dialog): it may reach past the island. */
  const [popup, setPopup] = useState(false)
  /** Something's typed in the prompt: leaving the island doesn't close it then. */
  const typed = useRef(false)
  const onTyping = useCallback((on: boolean) => {
    typed.current = on
  }, [])
  const [phase, setPhase] = useState<Phase>('rest')
  /** Open and done growing: its height follows what it shows at once, never cut off on the way. */
  const [settled, setSettled] = useState(false)
  /** Counts opens and closes, so an open that a close overtook doesn't finish. */
  const turn = useRef(0)
  const body = useRef<HTMLDivElement>(null)
  const [bodyHeight, setBodyHeight] = useState(0)

  useEffect(() => {
    // The first answer, unless a newer shape came first.
    let heard = false
    void api.islandShape().then((s) => !heard && setShape(s))
    return api.onIslandShape((s) => {
      heard = true
      setShape(s)
    })
  }, [api])
  const opens = shown?.settings.config.app.island_opens ?? 'hover'
  // Opening on hover: the pointer resting on the notch opens it; leaving the island closes it,
  // unless you've started typing in it.
  const hovering = useRef<number | undefined>(undefined)
  const onPointer = useEffectEvent((inside: boolean) => {
    setPointerOn(inside)
    clearTimeout(hovering.current)
    if (opens !== 'hover') return
    const typing = typed.current
    if (inside && phase !== 'open') hovering.current = window.setTimeout(() => api.openIsland(), HOVER_OPEN_MS)
    else if (!inside && phase === 'open' && !typing) {
      hovering.current = window.setTimeout(() => api.dismiss(), HOVER_CLOSE_MS)
    }
  })
  useEffect(() => api.onIslandPointer((inside) => onPointer(inside)), [api])
  const island = useRef<HTMLDivElement>(null)
  const onOpen = useEffectEvent((s: IslandShape) => {
    turn.current++
    setSettled(false)
    // Out of the notch it rests in (or back out, if it was going in), from the next frame.
    if (JSON.stringify(s) === JSON.stringify(shape) && phase !== 'open') {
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
  })
  useEffect(() => api.onIslandOpen((s) => onOpen(s)), [api])
  // Back in the notch once it has shrunk into it (or at once, with Reduce Motion): typing goes
  // back to the app you were in.
  const rested = useCallback(() => {
    setPhase('rest')
    api.closed()
  }, [api])
  useEffect(
    () =>
      api.onIslandClose(() => {
        const mine = ++turn.current
        setSettled(false)
        if (document.documentElement.dataset.motion === 'reduced') {
          rested()
          return
        }
        setPhase('closing')
        // Closed before it had grown, nothing moves and no transition ends: done after as long anyway.
        setTimeout(() => turn.current === mine && rested(), CLOSING_MS + 50)
      }),
    [api, rested],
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

  // Below the notch, or where it would be: as tall as the menu bar without one.
  const top = shape.notch?.height ?? shape.menuBar
  const open = phase === 'open'
  // At rest: the notch; without one, a notch or a pill standing in for it, or nothing until the
  // pointer touches the top of the screen there.
  const without = shown?.settings.config.app.without_notch ?? 'pill'
  const notchLike = { width: shape.notch?.width ?? STAND_IN_WIDTH, height: top, radius: 10, ear: EAR }
  const rest = shape.notch
    ? notchLike
    : without === 'pill'
      ? { ...notchLike, radius: top / 2, ear: 0 }
      : without === 'notch' || pointerOn
        ? notchLike
        : { ...notchLike, height: 0, radius: 0, ear: 0 }

  // Where the island is, for the app: the pointer goes through everywhere else. At rest, the
  // notch, or where it would be (resting there, or a click, opens it).
  const centred = (width: number, height: number): Rect => ({ x: (innerWidth - width) / 2, y: 0, width, height })
  // With a popup open, the whole window: a click on the popup, or beside it to close it, is the
  // page's.
  const hot = popup
    ? { x: 0, y: 0, width: innerWidth, height: innerHeight }
    : open
      ? centred(ISLAND.width + EAR * 2, bodyHeight)
      : centred(notchLike.width + EAR * 2, top)
  const hotKey = JSON.stringify(hot)
  useEffect(() => api.islandHot(JSON.parse(hotKey) as Rect), [api, hotKey])

  // The island is drawn at its open size all along, still; what shows of it is clipped to its
  // outline now (the notch, or open), and the outline moves. The compositor animates a clip by
  // itself, frame after frame, whatever the page is doing; the curves into the top edge are part
  // of the outline, so they move with its sides exactly; and what's in it never moves, so it
  // can't wobble.
  const full = top + ISLAND.maxHeight
  const width = open ? ISLAND.width : rest.width
  const height = open ? bodyHeight : rest.height
  const radius = open ? ISLAND.radius : rest.radius
  const side = (ISLAND.width - width) / 2
  const ear = open ? EAR : rest.ear
  const style = {
    '--top': `${top}px`,
    '--island-width': `${ISLAND.width}px`,
    '--ear': `${EAR}px`,
    '--full': `${full}px`,
    '--clip': `path('${outline(side, height, radius, ear)}')`,
  } as CSSProperties

  return (
    // A click beside the island, in the room for its top corners' curves, puts it away like a
    // click anywhere else (with a popup open, it closes the popup instead).
    <div className="island-room" onMouseDown={(e) => e.target === e.currentTarget && !popup && api.dismiss()}>
      <div
        ref={island}
        className="island"
        data-testid="island"
        data-phase={phase}
        data-settled={settled || undefined}
        data-width={width}
        data-height={height}
        style={style}
        // A click on the notch opens it; open, a click in the black band along its top (where the
        // notch is) puts it back, as Esc does.
        onMouseDown={(e) => {
          if (!open) api.openIsland()
          else if (e.clientY < top) api.dismiss()
        }}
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
            {/* In the notch, it isn't there for a screen reader either (the keyboard can't reach
                it: its window isn't the one in front). */}
            <main className="island-panel" aria-hidden={phase === 'rest' || undefined}>
              <Inbox
                notice={shown?.notice ?? null}
                cards={shown?.settings.config.inbox.cards ?? FIRST_LOOK}
                snooze={shown?.settings.config.inbox.snooze.options ?? FIRST_SNOOZE}
                onDismiss={() => api.dismiss()}
                onSettings={() => api.openSettings()}
                onPopup={setPopup}
                onTyping={onTyping}
                active={open}
              />
            </main>
          </div>
        </div>
      </div>
    </div>
  )
}
