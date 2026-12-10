// What every one of Pico's windows is made with: its page, and what that page may do.

import type { BrowserWindow } from 'electron'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))

/** Tests run the real app with its windows never shown, and nothing of the Mac's touched: no
 * hotkey, no Dock or menu bar icon, a hub of their own. */
export const TEST = process.env.PICO_TEST === '1'

export type Page = 'panel' | 'window' | 'island' | 'notch' | 'settings'

export function load(w: BrowserWindow, page: Page): void {
  if (process.env.ELECTRON_RENDERER_URL) void w.loadURL(`${process.env.ELECTRON_RENDERER_URL}/${page}.html`)
  else void w.loadFile(join(here, `../renderer/${page}.html`))
}

export const webPreferences = () => ({
  preload: join(here, '../preload/index.cjs'),
  sandbox: true,
  backgroundThrottling: false,
})
