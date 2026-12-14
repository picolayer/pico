// The island: Pico out of the notch, as the Dynamic Island is on the iPhone. At rest it's the
// notch itself, and a click on the notch opens it; open, it grows out of the notch into the prompt
// and the inbox, black like the notch, and shrinks back into it when put away. On a screen without
// a notch it drops from the middle of the top edge, and there's nothing at rest.
//
// Its window never hides, so it never shows a stale frame or waits for its page to wake: it stays
// over the top of the screen, see-through, letting the pointer through everywhere but over the
// island (its page says where that is; the pointer is looked at every 25 ms).

import { BaseWindow, BrowserWindow, app, screen } from 'electron'
import { execFile } from 'node:child_process'
import { join } from 'node:path'
import { ISLAND, type IslandShape, type Rect } from '../shared/surfaces'
import { ON_SCREEN, TEST, load, webPreferences } from './pages'
import { missionControl, pressed, stayPut } from './mac'
import { held } from './hold'
import type { Surface } from './surface'
import { hear, respond, tell } from './ipc'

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
 * Tests give the main screen a notch of their own (PICO_NOTCH, "185x32") or none, unless measuring
 * on screen. */
function screens(): Promise<ScreenInfo[]> {
  if (TEST && !ON_SCREEN) {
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
    width: ISLAND.width + ISLAND.reach * 2,
    height: ISLAND.maxHeight + ISLAND.room,
    transparent: true,
    backgroundColor: '#00000000',
    // A click on the notch counts though Pico isn't the app in front.
    acceptFirstMouse: true,
    webPreferences: webPreferences(),
  })
  onTop(w)
  // A click anywhere else and it goes back into the notch, as does ⌘Tab. A click on the notch makes
  // Pico the app in front, and a click in another app then takes that from Pico: macOS also says the
  // island lost the keyboard, but Electron drops that while Pico still looks in front (as if a menu
  // bar extra were clicked), so the click into the other app is what's heard. A click that leaves
  // Pico in front (the menu bar, the Dock) is seen below; one in another of Pico's windows is a blur.
  w.on('blur', () => held() || close())
  const resigned = () => held() || close()
  app.on('did-resign-active', resigned)
  load(w, 'island')

  /** The main screen's notch, once pico-screens has said. */
  let notch: Notch | null = null
  /** The main screen's menu bar, as tall as a notch there would be (24 points while it hides). */
  const menuBar = () => {
    const d = screen.getPrimaryDisplay()
    return d.workArea.y - d.bounds.y || 24
  }
  /** Where the window is, in screen points. */
  let bounds = w.getBounds()

  /** The window hangs from the top of the main screen, centred on the notch, and stays there. */
  const place = () => {
    if (w.isDestroyed()) return
    const b = screen.getPrimaryDisplay().bounds
    const width = ISLAND.width + ISLAND.reach * 2
    const centre = notch ? b.x + notch.x + notch.width / 2 : b.x + b.width / 2
    w.setBounds({
      x: Math.round(centre - width / 2),
      y: b.y,
      width,
      height: (notch?.height ?? menuBar()) + ISLAND.maxHeight + ISLAND.room,
    })
    bounds = w.getBounds()
    if ((!TEST || ON_SCREEN) && !w.isVisible()) {
      w.showInactive()
      // In a space of its own and stationary: switching desktops or Mission Control leaves it at
      // the notch.
      if (!TEST) stayPut(w.getMediaSourceId(), w.getNativeWindowHandle())
    }
  }

  /** Find the notch on the main screen; done once the island is placed for it. */
  const measure = async () => {
    const all = await screens()
    // The view may have changed while the screens were looked at.
    if (w.isDestroyed()) return
    const b = screen.getPrimaryDisplay().bounds
    notch = all.find((s) => s.x === b.x && s.y === b.y && s.width === b.width && s.height === b.height)?.notch ?? null
    place()
    tell(w.webContents, 'pico:island-shape', shape())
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
  const shape = (): IslandShape => ({
    notch: notch && { width: notch.width, height: notch.height },
    menuBar: menuBar(),
  })
  // Its page asks for the notch once it's loaded (it may have missed it), and it's then listening:
  // until it is, what it's told is lost, and an island opened at once would stay in the notch.
  let listening = (): void => {}
  const listens = new Promise<void>((done) => (listening = done))
  respond(
    'pico:island-shape',
    async () => {
      listening()
      await measured
      return shape()
    },
    w.webContents.ipc,
  )

  // The pointer goes through the window except over the island, which its page says where is.
  let hot: Rect | null = null
  let over = false
  w.setIgnoreMouseEvents(true)
  // Opened from the notch (not the hotkey): by a click, or by the pointer resting on it.
  hear('pico:open-island', () => void show(), w.webContents.ipc)
  hear(
    'pico:island-hot',
    (_, rect) => {
      // From the page: four numbers, or none.
      const ok =
        rect === null || (typeof rect === 'object' && [rect.x, rect.y, rect.width, rect.height].every(Number.isFinite))
      if (ok) hot = rect
    },
    w.webContents.ipc,
  )
  // Mission Control is up: the pointer at the notch is picking a desktop, not asking for Pico. It
  // doesn't count until it has left (Mission Control may close under it), and an open island
  // closes, as a menu would (looked at every 200 ms while it's open).
  const desktops = () => !TEST && missionControl(screen.getPrimaryDisplay().bounds.width)
  let picking = false
  let looks = 0
  /** A mouse button was down at the last look (while it's open). */
  let down = false
  const follow = TEST
    ? undefined
    : setInterval(() => {
        if (w.isDestroyed()) return
        if (open && ++looks % 8 === 0 && desktops()) close()
        const p = screen.getCursorScreenPoint()
        const x = p.x - bounds.x
        const y = p.y - bounds.y
        const inside = hot !== null && x >= hot.x && x < hot.x + hot.width && y >= hot.y && y < hot.y + hot.height
        // A button gone down away from the island puts it away. (macOS also counts clicks, but
        // only every half second or so: too late, and the click that opened it would then count
        // as one elsewhere once the pointer had moved away.)
        if (open) {
          const now = pressed()
          if (now && !down && !inside) close()
          down = now
        }
        if (inside === over) return
        over = inside
        if (inside && desktops()) picking = true
        if (!inside) picking = false
        const counts = inside && !picking
        w.setIgnoreMouseEvents(!counts)
        // Its page opens it as the pointer rests on the notch, and closes it as it leaves.
        tell(w.webContents, 'pico:island-pointer', counts)
      }, 25)

  let open = false
  let resting: NodeJS.Timeout | undefined

  // It takes the keyboard without switching apps, as the panel does: the menu bar stays with the
  // app you're in.
  const show = async () => {
    if (w.isDestroyed() || desktops()) return
    clearTimeout(resting)
    await Promise.all([measured, listens])
    if (w.isDestroyed()) return
    if (!open) {
      open = true
      // The press that opened it isn't one elsewhere, wherever the pointer goes before it's let go.
      down = !TEST && pressed()
      tell(w.webContents, 'pico:island-open', shape())
    }
    // Tests see it open and close on its page, its window never shown or, measured on screen,
    // never taking the keyboard.
    if (!TEST || ON_SCREEN) w.moveTop()
    if (!TEST) w.focus()
    tell(w.webContents, 'pico:shown')
  }
  // Its page shrinks it back into the notch, then says it's closed (or it's taken as closed soon).
  const close = () => {
    if (!open || w.isDestroyed()) return
    open = false
    tell(w.webContents, 'pico:island-close')
    resting = setTimeout(rest, 600)
  }
  // Back in the notch: typing goes back to the app you were in. Electron can only unfocus a window
  // by putting it away and back, and macOS then shows an old frame of it for a moment, with a
  // shadow (the island jiggled at the end of closing). So the island's window is left alone: an
  // invisible window of Pico's takes the keyboard and goes, and macOS gives it back to your app.
  // Measured on screen, it does so every time, as it would after typing.
  const keyboard = new BaseWindow({ ...drawn, width: 1, height: 1, x: 0, y: 0, transparent: true })
  const rest = () => {
    clearTimeout(resting)
    if (open || w.isDestroyed() || (TEST && !ON_SCREEN)) return
    if (!w.isFocused() && !ON_SCREEN) return
    keyboard.showInactive()
    keyboard.focus()
    keyboard.hide()
  }

  return {
    name: 'island',
    show: () => void show(),
    toggle: () => (open ? close() : void show()),
    dismiss: close,
    closed: rest,
    owns: (page) => page === w.webContents,
    setBackground: () => {},
    destroy: () => {
      screen.off('display-added', remeasure)
      screen.off('display-removed', remeasure)
      screen.off('display-metrics-changed', remeasure)
      clearTimeout(settling)
      clearTimeout(resting)
      clearInterval(follow)
      app.off('did-resign-active', resigned)
      keyboard.destroy()
      w.destroy()
    },
  }
}
