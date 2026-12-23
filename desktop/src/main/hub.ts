// The hub, from the app's side: the one running, or one started from beside this app (it keeps
// running after the app quits); its HTTP API behind the token; and its live stream of changes,
// followed for as long as the app runs, reconnecting from the last cursor when it drops.

import { spawn } from 'node:child_process'
import { closeSync, createReadStream, existsSync, mkdirSync, openSync, readFileSync, rmSync } from 'node:fs'
import { basename, join } from 'node:path'
import { Readable } from 'node:stream'
import type { FromHub } from '../shared/api'
import { mediaTypeOf } from '../shared/media'
import type { AgentId, Attended, Spending } from '../shared/agents'
import {
  type Answer,
  type Attachment,
  type Card,
  type Change,
  EMPTY_VIEW,
  HUB_SETTINGS,
  type Health,
  type HubSettings,
  type Patch,
  type Problem,
  type Request,
  type Task,
  type View,
} from '../shared/protocol'

/** The hub wouldn't do what it was asked: why, as it says (a code, and its sentence). */
export class HubError extends Error {
  constructor(readonly problem: Problem) {
    super(problem.message)
  }
}

/** What a refused call's answer says: the hub's problem, or what it said, or its status. */
async function problemIn(r: Response): Promise<Problem> {
  const text = await r.text().catch(() => '')
  try {
    const p = JSON.parse(text) as Partial<Problem>
    if (typeof p.code === 'string' && typeof p.message === 'string') return { code: p.code, message: p.message }
  } catch {
    // Not the hub's JSON: an older hub, or something else answering.
  }
  return { code: 'internal', message: text || `${r.status} ${r.statusText}` }
}

/** `e`, or, when the hub found nothing at a call's path, `code` (`no_text`, `no_file`): the
 * hub's own `not_found` is said as a card gone. */
function missing(e: unknown, code: string): unknown {
  return e instanceof HubError && e.problem.code === 'not_found' ? new HubError({ ...e.problem, code }) : e
}

/** Why `e` happened, as a problem: the hub's own, or the hub couldn't be reached. */
export function problemOf(e: unknown): Problem {
  if (e instanceof HubError) return e.problem
  return { code: 'unreachable', message: e instanceof Error ? e.message : String(e) }
}

/** One call to the hub, as developer mode's telemetry logs it. */
interface HubCall {
  method: string
  path: string
  /** What was sent, cut to 2,000 characters. */
  body?: string
  /** Its HTTP status, or null if the hub wasn't reached. */
  status: number | null
  ms: number
  problem?: Problem
}

let observer: ((call: HubCall) => void) | null = null

/** How long a file may take to go up or come down: a screen recording can be large. */
const FILE_MS = 10 * 60_000

/** Only a hash names a kept text or file: nothing else reaches the path. */
const isHash = (hash: string) => /^[0-9a-f]{64}$/.test(hash)

/** Hear every call to the hub as it ends (null: stop). */
export function observeHub(f: ((call: HubCall) => void) | null): void {
  observer = f
}

export class HubClient {
  constructor(
    private readonly base: string,
    private readonly token: string,
  ) {}

  /** The hub whose files are in `dir`: its port from hub.json, its token from token. */
  static fromDir(dir: string): HubClient {
    const { port } = JSON.parse(readFileSync(join(dir, 'hub.json'), 'utf8')) as { port: number }
    const token = readFileSync(join(dir, 'token'), 'utf8').trim()
    return new HubClient(`http://127.0.0.1:${port}`, token)
  }

  private async call(path: string, init: RequestInit = {}, timeoutMs = 5000): Promise<Response> {
    const started = performance.now()
    const heard = (status: number | null, problem?: Problem) =>
      observer?.({
        method: init.method ?? 'GET',
        path,
        ...(typeof init.body === 'string' ? { body: init.body.slice(0, 2000) } : {}),
        status,
        ms: Math.round((performance.now() - started) * 10) / 10,
        ...(problem ? { problem } : {}),
      })
    let r: Response
    try {
      r = await fetch(`${this.base}${path}`, {
        ...init,
        headers: { authorization: `Bearer ${this.token}`, 'content-type': 'application/json', ...init.headers },
        signal: init.signal ?? AbortSignal.timeout(timeoutMs),
      })
    } catch (e) {
      heard(null, problemOf(e))
      throw e
    }
    if (!r.ok) {
      const problem = await problemIn(r)
      heard(r.status, problem)
      throw new HubError(problem)
    }
    heard(r.status)
    return r
  }

  async health(): Promise<Health> {
    return (await (await this.call('/v1/health', {}, 1000)).json()) as Health
  }

  /** Tell Pico `text`, with `files` (uploaded first; then `text` may be blank) and the entity keys
   * of the people and things it mentions, `wroteMs` having gone into writing it. */
  async say(text: string, files: Attachment[] = [], about: string[] = [], wroteMs = 0): Promise<Request> {
    const body = JSON.stringify({
      text,
      ...(files.length ? { files } : {}),
      ...(about.length ? { about } : {}),
      ...(wroteMs ? { wrote_ms: wroteMs } : {}),
    })
    // Its not_found is a file or mention the hub doesn't know, not a card.
    const r = await this.call('/v1/say', { method: 'POST', body }).catch((e) => Promise.reject(missing(e, 'unknown')))
    return (await r.json()) as Request
  }

