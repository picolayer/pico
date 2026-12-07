import { describe, expect, test } from 'bun:test'
import { mkdtempSync, readFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileStore, readSignups } from '../server/file-store'
import { memoryStore, redisStore, storeFromEnv, webhookStore, type Store } from '../server/stores'
import { handleWaitlist, MAX_BODY, ROLES } from '../server/waitlist'

const URL_ = 'https://pico.example/api/waitlist'
const NOW = new Date('2026-12-07T12:00:00Z')

const post = (body: unknown, headers: Record<string, string> = {}) =>
  new Request(URL_, {
    method: 'POST',
    headers: { 'content-type': 'application/json', origin: 'https://pico.example', ...headers },
    body: typeof body === 'string' ? body : JSON.stringify(body),
  })
const form = (fields: Record<string, string>) =>
  new Request(URL_, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', origin: 'https://pico.example' }, body: new URLSearchParams(fields) })

async function run(req: Request, store: Store | null = memoryStore()) {
  const logs: string[] = []
  const res = await handleWaitlist(req, store, { now: () => NOW, log: (m) => logs.push(m) })
  const body = res.headers.get('content-type')?.includes('json') ? await res.json() : null
  return { res, body, logs }
}

describe('a signup', () => {
  test('is saved, with the email in lower case and the fields tidied', async () => {
    const store = memoryStore()
    const { res, body } = await run(post({ email: '  Ada@Example.COM ', name: '  Ada   Lovelace ', role: 'founder', source: 'join' }), store)
    expect(res.status).toBe(200)
    expect(body).toEqual({ ok: true })
    expect(res.headers.get('cache-control')).toBe('no-store')
    expect(store.signups).toEqual([{ email: 'ada@example.com', name: 'Ada Lovelace', role: 'founder', source: 'join', at: '2026-12-07T12:00:00.000Z' }])
  })

  test('without a name or role is fine', async () => {
    const store = memoryStore()
    const { res } = await run(post({ email: 'ada@example.com' }), store)
    expect(res.status).toBe(200)
    expect(store.signups[0]).toMatchObject({ name: null, role: null, source: null })
  })

  test('twice gets the same answer, and the first one is kept', async () => {
    const store = memoryStore()
    await run(post({ email: 'ada@example.com', name: 'Ada' }), store)
    const again = await run(post({ email: 'ADA@example.com', name: 'Someone else' }), store)
    expect(again.res.status).toBe(200)
    expect(again.body).toEqual({ ok: true })
    expect(store.signups.map((s) => s.name)).toEqual(['Ada'])
  })

  test('loses invisible characters that could hide text', async () => {
    const store = memoryStore()
    await run(post({ email: 'ada@exa\u200bmple.com', name: 'Ada\u202e\u0007' }), store)
    expect(store.signups[0]).toMatchObject({ email: 'ada@example.com', name: 'Ada' })
  })

  test('keeps a made-up source out', async () => {
    const store = memoryStore()
    await run(post({ email: 'ada@example.com', source: '<script>' }), store)
    expect(store.signups[0]?.source).toBeNull()
  })
})

describe('a signup that is turned away', () => {
  for (const email of ['', 'ada', 'ada@', '@example.com', 'ada@example', 'ada @example.com', 'ada@exa mple.com', 'ada@@example.com', `${'a'.repeat(250)}@example.com`])
    test(`email ${JSON.stringify(email.length > 30 ? `${email.slice(0, 10)}…` : email)}`, async () => {
      const store = memoryStore()
      const { res, body } = await run(post({ email }), store)
      expect(res.status).toBe(422)
      expect(body).toMatchObject({ ok: false, error: 'invalid_email', message: 'Enter an email address, like name@example.com.' })
      expect(store.signups).toEqual([])
    })

  test('a name over 100 characters', async () => {
    const { res, body } = await run(post({ email: 'ada@example.com', name: 'a'.repeat(101) }))
    expect(res.status).toBe(422)
    expect(body.error).toBe('invalid_name')
  })

  test('a role that is not in the list', async () => {
    const { res, body } = await run(post({ email: 'ada@example.com', role: 'ceo' }))
    expect(res.status).toBe(422)
    expect(body.error).toBe('invalid_role')
  })

  test('a body that is too big', async () => {
    const { res, body } = await run(post({ email: 'ada@example.com', name: 'a'.repeat(MAX_BODY) }))
    expect(res.status).toBe(413)
    expect(body.error).toBe('too_large')
  })

  test('a body that is not JSON or a form', async () => {
    expect((await run(post('{nope'))).res.status).toBe(400)
    expect((await run(post('["ada@example.com"]'))).res.status).toBe(400)
    expect((await run(post('email=ada@example.com', { 'content-type': 'text/plain' }))).res.status).toBe(400)
  })

  test('a post from another site', async () => {
    const store = memoryStore()
    const { res, body } = await run(post({ email: 'ada@example.com' }, { origin: 'https://evil.example' }), store)
    expect(res.status).toBe(403)
    expect(body.error).toBe('forbidden')
    expect((await run(post({ email: 'ada@example.com' }, { origin: 'null' }))).res.status).toBe(403)
    expect(store.signups).toEqual([])
  })

  test('anything but a POST', async () => {
    const { res } = await run(new Request(URL_))
    expect(res.status).toBe(405)
    expect(res.headers.get('allow')).toBe('POST')
  })
})

test('a post with no Origin (curl, old browsers) is taken', async () => {
  const store = memoryStore()
  const req = new Request(URL_, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email: 'ada@example.com' }) })
  expect((await run(req, store)).res.status).toBe(200)
  expect(store.signups).toHaveLength(1)
})

