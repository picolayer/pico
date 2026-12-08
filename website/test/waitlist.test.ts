// The waitlist: the real Code.gs (built from apps-script/waitlist.ts and src/signup.ts) on the
// stand-in for Google, and the page build that points the form at it.
import { beforeAll, describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { buildAppsScript, CODE_GS } from '../scripts/apps-script'
import { contentSecurityPolicy, finishPage, waitlistOrigins } from '../scripts/build'
import { FakeSheet, runAppsScript, webApp, type Google, type Script } from '../scripts/google'
import { MAX_BODY, ROLES } from '../src/signup'

let code = ''
beforeAll(async () => {
  code = await buildAppsScript()
})

/** A fresh Google: an empty Sheet, the lock free, the logs kept. */
function google(): Google & { logs: string[]; script: Script } {
  const logs: string[] = []
  const g: Google & { logs: string[]; script?: Script } = { sheet: new FakeSheet(), locked: false, logs, log: (m) => void logs.push(m) }
  const script = runAppsScript(code, g)
  return Object.assign(g, { script })
}

/** Posts fields the way the page's script does (reply=json), and reads the answer. */
function post(g: ReturnType<typeof google>, fields: Record<string, string>, reply = 'json') {
  const contents = new URLSearchParams({ ...fields, ...(reply ? { reply } : {}) }).toString()
  const parameter = Object.fromEntries(new URLSearchParams(contents))
  const out = g.script.doPost({ parameter, postData: { contents, length: contents.length, type: 'application/x-www-form-urlencoded' } })
  return { out, body: out.mime === 'application/json' ? JSON.parse(out.content) : null }
}
const signups = (g: Google) => g.sheet.rows().slice(1)

describe('a signup', () => {
  test('is a row in the Waitlist tab, under a header, with the email in lower case and the fields tidied', () => {
    const g = google()
    const { out, body } = post(g, { email: '  Ada@Example.COM ', name: '  Ada   Lovelace ', role: 'founder', source: 'join' })
    expect(out.mime).toBe('application/json')
    expect(body).toEqual({ ok: true })
    const [header, row] = g.sheet.rows()
    expect(header).toEqual(['Joined', 'Email', 'Name', 'Role', 'Source'])
    expect(row).toEqual([expect.stringMatching(/^\d{4}-\d\d-\d\dT/), 'ada@example.com', 'Ada Lovelace', 'Founder', 'join'])
  })

  test('without a name or role is fine', () => {
    const g = google()
    expect(post(g, { email: 'ada@example.com' }).body).toEqual({ ok: true })
    expect(signups(g)).toEqual([[expect.any(String), 'ada@example.com', '', '', '']])
  })

  test('twice gets the same answer, and the first one is kept', () => {
    const g = google()
    post(g, { email: 'ada@example.com', name: 'Ada' })
    expect(post(g, { email: 'ADA@example.com', name: 'Someone else' }).body).toEqual({ ok: true })
    expect(signups(g).map((r) => r[2])).toEqual(['Ada'])
  })

  test('loses invisible characters that could hide text', () => {
    const g = google()
    post(g, { email: 'ada@exa\u200bmple.com', name: 'Ada\u202e\u0007' })
    expect(signups(g)[0]?.slice(1, 3)).toEqual(['ada@example.com', 'Ada'])
  })

  test('keeps a made-up source out', () => {
    const g = google()
    post(g, { email: 'ada@example.com', source: '<script>' })
    expect(signups(g)[0]?.[4]).toBe('')
  })

  test('never becomes a formula in the Sheet', () => {
    const g = google()
    post(g, { email: '=1+1@example.com', name: '=HYPERLINK("https://evil.example","Open")' })
    post(g, { email: '+ada@example.com', name: '@Ada' })
    post(g, { email: 'bob@example.com', name: '-Bob', source: '-x' })
    expect(JSON.stringify(g.sheet.rows())).not.toContain('formula')
    expect(signups(g).map((r) => r[1])).toEqual(['=1+1@example.com', '+ada@example.com', 'bob@example.com'])
    expect(signups(g)[0]?.[2]).toBe('=HYPERLINK("https://evil.example","Open")')
    // A repeat of a quoted email is still a repeat.
    post(g, { email: '=1+1@example.com' })
    expect(signups(g)).toHaveLength(3)
  })
})

describe('a signup that is turned away', () => {
  for (const email of ['', 'ada', 'ada@', '@example.com', 'ada@example', 'ada @example.com', 'ada@exa mple.com', 'ada@@example.com', `${'a'.repeat(250)}@example.com`])
    test(`email ${JSON.stringify(email.length > 30 ? `${email.slice(0, 10)}…` : email)}`, () => {
      const g = google()
      expect(post(g, { email }).body).toEqual({ ok: false, error: 'invalid_email', message: 'Enter an email address, like name@example.com.' })
      expect(g.sheet.rows()).toEqual([])
    })

  test('a name over 100 characters', () => {
    expect(post(google(), { email: 'ada@example.com', name: 'a'.repeat(101) }).body.error).toBe('invalid_name')
  })

  test('a role that is not in the list, even one every object has', () => {
    for (const role of ['ceo', 'toString', 'constructor', '__proto__'])
      expect(post(google(), { email: 'ada@example.com', role }).body.error).toBe('invalid_role')
  })

  test('a body that is too big', () => {
    expect(post(google(), { email: 'ada@example.com', name: 'a'.repeat(MAX_BODY) }).body.error).toBe('too_large')
  })
})

test('a bot that fills the hidden field is told it worked, and nothing is saved', () => {
  const g = google()
  expect(post(g, { email: 'bot@example.com', website: 'https://spam.example' }).body).toEqual({ ok: true })
  expect(g.sheet.rows()).toEqual([])
})

describe('when the Sheet', () => {
  test('is busy with another signup for longer than the script waits, the person is asked to try again', () => {
    const g = google()
    g.locked = true
    expect(post(g, { email: 'ada@example.com' }).body).toMatchObject({ ok: false, error: 'busy' })
    expect(g.sheet.rows()).toEqual([])
  })

  test('fails, the person is asked to try again, and the log never has their email', () => {
    const g = google()
    g.sheet.failing = true
    expect(post(g, { email: 'ada@example.com' }).body).toEqual({ ok: false, error: 'store_failed', message: 'Your signup did not save. Try again in a minute.' })
    expect(g.logs).toEqual(['waitlist: the sheet failed: Service Spreadsheets failed while accessing document'])
    expect(g.logs.join()).not.toContain('ada')
  })
})

describe('without JavaScript, a form post', () => {
  test('gets a page that says it worked', () => {
    const g = google()
    const { out } = post(g, { email: 'ada@example.com', name: '<b>Ada</b>' }, '')
    expect(out.mime).toBe('text/html')
    expect(out.content).toContain("<h1>You're on the list.</h1>")
    // Nothing the person typed is put on the page.
    expect(out.content).not.toContain('Ada')
    expect(signups(g)).toHaveLength(1)
  })

  test('that fails gets a page that says why', () => {
    const { out } = post(google(), { email: 'ada@' }, '')
    expect(out.content).toContain("<h1>That didn't go through.</h1>")
    expect(out.content).toContain('Enter an email address, like name@example.com.')
  })
})

test("opening the web app's address says it's running", () => {
  expect(google().script.doGet().content).toBe("Pico's waitlist is running. Sign up on the Pico website.")
})

describe("the web app's address, as Google answers it", () => {
  const form = (fields: Record<string, string>) =>
    new Request('http://127.0.0.1:5192/exec', { method: 'POST', body: new URLSearchParams(fields), headers: { origin: 'https://picolayer.github.io' } })

  test('sends JSON on through a one-time address, both readable from any site', async () => {
    const g = google()
    const app = webApp(g.script, '/exec')
    const res = await app(form({ email: 'ada@example.com', reply: 'json' }))
    expect(res.status).toBe(302)
    expect(res.headers.get('access-control-allow-origin')).toBe('*')
    const echo = res.headers.get('location')!
    expect(echo).toStartWith('http://127.0.0.1:5192/exec/echo?user_content_key=')
    const answer = await app(new Request(echo))
    expect(answer.headers.get('access-control-allow-origin')).toBe('*')
    expect(await answer.json()).toEqual({ ok: true })
    expect((await app(new Request(echo))).status).toBe(404)
  })

  test('answers a plain form post with the page itself', async () => {
    const res = await webApp(google().script, '/exec')(form({ email: 'ada@example.com' }))
    expect(res.status).toBe(200)
    expect(res.headers.get('content-type')).toStartWith('text/html')
  })
})

describe('Code.gs', () => {
  test('is the one committed (bun run apps-script)', () => {
    expect(readFileSync(CODE_GS, 'utf8')).toBe(code)
  })

  test('has doPost and doGet at the top, and no modules, as Apps Script needs', () => {
    expect(code).toMatch(/^function doPost\(/m)
    expect(code).toMatch(/^function doGet\(/m)
    expect(code).not.toMatch(/^\s*(import|export)\b/m)
  })
})

test("the page's role list is the one the waitlist takes", () => {
  const html = readFileSync(join(import.meta.dir, '../index.html'), 'utf8')
  const select = html.slice(html.indexOf('<select id="role"'), html.indexOf('</select>'))
  const options = [...select.matchAll(/<option value="([^"]*)">([^<]*)<\/option>/g)].map(([, value, label]) => [value, label])
  expect(options).toEqual([['', 'Choose…'], ...Object.entries(ROLES)])
})

describe('the built page', () => {
  const GOOGLE = 'https://script.google.com/macros/s/AKfy-example/exec'
  const html = '<html><head><meta charset="utf-8" /><meta property="og:image" content="__SITE_URL__/og.png" /></head><body><form action="/api/waitlist"></form></body></html>'

  test("posts to the waitlist's web app, and lets the page talk to Google's two addresses and nothing else", () => {
    const out = finishPage(html, { WAITLIST_URL: GOOGLE, SITE_URL: 'https://picolayer.github.io/pico/' })
    expect(out).toContain(`action="${GOOGLE}"`)
    expect(out).toContain('content="https://picolayer.github.io/pico/og.png"')
    const policy = out.match(/http-equiv="Content-Security-Policy" content="([^"]*)"/)![1]!
    expect(policy).toContain("connect-src 'self' https://script.google.com https://script.googleusercontent.com;")
    expect(policy).toContain("form-action 'self' https://script.google.com https://script.googleusercontent.com")
    expect(policy).toContain("script-src 'self';")
    // The policy comes before anything it governs.
    expect(out.indexOf('Content-Security-Policy')).toBeLessThan(out.indexOf('og:image'))
  })

  test('without a web app, posts to /api/waitlist and talks only to itself', () => {
    const out = finishPage(html, {})
    expect(out).toContain('action="/api/waitlist"')
    expect(contentSecurityPolicy(undefined)).toContain("connect-src 'self';")
    expect(waitlistOrigins('')).toEqual([])
  })

  test('takes only an https address, or this machine', () => {
    expect(() => waitlistOrigins('http://script.google.com/exec')).toThrow('https')
    expect(() => waitlistOrigins('javascript:alert(1)')).toThrow('https')
    expect(waitlistOrigins('http://127.0.0.1:5192/exec')).toEqual(['http://127.0.0.1:5192'])
  })

  test('refuses a page whose form it cannot find', () => {
    expect(() => finishPage(html.replace('/api/waitlist', '/elsewhere'), {})).toThrow('one form')
  })
})
