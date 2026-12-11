// Pico on macOS, in Electron: in the Dock and the menu bar, a hotkey that opens it as the
// spotlight panel, a window or the island (Settings → View), and Settings, each set in
// config.toml (changes apply at once). The hub runs as its own process; this process holds its
// token and relays to the windows, which only draw and send.

import {
  BrowserWindow,
  Menu,
  type MenuItemConstructorOptions,
  Tray,
  app,
  globalShortcut,
  nativeImage,
  nativeTheme,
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
import { join } from 'node:path'
import { CATEGORIES, type Category, type FromHub, type Settings } from '../shared/api'
import { type Config, type SurfaceName, defaults, parse, template } from '../shared/config'
import { type Setting, set } from '../shared/edit'
import { accelerator } from '../shared/hotkey'
import { LANGUAGES, type Messages, type Said, TEST_LANGUAGES, messages, resolve, sayError } from '../shared/i18n'
import { colorsOf } from '../shared/look'
import { EMPTY_VIEW, type Problem, type View, apply } from '../shared/protocol'
import { SETTINGS, settingsMinWidth } from '../shared/surfaces'
import { withFiles } from '../shared/themes'
import type { UpdateStatus } from '../shared/updates'
import { developerMode } from './developer'
import { HubClient, follow, problemOf, startHub } from './hub'
import { island } from './island'
import { TEST, load, present, webPreferences } from './pages'
import { spotlight } from './spotlight'
import type { Surface } from './surface'
import { window } from './window'
import { hear, respond, tell } from './ipc'

/** For measuring: where to log how long rows from the hub took to be drawn (PICO_TRACE_FILE). */
const TRACE_FILE = process.env.PICO_TRACE_FILE
// Hidden from the Dock from the very start, so a test run doesn't flash an icon.
if (TEST) app.dock?.hide()
// An error in a test's main process fails the test (the app quits), never Electron's error dialog
// on your screen.
if (TEST) {
  process.on('uncaughtException', (e) => {
    console.error(e)
    app.exit(1)
  })
}

/** What tests can reach in the main process (app.evaluate): how often Esc put Pico away, and the
 * hotkey. */
const testing = { dismissed: 0, hotkey: () => surface?.toggle() }
if (TEST) Object.assign(globalThis, { picoTesting: testing })
const dir = process.env.PICO_DIR ?? join(app.getPath('appData'), 'pico-next')
// Over another data folder (tests, a try-out), the windows keep what they remember (the sidebar
// hidden, say) in it too, not in the Pico you use.
if (process.env.PICO_DIR) app.setPath('userData', join(dir, 'electron'))
const configPath = join(dir, 'config.toml')
const themesDir = join(dir, 'themes')
const hubExe =
  process.env.PICO_HUB_EXE ??
  (app.isPackaged ? join(process.resourcesPath, 'pico-hub') : join(app.getAppPath(), '../target/release/pico-hub'))

let settings: Settings
let hub: HubClient | null = null
/** The hub's view, as the windows should show it, and why it can't be reached, if it can't. */
let view: View = EMPTY_VIEW
let away: Problem | null = null
const followers = new Set<WebContents>()
/** How Pico opens now (Settings → View); null until the hub is reached. */
let surface: Surface | null = null
let settingsWindow: BrowserWindow | null = null
let tray: Tray | null = null
let hotkey: string | null = null
let updates: UpdateStatus = { kind: 'notChecked' }
let ready = false
let launchedInFront = false
/** Developer mode: its telemetry and feedback (on as Settings says). */
const developer = developerMode({ dir, view: () => view, words: () => t })

// ── Settings ──────────────────────────────────────────────────────────────────────────────

/** The settings in config.toml (written from the template the first time), or why they can't
 * be read. */
function readConfig(): Config | Said {
  try {
    if (!existsSync(configPath)) {
      mkdirSync(dir, { recursive: true })
      const first = existsSync('/Applications/Pico.app') ? 'alt+shift+space' : 'alt+space'
      writeFileSync(configPath, template(first))
    }
    return parse(readFileSync(configPath, 'utf8'))
  } catch (e) {
    return sayError(e)
  }
}

/** The words Pico speaks now: its menus' and its notices' (the windows have their own). */
let t: Messages = messages('en')

/** The language `config` asks for, and whether Pico speaks it (the made-up test languages only
 * in tests). */
function languageOf(config: Config) {
  const asked = config.app.language
  const known =
    asked === 'system' ||
    (LANGUAGES as readonly string[]).includes(asked) ||
    (TEST && (TEST_LANGUAGES as readonly string[]).includes(asked))
  return { language: resolve(known ? asked : 'system', app.getPreferredSystemLanguages()), known }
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
  const problems: Said[] = []
  const inFile =
    (said: Said): Said =>
    (t) =>
      t.problems.inFile('config.toml', said(t))
  if (typeof read === 'function') problems.push(inFile(read))
  const { themes, problems: themeProblems } = readThemes()
  problems.push(...themeProblems)
  if (typeof read !== 'function' && !TEST) {
    applyDock(read)
    const hk = setHotkey(read.app.hotkey)
    if (hk) problems.push(inFile(hk))
    setMenuBarIcon(read.app.menu_bar_icon)
  }
  // Settings that can't be read keep what's set (the defaults, at first).
  const config = typeof read === 'function' ? (settings?.config ?? defaults()) : read
  const { language, known } = languageOf(config)
  if (!known) problems.push(inFile((t) => t.problems.noLanguage(config.app.language)))
  t = messages(language)
  // macOS's own parts in Pico's mode, not the system's: the edge it draws round the window and
  // Settings (a dark mode's round a light window was a dark outline), menus. Only when it changes.
  if (nativeTheme.themeSource !== config.appearance.mode) nativeTheme.themeSource = config.appearance.mode
  settings = {
    config,
    themes,
    notice: problems.length ? t.problems.joined(problems.map((said) => said(t))) : null,
    version: app.getVersion(),
    language,
  }
  // The view picked may have changed (there's none to change until the hub is reached).
  if (surface) setSurface(settings.config.app.view)
  updateWindowBackground()
  if (settings.notice) console.warn(settings.notice)
  // Larger text needs a wider Settings: never narrower than it lays out at.
  if (settingsWindow && !settingsWindow.isDestroyed()) {
    const min = settingsMinWidth(config.appearance.font_size)
    settingsWindow.setMinimumSize(min, SETTINGS.minHeight)
    const [width, height] = settingsWindow.getSize()
    if (width < min) settingsWindow.setSize(min, height)
  }
  developer.apply(config, settings.notice)
  menus()
  for (const w of BrowserWindow.getAllWindows()) tell(w.webContents, 'pico:settings', settings)
}

/** In the Dock (a normal app, with its menu bar when in front) or not, as the setting says,
 * whatever is open: with the Dock icon off, Settings and the window come to the front without
 * Pico's menu bar (macOS gives an app out of the Dock none), and its shortcuts (⌘W, ⌘C) still
 * work. */
function applyDock(config: Config): void {
  if (TEST || !app.dock) return
  // Only when it changes: showing the Dock icon while it shows makes Electron activate the Dock
  // and come back, so Pico's windows lose focus for a frame (a blink on every settings change).
  if (config.app.dock_icon === app.dock.isVisible()) return
  if (config.app.dock_icon) void app.dock.show()
  else app.dock.hide()
}

/** Open as `name` from now on: the windows of the one before close, the new one's open hidden. */
function setSurface(name: SurfaceName): void {
  if (surface?.name === name) return
  surface?.destroy()
  surface = name === 'window' ? window({ background: windowBackground }) : name === 'island' ? island() : spotlight()
}

/** Open Pico as the view picked. */
const open = () => {
  developer.record('view.open', { view: settings?.config.app.view })
  surface?.show()
}

/** Make `written` the hotkey; if it can't be read or registered, the one before stays, and
 * the result says why. */
function setHotkey(written: string): Said | null {
  if (written === hotkey) return null
  let accel: string
  try {
    accel = accelerator(written)
  } catch (e) {
    return sayError(e)
  }
  const previous = hotkey ? accelerator(hotkey) : null
  if (previous) globalShortcut.unregister(previous)
  const toggle = () => {
    developer.record('hotkey', { view: settings?.config.app.view })
    surface?.toggle()
  }
  if (!globalShortcut.register(accel, toggle)) {
    if (previous) globalShortcut.register(previous, toggle)
    return (t) => t.problems.hotkeyTaken(written)
  }
  hotkey = written
  console.info(`${written} opens Pico`)
  return null
}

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

/** Watch config.toml and the themes, and apply them again whenever either changes. */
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
    // A file Pico could read stays one it can (a value out of range would leave every setting
    // unread until it was fixed by hand).
    const unreadable = (toml: string) => {
      try {
        parse(toml)
        return null
      } catch (e) {
        return e
      }
    }
    const broken = unreadable(text) === null ? unreadable(next) : null
    if (broken !== null) return sayError(broken)(t)
    const tmp = `${configPath}.tmp`
    writeFileSync(tmp, next)
    renameSync(tmp, configPath)
    // Apply it now, not when the watcher next looks; and once, not again when it does.
    applied = stamp()
    applySettings()
    developer.record('settings.set', { setting })
    return null
  } catch (e) {
    const why = e instanceof Error ? e.message : String(e)
    developer.record('settings.set', { setting, problem: why })
    return why
  }
}

