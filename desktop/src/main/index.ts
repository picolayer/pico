// Pico on macOS, in Electron: in the Dock and the menu bar, a hotkey for the panel, and Settings,
// each set in config.toml (changes apply at once). The hub runs as its own process; this process
// holds its token and relays to the windows, which only draw and send.

import {
  BrowserWindow,
  Menu,
  type MenuItemConstructorOptions,
  Tray,
  app,
  globalShortcut,
  ipcMain,
  nativeImage,
  nativeTheme,
  screen,
  session,
  type WebContents,
} from 'electron'
import {
  appendFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  renameSync,
  statSync,
  writeFileSync,
} from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import type { Category, FromHub, Settings } from '../shared/api'
import { type Config, parse, template } from '../shared/config'
import { type Setting, set } from '../shared/edit'
import { accelerator } from '../shared/hotkey'
import { EMPTY_VIEW, type View, apply } from '../shared/protocol'
import { withFiles } from '../shared/themes'
import type { UpdateStatus } from '../shared/updates'
import { type HubClient, follow, startHub } from './hub'

const here = dirname(fileURLToPath(import.meta.url))
/** Tests run the real app with its windows never shown, and nothing of the Mac's touched: no
 * hotkey, no Dock or menu bar icon, a hub of their own. */
const TEST = process.env.PICO_TEST === '1'
/** For measuring: where to log how long rows from the hub took to be drawn (PICO_TRACE_FILE). */
const TRACE_FILE = process.env.PICO_TRACE_FILE
// Hidden from the Dock from the very start, so a test run doesn't flash an icon.
if (TEST) app.dock?.hide()

/** What tests can read from the main process (app.evaluate): how often the panel was put away. */
const testing = { dismissed: 0 }
if (TEST) Object.assign(globalThis, { picoTesting: testing })
const dir = process.env.PICO_DIR ?? join(app.getPath('appData'), 'pico-next')
const configPath = join(dir, 'config.toml')
const themesDir = join(dir, 'themes')
const hubExe =
  process.env.PICO_HUB_EXE ??
  (app.isPackaged ? join(process.resourcesPath, 'pico-hub') : join(app.getAppPath(), '../target/release/pico-hub'))

/** The panel's size, and the room around it in its window for the shadow it draws. */
const PANEL = { width: 680, height: 440, room: 28 }

let settings: Settings
let hub: HubClient | null = null
/** The hub's view, as the windows should show it, and why it can't be reached, if it can't. */
let view: View = EMPTY_VIEW
let away: string | null = null
const followers = new Set<WebContents>()
let panel: BrowserWindow | null = null
let settingsWindow: BrowserWindow | null = null
let tray: Tray | null = null
let hotkey: string | null = null
let updates: UpdateStatus = { kind: 'notChecked' }
let ready = false
let launchedInFront = false

// ── Settings ──────────────────────────────────────────────────────────────────────────────

/** The settings in config.toml (written from the template the first time), or why they can't
 * be read. */
function readConfig(): Config | string {
  try {
    if (!existsSync(configPath)) {
      mkdirSync(dir, { recursive: true })
      const first = existsSync('/Applications/Pico.app') ? 'alt+shift+space' : 'alt+space'
      writeFileSync(configPath, template(first))
    }
    return parse(readFileSync(configPath, 'utf8'))
  } catch (e) {
    return e instanceof Error ? e.message : String(e)
  }
}

function readThemes() {
  let files: { name: string; text: string }[] = []
  try {
    files = readdirSync(themesDir)
      .filter((f) => f.endsWith('.toml'))
      .map((f) => ({ name: f.slice(0, -5), text: readFileSync(join(themesDir, f), 'utf8') }))
  } catch {
    // No themes folder: the built-in themes only.
  }
  return withFiles(files)
}

/** Make the app match the settings (or say why they can't be read, keeping what's set). */
function applySettings(): void {
  const read = readConfig()
  const problems: string[] = []
  const config = typeof read === 'string' ? (problems.push(`config.toml: ${read}`), settings?.config) : read
  const { themes, problems: themeProblems } = readThemes()
  problems.push(...themeProblems)
  if (config && typeof read !== 'string') {
    if (!TEST) {
      applyDock(config)
      const hk = setHotkey(config.app.hotkey)
      if (hk) problems.push(`config.toml: ${hk}`)
      setMenuBarIcon(config.app.menu_bar_icon)
    }
  }
  settings = {
    config: config ?? parse(''),
    themes,
    notice: problems.length ? problems.join(' · ') : null,
    version: app.getVersion(),
  }
  updateWindowBackground()
  if (settings.notice) console.warn(settings.notice)
  menus()
  for (const w of BrowserWindow.getAllWindows()) w.webContents.send('pico:settings', settings)
}

