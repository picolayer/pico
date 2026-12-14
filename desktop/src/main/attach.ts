// What the prompt attaches, found or made here: part of the screen taken with macOS's own tool (a
// screenshot, or a recording), files picked in a file picker, files found by name for `@`, a
// picture of a file to show before it goes, and what a page says of itself for its link's chip.
// Pico is held where it is while macOS's tool or picker is in front (hold.ts), then comes back.

import { BrowserWindow, dialog, nativeImage, systemPreferences } from 'electron'
import { execFile, spawn } from 'node:child_process'
import { mkdtemp, readdir, rm, stat } from 'node:fs/promises'
import { homedir, tmpdir } from 'node:os'
import { basename, join } from 'node:path'
import type { Captured, FoundFile, LinkPreview } from '../shared/api'
import { pageInfo } from '../shared/links'
import { whileHeld } from './hold'

/** macOS's screenshot tool; a stand-in in tests (it's on screen otherwise). */
const SCREENCAPTURE = process.env.PICO_SCREENCAPTURE ?? '/usr/sbin/screencapture'

/** Where captures are made before they're attached: a folder of Pico's own, emptied as it quits. */
let captures: string | null = null

/** Whether macOS lets Pico see the screen. In tests, PICO_SCREEN_ACCESS; with a stand-in tool and
 * none said, it does. */
function screenAccess(): string {
  return (
    process.env.PICO_SCREEN_ACCESS ??
    (process.env.PICO_SCREENCAPTURE ? 'granted' : systemPreferences.getMediaAccessStatus('screen'))
  )
}

/** Part of the screen, as you pick it in macOS's tool (an area or a window; Esc gives nothing): a
 * picture, or a recording (its toolbar in video mode, clicks shown; stopped from the menu bar).
 * The file; `denied` when macOS doesn't let Pico see the screen (then the tool makes nothing, and
 * says nothing); null when nothing was taken. */
export async function capture(kind: 'screenshot' | 'recording'): Promise<Captured> {
  captures ??= await mkdtemp(join(tmpdir(), 'pico-captures-'))
  const stamp = new Date().toISOString().replace(/[:.]/g, '-')
  const file = join(captures, kind === 'screenshot' ? `Screenshot ${stamp}.png` : `Recording ${stamp}.mov`)
  const args = kind === 'screenshot' ? ['-i', '-x', file] : ['-i', '-U', '-J', 'video', '-k', file]
  // The tool runs even when macOS last said no: allowed since, it works without Pico reopening.
  await whileHeld(
    () =>
      new Promise<void>((done) => {
        execFile(SCREENCAPTURE, args, () => done())
      }),
  )
  try {
    if ((await stat(file)).size > 0) return { path: file }
  } catch {
    // Nothing taken.
  }
  return screenAccess() === 'granted' ? null : { denied: true }
}

/** Captures made and not needed any more (Pico quitting). */
export async function forgetCaptures(): Promise<void> {
  if (captures) await rm(captures, { recursive: true, force: true })
}

/** Files picked in macOS's file picker, over `window`: their paths (none if it was cancelled). */
export async function pickFiles(window: BrowserWindow | null): Promise<string[]> {
  return whileHeld(async () => {
    const options: Electron.OpenDialogOptions = { properties: ['openFile', 'multiSelections'] }
    const picked = window ? await dialog.showOpenDialog(window, options) : await dialog.showOpenDialog(options)
    return picked.canceled ? [] : picked.filePaths
  })
}

/** At most how many files `@` suggests. */
const FOUND = 8

/** Where files aren't looked for: what isn't yours to attach (apps' own, caches, what's hidden,
 * what builds make). */
const unlikely = (path: string) =>
  /\/(Library|node_modules|target|build|dist|DerivedData|\.[^/]+)\//.test(path) || /\.(o|d|rlib|rmeta)$/.test(path)

/** Files in your home folder whose names have `query` in them, most recently changed first, by
 * Spotlight (in tests, a walk of PICO_FIND_IN). Nothing for less than two letters. */
export async function findFiles(query: string): Promise<FoundFile[]> {
  const q = query.trim()
  if (q.length < 2) return []
  const paths = process.env.PICO_FIND_IN ? await walk(process.env.PICO_FIND_IN, q) : await spotlight(q)
  const found = await Promise.all(
    paths
      .filter((p) => !unlikely(p))
      .slice(0, 60)
      .map(async (path): Promise<FoundFile | null> => {
        try {
          const s = await stat(path)
          if (!s.isFile()) return null
          return { path, name: basename(path), bytes: s.size, modified: s.mtimeMs }
        } catch {
          return null
        }
      }),
  )
  return found
    .filter((f): f is FoundFile => f !== null)
    .sort((a, b) => b.modified - a.modified)
    .slice(0, FOUND)
}

