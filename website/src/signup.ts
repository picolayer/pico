// What a signup is and how its fields are checked. The page checks them before it sends, and the
// waitlist's Apps Script (`apps-script/waitlist.ts`) checks them again before it saves, from this
// one file, so the two never disagree.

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
  /** Where on the page they signed up (`join`), for nothing more than counting. */
  source: string | null
  /** ISO 8601, UTC. */
  at: string
}

export type Problem = 'invalid_email' | 'invalid_name' | 'invalid_role' | 'too_large' | 'busy' | 'store_failed'

/** What the page shows for each problem. */
export const MESSAGES: Record<Problem, string> = {
  invalid_email: 'Enter an email address, like name@example.com.',
  invalid_name: 'Keep your name under 100 characters.',
  invalid_role: 'Pick one of the roles in the list, or leave it empty.',
  too_large: 'That is more than the form takes. Shorten your name and try again.',
  busy: 'A lot of people are signing up right now. Try again in a minute.',
  store_failed: 'Your signup did not save. Try again in a minute.',
}

/** The most a signup's body can be: three short fields and two hidden ones. */
export const MAX_BODY = 4096
/** The honeypot: a field people never see. Bots fill it; a signup with it filled is dropped quietly. */
export const HONEYPOT = 'website'

// One @, something on each side, a dot in the domain, no spaces. Mail servers decide the rest.
const EMAIL = /^[^\s@]+@[^\s@.]+(\.[^\s@.]+)+$/
// Control characters and the invisible ones that can hide text.
const INVISIBLE = /[\u0000-\u001f\u007f-\u009f\u200b-\u200f\u2028-\u202e\u2060-\u2064\ufeff]/g

export type Fields = Record<string, string | undefined>

/** Checks the fields. Returns the signup, a problem, or `bot` when the honeypot is filled. */
export function parseSignup(fields: Fields, now: Date): Signup | Problem | 'bot' {
  if ((fields[HONEYPOT] ?? '').trim() !== '') return 'bot'
  const email = (fields.email ?? '').replace(INVISIBLE, '').trim().toLowerCase()
  if (email.length > 254 || !EMAIL.test(email)) return 'invalid_email'
  const name = (fields.name ?? '').replace(INVISIBLE, '').replace(/\s+/g, ' ').trim()
  if (name.length > 100) return 'invalid_name'
  const role = (fields.role ?? '').trim()
  // Its own keys only: `role in ROLES` would take `toString`. (Object.hasOwn is newer than Apps Script may be.)
  if (role !== '' && !Object.prototype.hasOwnProperty.call(ROLES, role)) return 'invalid_role'
  const source = (fields.source ?? '').trim()
  return {
    email,
    name: name || null,
    role: role ? (role as Role) : null,
    source: /^[a-z-]{1,20}$/.test(source) ? source : null,
    at: now.toISOString(),
  }
}
