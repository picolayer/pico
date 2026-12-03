import { describe, expect, test } from 'vitest'
import { ApiError, HttpApi, Unreachable, parseSse } from './client'

/** A response body that arrives in the given pieces. */
function body(...chunks: (string | Uint8Array)[]): ReadableStream<Uint8Array> {
  const enc = new TextEncoder()
  return new ReadableStream({
    start(c) {
      for (const chunk of chunks) c.enqueue(typeof chunk === 'string' ? enc.encode(chunk) : chunk)
      c.close()
    },
  })
}

async function all<T>(it: AsyncIterable<T>): Promise<T[]> {
  const out: T[] = []
  for await (const x of it) out.push(x)
  return out
}

describe('server-sent events', () => {
  test('events split across chunks, mid-line and mid-character, come out whole', async () => {
    const bytes = new TextEncoder().encode('event: message\ndata: {"text":"café"}\n\n')
    const cut = bytes.indexOf(0xc3) + 1 // inside "é"
    const events = await all(parseSse(body('event: brief\nda', 'ta: {"a":1}\n', '\n', bytes.slice(0, cut), bytes.slice(cut))))
    expect(events).toEqual([
      { event: 'brief', data: '{"a":1}' },
      { event: 'message', data: '{"text":"café"}' },
    ])
  })

  test('keep-alive comments are skipped, multi-line data is joined, CRLF works', async () => {
    const events = await all(parseSse(body(':\n\n', 'event: x\r\ndata: one\r\ndata: two\r\n\r\n', 'data: no name\n\n')))
    expect(events).toEqual([
      { event: 'x', data: 'one\ntwo' },
      { event: 'message', data: 'no name' },
    ])
  })
})

describe('the HTTP client', () => {
  type Seen = { url: string; init: RequestInit }

  function api(respond: (seen: Seen) => Response | Promise<Response>) {
    const seen: Seen[] = []
    const fetchFn = (async (url: string, init: RequestInit) => {
      seen.push({ url, init })
      return respond({ url, init })
    }) as typeof fetch
    return { api: new HttpApi({ url: 'http://monism.test', token: 'secret' }, 'desktop', fetchFn), seen }
  }

  test('calls carry the token and JSON bodies', async () => {
    const { api: a, seen } = api(() => Response.json({ signal_id: 3, text: 'Got it.' }))
    expect(await a.say('hello')).toEqual({ signal_id: 3, text: 'Got it.' })
    expect(seen[0]!.url).toBe('http://monism.test/v1/messages')
    expect(seen[0]!.init.method).toBe('POST')
    expect((seen[0]!.init.headers as Record<string, string>).Authorization).toBe('Bearer secret')
    expect((seen[0]!.init.headers as Record<string, string>)['X-Monism-Client']).toBe('desktop')
    expect(seen[0]!.init.body).toBe('{"text":"hello"}')
  })

  test("the daemon's error message comes through with its status", async () => {
    const { api: a } = api(() => Response.json({ error: 'd3 was already answered' }, { status: 409 }))
    const err = await a.answer(3, { answer: 'retry' }).catch((e: unknown) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect(err).toMatchObject({ status: 409, message: 'd3 was already answered' })
  })

  test('a daemon that is not running is "unreachable", not a crash', async () => {
    const { api: a } = api(() => Promise.reject(new TypeError('fetch failed')))
    await expect(a.stop()).rejects.toBeInstanceOf(Unreachable)
  })

  test('the event stream yields typed events and resumes after a message id', async () => {
    const { api: a, seen } = api(
      () =>
        new Response(
          body(
            'event: brief\ndata: {"needs_you":[],"in_progress":[],"done":[],"blocked":[],"pending":[]}\n\n',
            'event: message\ndata: {"id":8,"text":"hi","created_at":"2026-12-02T09:00:00Z","signal_id":null}\n\n',
            'event: something_new\ndata: {}\n\n',
          ),
          { headers: { 'content-type': 'text/event-stream' } },
        ),
    )
    const events = await all(a.events(7, new AbortController().signal))
    expect(seen[0]!.url).toBe('http://monism.test/v1/events?after=7')
    expect(events.map((e) => e.event)).toEqual(['brief', 'message']) // unknown events are ignored
  })
})
