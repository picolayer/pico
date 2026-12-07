// Where signups go. Chosen from the environment (`storeFromEnv`), so the same code runs anywhere:
//
//   UPSTASH_REDIS_REST_URL + UPSTASH_REDIS_REST_TOKEN   Redis over HTTPS (Upstash's names), or
//   KV_REST_API_URL + KV_REST_API_TOKEN                 the same, as the Vercel Marketplace names it.
//                                                      One hash, `waitlist`: email → the signup as JSON.
//   WAITLIST_WEBHOOK_URL                                each new signup is also posted here (a Slack
//                                                      incoming webhook gets a line of text; any other
//                                                      URL gets the signup as JSON). Alone, it is the store.
//
// With none of them, there's no store and the endpoint says the waitlist isn't open (503). The
// local server uses a file instead (`server/file-store.ts`). Only `fetch`: no SDKs, no Node APIs.

import type { Signup } from './waitlist.js'
import { ROLES } from './waitlist.js'

export interface Store {
  /** What it is, for the logs. */
  readonly name: string
  /** Adds a signup. `exists` when the email is on the list already (the first signup is kept). */
  add(signup: Signup): Promise<'added' | 'exists'>
}

type Env = Record<string, string | undefined>

/** The store this deployment's environment sets up, or null when it sets up none. */
export function storeFromEnv(env: Env, fetcher: typeof fetch = fetch): Store | null {
  const url = env.UPSTASH_REDIS_REST_URL ?? env.KV_REST_API_URL
  const token = env.UPSTASH_REDIS_REST_TOKEN ?? env.KV_REST_API_TOKEN
  const hook = env.WAITLIST_WEBHOOK_URL
  const redis = url && token ? redisStore(url, token, env.WAITLIST_KEY ?? 'waitlist', fetcher) : null
  const webhook = hook ? webhookStore(hook, fetcher) : null
  if (redis && webhook) return notifying(redis, webhook)
  return redis ?? webhook
}

/** Redis over Upstash's REST API: `HSETNX waitlist <email> <signup>`, so the first signup wins. */
export function redisStore(url: string, token: string, key: string, fetcher: typeof fetch = fetch): Store {
  return {
    name: 'redis',
    async add(signup) {
      const res = await fetcher(url.replace(/\/$/, ''), {
        method: 'POST',
        headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
        body: JSON.stringify(['HSETNX', key, signup.email, JSON.stringify(signup)]),
        signal: AbortSignal.timeout(5000),
      })
      const body = (await res.json().catch(() => null)) as { result?: unknown; error?: string } | null
      if (!res.ok || !body || body.error) throw new Error(`HTTP ${res.status}${body?.error ? `: ${body.error}` : ''}`)
      return body.result === 1 ? 'added' : 'exists'
    },
  }
}

/** Every signup posted to a URL. It can't tell a repeat signup from a new one. */
export function webhookStore(url: string, fetcher: typeof fetch = fetch): Store {
  const slack = new URL(url).hostname === 'hooks.slack.com'
  return {
    name: 'webhook',
    async add(signup) {
      const res = await fetcher(url, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(slack ? { text: slackLine(signup) } : signup),
        signal: AbortSignal.timeout(5000),
      })
      if (!res.ok) throw new Error(`HTTP ${res.status}`)
      return 'added'
    },
  }
}

/** Saves to `store`, then tells `webhook` about new signups. A failed notice doesn't fail the signup. */
function notifying(store: Store, webhook: Store, log = (m: string) => console.error(m)): Store {
  return {
    name: `${store.name}+${webhook.name}`,
    async add(signup) {
      const result = await store.add(signup)
      if (result === 'added') await webhook.add(signup).catch((e: unknown) => log(`waitlist: the webhook failed: ${e instanceof Error ? e.message : String(e)}`))
      return result
    },
  }
}

// Slack reads `<!channel>` and `<@U123>` in text as mentions: what people typed is escaped.
const slackEscape = (t: string) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const slackLine = (s: Signup) =>
  slackEscape(`New on the Pico waitlist: ${s.email}${s.name ? ` (${s.name})` : ''}${s.role ? `, ${ROLES[s.role]}` : ''}`)

/** In memory, for tests. */
export function memoryStore(): Store & { signups: Signup[] } {
  const signups: Signup[] = []
  return {
    name: 'memory',
    signups,
    async add(signup) {
      if (signups.some((s) => s.email === signup.email)) return 'exists'
      signups.push(signup)
      return 'added'
    },
  }
}
