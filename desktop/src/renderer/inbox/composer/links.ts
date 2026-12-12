// What each link's page says of itself (main/attach.ts reads it), asked for once per link and
// kept while Pico runs: every chip and popup for the same link shares it.

import { useEffect, useSyncExternalStore } from 'react'
import type { LinkPreview } from '../../../shared/api'
import { useApi } from '../../api'

/** By link: what its page says (null: it couldn't be read), or undefined while it's being read. */
const pages = new Map<string, LinkPreview | null | undefined>()
const listeners = new Set<() => void>()

/** What `url`'s page says of itself, once read (null till then, or if it can't be). */
export function useLinkPreview(url: string | null): LinkPreview | null {
  const api = useApi()
  const page = useSyncExternalStore(
    (f) => {
      listeners.add(f)
      return () => listeners.delete(f)
    },
    () => (url ? pages.get(url) : null),
  )
  useEffect(() => {
    if (!url || pages.has(url)) return
    pages.set(url, undefined)
    void api.linkPreview(url).then((p) => {
      pages.set(url, p)
      for (const f of listeners) f()
    })
  }, [api, url])
  return page ?? null
}