/** In the Dock (a normal app, with its menu bar when in front) or not (in the menu bar only).
 * macOS gives a menu-bar-only app no menu bar of its own, so while Settings is open Pico is a
 * normal app whatever the setting: clicking Settings makes Pico the app in front. */
function applyDock(config: Config): void {
  if (TEST || !app.dock) return
  const settingsOpen = settingsWindow !== null && !settingsWindow.isDestroyed()
  const wanted = config.app.dock_icon || settingsOpen
  // Only when it changes: showing the Dock icon while it shows makes Electron activate the Dock
  // and come back, so Pico's windows lose focus for a frame (a blink on every settings change).
  if (wanted === app.dock.isVisible()) return
  if (wanted) void app.dock.show()
  else app.dock.hide()
}

/** Make `written` the hotkey; if it can't be read or registered, the one before stays, and
 * the result says why. */
function setHotkey(written: string): string | null {
  if (written === hotkey) return null
  let accel: string
  try {
    accel = accelerator(written)
  } catch (e) {
    return e instanceof Error ? e.message : String(e)
  }
  const previous = hotkey ? accelerator(hotkey) : null
  if (previous) globalShortcut.unregister(previous)
  if (!globalShortcut.register(accel, togglePanel)) {
    if (previous) globalShortcut.register(previous, togglePanel)
    return `hotkey "${written}" can't be used`
  }
  hotkey = written
  console.info(`${written} opens the panel`)
  return null
}

/** Watch config.toml and the themes, and apply them again whenever either changes. */
/** When config.toml and the newest theme file last changed. */
function stamp(): string {
  const mtime = (p: string) => {
    try {
      return statSync(p).mtimeMs
    } catch {
      return 0
    }
  }
  let newest = mtime(themesDir)
  try {
    for (const f of readdirSync(themesDir)) newest = Math.max(newest, mtime(join(themesDir, f)))
  } catch {
    // No themes folder.
  }
  return `${mtime(configPath)}:${newest}`
}

/** The files as last applied: the watcher applies them again only when they've changed since. */
let applied = ''

function watch(): void {
  applied = stamp()
  setInterval(() => {
    const now = stamp()
    if (now !== applied) {
      applied = now
      applySettings()
    }
  }, 1000).unref()
}

/** Write `setting` into config.toml, keeping everything else as written; null, or why not. */
function writeSetting(setting: Setting): string | null {
  try {
    const text = existsSync(configPath) ? readFileSync(configPath, 'utf8') : ''
    const next = set(text, setting)
    // Already so: nothing to write or apply.
    if (next === text) return null
    const tmp = `${configPath}.tmp`
    writeFileSync(tmp, next)
    renameSync(tmp, configPath)
    // Apply it now, not when the watcher next looks; and once, not again when it does.
    applied = stamp()
    applySettings()
    return null
  } catch (e) {
    return e instanceof Error ? e.message : String(e)
  }
}

// ── The panel ─────────────────────────────────────────────────────────────────────────────

function load(w: BrowserWindow, page: 'panel' | 'settings'): void {
  if (process.env.ELECTRON_RENDERER_URL) void w.loadURL(`${process.env.ELECTRON_RENDERER_URL}/${page}.html`)
  else void w.loadFile(join(here, `../renderer/${page}.html`))
}

const webPreferences = () => ({
  preload: join(here, '../preload/index.cjs'),
  sandbox: true,
  backgroundThrottling: false,
})

/** The panel: a floating window that doesn't take over the app, on every Space, near the top of
 * the main display like Spotlight. Drawn by Pico alone: no frame, no macOS shadow. */
