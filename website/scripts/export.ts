// The waitlist as CSV, oldest signup first, from the Redis store the site uses:
//
//   KV_REST_API_URL=… KV_REST_API_TOKEN=… bun scripts/export.ts > waitlist.csv
//
// (or UPSTASH_REDIS_REST_URL and UPSTASH_REDIS_REST_TOKEN; `vercel env pull` writes them to
// .env.local, which Bun reads). Without them, it reads the local server's file instead.
import { join } from 'node:path'
import { readSignups } from '../server/file-store.js'
import { ROLES, type Signup } from '../server/waitlist.js'

async function fromRedis(url: string, token: string, key: string): Promise<Signup[]> {
  const res = await fetch(url.replace(/\/$/, ''), {
    method: 'POST',
    headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
    body: JSON.stringify(['HVALS', key]),
  })
  const body = (await res.json()) as { result?: string[]; error?: string }
  if (!res.ok || body.error) throw new Error(`Redis said ${res.status}${body.error ? `: ${body.error}` : ''}`)
  return (body.result ?? []).map((v) => JSON.parse(v) as Signup)
}

const env = process.env
const url = env.UPSTASH_REDIS_REST_URL ?? env.KV_REST_API_URL
const token = env.UPSTASH_REDIS_REST_TOKEN ?? env.KV_REST_API_TOKEN
const signups = url && token ? await fromRedis(url, token, env.WAITLIST_KEY ?? 'waitlist') : readSignups(env.WAITLIST_FILE ?? join(import.meta.dir, '../.data/waitlist.jsonl'))

// A cell a spreadsheet would run as a formula (=, +, -, @) starts with ' instead.
const cell = (v: string | null) => {
  if (v === null) return ''
  const safe = /^[=+\-@\t\r]/.test(v) ? `'${v}` : v
  return /[",\n]/.test(safe) ? `"${safe.replace(/"/g, '""')}"` : safe
}
const rows = signups.sort((a, b) => a.at.localeCompare(b.at)).map((s) => [s.at, s.email, s.name, s.role ? ROLES[s.role] : null, s.source].map(cell).join(','))
console.log(['signed_up_at,email,name,role,source', ...rows].join('\n'))
console.error(`${signups.length} signups`)