// ── Settings window ───────────────────────────────────────────────────────────────────────

/** Open Settings at `category` (or where it was), `section` in sight, or bring it forward if it's
 * open. */
function openSettings(category?: Category, section?: string): void {
  if (settingsWindow && !settingsWindow.isDestroyed()) {
    const w = settingsWindow
    present(w, () => {
      app.focus({ steal: true })
      w.show()
    })
    if (category) tell(settingsWindow.webContents, 'pico:category', category, section)
    return
  }
  const minWidth = settingsMinWidth(settings.config.appearance.font_size)
  const w = new BrowserWindow({
    width: minWidth,
    height: SETTINGS.height,
    minWidth,
    minHeight: SETTINGS.minHeight,
    title: t.settings.title,
    titleBarStyle: 'hiddenInset',
    trafficLightPosition: { x: 14, y: 14 },
    // The theme's colour from the start, so it never shows white while opening or closing.
    backgroundColor: windowBackgroundNow,
    show: false,
    webPreferences: webPreferences(),
  })
  load(w, 'settings')
  let shown = false
  const show = () => {
    if (shown || w.isDestroyed()) return
    shown = true
    if (category) tell(w.webContents, 'pico:category', category, section)
    present(w, () => {
      app.focus({ steal: true })
      w.show()
    })
  }
  // Shown once it has painted in the theme (pico:painted), or after a second whatever happens.
  w.webContents.once('did-finish-load', () => setTimeout(show, 1000))
  showSettings = show
  developer.record('settings.open', { category, section })
  w.on('closed', () => {
    developer.record('settings.closed')
    settingsWindow = null
    showSettings = null
  })
  settingsWindow = w
}