/** Spotlight's files named with `q` in the home folder: the first 200 it gives, within 1.5 s. */
function spotlight(q: string): Promise<string[]> {
  return new Promise((done) => {
    // A name with `q` in it, any case or accent (`cd`); quotes and backslashes can't end the string.
    const name = q.replace(/["\\*]/g, '')
    const p = spawn('/usr/bin/mdfind', ['-onlyin', homedir(), `kMDItemFSName == "*${name}*"cd`])
    const paths: string[] = []
    let rest = ''
    const finish = () => {
      clearTimeout(timer)
      p.kill()
      done(paths)
    }
    const timer = setTimeout(finish, 1500)
    p.stdout.on('data', (chunk: Buffer) => {
      const lines = (rest + chunk.toString('utf8')).split('\n')
      rest = lines.pop() ?? ''
      paths.push(...lines.filter(Boolean))
      if (paths.length >= 200) finish()
    })
    p.on('close', finish)
    p.on('error', finish)
  })
}

/** Files under `dir` (three folders deep) named with `q` in them. */
async function walk(dir: string, q: string, depth = 0): Promise<string[]> {
  const out: string[] = []
  const entries = await readdir(dir, { withFileTypes: true }).catch(() => [])
  for (const e of entries) {
    const path = join(dir, e.name)
    if (e.isDirectory() && depth < 3) out.push(...(await walk(path, q, depth + 1)))
    else if (e.isFile() && e.name.toLowerCase().includes(q.toLowerCase())) out.push(path)
  }
  return out
}

/** A picture of the file at `path` as the Finder shows it (Quick Look), `size` points across, as a
 * data URL; null if there's none. */
export async function thumbnail(path: string, size: number): Promise<string | null> {
  try {
    const image = await nativeImage.createThumbnailFromPath(path, { width: size * 2, height: size * 2 })
    return image.isEmpty() ? null : image.toDataURL()
  } catch {
    return null
  }
}

/** The most of a page read for its title, and of its icon. */
const PAGE_BYTES = 512 * 1024
const ICON_BYTES = 64 * 1024

/** What `url`'s page says of itself (its title, its site, a line about it, its icon), read
 * without cookies, in at most 5 seconds; null if it can't be read. */
export async function linkPreview(url: string): Promise<LinkPreview | null> {
  let u: URL
  try {
    u = new URL(url)
  } catch {
    return null
  }
  if (u.protocol !== 'https:' && u.protocol !== 'http:') return null
  try {
    const page = await fetchSome(u.href, PAGE_BYTES, 'text/html')
    if (!page) return null
    const info = pageInfo(page.text, page.url)
    const iconUrl = info.icon ?? new URL('/favicon.ico', page.url).href
    const icon = await fetchSome(iconUrl, ICON_BYTES, 'image/*').catch(() => null)
    return {
      url: u.href,
      title: info.title ?? u.hostname,
      site: info.site ?? u.hostname.replace(/^www\./, ''),
      description: info.description,
      icon: icon?.type.startsWith('image/') ? `data:${icon.type};base64,${icon.bytes.toString('base64')}` : null,
    }
  } catch {
    return null
  }
}

/** The first `most` bytes of what's at `url` (following redirects), with where it ended up and
 * its type; null for an error. */
async function fetchSome(
  url: string,
  most: number,
  accept: string,
): Promise<{ url: string; type: string; bytes: Buffer; text: string } | null> {
  const r = await fetch(url, {
    headers: { accept, 'user-agent': 'Mozilla/5.0 (Macintosh) Pico link preview' },
    redirect: 'follow',
    signal: AbortSignal.timeout(5000),
  })
  if (!r.ok || !r.body) return null
  const chunks: Buffer[] = []
  let size = 0
  const reader = r.body.getReader()
  while (size < most) {
    const { done, value } = await reader.read()
    if (done) break
    chunks.push(Buffer.from(value))
    size += value.byteLength
  }
  void reader.cancel().catch(() => {})
  const bytes = Buffer.concat(chunks).subarray(0, most)
  const type = (r.headers.get('content-type') ?? '').split(';')[0].trim().toLowerCase()
  return { url: r.url || url, type, bytes, text: bytes.toString('utf8') }
}
