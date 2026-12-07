// The waitlist's one endpoint, `POST /api/waitlist`, as a Web-standard handler: a Request in, a
// Response out. It runs as a Vercel Function (`api/waitlist.ts`), in the local server
// (`scripts/serve.ts`) and in the tests; any host that speaks Request and Response can run it.
//
// It takes JSON (the page's script) or a plain form post (the page without JavaScript), checks the
// fields, and hands a signup to a store (`server/stores.ts`). A new email and one already on the
// list get the same answer, so the form can't be used to find out who signed up.

import type { Store } from './stores.js'

export const ROLES = {
  engineer: 'Software engineer',
  lead: 'Engineering lead or manager',
  founder: 'Founder',
  product: 'Designer or product manager',
  other: 'Something else',
} as const
export type Role = keyof typeof ROLES

export interface Signup {
  email: string
  name: string | null
  role: Role | null
  /** Where on the page they signed up (`hero`, `join`), for nothing more than counting. */
  source: string | null
  /** ISO 8601, UTC. */
  at: string
}

export type Problem = 'invalid_email' | 'invalid_name' | 'invalid_role' | 'bad_request' | 'too_large' | 'forbidden' | 'not_configured' | 'store_failed'

/** What the page shows for each problem. */
export const MESSAGES: Record<Problem, string> = {
  invalid_email: 'Enter an email address, like name@example.com.',
  invalid_name: 'Keep your name under 100 characters.',
  invalid_role: 'Pick one of the roles in the list, or leave it empty.',
  bad_request: 'Something in the form did not come through. Reload the page and try again.',
  too_large: 'That is more than the form takes. Shorten your name and try again.',
  forbidden: 'Sign up from the Pico website.',
  not_configured: 'The waitlist is not open yet. Try again later.',
  store_failed: 'Your signup did not save. Try again in a minute.',
}

const STATUS: Record<Problem, number> = {
  invalid_email: 422,
  invalid_name: 422,
  invalid_role: 422,
  bad_request: 400,
  too_large: 413,
  forbidden: 403,
  not_configured: 503,
  store_failed: 502,
}

/** The most a signup's body can be: three short fields and a hidden one. */
export const MAX_BODY = 4096
/** The honeypot: a field people never see. Bots fill it; a signup with it filled is dropped quietly. */
export const HONEYPOT = 'website'

// One @, something on each side, a dot in the domain, no spaces. Mail servers decide the rest.
const EMAIL = /^[^\s@]+@[^\s@.]+(\.[^\s@.]+)+$/
// Control characters and the invisible ones that can hide text.
const INVISIBLE = /[\u0000-\u001f\u007f-\u009f\u200b-\u200f\u2028-\u202e\u2060-\u2064\ufeff]/g

type Fields = Record<string, string>

/** Checks the fields. Returns the signup, a problem, or `bot` when the honeypot is filled. */
export function parseSignup(fields: Fields, now: Date): Signup | Problem | 'bot' {
  if ((fields[HONEYPOT] ?? '').trim() !== '') return 'bot'
  const email = (fields.email ?? '').replace(INVISIBLE, '').trim().toLowerCase()
  if (email.length > 254 || !EMAIL.test(email)) return 'invalid_email'
  const name = (fields.name ?? '').replace(INVISIBLE, '').replace(/\s+/g, ' ').trim()
  if (name.length > 100) return 'invalid_name'
  const role = (fields.role ?? '').trim()
  if (role !== '' && !(role in ROLES)) return 'invalid_role'
  const source = (fields.source ?? '').trim()
  return {
    email,
    name: name || null,
    role: role ? (role as Role) : null,
    source: /^[a-z-]{1,20}$/.test(source) ? source : null,
    at: now.toISOString(),
  }
}

/** Reads the body as fields: JSON from the page's script, or a form post without it. */
async function readFields(req: Request): Promise<Fields | Problem> {
  const declared = Number(req.headers.get('content-length') ?? '0')
  if (declared > MAX_BODY) return 'too_large'
  const text = await req.text()
  if (text.length > MAX_BODY) return 'too_large'
  const type = req.headers.get('content-type') ?? ''
  try {
    if (type.includes('application/json')) {
      const body: unknown = JSON.parse(text)
      if (typeof body !== 'object' || body === null || Array.isArray(body)) return 'bad_request'
      const fields: Fields = {}
      for (const [k, v] of Object.entries(body)) if (typeof v === 'string') fields[k] = v
      return fields
    }
    if (type.includes('application/x-www-form-urlencoded')) return Object.fromEntries(new URLSearchParams(text))
  } catch {
    return 'bad_request'
  }
  return 'bad_request'
}

/** A post from another site's page is turned away; a request with no Origin (curl, old browsers) is not. */
function sameOrigin(req: Request): boolean {
  const origin = req.headers.get('origin')
  if (origin === null) return true
  try {
    return new URL(origin).host === new URL(req.url).host
  } catch {
    return false
  }
}

export interface Options {
  now?: () => Date
  /** Where problems go (the host's logs). Never gets the email address. */
  log?: (message: string) => void
}

/** Handles `POST /api/waitlist`. `store` is null when no store is set up for this deployment. */
export async function handleWaitlist(req: Request, store: Store | null, opts: Options = {}): Promise<Response> {
  const log = opts.log ?? ((m: string) => console.error(m))
  const form = (req.headers.get('content-type') ?? '').includes('application/x-www-form-urlencoded')
  const answer = (problem: Problem | null) => (form ? redirect(req, problem) : json(problem))

  if (req.method !== 'POST') return new Response(null, { status: 405, headers: { allow: 'POST' } })
  if (!sameOrigin(req)) return answer('forbidden')
  const fields = await readFields(req)
  if (typeof fields === 'string') return answer(fields)
  const signup = parseSignup(fields, opts.now?.() ?? new Date())
  if (signup === 'bot') return answer(null)
  if (typeof signup === 'string') return answer(signup)
  if (!store) {
    log('waitlist: no store is set up (see website/README.md, "To go live")')
    return answer('not_configured')
  }
  try {
    await store.add(signup)
  } catch (e) {
    log(`waitlist: the ${store.name} store failed: ${e instanceof Error ? e.message : String(e)}`)
    return answer('store_failed')
  }
  return answer(null)
}

function json(problem: Problem | null): Response {
  const body = problem ? { ok: false, error: problem, message: MESSAGES[problem] } : { ok: true }
  return Response.json(body, { status: problem ? STATUS[problem] : 200, headers: { 'cache-control': 'no-store' } })
}

/**
 * Without JavaScript, the form posts and comes back to the page, at the part that says how it went
 * (`#waitlist-joined` or `#waitlist-error`, shown with `:target`).
 */
function redirect(req: Request, problem: Problem | null): Response {
  const to = new URL('/', req.url)
  to.hash = problem ? 'waitlist-error' : 'waitlist-joined'
  return new Response(null, { status: 303, headers: { location: to.toString(), 'cache-control': 'no-store' } })
}