test('a bot that fills the hidden field is told it worked, and nothing is saved', async () => {
  const store = memoryStore()
  const { res, body } = await run(post({ email: 'bot@example.com', website: 'https://spam.example' }), store)
  expect(res.status).toBe(200)
  expect(body).toEqual({ ok: true })
  expect(store.signups).toEqual([])
})

describe('when the store', () => {
  test('is not set up, the waitlist says it is not open, and the log says why', async () => {
    const { res, body, logs } = await run(post({ email: 'ada@example.com' }), null)
    expect(res.status).toBe(503)
    expect(body.error).toBe('not_configured')
    expect(logs.join()).toContain('no store')
  })

  test('fails, the person is asked to try again, and the log never has their email', async () => {
    const broken: Store = { name: 'redis', add: async () => Promise.reject(new Error('HTTP 500')) }
    const { res, body, logs } = await run(post({ email: 'ada@example.com' }), broken)
    expect(res.status).toBe(502)
    expect(body).toMatchObject({ error: 'store_failed', message: 'Your signup did not save. Try again in a minute.' })
    expect(logs).toEqual(['waitlist: the redis store failed: HTTP 500'])
  })
})

describe('without JavaScript, a form post', () => {
  test('comes back to the page at the part that says it worked', async () => {
    const store = memoryStore()
    const { res } = await run(form({ email: 'ada@example.com', name: 'Ada', role: 'lead' }), store)
    expect(res.status).toBe(303)
    expect(res.headers.get('location')).toBe('https://pico.example/#waitlist-joined')
    expect(store.signups[0]).toMatchObject({ email: 'ada@example.com', role: 'lead' })
  })

  test('that fails comes back at the part that says so', async () => {
    const { res } = await run(form({ email: 'nope' }))
    expect(res.status).toBe(303)
    expect(res.headers.get('location')).toBe('https://pico.example/#waitlist-error')
  })
})

test("the page's role list is the one the endpoint takes", () => {
  const html = readFileSync(join(import.meta.dir, '../index.html'), 'utf8')
  const select = html.slice(html.indexOf('<select id="role"'), html.indexOf('</select>'))
  const options = [...select.matchAll(/<option value="([^"]*)">([^<]*)<\/option>/g)].map(([, value, label]) => [value, label])
  expect(options).toEqual([['', 'Choose…'], ...Object.entries(ROLES)])
})

// ── The stores ──────────────────────────────────────────────────────────────────────────────

const signup = { email: 'ada@example.com', name: '<!channel> Ada', role: 'founder' as const, source: 'join', at: NOW.toISOString() }

/** A fetch that records what it was sent and answers with `reply`. */
function fakeFetch(reply: (url: string) => Response) {
  const calls: { url: string; init: RequestInit }[] = []
  const fetcher = (async (url: string | URL | Request, init?: RequestInit) => {
    calls.push({ url: String(url), init: init ?? {} })
    return reply(String(url))
  }) as typeof fetch
  return { fetcher, calls }
}

