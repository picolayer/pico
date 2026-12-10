// What the hub and its clients say to each other: the same shapes as crates/protocol.

/** What you told Pico, as the hub keeps it. */
export interface Request {
  key: string
  seq: number
  text: string
  /** When it was said, in ms since the epoch. */
  at: number
}

/** Everything the panel shows, as of `cursor`, newest first. */
export interface View {
  cursor: number
  requests: Request[]
}

/** One change: the request at `key` is now `value` (null: it's gone). */
export interface Patch {
  cursor: number
  key: string
  value: Request | null
}

export interface Health {
  ok: boolean
  version: string
}

/** The most requests a view holds. */
export const VIEW_LIMIT = 200

export const EMPTY_VIEW: View = { cursor: 0, requests: [] }

/** `view` with `patch` applied, newest first; a patch at or before the cursor is already in. */
export function apply(view: View, patch: Patch): View {
  if (patch.cursor <= view.cursor) return view
  const requests = view.requests.filter((r) => r.key !== patch.key)
  if (patch.value) {
    const value = patch.value
    const at = requests.findIndex((x) => x.seq < value.seq)
    requests.splice(at === -1 ? requests.length : at, 0, value)
  }
  return { cursor: patch.cursor, requests: requests.slice(0, VIEW_LIMIT) }
}
