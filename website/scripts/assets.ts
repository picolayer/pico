// Draws the site's images, from the same sources as the apps, and they're committed: the page's own
// into `assets/` (bundled with it, under hashed names), the link preview into `public/`:
//
//   bun scripts/assets.ts [breathing.gif]
//
// - The icon (Pico's own: the ring in soft 3D on black, C31) and Pico's poses, from
//   `ui/src/lib/icons/art.ts`, so the site always matches the app.
// - The breathing dot, from picolayer/assets' `breathing.gif` (fetched with `gh` when no path is
//   given), as a teal sprite for CSS (`scripts/breathing.py`, with `uv`).
// - The favicons, the iPhone's home-screen icon, and the image link previews show (`og.png`),
//   drawn with headless Chrome (set CHROME to use another).
import { execFileSync } from 'node:child_process'
import { mkdirSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { ICON_ACCENTS, iconSvg, picoSprite, POSES, type Cell } from '../../ui/src/lib/icons/art'

const SITE = join(import.meta.dir, '..')
const ASSETS = join(SITE, 'assets')
const PUBLIC = join(SITE, 'public')
const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const TMP = join(tmpdir(), 'pico-website-assets')
const TEAL = ICON_ACCENTS.teal
mkdirSync(join(ASSETS, 'pico'), { recursive: true })
mkdirSync(PUBLIC, { recursive: true })
mkdirSync(TMP, { recursive: true })

/** Screenshots `html` at `w`×`h`, transparent where the page is. */
function shoot(html: string, out: string, w: number, h: number) {
  const page = join(TMP, 'page.html')
  writeFileSync(page, html)
  execFileSync(CHROME, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', `--user-data-dir=${join(TMP, 'profile')}`, '--virtual-time-budget=4000', `--window-size=${w},${h}`, '--default-background-color=00000000', `--screenshot=${out}`, `file://${page}`], { stdio: 'ignore' })
}
const dataUrl = (svg: string) => `data:image/svg+xml;base64,${Buffer.from(svg).toString('base64')}`

// ── The icon ──────────────────────────────────────────────────────────────────────────────────
const icon = iconSvg('soft-3d', 'teal')
// Rounded like an app icon, for the browser tab and the page's header.
const rounded = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><defs><clipPath id="r"><rect width="1024" height="1024" rx="230"/></clipPath></defs><g clip-path="url(#r)">${icon.replace('<svg ', '<svg x="0" y="0" ')}</g></svg>`
writeFileSync(join(ASSETS, 'icon.svg'), rounded)
const png = (svg: string, out: string, px: number) =>
  shoot(`<html><body style="margin:0;background:transparent"><img src="${dataUrl(svg)}" width="${px}" height="${px}" style="display:block"></body></html>`, join(ASSETS, out), px, px)
png(rounded, 'favicon-32.png', 32)
// iOS rounds it itself: full bleed.
png(icon, 'apple-touch-icon.png', 180)

// ── Pico's poses ──────────────────────────────────────────────────────────────────────────────
/** A sprite as one path per colour: about 5 KB a pose (1 KB compressed), where a rect a cell is 22 KB. */
function spriteSvg(cells: readonly Cell[]): string {
  const groups = new Map<string, string[]>()
  for (const [x, y, colour, opacity] of cells) {
    const key = `${colour}|${opacity}`
    groups.set(key, [...(groups.get(key) ?? []), `M${x} ${y}h1v1h-1z`])
  }
  const paths = [...groups].map(([key, d]) => {
    const [colour, opacity] = key.split('|')
    return `<path fill="${colour}"${opacity === '1' ? '' : ` fill-opacity="${opacity}"`} d="${d.join('')}"/>`
  })
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" shape-rendering="crispEdges">${paths.join('')}</svg>`
}
for (const pose of POSES) writeFileSync(join(ASSETS, 'pico', `${pose}.svg`), spriteSvg(picoSprite(pose, TEAL)))

// ── The breathing dot ─────────────────────────────────────────────────────────────────────────
{
  let gif = process.argv[2]
  if (!gif) {
    gif = join(TMP, 'breathing.gif')
    const b64 = execFileSync('gh', ['api', 'repos/picolayer/assets/contents/breathing.gif', '-q', '.content'], { encoding: 'utf8' })
    writeFileSync(gif, Buffer.from(b64.replace(/\s/g, ''), 'base64'))
  }
  const out = execFileSync('uv', ['run', '-q', '--with', 'pillow', 'python', '-I', join(SITE, 'scripts/breathing.py'), gif, join(ASSETS, 'breathing.png'), TEAL], { encoding: 'utf8' })
  console.log('breathing.png:', out.trim())
}

// ── The link preview ──────────────────────────────────────────────────────────────────────────
{
  const pico = spriteSvg(picoSprite('done', TEAL))
  shoot(
    `<html><head><style>
      body{margin:0;width:1200px;height:630px;background:#000;color:#f4f4f6;font-family:-apple-system,'Inter',system-ui,sans-serif;position:relative;overflow:hidden}
      .glow{position:absolute;right:-140px;top:50%;width:760px;height:760px;transform:translateY(-50%);background:radial-gradient(closest-side,rgba(0,240,200,.18),transparent)}
      .brand{position:absolute;left:84px;top:76px;display:flex;align-items:center;gap:18px;font-size:34px;font-weight:600;letter-spacing:-.01em}
      .brand img{width:56px;height:56px}
      h1{position:absolute;left:84px;top:210px;margin:0;width:700px;font-size:68px;line-height:1.05;font-weight:650;letter-spacing:-.03em}
      p{position:absolute;left:84px;top:392px;margin:0;width:640px;font-size:27px;line-height:1.4;color:#9b9ca6}
      .pico{position:absolute;right:120px;top:155px;width:320px;height:320px;image-rendering:pixelated}
      .tag{position:absolute;left:84px;bottom:66px;font-size:21px;color:#5e5f69;display:flex;align-items:center;gap:10px}
      .tag i{width:9px;height:9px;border-radius:9px;background:#00f0c8;box-shadow:0 0 12px #00f0c8}
    </style></head><body>
      <div class="glow"></div>
      <div class="brand"><img src="${dataUrl(rounded)}">Pico</div>
      <h1>One agent you talk to.<br>It runs the rest.</h1>
      <p>The lead for your coding agents: a short brief and the decisions it needs from you.</p>
      <img class="pico" src="${dataUrl(pico)}">
      <div class="tag"><i></i>Private alpha · Mac and iPhone</div>
    </body></html>`,
    join(PUBLIC, 'og.png'),
    1200,
    630,
  )
}
console.log('assets →', ASSETS, 'and', PUBLIC)
