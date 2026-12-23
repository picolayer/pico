// The real app, as the tests run it: built (out/), launched by Playwright with its windows never
// shown, its own data folder, and its own hub on a free port, stopped when the app quits.

import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { _electron as electron, type ElectronApplication, type Page, test as base, expect } from '@playwright/test'
import type { Page as PageName } from '../src/main/pages'
import type { AgentId, Spending } from '../src/shared/agents'
import { type Config, parse, type SurfaceName } from '../src/shared/config'
import type { Answer, Card, CardContent, Entity, FieldValue, Message, Request, View } from '../src/shared/protocol'

const desktop = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const hubExe = resolve(desktop, '../target/release/pico-hub')

/** The accounts the stand-ins for agents are signed in to (scripts/acting.py says what each does). */
export type Accounts = Partial<Record<AgentId, { signed_in?: boolean; used?: [number, number]; back?: number }>>

/** For `launch`'s env: a hub with a home folder of its own, where the stand-ins for Claude and Codex
 * do the work by what they're told (scripts/acting.py says how). `projects` are repos it finds
 * there. Codex isn't there unless `accounts` has it. */
export function withStandIn(projects: string[] = [], accounts: Accounts = {}): Record<string, string> {
  const home = mkdtempSync(join(tmpdir(), 'pico-home-'))
  for (const name of projects) {
    const repo = join(home, 'Developer', name)
    mkdirSync(repo, { recursive: true })
    const git = (...args: string[]) =>
      execFileSync('git', ['-c', 'user.name=Test', '-c', 'user.email=test@example.com', ...args], { cwd: repo })
    git('init', '-q', '-b', 'main')
    git('config', 'user.name', 'Test')
    git('config', 'user.email', 'test@example.com')
    git('commit', '-q', '--allow-empty', '-m', 'Start')
  }
  // Only the hub's home: macOS looks for the app's keychain in the app's.
  const hub = join(home, 'hub')
  writeFileSync(hub, `#!/bin/sh\nHOME='${home}' SHELL=/bin/sh exec '${hubExe}' "$@"\n`, { mode: 0o755 })
  signedInTo(home, accounts)
  return {
    PICO_HUB_EXE: hub,
    PICO_STAND_INS: home,
    PICO_CLAUDE: resolve(desktop, '../scripts/acting-claude'),
    PICO_CODEX: accounts.codex ? resolve(desktop, '../scripts/acting-codex') : 'off',
    PICO_WORK: join(home, 'work'),
    // An answer counts almost at once, not after the seconds it can be taken back in.
    PICO_HOLD_MS: '50',
  }
}

/** From now on the stand-ins in `home` (`withStandIn`'s PICO_STAND_INS) have these accounts. */
export const signedInTo = (home: string, accounts: Accounts) =>
  writeFileSync(join(home, 'acting.json'), JSON.stringify(accounts))

export interface Running {
  app: ElectronApplication
  /** The page of the view Pico opens as: the panel, the window or the island. */
  view: Page
  dir: string
}

/** Every app a test launched, closed after it whatever happened: no app, and no hub of its own,
 * left running. Tests leave closing to it (closing one themselves only to launch again). It has
 * its own time for that, not the test's: with Settings open, an app can take seconds to quit on a
 * busy machine. */
const launched: ElectronApplication[] = []
export const test = base.extend<{ closesApps: void }>({
  closesApps: [
    // oxlint-disable-next-line no-empty-pattern -- Playwright reads a fixture's needs from this pattern.
    async ({}, use) => {
      await use()
      for (const app of launched.splice(0)) await app.close().catch(() => {})
    },
    { auto: true, timeout: 60_000 },
  ],
})

/** The page each view draws. */
export const PAGES: Record<SurfaceName, PageName> = { spotlight: 'panel', window: 'window', island: 'island' }

export interface LaunchOptions {
  /** The data folder: a fresh one unless given. */
  dir?: string
  args?: string[]
  /** The view Pico opens as (the spotlight panel unless given): written into config.toml as
   * `[app] view`. */
  view?: SurfaceName
  /** More of config.toml, after the view's line (so it can go on with `[app]`'s keys). Neither is
   * written over a config.toml already there. */
  config?: string
  env?: Record<string, string>
}