  /** Upload the file at `path`, streamed from disk, for what you say to attach: named by its file
   * name, of media type `type` (by default guessed from its extension). */
  upload(path: string, type?: string): Promise<Attachment> {
    const name = basename(path)
    return this.putFile(name, type ?? mediaTypeOf(name), Readable.toWeb(createReadStream(path)) as ReadableStream)
  }

  /** Upload `bytes` (a pasted image, long pasted text) as a file called `name`, of media type `type`. */
  uploadBytes(name: string, type: string, bytes: Uint8Array): Promise<Attachment> {
    return this.putFile(name, type, bytes)
  }

  private async putFile(name: string, type: string, body: ReadableStream | Uint8Array): Promise<Attachment> {
    const init = {
      method: 'PUT',
      body,
      headers: { 'content-type': type },
      // A stream is sent as it's read.
      duplex: 'half',
    } as RequestInit
    return (await (await this.call(`/v1/files?name=${encodeURIComponent(name)}`, init, FILE_MS)).json()) as Attachment
  }

  /** The whole of a file attached to what was said, by its `hash`. */
  async file(hash: string): Promise<Buffer> {
    if (!isHash(hash)) throw new HubError({ code: 'no_file', message: `there's no file ${hash}` })
    const r = await this.call(`/v1/files/${hash}`, {}, FILE_MS).catch((e) => Promise.reject(missing(e, 'no_file')))
    return Buffer.from(await r.arrayBuffer())
  }

  private async post<T>(path: string, body: unknown = {}): Promise<T> {
    return (await (await this.call(path, { method: 'POST', body: JSON.stringify(body) })).json()) as T
  }

  /** You opened card `key`. */
  openCard(key: string): Promise<Card> {
    return this.post(`/v1/cards/${encodeURIComponent(key)}/open`)
  }

  /** Answer card `key`: held a few seconds, then it counts. */
  answer(key: string, answer: Answer): Promise<Card> {
    return this.post(`/v1/cards/${encodeURIComponent(key)}/answer`, answer)
  }

  /** Take back the answer to card `key` while it's held. */
  undo(key: string): Promise<Card> {
    return this.post(`/v1/cards/${encodeURIComponent(key)}/undo`)
  }

  /** Snooze card `key` until `until` (ms since the epoch; null: until it's brought back). */
  snooze(key: string, until: number | null): Promise<Card> {
    return this.post(`/v1/cards/${encodeURIComponent(key)}/snooze`, { until })
  }

  /** Bring snoozed card `key` back now. */
  unsnooze(key: string): Promise<Card> {
    return this.post(`/v1/cards/${encodeURIComponent(key)}/unsnooze`)
  }

  /** Try again with what you said, at `key`, that Pico couldn't deal with. */
  retry(key: string): Promise<Request> {
    return this.post(`/v1/requests/${encodeURIComponent(key)}/retry`)
  }

  /** Stop the work at `key`. */
  stopTask(key: string): Promise<Task> {
    return this.post(`/v1/tasks/${encodeURIComponent(key)}/stop`)
  }

  /** Change how Pico works: the settings as they are now. */
  async change(change: Change): Promise<HubSettings> {
    return (await (
      await this.call('/v1/settings', { method: 'PUT', body: JSON.stringify(change) })
    ).json()) as HubSettings
  }

  /** Have the hub ask each agent's program, soon, whose account it's signed in to and what's left of
   * its plan. */
  async look(): Promise<void> {
    await this.call('/v1/agents/look', { method: 'POST' })
  }

  /** Open `agent`'s own sign-in, for you to finish. */
  signIn(agent: AgentId): Promise<unknown> {
    return this.post(`/v1/agents/${encodeURIComponent(agent)}/sign-in`)
  }

  /** Go on with what waits for `agent`'s usage, now. */
  resume(agent: AgentId): Promise<unknown> {
    return this.post(`/v1/agents/${encodeURIComponent(agent)}/resume`)
  }

  /** Have the work at `key` go on with what's kept for critical work. */
  runNow(key: string): Promise<Task> {
    return this.post(`/v1/tasks/${encodeURIComponent(key)}/now`)
  }

  /** You spent time on something. */
  async attend(spent: Attended): Promise<void> {
    await this.call('/v1/attention', { method: 'POST', body: JSON.stringify(spent) })
  }

  /** Where usage and time went over the last `days`. */
  async spending(days: number): Promise<Spending> {
    return (await (await this.call(`/v1/usage?days=${days}`)).json()) as Spending
  }

  /** The whole of a long text the view names by `hash` (it shows its start). */
  async fullText(hash: string): Promise<string> {
    if (!isHash(hash)) throw new HubError({ code: 'no_text', message: `there's no text ${hash}` })
    const r = await this.call(`/v1/texts/${hash}`).catch((e) => Promise.reject(missing(e, 'no_text')))
    return r.text()
  }

