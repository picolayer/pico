// docs/features.md stays current: every route the daemon has is in its Routes table, every route
// in the table is the daemon's, and the Mac (`api/client.ts`) and the iPhone (`phone/Pico`) call
// only routes the table marks for them.

import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { describe, expect, test } from 'vitest'

const root = resolve(__dirname, '../../..')
const read = (path: string) => readFileSync(join(root, path), 'utf8')

type Row = { route: string; mac: boolean; iphone: boolean; cli: boolean }

/** `GET /v1/cards/{id}/later` → `GET /v1/cards/*\/later`: any parameter matches any other. */
const shape = (route: string) => route.replace(/\{[^}]*\}/g, '*')

/** The daemon's routes, from its router: `METHOD /path`. */
function routerRoutes(): string[] {
  const source = read('crates/daemon/src/lib.rs')
  const out: string[] = []
  for (const line of source.split('\n')) {
    const m = line.match(/\.route\("([^"]+)",\s*(.*)$/)
    if (!m) continue
    for (const method of m[2]!.matchAll(/\b(get|post|put|delete)\(/g)) out.push(`${method[1]!.toUpperCase()} ${m[1]}`)
  }
  return [...new Set(out)]
}

/** The Routes table of docs/features.md. */
function documented(): Row[] {
  const doc = read('docs/features.md')
  const table = doc.slice(doc.indexOf('## Routes'))
  return [...table.matchAll(/^\| `([A-Z]+ \/v1\/[^`]+)` \|([^|]*)\|([^|]*)\|([^|]*)\|$/gm)].map((m) => ({
    route: m[1]!,
    mac: m[2]!.includes('✓'),
    iphone: m[3]!.includes('✓'),
    cli: m[4]!.includes('✓'),
  }))
}

/** What the Mac's client calls: `METHOD /path`. */
function macCalls(): string[] {
  const source = read('ui/src/lib/api/client.ts')
  return [...source.matchAll(/this\.request(?:<[^>]*>)?\(\s*'([A-Z]+)',\s*[`']([^`'?]+)/g)].map(
    (m) => `${m[1]} ${m[2]!.replace(/\$\{[^}]*\}/g, '{}')}`,
  )
}

/** Every Swift file under `dir`. */
function swiftFiles(dir: string): string[] {
  return readdirSync(join(root, dir)).flatMap((name) => {
    const path = join(dir, name)
    if (statSync(join(root, path)).isDirectory()) return swiftFiles(path)
    return name.endsWith('.swift') ? [path] : []
  })
}

/** `\(…)` in a Swift string (parentheses inside it too) → `{}`. */
function unInterpolate(text: string): string {
  let out = ''
  for (let i = 0; i < text.length; i++) {
    if (text[i] === '\\' && text[i + 1] === '(') {
      let depth = 1
      i += 2
      while (i < text.length && depth > 0) {
        if (text[i] === '(') depth++
        else if (text[i] === ')') depth--
        i++
      }
      i--
      out += '{}'
    } else {
      out += text[i]
    }
  }
  return out
}

/** The paths the iPhone calls (`/v1/…`, any method). */
function iphonePaths(): string[] {
  const paths = swiftFiles('phone/Pico').flatMap((file) =>
    [...read(file).matchAll(/"(v1\/(?:[^"\\]|\\\((?:[^()]|\([^()]*\))*\))*)"/g)].map(
      (m) => '/' + unInterpolate(m[1]!).split('?')[0],
    ),
  )
  return [...new Set(paths)]
}

describe('docs/features.md', () => {
  const routes = routerRoutes()
  const rows = documented()

  test('reads the router and the table', () => {
    expect(routes.length).toBeGreaterThan(40)
    expect(rows.length).toBeGreaterThan(40)
  })

  test('names every route the daemon has', () => {
    const named = new Set(rows.map((r) => shape(r.route)))
    expect(routes.filter((r) => !named.has(shape(r)))).toEqual([])
  })

  test('names no route the daemon no longer has', () => {
    const real = new Set(routes.map(shape))
    expect(rows.filter((r) => !real.has(shape(r.route))).map((r) => r.route)).toEqual([])
  })

  test("marks each route the Mac calls as the Mac's", () => {
    const mac = new Set(rows.filter((r) => r.mac).map((r) => shape(r.route)))
    expect(macCalls().filter((c) => !mac.has(shape(c)))).toEqual([])
  })

  test("marks each route the iPhone calls as the iPhone's", () => {
    const phone = new Set(rows.filter((r) => r.iphone).map((r) => shape(r.route).split(' ')[1]))
    const calls = iphonePaths()
    expect(calls.length).toBeGreaterThan(20)
    expect(calls.filter((p) => !phone.has(shape(p)))).toEqual([])
  })
})
