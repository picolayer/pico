// Builds the page into `dist/`, the files GitHub Pages serves: the HTML with its CSS and script
// bundled and minified, and `public/` copied beside it.
//
//   WAITLIST_URL   where the form posts: the waitlist's Apps Script web app (its /exec address).
//                  Unset, it posts to /api/waitlist, which only `bun run preview` answers.
//   SITE_URL       the site's address, for the link preview image (the Pages workflow sets it).
//
// GitHub Pages can't set headers, so the content security policy goes in the page, as a <meta>, and
// lets the page talk to this site and the waitlist's address, nothing else.
import { cpSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

/** The origins the form talks to besides this site. Google answers a web app from a second address. */
export function waitlistOrigins(waitlist: string | undefined): string[] {
  if (!waitlist) return []
  const url = new URL(waitlist)
  const local = url.hostname === 'localhost' || url.hostname === '127.0.0.1'
  if (url.protocol !== 'https:' && !(local && url.protocol === 'http:')) throw new Error(`WAITLIST_URL must be an https address: ${waitlist}`)
  return url.hostname === 'script.google.com' ? [url.origin, 'https://script.googleusercontent.com'] : [url.origin]
}

/**
 * The page's content security policy. Without `frame-ancestors`, which browsers ignore in a <meta>
 * (and report in the console), so another site can frame the page; it has nothing to click that matters.
 */
export function contentSecurityPolicy(waitlist: string | undefined): string {
  const talksTo = ["'self'", ...waitlistOrigins(waitlist)].join(' ')
  return [
    "default-src 'self'",
    "script-src 'self'",
    "style-src 'self'",
    "img-src 'self' data:",
    `connect-src ${talksTo}`,
    "object-src 'none'",
    "base-uri 'self'",
    `form-action ${talksTo}`,
  ].join('; ')
}

const attr = (value: string) => value.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;')

/** Puts the waitlist's address, the policy and the site's address into the built page. */
export function finishPage(html: string, env: { WAITLIST_URL?: string; SITE_URL?: string }): string {
  const waitlist = env.WAITLIST_URL || undefined
  const action = 'action="/api/waitlist"'
  if (html.split(action).length !== 2) throw new Error(`index.html should have one form with ${action}`)
  const charset = '<meta charset="utf-8" />'
  if (!html.includes(charset)) throw new Error(`index.html should start its <head> with ${charset}`)
  const site = (env.SITE_URL ?? '').replace(/\/$/, '')
  return html
    .replace(action, () => `action="${attr(waitlist ? new URL(waitlist).toString() : '/api/waitlist')}"`)
    .replace(charset, () => `${charset}\n    <meta http-equiv="Content-Security-Policy" content="${attr(contentSecurityPolicy(waitlist))}" />`)
    .replaceAll('__SITE_URL__', site)
}

if (import.meta.main) {
  const SITE = join(import.meta.dir, '..')
  const DIST = join(SITE, 'dist')
  rmSync(DIST, { recursive: true, force: true })

  // Everything bundled goes under /assets/ with a hash in its name, so a change shows at once
  // however long a browser keeps the old files.
  const built = await Bun.build({
    entrypoints: [join(SITE, 'index.html')],
    outdir: DIST,
    minify: true,
    naming: { entry: '[dir]/[name].[ext]', chunk: 'assets/[name]-[hash].[ext]', asset: 'assets/[name]-[hash].[ext]' },
  })
  if (!built.success) {
    for (const log of built.logs) console.error(log)
    process.exit(1)
  }
  cpSync(join(SITE, 'public'), DIST, { recursive: true })

  const page = join(DIST, 'index.html')
  writeFileSync(page, finishPage(readFileSync(page, 'utf8'), { WAITLIST_URL: process.env.WAITLIST_URL, SITE_URL: process.env.SITE_URL }))

  for (const out of built.outputs) console.log(`${out.path.slice(DIST.length + 1).padEnd(38)} ${(out.size / 1024).toFixed(1)} KB`)
  console.log(`dist → ${DIST}`)
  console.log(`  the form posts to ${process.env.WAITLIST_URL || '/api/waitlist (only `bun run preview` answers it)'}`)
  if (process.env.SITE_URL) console.log(`  for ${process.env.SITE_URL}`)
}
