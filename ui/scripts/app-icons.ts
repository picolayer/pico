// Draws Pico's icons from src/lib/icons/art.ts, with headless Chrome (so they match a browser):
//
//   bun scripts/app-icons.ts            the Mac's own icon (src-tauri/icons, through `tauri icon`),
//                                       the iPhone's icon sets and their previews, and Pico's
//                                       menu-bar images (src-tauri/icons/tray)
//   bun scripts/app-icons.ts sheet out.png
//                                       every style in every colour on one sheet, to look at
//
// The iPhone's own icon is Pico's (soft 3D, teal: C31); a Debug build's is the blueprint's (C36,
// `project.yml`). Every other style and colour is an alternate icon at the home screen's sizes
// (120 and 180 px: a 1024 each would add about 40 MB), with a preview for Settings.
import { execFileSync } from 'node:child_process'
import { mkdirSync, readdirSync, rmSync, writeFileSync, copyFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { deflateSync } from 'node:zlib'
import { coloursOf, ICON_STYLE_IDS, ICON_STYLES, iconName, iconSvg, macIconSvg, type IconColour, type IconStyle, type Pose, POSES } from '../src/lib/icons/art'
import { trayCells } from '../src/lib/icons/tray'

const UI = join(import.meta.dir, '..')
const ROOT = join(UI, '..')
const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const TMP = join(tmpdir(), 'pico-app-icons')
mkdirSync(TMP, { recursive: true })

/** Screenshots `html` at `w`×`h`. */
function shoot(html: string, out: string, w: number, h: number) {
  const page = join(TMP, 'page.html')
  writeFileSync(page, html)
  execFileSync(CHROME, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', `--user-data-dir=${join(TMP, 'profile')}`, '--virtual-time-budget=4000', `--window-size=${w},${h}`, '--default-background-color=00000000', `--screenshot=${out}`, `file://${page}`], { stdio: 'ignore' })
}
/** One SVG as a PNG, `px` square. */
function png(svg: string, out: string, px: number) {
  const file = join(TMP, 'icon.svg')
  writeFileSync(file, svg)
  shoot(`<html><body style="margin:0;background:transparent"><img src="file://${file}" width="${px}" height="${px}" style="display:block"></body></html>`, out, px, px)
}
const every = (): [IconStyle, IconColour | null][] => ICON_STYLE_IDS.flatMap((s) => (coloursOf(s).length ? coloursOf(s).map((c) => [s, c] as [IconStyle, IconColour]) : [[s, null] as [IconStyle, null]]))

const [mode, out] = process.argv.slice(2)

if (mode === 'sheet') {
  // Every style a row, every colour a column, at 120 px under the squircle.
  const rows = ICON_STYLE_IDS.map((s) => {
    const cells = (coloursOf(s).length ? coloursOf(s) : [null]).map((c) => `<figure><img src="data:image/svg+xml;base64,${Buffer.from(iconSvg(s, c)).toString('base64')}" width="120" height="120"><figcaption>${c ?? ''}</figcaption></figure>`)
    return `<section><h2>${ICON_STYLES[s].label} <small>${ICON_STYLES[s].design}</small></h2><div>${cells.join('')}</div></section>`
  })
  shoot(`<html><head><style>body{margin:0;padding:24px;background:#111;color:#ccc;font:13px -apple-system}section{margin-bottom:14px}h2{font-size:14px;margin:0 0 6px}small{color:#777}div{display:flex;gap:10px}figure{margin:0;text-align:center}img{border-radius:27px;display:block}</style></head><body>${rows.join('')}</body></html>`, out ?? join(TMP, 'sheet.png'), 24 * 2 + 11 * 130, 24 * 2 + ICON_STYLE_IDS.length * 172)
  console.log('sheet →', out)
  process.exit(0)
}

// ── The Mac's own icon: Pico's, on macOS's grid ─────────────────────────────────────────────────
{
  const icons = join(UI, 'src-tauri/icons')
  writeFileSync(join(icons, 'icon.svg'), macIconSvg('soft-3d', 'teal'))
  const big = join(TMP, 'mac-1024.png')
  png(macIconSvg('soft-3d', 'teal'), big, 1024)
  execFileSync('bun', ['tauri', 'icon', big, '-o', icons], { cwd: UI, stdio: 'ignore' })
  // `tauri icon` writes the mobile sets too; Pico's iPhone app is its own project.
  for (const dir of ['ios', 'android']) rmSync(join(icons, dir), { recursive: true, force: true })
  console.log('mac icon →', icons)
}

// ── The iPhone's icon sets and previews ─────────────────────────────────────────────────────────
{
  const catalog = join(ROOT, 'phone/Pico/Assets.xcassets')
  for (const name of readdirSync(catalog)) if (name.startsWith('AppIcon')) rmSync(join(catalog, name), { recursive: true })
  const previews = join(catalog, 'Icons')
  rmSync(previews, { recursive: true, force: true })
  mkdirSync(previews)
  writeFileSync(join(previews, 'Contents.json'), JSON.stringify({ info: { author: 'xcode', version: 1 }, properties: { 'provides-namespace': true } }))
  const single = (set: string, svg: string) => {
    mkdirSync(set)
    png(svg, join(set, 'icon.png'), 1024)
    writeFileSync(join(set, 'Contents.json'), JSON.stringify({ images: [{ filename: 'icon.png', idiom: 'universal', platform: 'ios', size: '1024x1024' }], info: { author: 'xcode', version: 1 } }))
  }
  // Pico's own, and a Debug build's.
  single(join(catalog, 'AppIcon.appiconset'), iconSvg('soft-3d', 'teal'))
  single(join(catalog, 'AppIcon-blueprint-3d.appiconset'), iconSvg('blueprint-3d', null))
  let n = 0
  for (const [style, colour] of every()) {
    const name = iconName(style, colour)
    const big = join(TMP, `${name}-180.png`)
    png(iconSvg(style, colour), big, 180)
    if (name !== 'soft-3d-teal' && name !== 'blueprint-3d') {
      const set = join(catalog, `AppIcon-${name}.appiconset`)
      mkdirSync(set)
      copyFileSync(big, join(set, 'icon-180.png'))
      execFileSync('sips', ['-z', '120', '120', big, '--out', join(set, 'icon-120.png')], { stdio: 'ignore' })
      writeFileSync(join(set, 'Contents.json'), JSON.stringify({ images: [{ filename: 'icon-120.png', idiom: 'iphone', scale: '2x', size: '60x60' }, { filename: 'icon-180.png', idiom: 'iphone', scale: '3x', size: '60x60' }], info: { author: 'xcode', version: 1 } }))
    }
    const preview = join(previews, `${name}.imageset`)
    mkdirSync(preview)
    copyFileSync(big, join(preview, 'icon.png'))
    writeFileSync(join(preview, 'Contents.json'), JSON.stringify({ images: [{ filename: 'icon.png', idiom: 'universal' }], info: { author: 'xcode', version: 1 } }))
    n++
  }
  console.log(`iPhone: ${n} icons and previews →`, catalog)
}

// ── Pico in the menu bar: template images, one per pose, and the working spinner's frames ───────
{
  const dir = join(UI, 'src-tauri/icons/tray')
  rmSync(dir, { recursive: true, force: true })
  mkdirSync(dir)
  const write = (name: string, pose: Pose, spin = 0) => writeFileSync(join(dir, `${name}.png`), templatePng(pose, spin))
  for (const pose of POSES) if (pose !== 'working') write(pose, pose)
  for (let i = 0; i < 8; i++) write(`working-${i}`, 'working', i * 45)
  console.log('menu bar →', dir)
}

/** A template image (black, the pose in its alpha) at 18 pt, @2x: every cell 2×2 pixels. */
function templatePng(pose: Pose, spin: number) {
  const size = 18, scale = 2, w = size * scale
  const rgba = Buffer.alloc(w * w * 4)
  for (const [x, y, a] of trayCells(pose, spin))
    for (let dy = 0; dy < scale; dy++) for (let dx = 0; dx < scale; dx++) rgba[((y * scale + dy) * w + x * scale + dx) * 4 + 3] = Math.round(a * 255)
  return pngBytes(w, w, rgba)
}
/** A PNG, straight from pixels: 8-bit RGBA, no filtering. */
function pngBytes(w: number, h: number, rgba: Buffer) {
  const table = Array.from({ length: 256 }, (_, n) => {
    let c = n
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
    return c >>> 0
  })
  const crc32 = (buf: Buffer) => {
    let c = 0xffffffff
    for (const b of buf) c = table[(c ^ b) & 0xff]! ^ (c >>> 8)
    return (c ^ 0xffffffff) >>> 0
  }
  const chunk = (type: string, data: Buffer) => {
    const body = Buffer.concat([Buffer.from(type), data]), len = Buffer.alloc(4), crc = Buffer.alloc(4)
    len.writeUInt32BE(data.length)
    crc.writeUInt32BE(crc32(body))
    return Buffer.concat([len, body, crc])
  }
  const ihdr = Buffer.alloc(13)
  ihdr.writeUInt32BE(w, 0)
  ihdr.writeUInt32BE(h, 4)
  ihdr[8] = 8
  ihdr[9] = 6
  const raw = Buffer.alloc((w * 4 + 1) * h)
  for (let y = 0; y < h; y++) rgba.copy(raw, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4)
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))])
}
