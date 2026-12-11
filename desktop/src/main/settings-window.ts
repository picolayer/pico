// The Settings window: one at most, opened at a category (and a section in it), shown once it has
// painted in the theme, as wide as its text size needs.

import { BrowserWindow, app } from 'electron'
import type { Category } from '../shared/api'
import { SETTINGS, settingsMinWidth } from '../shared/surfaces'
import { tell } from './ipc'
import { load, present, webPreferences } from './pages'

export function settingsWindow(o: {
  title: () => string
  /** The theme's ground, to show from the first frame. */
  background: () => string
  fontSize: () => number
  record: (event: string, data?: Record<string, unknown>) => void
}) {
  let w: BrowserWindow | null = null
  let show: (() => void) | null = null
  const open = () => w !== null && !w.isDestroyed()
  const front = (win: BrowserWindow) =>
    present(win, () => {
      app.focus({ steal: true })
      win.show()
    })

  return {
    /** Open at `category` (or where it was), `section` in sight, or bring it forward if it's open. */
    open(category?: Category, section?: string): void {
      if (w && open()) {
        front(w)
        if (category) tell(w.webContents, 'pico:category', category, section)
        return
      }
      const minWidth = settingsMinWidth(o.fontSize())
      const win = new BrowserWindow({
        width: minWidth,
        height: SETTINGS.height,
        minWidth,
        minHeight: SETTINGS.minHeight,
        title: o.title(),
        titleBarStyle: 'hiddenInset',
        trafficLightPosition: { x: 14, y: 14 },
        // The theme's colour from the start, so it never shows white while opening or closing.
        backgroundColor: o.background(),
        show: false,
        webPreferences: webPreferences(),
      })
      load(win, 'settings')
      let shown = false
      show = () => {
        if (shown || win.isDestroyed()) return
        shown = true
        if (category) tell(win.webContents, 'pico:category', category, section)
        front(win)
      }
      // Shown once it has painted in the theme (pico:painted), or after a second whatever happens.
      win.webContents.once('did-finish-load', () => setTimeout(() => show?.(), 1000))
      o.record('settings.open', { category, section })
      win.on('closed', () => {
        o.record('settings.closed')
        w = null
        show = null
      })
      w = win
    },

    /** `sender` painted: if it's Settings, it can show now. */
    painted(sender: Electron.WebContents): boolean {
      if (!w || !open() || sender !== w.webContents) return false
      show?.()
      return true
    },

    setBackground(color: string): void {
      if (w && open()) w.setBackgroundColor(color)
    },

    /** Larger text needs a wider Settings: never narrower than it lays out at. */
    fit(): void {
      if (!w || !open()) return
      const min = settingsMinWidth(o.fontSize())
      w.setMinimumSize(min, SETTINGS.minHeight)
      const [width, height] = w.getSize()
      if (width < min) w.setSize(min, height)
    },
  }
}