/** The app over the data in `dir`, with `args`, opening as `view`. */
export async function launch(opts: LaunchOptions = {}): Promise<Running> {
  const dir = opts.dir ?? mkdtempSync(join(tmpdir(), 'pico-e2e-'))
  const config = join(dir, 'config.toml')
  if ((opts.view || opts.config) && !existsSync(config)) {
    writeFileSync(config, `${opts.view ? `[app]\nview = "${opts.view}"\n` : ''}${opts.config ?? ''}`)
  }
  const app = await electron.launch({
    // PICO_CHROMIUM: Chromium switches to try (say, a GPU backend), in profiles.
    args: ['.', ...(opts.args ?? []), ...(process.env.PICO_CHROMIUM?.split(' ').filter(Boolean) ?? [])],
    cwd: desktop,
    env: {
      ...process.env,
      PICO_TEST: '1',
      PICO_DIR: dir,
      PICO_HUB_PORT: '0',
      PICO_HUB_EXE: hubExe,
      // Never the real Claude or Codex: what's said is only kept, unless a test names a stand-in.
      PICO_CLAUDE: 'off',
      PICO_CODEX: 'off',
      ...opts.env,
    },
  })
  launched.push(app)
  const view = await page(app, PAGES[opts.view ?? 'spotlight'])
  // Pico opens before its hub answers: what a test asks of the hub waits for it.
  await expect.poll(() => existsSync(join(dir, 'hub.json')), { timeout: 15_000 }).toBe(true)
  return { app, view, dir }
}

/** The app opened on Settings (at `category`, or where Settings opens), and config.toml as it's
 * written now. */
export async function openSettings(opts: Omit<LaunchOptions, 'args'> & { category?: string } = {}) {
  const running = await launch({ ...opts, args: ['--settings', ...(opts.category ? [opts.category] : [])] })
  const settings = await page(running.app, 'settings')
  return { ...running, settings, written: () => written(running.dir) }
}

/** config.toml in `dir`, as written now. */
export const written = (dir: string): Config => parse(readFileSync(join(dir, 'config.toml'), 'utf8'))

/** The window showing `name`.html, once it's open. */
export async function page(app: ElectronApplication, name: PageName): Promise<Page> {
  for (;;) {
    const found = app.windows().find((w) => w.url().includes(`${name}.html`))
    if (found) {
      await found.waitForLoadState('domcontentloaded')
      return found
    }
    await app.waitForEvent('window')
  }
}

/** What the app's hub says at `path`, as another client would hear it. */
async function fromHub<T>(dir: string, path: string): Promise<T> {
  const { port } = JSON.parse(readFileSync(join(dir, 'hub.json'), 'utf8')) as { port: number }
  const token = readFileSync(join(dir, 'token'), 'utf8').trim()
  const r = await fetch(`http://127.0.0.1:${port}${path}`, { headers: { authorization: `Bearer ${token}` } })
  if (!r.ok) throw new Error(await r.text())
  return (await r.json()) as T
}

/** The hub's view, as another client would see it. */
export const hubView = (dir: string) => fromHub<View>(dir, '/v1/view')

/** Where usage and time went, over the last day. */
export const spending = (dir: string) => fromHub<Spending>(dir, '/v1/usage')

/** POST `body` to the app's hub at `path`, as another client would. */
async function toHub<T>(dir: string, path: string, body: unknown): Promise<T> {
  const { port } = JSON.parse(readFileSync(join(dir, 'hub.json'), 'utf8')) as { port: number }
  const token = readFileSync(join(dir, 'token'), 'utf8').trim()
  const r = await fetch(`http://127.0.0.1:${port}${path}`, {
    method: 'POST',
    headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
    body: JSON.stringify(body),
  })
  if (!r.ok) throw new Error(await r.text())
  return (await r.json()) as T
}

/** Tell the app's hub `text` directly, as another client would. */
export const sayElsewhere = (dir: string, text: string) => toHub<Request>(dir, '/v1/say', { text })

/** Put a card up in the app's hub, as Pico would. */
export const putUp = (dir: string, card: Partial<CardContent> & Pick<CardContent, 'kind' | 'title'>) =>
  toHub<Card>(dir, '/v1/cards', card)