describe('storeFromEnv', () => {
  test('finds nothing when nothing is set', () => {
    expect(storeFromEnv({})).toBeNull()
  })
  test("takes Upstash's names and the Vercel Marketplace's", () => {
    expect(storeFromEnv({ UPSTASH_REDIS_REST_URL: 'https://u.example', UPSTASH_REDIS_REST_TOKEN: 't' })?.name).toBe('redis')
    expect(storeFromEnv({ KV_REST_API_URL: 'https://u.example', KV_REST_API_TOKEN: 't' })?.name).toBe('redis')
    expect(storeFromEnv({ KV_REST_API_URL: 'https://u.example' })).toBeNull()
  })
  test('uses the webhook alone, or beside Redis', () => {
    expect(storeFromEnv({ WAITLIST_WEBHOOK_URL: 'https://hooks.example/x' })?.name).toBe('webhook')
    expect(storeFromEnv({ KV_REST_API_URL: 'https://u.example', KV_REST_API_TOKEN: 't', WAITLIST_WEBHOOK_URL: 'https://hooks.example/x' })?.name).toBe('redis+webhook')
  })
})

describe('the Redis store', () => {
  test('sends HSETNX with the token, and reads whether the email was new', async () => {
    let result = 1
    const { fetcher, calls } = fakeFetch(() => Response.json({ result }))
    const store = redisStore('https://u.example/', 'secret', 'waitlist', fetcher)
    expect(await store.add(signup)).toBe('added')
    result = 0
    expect(await store.add(signup)).toBe('exists')
    expect(calls[0]?.url).toBe('https://u.example')
    expect(new Headers(calls[0]?.init.headers).get('authorization')).toBe('Bearer secret')
    expect(JSON.parse(String(calls[0]?.init.body))).toEqual(['HSETNX', 'waitlist', 'ada@example.com', JSON.stringify(signup)])
  })
  test('throws on an error, so the signup is reported as not saved', async () => {
    const { fetcher } = fakeFetch(() => Response.json({ error: 'WRONGPASS' }, { status: 401 }))
    await expect(redisStore('https://u.example', 'bad', 'waitlist', fetcher).add(signup)).rejects.toThrow('HTTP 401: WRONGPASS')
  })
})

describe('the webhook', () => {
  test('sends Slack a line of text, with what people typed unable to mention anyone', async () => {
    const { fetcher, calls } = fakeFetch(() => new Response('ok'))
    await webhookStore('https://hooks.slack.com/services/T/B/x', fetcher).add(signup)
    expect(JSON.parse(String(calls[0]?.init.body))).toEqual({ text: 'New on the Pico waitlist: ada@example.com (&lt;!channel&gt; Ada), Founder' })
  })
  test('sends any other URL the signup as JSON', async () => {
    const { fetcher, calls } = fakeFetch(() => new Response('ok'))
    await webhookStore('https://hooks.example/waitlist', fetcher).add(signup)
    expect(JSON.parse(String(calls[0]?.init.body))).toEqual(signup)
  })
  test('beside Redis: only new signups go out, and a failed one does not fail the signup', async () => {
    let result = 1
    const { fetcher, calls } = fakeFetch((url) => (url.includes('hooks') ? new Response('down', { status: 500 }) : Response.json({ result })))
    const store = storeFromEnv({ KV_REST_API_URL: 'https://u.example', KV_REST_API_TOKEN: 't', WAITLIST_WEBHOOK_URL: 'https://hooks.example/x' }, fetcher)!
    const quiet = console.error
    console.error = () => {}
    try {
      expect(await store.add(signup)).toBe('added')
      result = 0
      expect(await store.add(signup)).toBe('exists')
    } finally {
      console.error = quiet
    }
    expect(calls.filter((c) => c.url.includes('hooks'))).toHaveLength(1)
  })
})

test('the file store keeps one line per new email', async () => {
  const path = join(mkdtempSync(join(tmpdir(), 'pico-waitlist-')), 'waitlist.jsonl')
  const store = fileStore(path)
  expect(await store.add(signup)).toBe('added')
  expect(await store.add({ ...signup, name: 'Again' })).toBe('exists')
  expect(readSignups(path)).toEqual([signup])
})
