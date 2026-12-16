// Pico on macOS, in Electron: in the Dock and the menu bar, a hotkey that opens it as the
// spotlight panel, a window or the island (Settings → View), and Settings, each set in
// config.toml (changes apply at once). The hub runs as its own process; this process holds its
// token and relays to the windows, which only draw and send. This file wires the parts together
// (docs/architecture.md).

import { BrowserWindow, app, globalShortcut, nativeTheme, session, shell } from 'electron'
import { appendFileSync } from 'node:fs'
import { join } from 'node:path'
import { CATEGORIES, type Settings } from '../shared/api'
import { type Config, type SurfaceName, defaults } from '../shared/config'
import type { Setting } from '../shared/edit'
import { isWeb } from '../shared/about'
import { accelerator } from '../shared/hotkey'
import { LANGUAGES, type Messages, type Said, TEST_LANGUAGES, messages, resolve, sayError } from '../shared/i18n'
import { colorsOf } from '../shared/look'
import type { UpdateStatus } from '../shared/updates'
import { accesses, ask, openPrivacy } from './permissions'
import { capture, findFiles, forgetCaptures, linkPreview, pickFiles, thumbnail } from './attach'
import { developerMode } from './developer'
import { dictators, startDictation, transcribe } from './dictation'
import { hubLink } from './hub-link'
import { hear, respond, tell } from './ipc'
import { island } from './island'
import { menus } from './menus'
import { TEST } from './pages'
import { settingsFiles } from './settings-files'
import { settingsWindow } from './settings-window'
import { spotlight } from './spotlight'
import type { Surface } from './surface'
import { window } from './window'
import { moveHubIn, picoFolder } from './folder'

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
// Pico's folder (main/folder.ts), or another one (tests, a try-out). What the windows remember (the
// sidebar hidden, say) is in it too, under electron/, with the lock that keeps
// one Pico at a time, so it's set first.
const dir = process.env.PICO_DIR ?? picoFolder(app.getPath('appData'))
app.setPath('userData', join(dir, 'electron'))
// One Pico at a time: a second one started opens the first instead (tests run many, each over a
// folder of its own).
if (!TEST && !app.requestSingleInstanceLock()) app.exit(0)

/** What tests can reach in the main process (app.evaluate): how often Esc put Pico away, and the
 * hotkey. */
const testing = { dismissed: 0, hotkey: () => surface?.toggle() }
if (TEST) Object.assign(globalThis, { picoTesting: testing })
const hubExe =
  process.env.PICO_HUB_EXE ??
  (app.isPackaged ? join(process.resourcesPath, 'pico-hub') : join(app.getAppPath(), '../target/release/pico-hub'))

let settings: Settings
/** The words Pico speaks now: its menus' and its notices' (the windows have their own). */
let t: Messages = messages('en')
/** How Pico opens now (Settings → View); made once the settings are first read. */
let surface: Surface | null = null
let hotkey: string | null = null
let updates: UpdateStatus = { kind: 'notChecked' }
let ready = false
let launchedInFront = false

const files = settingsFiles(dir)
const link = hubLink({
  dir,
  exe: hubExe,
  port: Number(process.env.PICO_HUB_PORT ?? 7610),
  version: app.getVersion(),
  ready: process.env.PICO_DIR
    ? undefined
    : moveHubIn(app.getPath('appData'), dir).catch((e: unknown) => {
        console.error(`the hub's files couldn't be moved into ${dir}: ${String(e)}`)
      }),
  detached: !TEST,
  heard: (e) => developer.hub(e),
})
/** Developer mode: its telemetry and feedback (on as Settings says). */
const developer = developerMode({ dir, view: link.view, words: () => t })
const settingsWin = settingsWindow({
  title: () => t.settings.title,
  background: () => windowBackground(),
  fontSize: () => settings.config.appearance.font_size,
  record: developer.record,
})
const menu = menus({
  open: () => open(),
  openSettings: () => settingsWin.open(),
  update: () => (updates.kind === 'ready' ? restartToUpdate() : checkForUpdates(true)),
  updateLabel: () => (updates.kind === 'ready' ? t.app.restartToUpdate : t.app.checkForUpdates),
  hotkey: () => hotkey,
})

// ── Settings ──────────────────────────────────────────────────────────────────────────────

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

/** Make the app match the settings (or say why they can't be read, keeping what's set). */
function applySettings(): void {
  const read = files.readConfig()
  const problems: Said[] = []
  const inFile =
    (said: Said): Said =>
    (t) =>
      t.problems.inFile('config.toml', said(t))
  if (typeof read === 'function') problems.push(inFile(read))
  const { themes, problems: themeProblems } = files.readThemes()
  problems.push(...themeProblems)
  // Settings that can't be read keep what's set (the defaults, at first).
  const config = typeof read === 'function' ? (settings?.config ?? defaults()) : read
  const { language, known } = languageOf(config)
  if (!known) problems.push(inFile((t) => t.problems.noLanguage(config.app.language)))
  t = messages(language)
  if (!TEST) {
    applyDock(config)
    const hk = setHotkey(config.app.hotkey)
    if (hk) problems.push(inFile(hk))
    menu.setIcon(config.app.menu_bar_icon, t)
  }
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
  if (surface) setSurface(settings.config.app.view)
  updateWindowBackground()
  if (settings.notice) console.warn(settings.notice)
  settingsWin.fit()
  developer.apply(config, settings.notice)
  menu.build(t)
  for (const w of BrowserWindow.getAllWindows()) tell(w.webContents, 'pico:settings', settings)
}

