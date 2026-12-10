// What every one of Pico's windows is made with: its page, and what that page may do.

import type { BrowserWindow } from 'electron'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))

/** Tests run the real app with nothing of the Mac's touched: no hotkey, no Dock or menu bar icon,
 * a hub of their own, nothing taking the keyboard. Their windows are never shown, except to
 * measure how the island draws on screen (PICO_TEST=shown, `bun run profile`). */
export const TEST = process.env.PICO_TEST === '1' || process.env.PICO_TEST === 'shown'
export const ON_SCREEN = process.env.PICO_TEST === 'shown'

/** Show `w`: in front with the keyboard; in tests not at all, or, measured on screen, without
 * the keyboard. */
export function present(w: BrowserWindow, front: () => void): void {
  if (ON_SCREEN) w.showInactive()
  else if (!TEST) front()
}

export type Page = 'panel' | 'window' | 'island' | 'settings'

export function load(w: BrowserWindow, page: Page): void {
  if (process.env.ELECTRON_RENDERER_URL) void w.loadURL(`${process.env.ELECTRON_RENDERER_URL}/${page}.html`)
  else void w.loadFile(join(here, `../renderer/${page}.html`))
}

export const webPreferences = () => ({
  preload: join(here, '../preload/index.cjs'),
  sandbox: true,
  backgroundThrottling: false,
})