/** Answer card `key`, as another client would. */
export const answer = (dir: string, key: string, answer: Answer) => toHub<Card>(dir, `/v1/cards/${key}/answer`, answer)

/** Tell the app's hub what's known of an entity (a person, a project, a PR…), as Pico would. */
export const claim = (dir: string, entity: Entity) => toHub<Entity>(dir, '/v1/entities', entity)

/** A message Pico heard elsewhere (Slack, GitHub), for cards to come from. */
export const hear = (dir: string, message: Omit<Message, 'key'>) => toHub<Message>(dir, '/v1/heard', message)

/** An extension sets (or, with no value, clears) its field on card `key`. */
export const setField = (dir: string, key: string, extension: string, field: string, value: FieldValue | null) =>
  toHub<Card>(dir, `/v1/cards/${key}/fields`, { extension, field, value })

/** The cards a view shows (not those found out or filtered out), as (title, state, and "new" while
 * it is). */
export async function cards(view: Page): Promise<string[][]> {
  return view.locator('[data-testid=card]').evaluateAll((els) =>
    els.map((el) => {
      const shown = [el.querySelector('.text')?.textContent ?? '', (el as HTMLElement).dataset.state ?? '']
      return (el as HTMLElement).dataset.new === undefined ? shown : [...shown, 'new']
    }),
  )
}

/** What shows of the island now, from its outline (it's drawn at its open size all along, and
 * clipped to it), in the page's points: as it's drawn this frame, mid-animation too. Its width
 * leaves out the curves into the top edge. */
export function islandShown(): { width: number; height: number } {
  const path = getComputedStyle(document.querySelector('.island-shape')!).clipPath
  // Walk it: M x y, H x, V y, A rx ry rotation large sweep x y, Z.
  const tokens = path.match(/[MHVAZ]|-?\d+(\.\d+)?(e-?\d+)?/g) ?? []
  const take: Record<string, number> = { M: 2, H: 1, V: 1, A: 7, Z: 0 }
  const xs: number[] = []
  const ys: number[] = []
  let ear = 0
  for (let i = 0; i < tokens.length;) {
    const command = tokens[i++]
    const args = tokens.slice(i, i + take[command]).map(Number)
    i += take[command]
    if (command === 'M') {
      xs.push(args[0])
      ys.push(args[1])
    } else if (command === 'H') xs.push(args[0])
    else if (command === 'V') ys.push(args[0])
    else if (command === 'A') {
      ear ||= args[0]
      xs.push(args[5])
      ys.push(args[6])
    }
  }
  // Its width leaves out the curves into the top edge (the first arc's); its bottom is its lowest point.
  return { width: Math.max(...xs) - Math.min(...xs) - 2 * ear, height: Math.max(0, ...ys) }
}

/** The pages open now, by name: only the view picked has windows. */
export const pagesOpen = (app: ElectronApplication) =>
  app.windows().map((w) => /([a-z]+)\.html/.exec(w.url())?.[1] ?? w.url())

/** The rows a view shows (not those found out or filtered out), as (text, what its right side says). */
export async function rows(panel: Page): Promise<string[][]> {
  return panel
    .getByTestId('row')
    .evaluateAll((els) =>
      els.map((el) => [el.querySelector('.text')?.textContent ?? '', el.querySelector('.status')?.textContent ?? '']),
    )
}

/** What the main process lets tests reach (each evaluate runs there, so it names it in full). */
interface Testing {
  dismissed: number
  hotkey(): void
}

export const dismissed = (app: ElectronApplication) =>
  app.evaluate(() => (globalThis as unknown as { picoTesting: Testing }).picoTesting.dismissed)

/** The pointer comes onto the island or leaves it, as the app tells the island's page (in tests
 * the app doesn't watch the pointer). */
export const pointer = (app: ElectronApplication, inside: boolean) =>
  app.evaluate(({ BrowserWindow }, inside) => {
    const island = BrowserWindow.getAllWindows().find((w) => w.webContents.getURL().includes('island.html'))
    island?.webContents.send('pico:island-pointer', inside)
  }, inside)

/** Press the hotkey (in tests it's never registered with macOS). */
export const hotkey = (app: ElectronApplication) =>
  app.evaluate(() => (globalThis as unknown as { picoTesting: Testing }).picoTesting.hotkey())