function openPanel(): BrowserWindow {
  const d = screen.getPrimaryDisplay().bounds
  const width = PANEL.width + PANEL.room * 2
  const height = PANEL.height + PANEL.room * 2
  const w = new BrowserWindow({
    width,
    height,
    x: Math.round(d.x + (d.width - width) / 2),
    y: Math.round(d.y + d.height * 0.18 - PANEL.room),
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
  w.on('blur', () => hidePanel())
  load(w, 'panel')
  // Launched in front (opened, not started in the background), it opens with the panel.
  w.once('ready-to-show', () => {
    ready = true
    if (launchedInFront) showPanel()
  })
  return w
}

/** Show the panel as Spotlight shows itself: it takes the keyboard without switching apps, so
 * the menu bar stays with the app you're in. Settings (and the window, later) get the menu bar. */
function showPanel(): void {
  if (!panel || TEST) return
  panel.show()
  panel.focus()
  panel.webContents.send('pico:shown')
}

function hidePanel(): void {
  testing.dismissed++
  if (panel?.isVisible()) panel.hide()
}

function togglePanel(): void {
  if (panel?.isVisible()) hidePanel()
  else showPanel()
}

// ── Settings window ───────────────────────────────────────────────────────────────────────

/** Open Settings at `category` (or where it was), or bring it forward if it's open. */
function openSettings(category?: Category): void {
  if (settingsWindow && !settingsWindow.isDestroyed()) {
    if (!TEST) {
      app.focus({ steal: true })
      settingsWindow.show()
    }
    if (category) settingsWindow.webContents.send('pico:category', category)
    return
  }
  const w = new BrowserWindow({
    width: 760,
    height: 560,
    minWidth: 620,
    minHeight: 420,
    title: 'Pico Settings',
    titleBarStyle: 'hiddenInset',
    trafficLightPosition: { x: 14, y: 14 },
    // The theme's colour from the start, so it never shows white while opening or closing.
    backgroundColor: (windowBackgroundNow = windowBackground()),
    show: false,
    webPreferences: webPreferences(),
  })
  load(w, 'settings')
  let shown = false
  const show = () => {
    if (shown || w.isDestroyed()) return
    shown = true
    if (category) w.webContents.send('pico:category', category)
    if (!TEST) {
      app.focus({ steal: true })
      w.show()
    }
  }
  // Shown once it has painted in the theme (pico:painted), or after a second whatever happens.
  w.webContents.once('did-finish-load', () => setTimeout(show, 1000))
  showSettings = show
  w.on('closed', () => {
    settingsWindow = null
    showSettings = null
    applyDock(settings.config)
  })
  settingsWindow = w
  applyDock(settings.config)
}

/** The theme's panel colour, as the windows draw their background now. */
function windowBackground(): string {
  const a = settings.config.appearance
  const theme = settings.themes.find((t) => t.name === a.theme) ?? settings.themes[0]
  const dark = a.mode === 'system' ? nativeTheme.shouldUseDarkColors : a.mode === 'dark'
  return (dark ? theme.dark : theme.light).panel
}

let showSettings: (() => void) | null = null

/** Give Settings the theme's background, only when it changed: setting it makes the window paint. */
let windowBackgroundNow = ''
function updateWindowBackground(): void {
  if (!settingsWindow || settingsWindow.isDestroyed()) return
  const color = windowBackground()
  if (color === windowBackgroundNow) return
  windowBackgroundNow = color
  settingsWindow.setBackgroundColor(color)
}

// ── Menus ─────────────────────────────────────────────────────────────────────────────────

const updateLabel = () => (updates.kind === 'ready' ? 'Restart to Update' : 'Check for Updates…')

function update(): void {
  if (updates.kind === 'ready') restartToUpdate()
  else checkForUpdates(true)
}

/** The app menu as Mac apps have it, and the menu bar icon's; the update item says what it does. */
function menus(): void {
  const template: MenuItemConstructorOptions[] = [
    {
      label: app.name,
      submenu: [
        { label: 'About Pico', role: 'about' },
        { label: updateLabel(), click: update },
        { type: 'separator' },
        { label: 'Settings…', accelerator: 'Command+,', click: () => openSettings() },
        { type: 'separator' },
        { role: 'services' },
        { type: 'separator' },
        { label: 'Hide Pico', role: 'hide' },
        { role: 'hideOthers' },
        { label: 'Show All', role: 'unhide' },
        { type: 'separator' },
        { label: 'Quit Pico', role: 'quit' },
      ],
    },
    // Copy, paste and undo in text fields come from the Edit menu's roles.
    { role: 'editMenu' },
    { role: 'windowMenu' },
  ]
  Menu.setApplicationMenu(Menu.buildFromTemplate(template))
  if (tray) tray.setContextMenu(trayMenu())
}

function trayMenu(): Menu {
  let open: string | undefined
  try {
    open = hotkey ? accelerator(hotkey) : undefined
  } catch {
    open = undefined
  }
  return Menu.buildFromTemplate([
    // The shortcuts are shown, not registered: the hotkey is global already.
    { label: 'Open Pico', accelerator: open, registerAccelerator: false, click: showPanel },
    { type: 'separator' },
    { label: updateLabel(), click: update },
    { label: 'Settings…', accelerator: 'Command+,', registerAccelerator: false, click: () => openSettings() },
    { type: 'separator' },
    { label: 'Quit Pico', accelerator: 'Command+Q', registerAccelerator: false, click: () => app.quit() },
  ])
}

function setMenuBarIcon(on: boolean): void {
  if (on && !tray) {
    tray = new Tray(ringIcon())
    tray.setToolTip('Pico')
    tray.setContextMenu(trayMenu())
  } else if (!on && tray) {
    tray.destroy()
    tray = null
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

// ── Updates ───────────────────────────────────────────────────────────────────────────────

function setUpdates(s: UpdateStatus): void {
  updates = s
  menus()
  for (const w of BrowserWindow.getAllWindows()) w.webContents.send('pico:updates', s)
}

/** Look for a new version; `show` opens Settings, where it says how that goes. Releases aren't
 * published yet: electron-updater takes over with the first one. */
function checkForUpdates(show: boolean): void {
  if (show) openSettings('general')
  setUpdates({ kind: 'notPublished' })
}

function restartToUpdate(): void {
  // Nothing is ever downloaded until releases are published.
}

// ── The hub ───────────────────────────────────────────────────────────────────────────────

function relay(m: FromHub): void {
  for (const wc of followers) if (!wc.isDestroyed()) wc.send('pico:hub', m)
}

async function connect(): Promise<void> {
  const port = Number(process.env.PICO_HUB_PORT ?? 7610)
  try {
    hub = await startHub(dir, app.getVersion(), hubExe, port, !TEST)
  } catch (e) {
    console.error(`the hub didn't start: ${String(e)}`)
  }
  follow(
    () => hub,
    (e) => {
      if (e.kind === 'loaded') {
        view = e.view
        away = null
      } else if (e.kind === 'patch') {
        view = apply(view, e.patch)
        away = null
      } else away = e.why
      relay(e)
    },
  )
}

function ipc(): void {
  ipcMain.handle('pico:settings', () => settings)
  ipcMain.handle('pico:say', async (_, text: string) => {
    try {
      if (!hub) throw new Error("can't reach the hub")
      return { key: (await hub.say(text)).key }
    } catch (e) {
      return { error: e instanceof Error ? e.message : String(e) }
    }
  })
  ipcMain.on('pico:follow', (e) => {
    followers.add(e.sender)
    e.sender.once('destroyed', () => followers.delete(e.sender))
    e.sender.send('pico:hub', { kind: 'loaded', view } satisfies FromHub)
    if (away) e.sender.send('pico:hub', { kind: 'away', why: away } satisfies FromHub)
  })
  ipcMain.on('pico:unfollow', (e) => followers.delete(e.sender))
  ipcMain.on('pico:dismiss', () => hidePanel())
  ipcMain.on('pico:painted', (e) => {
    if (settingsWindow && e.sender === settingsWindow.webContents) showSettings?.()
  })
  ipcMain.handle('pico:set', (_, setting: Setting) => writeSetting(setting))
  ipcMain.handle('pico:updates', () => updates)
  ipcMain.on('pico:check-updates', () => checkForUpdates(false))
  ipcMain.on('pico:restart-update', () => restartToUpdate())
  ipcMain.on('pico:trace', (_, ms: number) => {
    if (TRACE_FILE) appendFileSync(TRACE_FILE, `${ms}\n`)
  })
}

// ── Start ─────────────────────────────────────────────────────────────────────────────────

app.setAboutPanelOptions({ applicationName: 'Pico', applicationVersion: app.getVersion() })
// The system turning light or dark changes the theme's colours when the mode follows it.
nativeTheme.on('updated', () => updateWindowBackground())

app.whenReady().then(async () => {
  // The windows may list the fonts installed (for the font picker), and nothing else a web page
  // could ask for.
  session.defaultSession.setPermissionCheckHandler((_, permission) => permission === 'local-fonts')
  session.defaultSession.setPermissionRequestHandler((_, permission, done) => done(permission === 'local-fonts'))
  ipc()
  applySettings()
  watch()
  await connect()
  panel = openPanel()
  // `--settings [appearance]` starts with Settings open.
  const at = process.argv.indexOf('--settings')
  if (at !== -1) openSettings(process.argv[at + 1] === 'appearance' ? 'appearance' : 'general')
  // Check soon after starting, then every few hours, while [updates] automatic is on.
  setTimeout(() => {
    const check = () => settings.config.updates.automatic && checkForUpdates(false)
    check()
    setInterval(check, 6 * 3600 * 1000).unref()
  }, 30_000).unref()
})

// A click on the Dock icon opens the panel.
app.on('activate', () => showPanel())
app.once('did-become-active', () => {
  // Opening Settings at launch activates the app too: that's not opening it in front.
  if (process.uptime() > 5 || process.argv.includes('--settings')) return
  launchedInFront = true
  if (ready) showPanel()
})
// Closing Settings doesn't quit: Pico lives in the menu bar and the hotkey.
app.on('window-all-closed', () => {})
app.on('will-quit', () => {
  globalShortcut.unregisterAll()
  // A test's hub is its own; the real one keeps running for the next launch.
  if (TEST && hub) void hub.stop().catch(() => {})
})
