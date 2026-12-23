// Your time, as this window sees it, so Settings → Usage can say what each project, task and card
// took of yours as well as the agents': a card open while the window is in front of you (up to ten
// minutes a look), and the time between keystrokes as you write to Pico (a longer pause than half a
// minute isn't writing), sent with what you wrote.

import { useEffect, useMemo, useSyncExternalStore } from 'react'
import type { Attended } from '../../shared/agents'
import { useApi } from '../api'

/** The longest pause between keystrokes that still counts as writing. */
const PAUSE_MS = 30_000
/** The longest one look at a card counts for: open longer than that, you weren't reading it. */
const LOOK_MS = 10 * 60_000
/** Anything shorter isn't worth saying. */
const LEAST_MS = 1000

export class AttentionClock {
  private reading: { on: string; since: number } | null = null
  private writing = 0
  private lastKey: number | null = null

  constructor(
    private readonly spent: (a: Attended) => void,
    private readonly now: () => number = Date.now,
  ) {}

  /** What's in front of you now: a card, by key, or nothing. */
  look(on: string | null): void {
    if ((this.reading?.on ?? null) === on) return
    const now = this.now()
    if (this.reading) {
      const ms = Math.min(now - this.reading.since, LOOK_MS)
      if (ms >= LEAST_MS) this.spent({ on: this.reading.on, how: 'read', ms: Math.round(ms) })
    }
    this.reading = on === null ? null : { on, since: now }
  }

  /** You typed. */
  typed(): void {
    const now = this.now()
    if (this.lastKey !== null && now - this.lastKey <= PAUSE_MS) this.writing += now - this.lastKey
    this.lastKey = now
  }

  /** How long you wrote what you're sending; what you write next starts from nothing. */
  wrote(): number {
    const ms = Math.round(this.writing)
    this.writing = 0
    this.lastKey = null
    return ms >= LEAST_MS ? ms : 0
  }
}

const subscribe = (changed: () => void) => {
  const events = ['focus', 'blur'] as const
  for (const e of events) window.addEventListener(e, changed)
  document.addEventListener('visibilitychange', changed)
  return () => {
    for (const e of events) window.removeEventListener(e, changed)
    document.removeEventListener('visibilitychange', changed)
  }
}

/** The clock for this window, with card `open` (by key) read while it's in front. */
export function useAttention(open: string | null): AttentionClock {
  const api = useApi()
  const clock = useMemo(() => new AttentionClock(api.attend), [api])
  const inFront = useSyncExternalStore(subscribe, () => document.hasFocus() && !document.hidden)
  const read = inFront ? open : null
  useEffect(() => clock.look(read), [clock, read])
  // The window closing (the island goes back into the notch) ends the look too.
  useEffect(() => {
    const end = () => clock.look(null)
    window.addEventListener('pagehide', end)
    return () => {
      window.removeEventListener('pagehide', end)
      end()
    }
  }, [clock])
  return clock
}
