// The window: Pico as a Mac app window, a sidebar on the left like Linear's and the inbox beside
// it. With the Dock icon on, Pico has its menu bar while the window is in front; off, it has none
// (macOS gives an app out of the Dock none). Closing it only hides it, so it comes back at once,
// as it was; quitting closes it.

import { BrowserWindow, app } from 'electron'
import { ON_SCREEN, TEST, load, present, webPreferences } from './pages'
import type { Context, Surface } from './surface'
import { tell } from './ipc'

export function window(ctx: Context): Surface {
  const w = new BrowserWindow({
    width: 920,
    height: 620,
    minWidth: 560,
    minHeight: 380,
    title: 'Pico',
    titleBarStyle: 'hiddenInset',
    trafficLightPosition: { x: 14, y: 14 },
    // The theme's colour from the start, so it never shows white while opening or closing.
    backgroundColor: ctx.background(),
    show: false,
    webPreferences: webPreferences(),
  })
  load(w, 'window')

  let quitting = false
  const onQuit = () => {
    quitting = true
  }
  app.on('before-quit', onQuit)
  w.on('close', (e) => {
    if (quitting) return
    e.preventDefault()
    w.hide()
  })

  const show = () => {
    if ((TEST && !ON_SCREEN) || w.isDestroyed()) return
    present(w, () => {
      app.focus({ steal: true })
      w.show()
      w.focus()
    })
    tell(w.webContents, 'pico:shown')
  }
  // Away: the window only (Settings stays where it is), and back to the app you were in if
  // nothing else of Pico's is open.
  const hide = () => {
    if (w.isDestroyed() || !w.isVisible()) return
    w.hide()
    if (!BrowserWindow.getAllWindows().some((other) => other !== w && other.isVisible())) app.hide()
  }
  return {
    name: 'window',
    show,
    toggle: () => (w.isVisible() && w.isFocused() ? hide() : show()),
    // Esc in the prompt clears it; the window stays until you close it.
    dismiss: () => {},
    closed: () => {},
    owns: (page) => page === w.webContents,
    setBackground: (color) => w.setBackgroundColor(color),
    destroy: () => {
      app.off('before-quit', onQuit)
      w.destroy()
    },
  }
}