  async view(): Promise<View> {
    const view = (await (await this.call('/v1/view')).json()) as View
    // What a hub from an earlier build doesn't say yet is as it is at first.
    return { ...EMPTY_VIEW, ...view, settings: { ...HUB_SETTINGS, ...view.settings } }
  }

  /** Ask the hub to stop: it finishes what's under way, ends its streams and exits. */
  async stop(): Promise<void> {
    await this.call('/v1/stop', { method: 'POST' })
  }

  /** Every change after `cursor`, as it happens, until the connection ends or `signal` aborts. */
  async *stream(cursor: number, signal: AbortSignal): AsyncGenerator<Patch> {
    const r = await this.call(`/v1/stream?after=${cursor}`, { signal })
    if (!r.body) throw new Error('the stream has no body')
    const decoder = new TextDecoder()
    let buffer = ''
    for await (const chunk of r.body) {
      buffer += decoder.decode(chunk, { stream: true })
      let end = buffer.indexOf('\n\n')
      while (end !== -1) {
        const event = buffer.slice(0, end)
        buffer = buffer.slice(end + 2)
        const data = event
          .split('\n')
          .filter((l) => l.startsWith('data:'))
          .map((l) => l.slice(5).trimStart())
          .join('\n')
        if (data) {
          let patch: Patch
          try {
            patch = JSON.parse(data) as Patch
          } catch {
            // The hub answered, with something unreadable: not a reason to look for another.
            throw new HubError({ code: 'internal', message: `an event that isn't JSON: ${data.slice(0, 200)}` })
          }
          yield patch
        }
        end = buffer.indexOf('\n\n')
      }
    }
  }
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

export async function answers(dir: string): Promise<HubClient | null> {
  try {
    const c = HubClient.fromDir(dir)
    await c.health()
    return c
  } catch {
    return null
  }
}

/** The hub for `dir`: the running one if it's this `version`, else this version's, started from
 * `exe` on `port` (0: any free port). */
export async function startHub(
  dir: string,
  version: string,
  exe: string,
  port: number,
  detached = true,
): Promise<HubClient> {
  const running = await answers(dir)
  if (running) {
    const health = await running.health()
    if (health.version === version) return running
    console.info(`replacing the hub of version ${health.version} with ${version}'s`)
    try {
      await running.stop()
    } catch (e) {
      // A hub from before it could be asked to stop: better the old hub than none.
      console.warn(`keeping the hub of version ${health.version}, which can't be stopped: ${String(e)}`)
      return running
    }
    for (const until = Date.now() + 5000; (await answers(dir)) && Date.now() < until;) await sleep(25)
  }
  mkdirSync(dir, { recursive: true })
  rmSync(join(dir, 'hub.json'), { force: true })
  if (!existsSync(exe)) throw new Error(`there's no hub at ${exe}`)
  const log = openSync(join(dir, 'hub.log'), 'w')
  const child = spawn(exe, ['serve', '--dir', dir, '--port', String(port)], {
    detached,
    stdio: ['ignore', 'ignore', log],
  })
  closeSync(log)
  // One that exists but can't run (not executable, another architecture) says so here.
  let failed: Error | null = null
  child.once('error', (e) => {
    failed = e
  })
  if (detached) child.unref()
  for (const until = Date.now() + 5000; Date.now() < until; await sleep(25)) {
    if (failed) throw new Error(`it couldn't run: ${String(failed)}`)
    const c = await answers(dir)
    if (c) return c
  }
  throw new Error(`it didn't answer within 5 s (see ${join(dir, 'hub.log')})`)
}

/** Follow the hub: load the view, then every change; when the connection drops, say so, wait
 * (250 ms, doubling to 5 s), and resume from the last cursor. Stops when the returned function is
 * called. */
export function follow(
  hub: () => HubClient | null,
  emit: (e: FromHub) => void,
  /** The hub couldn't be reached, or didn't know the token: find it again before the next try. */
  lost: () => void = () => {},
): () => void {
  const stop = new AbortController()
  void (async () => {
    let cursor: number | null = null
    let wait = 250
    while (!stop.signal.aborted) {
      try {
        const c = hub()
        if (!c) throw new Error("the hub hasn't started")
        if (cursor === null) {
          const view = await c.view()
          cursor = view.cursor
          emit({ kind: 'loaded', view })
        }
        for await (const patch of c.stream(cursor, stop.signal)) {
          cursor = patch.cursor
          wait = 250
          emit({ kind: 'patch', patch })
        }
        throw new Error('the stream ended')
      } catch (e) {
        if (stop.signal.aborted) return
        // The hub's log ends before where we were (it's another, or started anew): load its view
        // again rather than wait for what will never come.
        if (problemOf(e).code === 'ahead') {
          cursor = null
          continue
        }
        const why = problemOf(e)
        if (why.code === 'unreachable' || why.code === 'unauthorized') lost()
        emit({ kind: 'away', why })
        await sleep(wait)
        wait = Math.min(wait * 2, 5000)
      }
    }
  })()
  return () => stop.abort()
}
