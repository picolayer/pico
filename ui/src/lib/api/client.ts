// The daemon's HTTP API. Types come from the Rust protocol crate (`./types`, generated).

import type { Ack } from './types/Ack'
import type { AnswerRequest } from './types/AnswerRequest'
import type { AnswerResponse } from './types/AnswerResponse'
import type { AskResponse } from './types/AskResponse'
import type { Card } from './types/Card'
import type { CardId } from './types/CardId'
import type { DecisionId } from './types/DecisionId'
import type { MessageId } from './types/MessageId'
import type { StopResponse } from './types/StopResponse'
import type { StreamEvent } from './types/StreamEvent'
import type { UiEvents } from './types/UiEvents'

/** Where the daemon is and the token to use. */
export type Connection = { url: string; token: string }

/** The daemon answered with an error status. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message)
    this.name = 'ApiError'
  }
}

/** The daemon couldn't be reached at all. */
export class Unreachable extends Error {
  constructor(readonly url: string) {
    super(`can't reach monism at ${url}`)
    this.name = 'Unreachable'
  }
}

export interface Api {
  say(text: string): Promise<Ack>
  answer(id: DecisionId, req: AnswerRequest): Promise<AnswerResponse>
  /** Ask about an open decision; the answer comes with it, in the brief. */
  ask(id: DecisionId, question: string): Promise<AskResponse>
  stop(): Promise<StopResponse>
  dismissCard(id: CardId): Promise<Card>
  act(id: CardId, index: number): Promise<Ack>
  /**
   * Follow `GET /v1/events`: the brief now and whenever it changes, and lead messages after
   * `after` (or the last few, when `null`). Ends when the connection drops or `signal` aborts.
   */
  events(after: MessageId | null, signal: AbortSignal, notify?: boolean): AsyncIterable<StreamEvent>
  /** Record what you did in the panel (for debugging and improving it). */
  uiEvents(batch: UiEvents): Promise<void>
}

export class HttpApi implements Api {
  constructor(
    private readonly conn: Connection,
    /** Sent as `X-Monism-Client`, so the daemon's log says where a request came from. */
    private readonly client: 'desktop' | 'browser' = 'browser',
    private readonly fetchFn: typeof fetch = (...args) => fetch(...args),
  ) {}

  say(text: string): Promise<Ack> {
    return this.request('POST', '/v1/messages', { text })
  }

  answer(id: DecisionId, req: AnswerRequest): Promise<AnswerResponse> {
    return this.request('POST', `/v1/decisions/${id}/answer`, req)
  }

  ask(id: DecisionId, question: string): Promise<AskResponse> {
    return this.request('POST', `/v1/decisions/${id}/ask`, { question })
  }

  stop(): Promise<StopResponse> {
    return this.request('POST', '/v1/stop')
  }

  dismissCard(id: CardId): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/dismiss`)
  }

  act(id: CardId, index: number): Promise<Ack> {
    return this.request('POST', `/v1/cards/${id}/act`, { index })
  }

  async uiEvents(batch: UiEvents): Promise<void> {
    // keepalive: still delivered if the page is closing.
    await this.send('POST', '/v1/ui-events', batch, undefined, true)
  }

  /** The live stream. `notify`: this client posts notifications (the desktop app), so the
   * daemon sends them here instead of posting them itself. */
  async *events(after: MessageId | null, signal: AbortSignal, notify = false): AsyncGenerator<StreamEvent> {
    const params = new URLSearchParams()
    if (after !== null) params.set('after', String(after))
    if (notify) params.set('notify', 'true')
    const query = params.size ? `?${params}` : ''
    const resp = await this.send('GET', `/v1/events${query}`, undefined, signal)
    if (!resp.body) return
    for await (const { event, data } of parseSse(resp.body, signal)) {
      if (event === 'brief' || event === 'message' || event === 'activity' || event === 'notification') {
        yield { event, data: JSON.parse(data) } as StreamEvent
      }
    }
  }

  private async request<T>(method: string, path: string, body?: unknown): Promise<T> {
    const resp = await this.send(method, path, body)
    return (await resp.json()) as T
  }

  private async send(
    method: string,
    path: string,
    body?: unknown,
    signal?: AbortSignal,
    keepalive = false,
  ): Promise<Response> {
    const headers: Record<string, string> = {
      Authorization: `Bearer ${this.conn.token}`,
      'X-Monism-Client': this.client,
    }
    if (body !== undefined) headers['Content-Type'] = 'application/json'
    let resp: Response
    try {
      resp = await this.fetchFn(this.conn.url + path, {
        method,
        headers,
        body: body === undefined ? undefined : JSON.stringify(body),
        signal,
        keepalive,
      })
    } catch (e) {
      if (signal?.aborted) throw e
      throw new Unreachable(this.conn.url)
    }
    if (!resp.ok) {
      const text = await resp.text()
      let message = text
      try {
        message = (JSON.parse(text) as { error?: string }).error ?? text
      } catch {
        // not JSON: use the text
      }
      throw new ApiError(resp.status, message || resp.statusText)
    }
    return resp
  }
}

/** Server-sent events from a byte stream: `{event, data}` per event; comments are skipped. */
export async function* parseSse(
  body: ReadableStream<Uint8Array>,
  signal?: AbortSignal,
): AsyncGenerator<{ event: string; data: string }> {
  const reader = body.getReader()
  const decoder = new TextDecoder()
  const abort = () => void reader.cancel().catch(() => {})
  signal?.addEventListener('abort', abort, { once: true })
  let buf = ''
  try {
    for (;;) {
      const { value, done } = await reader.read()
      if (done) return
      buf += decoder.decode(value, { stream: true }).replace(/\r\n?/g, '\n')
      let end: number
      while ((end = buf.indexOf('\n\n')) >= 0) {
        const block = buf.slice(0, end)
        buf = buf.slice(end + 2)
        let event = 'message'
        const data: string[] = []
        for (const line of block.split('\n')) {
          if (line === '' || line.startsWith(':')) continue
          const colon = line.indexOf(':')
          const field = colon < 0 ? line : line.slice(0, colon)
          let value = colon < 0 ? '' : line.slice(colon + 1)
          if (value.startsWith(' ')) value = value.slice(1)
          if (field === 'event') event = value
          else if (field === 'data') data.push(value)
        }
        if (data.length > 0) yield { event, data: data.join('\n') }
      }
    }
  } finally {
    signal?.removeEventListener('abort', abort)
    reader.releaseLock()
  }
}

/** A one-line description of an error for the UI. */
export function describe(e: unknown): string {
  if (e instanceof ApiError || e instanceof Unreachable) return e.message
  if (e instanceof Error) return e.message
  return String(e)
}