/** The theme's ground, as its pages draw it, which the window and Settings are framed in (the
 * window's own colour). */
function windowBackground(): string {
  const system = {
    dark: nativeTheme.shouldUseDarkColors,
    moreContrast: nativeTheme.shouldUseHighContrastColors,
    reducedMotion: false,
  }
  return colorsOf(settings.config, settings.themes, system).bg
}

let showSettings: (() => void) | null = null

/** Give Settings and the window the theme's background, only when it changed: setting it makes a
 * window paint. */
let windowBackgroundNow = ''
function updateWindowBackground(): void {
  // The system's appearance can change before the settings are first read.
  if (!settings) return
  const color = windowBackground()
  if (color === windowBackgroundNow) return
  windowBackgroundNow = color
  if (settingsWindow && !settingsWindow.isDestroyed()) settingsWindow.setBackgroundColor(color)
  surface?.setBackground(color)
}

// ── Menus ─────────────────────────────────────────────────────────────────────────────────

const updateLabel = () => (updates.kind === 'ready' ? t.app.restartToUpdate : t.app.checkForUpdates)

function update(): void {
  if (updates.kind === 'ready') restartToUpdate()
  else checkForUpdates(true)
}

/** The app menu as Mac apps have it, and the menu bar icon's; the update item says what it does.
 * Every item is named in Pico's language: Electron names its roles' items in English only. */
