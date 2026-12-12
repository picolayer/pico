// The island opening on hover: the pointer resting on the notch opens it, and leaving the island
// closes it, unless you're typing in it. Each waits a moment, and the pointer's next move calls it
// off: passing over the notch doesn't open it.

/** The pointer resting on the notch this long opens it; off the island this long, it closes. */
export const HOVER_OPEN_MS = 70
export const HOVER_CLOSE_MS = 90

export function hovering(open: () => void, close: () => void) {
  let waiting: ReturnType<typeof setTimeout> | undefined
  const cancel = () => clearTimeout(waiting)
  return {
    /** The pointer came onto the island (`inside`) or left it, the island being as `now` says. */
    pointer(inside: boolean, now: { open: boolean; typing: boolean }) {
      cancel()
      if (inside && !now.open) waiting = setTimeout(open, HOVER_OPEN_MS)
      else if (!inside && now.open && !now.typing) waiting = setTimeout(close, HOVER_CLOSE_MS)
    },
    /** Calls off what's waiting (the island opening on a click instead, say). */
    cancel,
  }
}
