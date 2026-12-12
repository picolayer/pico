// The app's link to the hub: started or found, followed (its view kept here and relayed to every
// window following it), and what windows ask of it (say, answer, undo, snooze) passed on. Windows
// never hold the hub's token.

import type { WebContents } from 'electron'
import type { FromHub } from '../shared/api'
import { EMPTY_VIEW, type Problem, type View, apply } from '../shared/protocol'
import { HubClient, follow, problemOf, startHub } from './hub'
import { hear, respond, tell } from './ipc'

export function hubLink(o: {
  dir: string
  exe: string
  port: number
  version: string
  /** Started detached, to keep running after the app quits (not in tests). */
  detached: boolean
  heard: (e: FromHub) => void
}) {
  let hub: HubClient | null = null
  let view: View = EMPTY_VIEW
  let away: Problem | null = null
  const followers = new Set<WebContents>()

  const relay = (m: FromHub) => {
    for (const wc of followers) {
      if (wc.isDestroyed()) followers.delete(wc)
      else tell(wc, 'pico:hub', m)
    }
  }
  /** What a window asked of the hub: null, or why it wouldn't (shown where it was asked). */
  const toHub = async (f: (hub: HubClient) => Promise<unknown>): Promise<Problem | null> => {
    try {
      if (!hub) throw new Error("can't reach the hub")
      await f(hub)
      return null
    } catch (e) {
      return problemOf(e)
    }
  }

  respond('pico:say', async (_, text) => {
    try {
      if (!hub) throw new Error("can't reach the hub")
      return { key: (await hub.say(text)).key }
    } catch (e) {
      return { error: problemOf(e) }
    }
  })
  respond('pico:full-text', async (_, hash) => {
    try {
      if (!hub) throw new Error("can't reach the hub")
      return { text: await hub.fullText(String(hash)) }
    } catch (e) {
      return { error: problemOf(e) }
    }
  })
  hear('pico:open-card', (_, key) => void toHub((h) => h.openCard(key)))
  respond('pico:answer', (_, key, answer) => toHub((h) => h.answer(key, answer)))
  respond('pico:undo', (_, key) => toHub((h) => h.undo(key)))
  respond('pico:snooze', (_, key, until) => toHub((h) => h.snooze(key, until)))
  respond('pico:unsnooze', (_, key) => toHub((h) => h.unsnooze(key)))
  // A window that goes without unfollowing is dropped at the next relay.
  hear('pico:follow', (e) => {
    followers.add(e.sender)
    tell(e.sender, 'pico:hub', { kind: 'loaded', view })
    if (away) tell(e.sender, 'pico:hub', { kind: 'away', why: away })
  })
  hear('pico:unfollow', (e) => followers.delete(e.sender))

  return {
    /** The hub's view as the windows should show it. */
    view: () => view,

    /** Start (or find) the hub, then follow it for as long as the app runs. */
    async connect(): Promise<void> {
      try {
        hub = await startHub(o.dir, o.version, o.exe, o.port, o.detached)
      } catch (e) {
        console.error(`the hub didn't start: ${String(e)}`)
      }
      follow(
        // The hub as it was found; lost (or never found), as its folder says it is now: one started
        // late, or again with another port or token.
        () => {
          if (!hub) {
            try {
              hub = HubClient.fromDir(o.dir)
            } catch {
              // Not running yet: tried again with the next try.
            }
          }
          return hub
        },
        (e) => {
          if (e.kind === 'loaded') {
            view = e.view
            away = null
          } else if (e.kind === 'patch') {
            view = apply(view, e.patch)
            away = null
          } else away = e.why
          o.heard(e)
          relay(e)
        },
        () => {
          hub = null
        },
      )
    },

    /** Ask the hub to stop (a test's hub is its own). */
    stop(): void {
      if (hub) void hub.stop().catch(() => {})
    },
  }
}
