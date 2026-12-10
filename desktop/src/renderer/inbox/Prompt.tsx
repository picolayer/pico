// The prompt's text field, with a caret 2 points wide. Chromium draws a 1-point caret and can't be
// told otherwise, so the field's own is hidden and this one drawn where it would be: in the
// accent colour, blinking as a Mac's does (on and off twice a second, by a timer: an endless CSS
// animation would have the page draw every frame), steady while you type or move it, and gone
// while text is selected or its window doesn't have the keyboard.

import { type ComponentProps, type Ref, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'

/** Where the caret is, in the field. */
interface At {
  x: number
  y: number
  height: number
  /** Changes whenever it moves: the caret is drawn anew, on, and blinks from there. */
  moved: number
}

/** How long the caret is on, then off (a Mac's blinks at about this). */
const BLINK_MS = 530

let measurer: CanvasRenderingContext2D | null = null

/** How wide `text` is in `field`'s font. */
function widthOf(text: string, field: HTMLInputElement): number {
  measurer ??= document.createElement('canvas').getContext('2d')
  if (!measurer) return 0
  const s = getComputedStyle(field)
  measurer.font = `${s.fontStyle} ${s.fontWeight} ${s.fontSize} ${s.fontFamily}`
  return measurer.measureText(text).width
}

export function Prompt({ ref, ...props }: ComponentProps<'input'> & { ref?: Ref<HTMLInputElement> }) {
  const field = useRef<HTMLInputElement | null>(null)
  // The same function from one render to the next, so React doesn't let go of the field and take
  // it again each time the prompt is drawn.
  const attach = useCallback(
    (el: HTMLInputElement | null) => {
      field.current = el
      if (typeof ref === 'function') ref(el)
      else if (ref) ref.current = el
    },
    [ref],
  )
  const [caret, setCaret] = useState<At | null>(null)

  const place = useCallback(() => {
    const el = field.current
    if (!el || !document.hasFocus() || document.activeElement !== el || el.selectionStart !== el.selectionEnd) {
      setCaret(null)
      return
    }
    const s = getComputedStyle(el)
    const size = parseFloat(s.fontSize)
    const height = Math.round(size * 1.2)
    const x = el.offsetLeft + parseFloat(s.paddingLeft) + widthOf(el.value.slice(0, el.selectionStart ?? 0), el)
    setCaret((c) => ({
      x: x - el.scrollLeft,
      y: el.offsetTop + (el.offsetHeight - height) / 2,
      height,
      moved: (c?.moved ?? 0) + 1,
    }))
  }, [])

  // Typing, arrows, clicks and ⌘A all move the selection; scrolling a long line moves the text.
  useEffect(() => {
    const el = field.current
    if (!el) return
    const observer = new ResizeObserver(place)
    observer.observe(el)
    document.addEventListener('selectionchange', place)
    el.addEventListener('scroll', place)
    el.addEventListener('focus', place)
    el.addEventListener('blur', place)
    window.addEventListener('focus', place)
    window.addEventListener('blur', place)
    return () => {
      observer.disconnect()
      window.removeEventListener('focus', place)
      window.removeEventListener('blur', place)
      document.removeEventListener('selectionchange', place)
      el.removeEventListener('scroll', place)
      el.removeEventListener('focus', place)
      el.removeEventListener('blur', place)
    }
  }, [place])
  // The text changed (and with it where the caret is), or the font did.
  useLayoutEffect(place, [place, props.value, props.style])
  return (
    <div className="prompt-field">
      <input {...props} ref={attach} />
      {caret && <Caret key={caret.moved} at={caret} />}
    </div>
  )
}

/** The caret at `at`: on as it's drawn (anew each time it moves), then off and on until it moves
 * again. Its blinking draws only itself, not the field. */
function Caret(props: { at: At }) {
  const [on, setOn] = useState(true)
  useEffect(() => {
    const t = setInterval(() => setOn((o) => !o), BLINK_MS)
    return () => clearInterval(t)
  }, [])
  const { x, y, height } = props.at
  return <span className="caret" data-off={on ? undefined : ''} aria-hidden style={{ left: x, top: y, height }} />
}
