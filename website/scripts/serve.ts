// The site on this machine, with the waitlist working:
//
//   bun run dev        the page from source, reloading as you edit
//   bun run preview    the built page (`dist/`), as a host would serve it
//
// Signups go where the environment says (server/stores.ts); with nothing set, to a file:
// WAITLIST_FILE, or `.data/waitlist.jsonl` here. PORT sets the port (5190).
import { existsSync, readFileSync, statSync } from 'node:fs'
import { join, normalize } from 'node:path'
import index from '../index.html'
import { fileStore } from '../server/file-store.js'
import { storeFromEnv } from '../server/stores.js'
import { handleWaitlist } from '../server/waitlist.js'

const SITE = join(import.meta.dir, '..')
const fromDist = process.argv.includes('--dist')
const DIST = join(SITE, 'dist')
const file = process.env.WAITLIST_FILE ?? join(SITE, '.data/waitlist.jsonl')
const store = storeFromEnv(process.env) ?? fileStore(file)

// The built site gets the headers vercel.json gives it (its content security policy, caching), so
// the end-to-end tests see what visitors will. Its sources are plain regular expressions.
const RULES = (JSON.parse(readFileSync(join(SITE, 'vercel.json'), 'utf8')).headers as { source: string; headers: { key: string; value: string }[] }[]).map(
  (r) => ({ match: new RegExp(`^${r.source}$`), headers: r.headers }),
)
function withHeaders(pathname: string, res: Response): Response {
  if (!fromDist) return res
  for (const rule of RULES) if (rule.match.test(pathname)) for (const { key, value } of rule.headers) res.headers.set(key, value)
  return res
}

/** A file under `root`, or null (never one outside it). */
function staticFile(root: string, pathname: string): Response | null {
  const path = normalize(join(root, decodeURIComponent(pathname)))
  if (!path.startsWith(root + '/') || !existsSync(path) || !statSync(path).isFile()) return null
  return withHeaders(pathname, new Response(Bun.file(path), { headers: { 'cache-control': 'no-cache' } }))
}

const server = Bun.serve({
  port: Number(process.env.PORT ?? 5190),
  development: !fromDist,
  routes: {
    '/api/waitlist': { POST: (req) => handleWaitlist(req, store) },
    '/': fromDist ? () => staticFile(DIST, '/index.html')! : index,
  },
  fetch(req) {
    const { pathname } = new URL(req.url)
    if (pathname === '/api/waitlist') return new Response(null, { status: 405, headers: { allow: 'POST' } })
    return staticFile(fromDist ? DIST : join(SITE, 'public'), pathname) ?? new Response('Not found', { status: 404 })
  },
})

console.log(`${fromDist ? 'dist' : 'dev'}: ${server.url} · signups → ${store.name === 'file' ? file : store.name}`)
