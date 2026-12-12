// The prompt's text field, with a caret 2 points wide. Chromium draws a 1-point caret and can't be
// told otherwise, so the field's own is hidden and this one drawn where it would be: in the
// accent colour, blinking as a Mac's does (on and off twice a second, by a timer: an endless CSS
// animation would have the page draw every frame), steady while you type or move it, and gone
// while text is selected or its window doesn't have the keyboard.

import { useDirection } from '@base-ui/react/direction-provider'
import { type ComponentProps, type Ref, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'

/** Where the caret is, in the field. */
export interface At {
  x: number
  y: number
  height: number
  /** Changes whenever it moves: the caret is drawn anew, on, and blinks from there. */
  moved: number
}

/** How long the caret is on, then off (a Mac's blinks at about this). */
const BLINK_MS = 530

/** Whether `text` reads right to left, as its first letter does (null: it has none). */
function rightToLeft(text: string): boolean | null {
  const first = /\p{L}/u.exec(text)?.[0]
  return first === undefined
    ? null
    : /[\p{Script=Hebrew}\p{Script=Arabic}\p{Script=Syriac}\p{Script=Thaana}]/u.test(first)
}

let measurer: CanvasRenderingContext2D | null = null

/** How wide `text` is in `font`, measured off the page. */
function widthOf(text: string, font: string): number {
  measurer ??= document.createElement('canvas').getContext('2d')
  if (!measurer) return 0
  measurer.font = font
  return measurer.measureText(text).width
}

/** What doesn't change as you type: the field's font, where its text starts (its left edge, or
 * its right one written right to left), how much fits. */
interface Fit {
  font: string
  left: number
  right: number
  top: number
  /** How wide its text can be before it scrolls. */
  room: number
  fieldHeight: number
  caretHeight: number
}

/** Read from the page, which lays it out first: done when the field's size or style may have
 * changed, never per key (with 250 rows coming back into view, a key spent 4 ms on it). */
function fit(el: HTMLInputElement): Fit {
  const s = getComputedStyle(el)
  const pad = parseFloat(s.paddingLeft)
  return {
    font: `${s.fontStyle} ${s.fontWeight} ${s.fontSize} ${s.fontFamily}`,
    left: el.offsetLeft + pad,
    right: el.offsetLeft + el.clientWidth - parseFloat(s.paddingRight),
    top: el.offsetTop,
    room: el.clientWidth - pad - parseFloat(s.paddingRight),
    fieldHeight: el.offsetHeight,
    caretHeight: Math.round(parseFloat(s.fontSize) * 1.2),
  }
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
  const fits = useRef<Fit | null>(null)

  /** Put the caret where the selection is; `again`, measuring the field anew first. */
  const place = useCallback((again: boolean) => {
    const el = field.current
    if (!el || !document.hasFocus() || document.activeElement !== el || el.selectionStart !== el.selectionEnd) {
      setCaret(null)
      return
    }
    const f = again || !fits.current ? (fits.current = fit(el)) : fits.current
    const before = widthOf(el.value.slice(0, el.selectionStart ?? 0), f.font)
    const all = widthOf(el.value, f.font)
    // The field sits at its left edge, or its right one written right to left (as the language
    // is); what's typed reads its own way (as its first letter does), from its own start.
    const fieldRtl = el.matches(':dir(rtl)')
    const textRtl = rightToLeft(el.value) ?? fieldRtl
    const start = fieldRtl ? (textRtl ? f.right : f.right - all) : textRtl ? f.left + all : f.left
    const x = textRtl ? start - before : start + before
    // A line too long for the field scrolls it: only then is how far worth asking the page (written
    // right to left, Chromium counts it below 0).
    const scrolled = all > f.room ? el.scrollLeft : 0
    setCaret((c) => ({
      x: x - scrolled,
      y: f.top + (f.fieldHeight - f.caretHeight) / 2,
      height: f.caretHeight,
      moved: (c?.moved ?? 0) + 1,
    }))
  }, [])

  // Typing, arrows, clicks and ⌘A all move the selection; scrolling a long line moves the text.
  // A new size, or the keyboard coming back (the font may have changed in Settings meanwhile),
  // measures the field anew.
  useEffect(() => {
    const el = field.current
    if (!el) return
    const moved = () => place(false)
    const measured = () => place(true)
    const observer = new ResizeObserver(measured)
    observer.observe(el)
    document.addEventListener('selectionchange', moved)
    el.addEventListener('scroll', moved)
    el.addEventListener('focus', measured)
    el.addEventListener('blur', moved)
    window.addEventListener('focus', measured)
    window.addEventListener('blur', moved)
    return () => {
      observer.disconnect()
      window.removeEventListener('focus', measured)
      window.removeEventListener('blur', moved)
      document.removeEventListener('selectionchange', moved)
      el.removeEventListener('scroll', moved)
      el.removeEventListener('focus', measured)
      el.removeEventListener('blur', moved)
    }
  }, [place])
  // The text changed, and with it where the caret is; or the font did, or the way the language is
  // written.
  const direction = useDirection()
  useLayoutEffect(() => place(false), [place, props.value])
  useLayoutEffect(() => place(true), [place, props.style, direction])
  return (
    <div className="prompt-field">
      <input {...props} ref={attach} />
      {caret && <Caret key={caret.moved} at={caret} />}
    </div>
  )
}

/** The caret at `at`: on as it's drawn (anew each time it moves), then off and on until it moves
 * again. Its blinking draws only itself, not the field. */
export function Caret(props: { at: At }) {
  const [on, setOn] = useState(true)
  useEffect(() => {
    const t = setInterval(() => setOn((o) => !o), BLINK_MS)
    return () => clearInterval(t)
  }, [])
  const { x, y, height } = props.at
  return <span className="caret" data-off={on ? undefined : ''} aria-hidden style={{ left: x, top: y, height }} />
}
