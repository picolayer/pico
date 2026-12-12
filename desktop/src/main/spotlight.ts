// The spotlight panel: a floating window that doesn't take over the app, on every Space, near the
// top of the main display like Spotlight. Drawn by Pico alone: no frame, no macOS shadow.

import { BrowserWindow, screen } from 'electron'
import { PANEL } from '../shared/surfaces'
import { TEST, load, present, webPreferences } from './pages'
import { held } from './hold'
import type { Surface } from './surface'
import { tell } from './ipc'

export function spotlight(): Surface {
  const width = PANEL.width + PANEL.room * 2
  const height = PANEL.height + PANEL.room * 2
  /** Where it opens: centred on the screen the pointer is on, a little below its top, as
   * Spotlight does; worked out each time, as screens come, go and change. */
  const place = () => {
    const d = screen.getDisplayNearestPoint(screen.getCursorScreenPoint()).bounds
    return {
      x: Math.round(d.x + (d.width - width) / 2),
      y: Math.round(d.y + d.height * 0.18 - PANEL.room),
    }
  }
  const w = new BrowserWindow({
    width,
    height,
    ...place(),
    type: 'panel',
    frame: false,
    transparent: true,
    hasShadow: false,
    roundedCorners: false,
    resizable: false,
    movable: false,
    minimizable: false,
    maximizable: false,
    fullscreenable: false,
    skipTaskbar: true,
    alwaysOnTop: true,
    show: false,
    backgroundColor: '#00000000',
    webPreferences: webPreferences(),
  })
  // Over full-screen apps too. Without skipTransformProcessType Electron makes the whole app a
  // menu-bar-only one for this, and macOS then never gives Pico the menu bar.
  w.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true, skipTransformProcessType: true })
  // Click anywhere else and it goes, like Spotlight.
  w.on('blur', () => held() || hide())
  load(w, 'panel')

  // Shown as Spotlight shows itself: it takes the keyboard without switching apps, so the menu
  // bar stays with the app you're in.
  const show = () => {
    if (w.isDestroyed()) return
    const { x, y } = place()
    w.setBounds({ x, y, width, height })
    present(w, () => {
      w.show()
      w.focus()
    })
    if (!TEST || w.isVisible()) tell(w.webContents, 'pico:shown')
  }
  const hide = () => {
    if (!w.isDestroyed() && w.isVisible()) w.hide()
  }
  return {
    name: 'spotlight',
    show,
    toggle: () => (w.isVisible() ? hide() : show()),
    dismiss: hide,
    closed: () => {},
    owns: (page) => page === w.webContents,
    setBackground: () => {},
    destroy: () => w.destroy(),
  }
}