function menus(): void {
  const m = t.app
  const template: MenuItemConstructorOptions[] = [
    {
      label: app.name,
      submenu: [
        { label: m.about, role: 'about' },
        { label: updateLabel(), click: update },
        { type: 'separator' },
        { label: m.settings, accelerator: 'Command+,', click: () => openSettings() },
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
  if (tray) tray.setContextMenu(trayMenu())
}

function trayMenu(): Menu {
  // Only a hotkey that was read and registered is ever kept.
  const shortcut = hotkey ? accelerator(hotkey) : undefined
  return Menu.buildFromTemplate([
    // The shortcuts are shown, not registered: the hotkey is global already.
    { label: t.app.open, accelerator: shortcut, registerAccelerator: false, click: open },
    { type: 'separator' },
    { label: updateLabel(), click: update },
    { label: t.app.settings, accelerator: 'Command+,', registerAccelerator: false, click: () => openSettings() },
    { type: 'separator' },
    { label: t.app.quit, accelerator: 'Command+Q', registerAccelerator: false, click: () => app.quit() },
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
  developer.record('updates', { status: s })
  menus()
  for (const w of BrowserWindow.getAllWindows()) tell(w.webContents, 'pico:updates', s)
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
  for (const wc of followers) {
    if (wc.isDestroyed()) followers.delete(wc)
    else tell(wc, 'pico:hub', m)
  }
}

async function connect(): Promise<void> {
  const port = Number(process.env.PICO_HUB_PORT ?? 7610)
  try {
    hub = await startHub(dir, app.getVersion(), hubExe, port, !TEST)
  } catch (e) {
    console.error(`the hub didn't start: ${String(e)}`)
  }
  follow(
    // The hub as it was found; lost (or never found), as its folder says it is now: one started
    // late, or again with another port or token.
    () => {
      if (!hub) {
        try {
          hub = HubClient.fromDir(dir)
        } catch {
          // Not running yet: tried again with the next try.
        }
      }
      return hub
    },
    (e) => {
      if (e.kind === 'loaded') {
        view = e.view
        away = null
      } else if (e.kind === 'patch') {
        view = apply(view, e.patch)
        away = null
      } else away = e.why
      developer.hub(e)
      relay(e)
    },
    () => {
      hub = null
    },
  )
}

function ipc(): void {
  respond('pico:settings', () => settings)
  respond('pico:say', async (_, text) => {
    try {
      if (!hub) throw new Error("can't reach the hub")
      return { key: (await hub.say(text)).key }
    } catch (e) {
      return { error: problemOf(e) }
    }
  })
  // What you did with a card: null, or why the hub wouldn't (shown on the card).
  const toHub = async (f: (hub: HubClient) => Promise<unknown>): Promise<Problem | null> => {
    try {
      if (!hub) throw new Error("can't reach the hub")
      await f(hub)
      return null
    } catch (e) {
      return problemOf(e)
    }
  }
  hear('pico:open-card', (_, key) => void toHub((h) => h.openCard(key)))
  respond('pico:answer', (_, key, answer) => toHub((h) => h.answer(key, answer)))
  respond('pico:undo', (_, key) => toHub((h) => h.undo(key)))
  respond('pico:snooze', (_, key, until) => toHub((h) => h.snooze(key, until)))
  respond('pico:unsnooze', (_, key) => toHub((h) => h.unsnooze(key)))
  // A window that goes without unfollowing is dropped at the next relay.
  hear('pico:follow', (e) => {
    followers.add(e.sender)
    tell(e.sender, 'pico:hub', { kind: 'loaded', view })
    if (away) tell(e.sender, 'pico:hub', { kind: 'away', why: away })
  })
  hear('pico:unfollow', (e) => followers.delete(e.sender))
  hear('pico:dismiss', () => {
    testing.dismissed++
    developer.record('view.dismiss', { view: settings?.config.app.view })
    surface?.dismiss()
  })
  hear('pico:closed', (e) => {
    if (surface?.owns(e.sender)) surface.closed()
  })
  hear('pico:open-settings', (_, category, section) =>
    openSettings(
      CATEGORIES.find((c) => c === category),
      typeof section === 'string' ? section : undefined,
    ),
  )
  hear('pico:painted', (e) => {
    if (settingsWindow && e.sender === settingsWindow.webContents) showSettings?.()
    else if (surface?.owns(e.sender) && !ready) {
      // Launched in front (opened, not started in the background), it opens as the view picked.
      ready = true
      if (launchedInFront) open()
    }
  })
  respond('pico:set', (_, setting) => writeSetting(setting))
  respond('pico:updates', () => updates)
  hear('pico:check-updates', () => checkForUpdates(false))
  hear('pico:restart-update', () => restartToUpdate())
  hear('pico:trace', (_, ms) => {
    if (TRACE_FILE) appendFileSync(TRACE_FILE, `${ms}\n`)
    developer.record('inbox.hub-to-screen', { ms })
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
  setSurface(settings.config.app.view)
  // `--settings [category]` starts with Settings open, there.
  const at = process.argv.indexOf('--settings')
  if (at !== -1) openSettings(CATEGORIES.find((c) => c === process.argv[at + 1]) ?? 'general')
  // Check soon after starting, then every few hours, while [updates] automatic is on.
  setTimeout(() => {
    const check = () => settings.config.updates.automatic && checkForUpdates(false)
    check()
    setInterval(check, 6 * 3600 * 1000).unref()
  }, 30_000).unref()
})

// A click on the Dock icon opens Pico.
app.on('activate', () => open())
app.once('did-become-active', () => {
  // Opening Settings at launch activates the app too: that's not opening it in front.
  if (process.uptime() > 5 || process.argv.includes('--settings')) return
  launchedInFront = true
  if (ready) open()
})
// Closing Settings doesn't quit: Pico lives in the menu bar and the hotkey.
app.on('window-all-closed', () => {})
app.on('will-quit', () => {
  globalShortcut.unregisterAll()
  developer.quit()
  // A test's hub is its own; the real one keeps running for the next launch.
  if (TEST && hub) void hub.stop().catch(() => {})
})
