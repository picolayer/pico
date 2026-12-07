// Builds the page into `dist/`: the HTML with its CSS and script bundled and minified, and
// `public/` copied beside it. The link preview's image needs the site's address: SITE_URL, or on
// Vercel the production domain it gives the build (VERCEL_PROJECT_PRODUCTION_URL).
import { cpSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const SITE = join(import.meta.dir, '..')
const DIST = join(SITE, 'dist')
rmSync(DIST, { recursive: true, force: true })

// Everything bundled goes under /assets/ with a hash in its name, so hosts can cache it for good
// (vercel.json); index.html itself is never cached.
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

const vercel = process.env.VERCEL_PROJECT_PRODUCTION_URL
const origin = (process.env.SITE_URL ?? (vercel ? `https://${vercel}` : '')).replace(/\/$/, '')
const html = join(DIST, 'index.html')
writeFileSync(html, readFileSync(html, 'utf8').replaceAll('__SITE_URL__', origin))

for (const out of built.outputs) console.log(`${out.path.slice(DIST.length + 1).padEnd(38)} ${(out.size / 1024).toFixed(1)} KB`)
console.log(`dist → ${DIST}${origin ? ` (for ${origin})` : ''}`)
