// The site on this machine, with the waitlist working:
//
//   bun run dev        the page from source, reloading as you edit
//   bun run preview    the built page (`dist/`), as GitHub Pages serves it
//
// The waitlist is the real apps-script/Code.gs, built from source at start, running on a stand-in
// for Google (scripts/google.ts). Its Sheet is a JSON file: WAITLIST_FILE, or `.data/waitlist.json`.
// The form posts to `/api/waitlist` here. With WAITLIST_PORT set, the web app also answers on that
// port at `/exec`, another origin, as Google's address is to the live site (the end-to-end tests).
// PORT sets the site's port (5190).
import { existsSync, statSync } from 'node:fs'
import { join, normalize } from 'node:path'
import index from '../index.html'
import { buildAppsScript } from './apps-script'
import { FakeSheet, runAppsScript, webApp } from './google'

const SITE = join(import.meta.dir, '..')
const fromDist = process.argv.includes('--dist')
const DIST = join(SITE, 'dist')
const file = process.env.WAITLIST_FILE ?? join(SITE, '.data/waitlist.json')
const script = runAppsScript(await buildAppsScript(), { sheet: new FakeSheet(file), locked: false, log: (m) => console.error(m) })
const sameOrigin = webApp(script, '/api/waitlist')

/** A file under `root`, or null (never one outside it). */
function staticFile(root: string, pathname: string): Response | null {
  const path = normalize(join(root, decodeURIComponent(pathname)))
  if (!path.startsWith(root + '/') || !existsSync(path) || !statSync(path).isFile()) return null
  return new Response(Bun.file(path), { headers: { 'cache-control': 'no-cache' } })
}

const server = Bun.serve({
  port: Number(process.env.PORT ?? 5190),
  development: !fromDist,
  routes: {
    '/': fromDist ? () => staticFile(DIST, '/index.html')! : index,
  },
  fetch(req) {
    const { pathname } = new URL(req.url)
    if (pathname === '/api/waitlist' || pathname.startsWith('/api/waitlist/')) return sameOrigin(req)
    return staticFile(fromDist ? DIST : join(SITE, 'public'), pathname) ?? new Response('Not found', { status: 404 })
  },
})
console.log(`${fromDist ? 'dist' : 'dev'}: ${server.url} · signups → ${file}`)

if (process.env.WAITLIST_PORT) {
  const google = Bun.serve({ port: Number(process.env.WAITLIST_PORT), fetch: webApp(script, '/exec') })
  console.log(`the waitlist's web app: ${google.url}exec`)
}
