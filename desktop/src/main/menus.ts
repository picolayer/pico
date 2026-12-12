// The app menu as Mac apps have it, and the menu bar icon's. Every item is named in Pico's language:
// Electron names its roles' items in English only.

import { Menu, type MenuItemConstructorOptions, Tray, app, nativeImage } from 'electron'
import { accelerator } from '../shared/hotkey'
import type { Messages } from '../shared/i18n'

export interface MenuActions {
  open: () => void
  openSettings: () => void
  /** Check for updates, or restart to one that's ready. */
  update: () => void
  /** What the update item says now. */
  updateLabel: () => string
  /** The hotkey as written in config.toml, if one is registered. */
  hotkey: () => string | null
}

export function menus(a: MenuActions) {
  let tray: Tray | null = null

  const trayMenu = (t: Messages) => {
    const shortcut = a.hotkey()
    return Menu.buildFromTemplate([
      // The shortcuts are shown, not registered: the hotkey is global already.
      {
        label: t.app.open,
        accelerator: shortcut ? accelerator(shortcut) : undefined,
        registerAccelerator: false,
        click: a.open,
      },
      { type: 'separator' },
      { label: a.updateLabel(), click: a.update },
      { label: t.app.settings, accelerator: 'Command+,', registerAccelerator: false, click: a.openSettings },
      { type: 'separator' },
      { label: t.app.quit, accelerator: 'Command+Q', registerAccelerator: false, click: () => app.quit() },
    ])
  }

  return {
    /** Build the menus again, in `t`'s words. */
    build(t: Messages): void {
      const m = t.app
      const template: MenuItemConstructorOptions[] = [
        {
          label: app.name,
          submenu: [
            { label: m.about, role: 'about' },
            { label: a.updateLabel(), click: a.update },
            { type: 'separator' },
            { label: m.settings, accelerator: 'Command+,', click: a.openSettings },
            { type: 'separator' },
            { label: m.services, role: 'services' },
            { type: 'separator' },
            { label: m.hide, role: 'hide' },
            { label: m.hideOthers, role: 'hideOthers' },
            { label: m.showAll, role: 'unhide' },
            { type: 'separator' },
            { label: m.quit, role: 'quit' },
          ],
        },
        // Close Window (⌘W), as in every Mac app.
        { label: m.file, submenu: [{ label: m.closeWindow, role: 'close' }] },
        // Copy, paste and undo in text fields come from the Edit menu's roles.
        {
          label: m.edit,
          submenu: [
            { label: m.undo, role: 'undo' },
            { label: m.redo, role: 'redo' },
            { type: 'separator' },
            { label: m.cut, role: 'cut' },
            { label: m.copy, role: 'copy' },
            { label: m.paste, role: 'paste' },
            { label: m.pasteAndMatchStyle, role: 'pasteAndMatchStyle' },
            { label: m.delete, role: 'delete' },
            { label: m.selectAll, role: 'selectAll' },
          ],
        },
        {
          label: m.window,
          role: 'windowMenu',
          submenu: [
            { label: m.minimize, role: 'minimize' },
            { label: m.zoom, role: 'zoom' },
            { type: 'separator' },
            { label: m.bringAllToFront, role: 'front' },
          ],
        },
      ]
      Menu.setApplicationMenu(Menu.buildFromTemplate(template))
      tray?.setContextMenu(trayMenu(t))
    },

    /** The menu bar icon, on or off. */
    setIcon(on: boolean, t: Messages): void {
      if (on && !tray) {
        tray = new Tray(ringIcon())
        tray.setToolTip(t.app.name)
        tray.setContextMenu(trayMenu(t))
      } else if (!on && tray) {
        tray.destroy()
        tray = null
      }
    },
  }
}

/** Pico's ring, for the menu bar: drawn as a template, so macOS tints it for the bar. */
function ringIcon() {
  const n = 36
  const [c, outer, inner] = [n / 2, 14.5, 9.5]
  const bgra = Buffer.alloc(n * n * 4)
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const d = Math.hypot(x + 0.5 - c, y + 0.5 - c)
      const coverage = Math.min(Math.max(outer - d, 0), 1) * Math.min(Math.max(d - inner, 0), 1)
      bgra[(y * n + x) * 4 + 3] = Math.round(coverage * 255)
    }
  }
  const icon = nativeImage.createFromBitmap(bgra, { width: n, height: n, scaleFactor: 2 })
  icon.setTemplateImage(true)
  return icon
}
