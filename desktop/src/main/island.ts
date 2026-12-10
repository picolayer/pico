// The island: Pico out of the notch, as the Dynamic Island is on the iPhone. At rest it's the
// notch itself, and a click on the notch opens it; open, it grows out of the notch into the prompt
// and the inbox, black like the notch, and shrinks back into it when put away. On a screen without
// a notch it drops from the middle of the top edge, and there's nothing at rest.

import { BrowserWindow, app, screen } from 'electron'
import { execFile } from 'node:child_process'
import { join } from 'node:path'
import { ISLAND, type IslandShape } from '../shared/surfaces'
import { TEST, load, webPreferences } from './pages'
import type { Surface } from './surface'

interface Notch {
  /** From its screen's left edge, in points. */
  x: number
  width: number
  height: number
}

/** A screen as pico-screens tells it (native/screens.swift). */
interface ScreenInfo {
  x: number
  y: number
  width: number
  height: number
  notch: Notch | null
}

const helper = app.isPackaged
  ? join(process.resourcesPath, 'pico-screens')
  : join(app.getAppPath(), '../target/native/pico-screens')

/** Every screen and its notch; none if that can't be told (the island then drops from the top edge).
 * Tests give the main screen a notch of their own (PICO_NOTCH, "185x32"), or none. */
function screens(): Promise<ScreenInfo[]> {
  if (TEST) {
    const [width, height] = (process.env.PICO_NOTCH ?? '').split('x').map(Number)
    const b = screen.getPrimaryDisplay().bounds
    const notch = width > 0 && height > 0 ? { x: (b.width - width) / 2, width, height } : null
    return Promise.resolve([{ ...b, notch }])
  }
  return new Promise((done) => {
    execFile(helper, { timeout: 2000 }, (err, stdout) => {
      if (err) {
        console.warn(`can't tell where the notch is: ${err.message}`)
        done([])
        return
      }
      try {
        done(JSON.parse(stdout) as ScreenInfo[])
      } catch {
        done([])
      }
    })
  })
}

/** Above the menu bar (which is where the notch is), and on every Space, full-screen apps too.
 * Without skipTransformProcessType Electron makes the whole app a menu-bar-only one for this. */
function onTop(w: BrowserWindow): void {
  w.setAlwaysOnTop(true, 'status')
  w.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true, skipTransformProcessType: true })
}

/** A window of Pico's own drawing, over the top of the screen: no frame, no shadow, placed where
 * it's put (over the menu bar), never moved or resized by hand. */
const drawn = {
  type: 'panel',
  frame: false,
  hasShadow: false,
  roundedCorners: false,
  resizable: false,
  movable: false,
  minimizable: false,
  maximizable: false,
  fullscreenable: false,
  skipTaskbar: true,
  alwaysOnTop: true,
  enableLargerThanScreen: true,
  show: false,
} as const

export function island(): Surface {
  const w = new BrowserWindow({
    ...drawn,
    width: ISLAND.width + ISLAND.room * 2,
    height: ISLAND.maxHeight + ISLAND.room,
    transparent: true,
    backgroundColor: '#00000000',
    webPreferences: webPreferences(),
  })
  onTop(w)
  // Click anywhere else and it goes back into the notch.
  w.on('blur', () => close())
  load(w, 'island')

  /** The main screen's notch, once pico-screens has said. */
  let notch: Notch | null = null
  /** The notch at rest: a click on it opens the island. Black, inside the notch, so it's never seen. */
  let rest: BrowserWindow | null = null

  /** The island's window hangs from the top of the main screen, centred on the notch; the notch at
   * rest covers the notch, short of its rounded corners. */
  const place = () => {
    if (w.isDestroyed()) return
    const b = screen.getPrimaryDisplay().bounds
    const width = ISLAND.width + ISLAND.room * 2
    const centre = notch ? b.x + notch.x + notch.width / 2 : b.x + b.width / 2
    w.setBounds({
      x: Math.round(centre - width / 2),
      y: b.y,
      width,
      height: (notch?.height ?? 0) + ISLAND.maxHeight + ISLAND.room,
    })
    if (!notch || TEST) {
      rest?.destroy()
      rest = null
      return
    }
    rest ??= notchAtRest()
    const left = Math.ceil(b.x + notch.x + 1)
    const right = Math.floor(b.x + notch.x + notch.width - 1)
    rest.setBounds({ x: left, y: b.y, width: right - left, height: Math.max(notch.height - 12, 8) })
    rest.showInactive()
  }

  /** Find the notch on the main screen; done once the island is placed for it. */
  const measure = async () => {
    const all = await screens()
    const b = screen.getPrimaryDisplay().bounds
    notch = all.find((s) => s.x === b.x && s.y === b.y && s.width === b.width && s.height === b.height)?.notch ?? null
    place()
  }
  /** The last measuring: the island opens once it's done, so it never opens as if there were no notch. */
  let measured = measure()
  // Another screen, or the screen's resolution changed: the notch may be elsewhere, or gone. Measured
  // again once the changes settle.
  let settling: NodeJS.Timeout | undefined
  const remeasure = () => {
    clearTimeout(settling)
    settling = setTimeout(() => {
      measured = measure()
    }, 100)
  }
  screen.on('display-added', remeasure)
  screen.on('display-removed', remeasure)
  screen.on('display-metrics-changed', remeasure)

  let open = false
  let hiding: NodeJS.Timeout | undefined
  const shape = (): IslandShape => ({ notch: notch && { width: notch.width, height: notch.height } })

  // It takes the keyboard without switching apps, as the panel does: the menu bar stays with the
  // app you're in.
  const show = async () => {
    if (w.isDestroyed()) return
    clearTimeout(hiding)
    await measured
    if (w.isDestroyed()) return
    if (!open) {
      open = true
      place()
      w.webContents.send('pico:island-open', shape())
    }
    // Tests see it open and close on its page, its window never shown.
    if (!TEST) {
      w.show()
      w.moveTop()
      w.focus()
    }
    w.webContents.send('pico:shown')
  }
  // Its page shrinks it back into the notch, then says it's closed; hidden then, or soon anyway.
  const close = () => {
    if (!open || w.isDestroyed()) return
    open = false
    w.webContents.send('pico:island-close')
    hiding = setTimeout(hide, 600)
  }
  const hide = () => {
    clearTimeout(hiding)
    if (!open && !w.isDestroyed()) w.hide()
  }

  return {
    name: 'island',
    show: () => void show(),
    toggle: () => (open ? close() : void show()),
    dismiss: close,
    closed: hide,
    owns: (page) => page === w.webContents || page === rest?.webContents,
    wantsMenuBar: () => false,
    setBackground: () => {},
    destroy: () => {
      screen.off('display-added', remeasure)
      screen.off('display-removed', remeasure)
      screen.off('display-metrics-changed', remeasure)
      clearTimeout(settling)
      clearTimeout(hiding)
      rest?.destroy()
      w.destroy()
    },
  }
}

/** The notch at rest: it never takes the keyboard, and the first click counts. */
function notchAtRest(): BrowserWindow {
  const w = new BrowserWindow({
    ...drawn,
    width: 100,
    height: 20,
    focusable: false,
    acceptFirstMouse: true,
    backgroundColor: '#000000',
    webPreferences: webPreferences(),
  })
  onTop(w)
  load(w, 'notch')
  return w
}
