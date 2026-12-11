// Developer mode in a window (shared/developer.ts): whether it's on, a way to log what happened
// here, and the feedback left on cards. While it's on, the window also logs by itself: each key
// (its name, not what's typed: a letter is "char") and how long until a frame showed it, each
// click and what it was on, slow frames, and errors.

import { type ReactNode, createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react'
import type { Feedback } from '../shared/developer'
import { useApi } from './api'

interface Developer {
  on: boolean
  /** Log `event`, about `data` (nothing while it's off). */
  record: (event: string, data?: Record<string, unknown>) => void
  feedback: Feedback[]
}

const D = createContext<Developer>({ on: false, record: () => {}, feedback: [] })

export function useDeveloper(): Developer {
  return useContext(D)
}

/** What an element is, for the log: its test id (and its card's key), else its tag. */
function what(el: EventTarget | null): Record<string, unknown> {
  if (!(el instanceof Element)) return {}
  const named = el.closest('[data-testid]')
  const card = el.closest('[data-key]')?.getAttribute('data-key')
  return {
    target: named?.getAttribute('data-testid') ?? el.tagName.toLowerCase(),
    ...(card ? { card } : {}),
  }
}

/** A key as the log has it: its name, with its modifiers; what's typed only as "char". */
function keyName(e: KeyboardEvent): string {
  const mods = `${e.ctrlKey ? '⌃' : ''}${e.altKey ? '⌥' : ''}${e.shiftKey ? '⇧' : ''}${e.metaKey ? '⌘' : ''}`
  const typed = e.key.length === 1 && !e.metaKey && !e.ctrlKey
  return typed ? 'char' : `${mods}${e.key.length === 1 ? e.key.toUpperCase() : e.key}`
}

export function Developing(props: { children: ReactNode }) {
  const api = useApi()
  const [on, setOn] = useState(false)
  const [feedback, setFeedback] = useState<Feedback[]>([])
  useEffect(() => {
    let live = true
    void api.settings().then((s) => live && setOn(s.config.developer.enabled))
    const off = api.onSettings((s) => setOn(s.config.developer.enabled))
    return () => {
      live = false
      off()
    }
  }, [api])
  useEffect(() => {
    if (!on) return
    let live = true
    void api.feedback().then((all) => live && setFeedback(all))
    const off = api.onFeedback(setFeedback)
    return () => {
      live = false
      off()
    }
  }, [api, on])
  const isOn = useRef(on)
  useEffect(() => {
    isOn.current = on
  }, [on])
  const record = useCallback(
    (event: string, data: Record<string, unknown> = {}) => {
      if (isOn.current) api.telemetry(event, data)
    },
    [api],
  )

  // What the window does by itself while it's on.
  useEffect(() => {
    if (!on) return
    const onKey = (e: KeyboardEvent) => {
      const started = performance.now()
      const about = { key: keyName(e), ...what(e.target) }
      requestAnimationFrame(() =>
        requestAnimationFrame(() => record('key', { ...about, ms: Math.round(performance.now() - started) })),
      )
    }
    const onClick = (e: MouseEvent) => record('click', what(e.target))
    const onError = (e: ErrorEvent) =>
      record('error', {
        message: e.message,
        source: e.filename,
        line: e.lineno,
        column: e.colno,
        stack: e.error?.stack,
      })
    const onRejection = (e: PromiseRejectionEvent) =>
      record('error.unhandled-rejection', {
        message: e.reason instanceof Error ? e.reason.message : String(e.reason),
        stack: e.reason instanceof Error ? e.reason.stack : undefined,
      })
    const onFocus = () => record('window.focus')
    const onBlur = () => record('window.blur')
    window.addEventListener('keydown', onKey, true)
    window.addEventListener('click', onClick, true)
    window.addEventListener('error', onError)
    window.addEventListener('unhandledrejection', onRejection)
    window.addEventListener('focus', onFocus)
    window.addEventListener('blur', onBlur)
    let slow: PerformanceObserver | null = null
    try {
      slow = new PerformanceObserver((list) => {
        for (const e of list.getEntries())
          record('long-task', { ms: Math.round(e.duration), start: Math.round(e.startTime) })
      })
      slow.observe({ type: 'longtask' })
    } catch {
      // No long tasks to observe here.
    }
    record('window.developer-mode', { title: document.title })
    return () => {
      window.removeEventListener('keydown', onKey, true)
      window.removeEventListener('click', onClick, true)
      window.removeEventListener('error', onError)
      window.removeEventListener('unhandledrejection', onRejection)
      window.removeEventListener('focus', onFocus)
      window.removeEventListener('blur', onBlur)
      slow?.disconnect()
    }
  }, [on, record])

  const value = useMemo(() => ({ on, record, feedback: on ? feedback : [] }), [on, record, feedback])
  return <D.Provider value={value}>{props.children}</D.Provider>
}