/** Write `setting` into config.toml and apply it: null, or why not. */
function writeSetting(setting: Setting): string | null {
  let why: string | null
  try {
    why = files.write(setting, t)
  } catch (e) {
    why = sayError(e)(t)
  }
  developer.record('settings.set', { setting, ...(why ? { problem: why } : {}) })
  if (why === null) applySettings()
  return why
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
function open(): void {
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

/** Give Settings and the window the theme's background, only when it changed: setting it makes a
 * window paint. */
let windowBackgroundNow = ''
function updateWindowBackground(): void {
  // The system's appearance can change before the settings are first read.
  if (!settings) return
  const color = windowBackground()
  if (color === windowBackgroundNow) return
  windowBackgroundNow = color
  settingsWin.setBackground(color)
  surface?.setBackground(color)
}

// ── Updates ───────────────────────────────────────────────────────────────────────────────

function setUpdates(s: UpdateStatus): void {
  updates = s
  developer.record('updates', { status: s })
  menu.build(t)
  for (const w of BrowserWindow.getAllWindows()) tell(w.webContents, 'pico:updates', s)
}

/** Look for a new version; `show` opens Settings, where it says how that goes. Releases aren't
 * published yet: electron-updater takes over with the first one. */
function checkForUpdates(show: boolean): void {
  if (show) settingsWin.open('general')
  setUpdates({ kind: 'notPublished' })
}

function restartToUpdate(): void {
  // Nothing is ever downloaded until releases are published.
}

// ── What the windows ask ──────────────────────────────────────────────────────────────────

function ipc(): void {
  respond('pico:settings', () => settings)
  hear('pico:dismiss', () => {
    testing.dismissed++
    developer.record('view.dismiss', { view: settings?.config.app.view })
    surface?.dismiss()
  })
  hear('pico:closed', (e) => {
    if (surface?.owns(e.sender)) surface.closed()
  })
  hear('pico:open-settings', (_, category, section) =>
    settingsWin.open(
      CATEGORIES.find((c) => c === category),
      typeof section === 'string' ? section : undefined,
    ),
  )
  hear('pico:painted', (e) => {
    if (settingsWin.painted(e.sender)) return
    if (surface?.owns(e.sender) && !ready) {
      // Launched in front (opened, not started in the background), it opens as the view picked.
      ready = true
      if (launchedInFront) open()
    }
  })
  respond('pico:set', (_, setting) => writeSetting(setting))
  respond('pico:updates', () => updates)
  // Only a web page opens: a link comes from what someone else said, and a file: or app: URL could
  // run something.
  hear('pico:open-link', (_, url) => {
    if (typeof url === 'string' && isWeb(url)) void shell.openExternal(url)
  })
  // What the prompt attaches: macOS's tool and file picker held Pico where it was; it comes back
  // in front, the cursor in the prompt.
  respond('pico:pick-files', async (e) => {
    const paths = await pickFiles(BrowserWindow.fromWebContents(e.sender))
    surface?.show()
    return paths
  })
  respond('pico:capture', async (_, kind) => {
    const taken = await capture(kind === 'recording' ? 'recording' : 'screenshot')
    surface?.show()
    return taken
  })
  // Where macOS lets apps see the screen or hear the microphone, for Pico to be allowed.
  hear('pico:open-privacy', (_, what) => openPrivacy(what === 'microphone' ? 'microphone' : 'screen'))
  respond('pico:permissions', () => accesses())
  respond('pico:ask-permission', (_, what) => ask(what === 'microphone' ? 'microphone' : 'screen'))
  respond('pico:find-files', (_, query) => findFiles(String(query)))
  respond('pico:thumbnail', (_, path, size) => thumbnail(String(path), Math.min(Math.max(Number(size) || 64, 16), 512)))
  respond('pico:link-preview', (_, url) => linkPreview(String(url)))
  respond('pico:dictators', () => dictators(dir))
  hear('pico:start-dictation', () => startDictation())
  respond('pico:transcribe', (_, id, wav) => transcribe(dir, String(id), wav, t))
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
  // Fonts for Settings' font picker; the microphone for dictation installed in Pico (macOS asks
  // you first), never the camera or the screen.
  const allowed = (permission: string, media?: string[]) =>
    permission === 'local-fonts' || (permission === 'media' && (media ?? []).every((m) => m === 'audio'))
  session.defaultSession.setPermissionCheckHandler((_, permission, __, details) =>
    allowed(permission, 'mediaType' in details && details.mediaType ? [details.mediaType] : undefined),
  )
  session.defaultSession.setPermissionRequestHandler((_, permission, done, details) =>
    done(allowed(permission, 'mediaTypes' in details ? details.mediaTypes : undefined)),
  )
  ipc()
  applySettings()
  files.watch(applySettings)
  // Pico opens at once; the hub, started or found meanwhile, fills it in.
  link.connect()
  setSurface(settings.config.app.view)
  // `--settings [category]` starts with Settings open, there.
  const at = process.argv.indexOf('--settings')
  if (at !== -1) settingsWin.open(CATEGORIES.find((c) => c === process.argv[at + 1]) ?? 'general')
  // Check soon after starting, then every few hours, while [updates] automatic is on.
  setTimeout(() => {
    const check = () => settings.config.updates.automatic && checkForUpdates(false)
    check()
    setInterval(check, 6 * 3600 * 1000).unref()
  }, 30_000).unref()
})

// A click on the Dock icon, or Pico started again, opens it.
app.on('activate', () => open())
app.on('second-instance', () => open())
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
  void forgetCaptures()
  // A test's hub is its own; the real one keeps running for the next launch.
  if (TEST) link.stop()
})
