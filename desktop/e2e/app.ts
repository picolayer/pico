// The real app, as the tests run it: built (out/), launched by Playwright with its windows never
// shown, its own data folder, and its own hub on a free port, stopped when the app quits.

import { mkdtempSync, readFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { _electron as electron, type ElectronApplication, type Page } from '@playwright/test'
import type { Request } from '../src/shared/protocol'

const desktop = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const hubExe = resolve(desktop, '../target/release/pico-hub')

export interface Running {
  app: ElectronApplication
  panel: Page
  dir: string
}

/** The app over the data in `dir` (a fresh folder unless given), with `args`. */
export async function launch(opts: { dir?: string; args?: string[] } = {}): Promise<Running> {
  const dir = opts.dir ?? mkdtempSync(join(tmpdir(), 'pico-e2e-'))
  const app = await electron.launch({
    args: ['.', ...(opts.args ?? [])],
    cwd: desktop,
    env: { ...process.env, PICO_TEST: '1', PICO_DIR: dir, PICO_HUB_PORT: '0', PICO_HUB_EXE: hubExe },
  })
  const panel = await page(app, 'panel')
  return { app, panel, dir }
}

/** The window showing `name`.html, once it's open. */
export async function page(app: ElectronApplication, name: 'panel' | 'settings'): Promise<Page> {
  for (;;) {
    const found = app.windows().find((w) => w.url().includes(`${name}.html`))
    if (found) {
      await found.waitForLoadState('domcontentloaded')
      return found
    }
    await app.waitForEvent('window')
  }
}

/** Tell the app's hub `text` directly, as another client would. */
export async function sayElsewhere(dir: string, text: string): Promise<Request> {
  const { port } = JSON.parse(readFileSync(join(dir, 'hub.json'), 'utf8')) as { port: number }
  const token = readFileSync(join(dir, 'token'), 'utf8').trim()
  const r = await fetch(`http://127.0.0.1:${port}/v1/say`, {
    method: 'POST',
    headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
    body: JSON.stringify({ text }),
  })
  return (await r.json()) as Request
}

/** The rows the panel shows, as (text, what its right side says). */
export async function rows(panel: Page): Promise<string[][]> {
  return panel
    .getByTestId('row')
    .evaluateAll((els) =>
      els.map((el) => [el.querySelector('.text')?.textContent ?? '', el.querySelector('.status')?.textContent ?? '']),
    )
}

export const dismissed = (app: ElectronApplication) =>
  app.evaluate(() => (globalThis as unknown as { picoTesting: { dismissed: number } }).picoTesting.dismissed)
