// The app's link to the hub: started or found, followed (its view kept here and relayed to every
// window following it), and what windows ask of it (say, answer, undo, snooze, stop) passed on. Windows
// never hold the hub's token.

import type { WebContents } from 'electron'
import type { Spending } from '../shared/agents'
import type { FromHub } from '../shared/api'
import { type Attachment, EMPTY_VIEW, type Problem, type View, apply } from '../shared/protocol'
import { HubClient, follow, problemOf, startHub } from './hub'
import { hear, respond, tell } from './ipc'

export function hubLink(o: {
  dir: string
  exe: string
  port: number
  version: string
  /** Done before the hub is first started (Pico's folder settled). */
  ready?: Promise<void>
  /** Started detached, to keep running after the app quits (not in tests). */
  detached: boolean
  heard: (e: FromHub) => void
}) {
  let hub: HubClient | null = null
  let view: View = EMPTY_VIEW
  /** A view has come from the hub (till then, windows are told nothing has loaded). */
  let loaded = false
  /** The hub being started (or found), while it is. */
  let starting: Promise<void> | null = null
  /** Tries in a row the hub didn't answer: past a few, it's started again. */
  let missed = 0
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

  respond('pico:say', async (_, text, files, about, wroteMs) => {
    let key = ''
    const error = await toHub(async (h) => {
      key = (await h.say(String(text), files, about, wroteMs)).key
    })
    return error ? { error } : { key }
  })
  respond('pico:upload', async (_, file) => {
    let kept: Attachment | null = null
    const error = await toHub(async (h) => {
      if (typeof file !== 'object' || file === null) throw new Error('no file')
      kept = 'path' in file ? await h.upload(String(file.path)) : await h.uploadBytes(file.name, file.type, file.bytes)
    })
    return error ? { error } : { file: kept! }
  })
  respond('pico:full-text', async (_, hash) => {
    let text = ''
    const error = await toHub(async (h) => {
      text = await h.fullText(String(hash))
    })
    return error ? { error } : { text }
  })
  hear('pico:open-card', (_, key) => void toHub((h) => h.openCard(key)))
  respond('pico:answer', (_, key, answer) => toHub((h) => h.answer(key, answer)))
  respond('pico:undo', (_, key) => toHub((h) => h.undo(key)))
  respond('pico:snooze', (_, key, until) => toHub((h) => h.snooze(key, until)))
  respond('pico:unsnooze', (_, key) => toHub((h) => h.unsnooze(key)))
  respond('pico:retry', (_, key) => toHub((h) => h.retry(key)))
  respond('pico:stop-task', (_, key) => toHub((h) => h.stopTask(key)))
  respond('pico:change', (_, change) => toHub((h) => h.change(change)))
  hear('pico:look', () => void toHub((h) => h.look()))
  respond('pico:sign-in', (_, agent) => toHub((h) => h.signIn(agent)))
  respond('pico:resume', (_, agent) => toHub((h) => h.resume(agent)))
  respond('pico:run-now', (_, key) => toHub((h) => h.runNow(key)))
  hear('pico:attend', (_, spent) => void toHub((h) => h.attend(spent)))
  respond('pico:spending', async (_, days) => {
    let spending: Spending | null = null
    const error = await toHub(async (h) => {
      spending = await h.spending(Number(days))
    })
    return error ? { error } : { spending: spending! }
  })
  // A window that goes without unfollowing is dropped at the next relay.
  hear('pico:follow', (e) => {
    followers.add(e.sender)
    if (loaded) tell(e.sender, 'pico:hub', { kind: 'loaded', view })
    if (away) tell(e.sender, 'pico:hub', { kind: 'away', why: away })
  })
  hear('pico:unfollow', (e) => followers.delete(e.sender))

  return {
    /** The hub's view as the windows should show it. */
    view: () => view,

    /** Start (or find) the hub, and follow it for as long as the app runs; one that stops
     * answering (it crashed, say) is started again. Returns at once: until the hub answers, the
     * windows say they're waiting for it. */
    connect(): void {
      const start = (): Promise<void> =>
        (starting ??= (o.ready ?? Promise.resolve())
          .then(() => startHub(o.dir, o.version, o.exe, o.port, o.detached))
          .then((h) => {
            hub = h
          })
          .catch((e: unknown) => console.error(`the hub didn't start: ${String(e)}`))
          .finally(() => {
            starting = null
          }))
      // Followed once it's first started (or not): before that, nothing to say but that it's coming.
      void start().then(() =>
        follow(
          // The hub as it was found; lost (or never found), as its folder says it is now: one started
          // late, or again with another port or token.
          () => {
            if (!hub && !starting) {
              try {
                hub = HubClient.fromDir(o.dir)
              } catch {
                // Not running yet: tried again with the next try.
              }
            }
            return hub
          },
          (e) => {
            if (e.kind !== 'away') missed = 0
            if (e.kind === 'loaded') {
              view = e.view
              loaded = true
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
            // Gone for several tries in a row (some seconds): it isn't coming back by itself.
            if (++missed >= 5 && !starting) {
              missed = 0
              void start()
            }
          },
        ),
      )
    },

    /** Ask the hub to stop (a test's hub is its own). */
    stop(): void {
      if (hub) void hub.stop().catch(() => {})
    },
  }
}
