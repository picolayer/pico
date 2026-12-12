// One clock for everything that says when: ages ("2m"), when a snoozed card comes back, how long
// a send has been waiting. Read only where a time is shown, so it moving on (every 30 seconds)
// draws those again and nothing else; something happening elsewhere (the hub's patches) never
// moves it.

import { useSyncExternalStore } from 'react'

const EVERY_MS = 30_000

let now = Date.now()
const readers = new Set<() => void>()
let timer: ReturnType<typeof setInterval> | undefined

function subscribe(read: () => void): () => void {
  readers.add(read)
  if (readers.size === 1) timer = setInterval(tick, EVERY_MS)
  return () => {
    readers.delete(read)
    if (readers.size === 0) clearInterval(timer)
  }
}

/** Read the time again now (a send that's started, or might be slow by now), not at the next tick. */
export function tick(): void {
  now = Date.now()
  for (const read of readers) read()
}

/** The time, as of the clock's last tick. */
export function useNow(): number {
  return useSyncExternalStore(subscribe, () => now)
}
