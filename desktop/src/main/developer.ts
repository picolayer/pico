// Developer mode, in the main process (shared/developer.ts says what it is). While it's on, the
// telemetry log gets: the app starting and quitting (versions, the Mac, its screens), settings
// applied and set, every call to the hub (what was sent, its status, how long it took), the hub's
// stream (loaded, each change, away), the views shown and put away, errors anywhere (this
// process's, each window's console and uncaught errors, processes that went), the app's processes
// every minute (CPU, memory), and what each window says happened (keys and how soon they showed,
// clicks, slow frames, cards opened, answered, snoozed). Feedback left on cards is kept with the
// card as it was. Nothing leaves this Mac.

import { BrowserWindow, type WebContents, app, screen, shell } from 'electron'
import { existsSync, mkdirSync } from 'node:fs'
import { arch, release, type } from 'node:os'
import { basename, dirname, join } from 'node:path'
import type { FromHub } from '../shared/api'
import type { Config } from '../shared/config'
import { DEVELOPER_FILES, MAX_COMMENT } from '../shared/developer'
import type { Messages } from '../shared/i18n'
import type { View } from '../shared/protocol'
import { FeedbackStore } from './feedback'
import { observeHub } from './hub'
import { hear, respond, tell } from './ipc'
import { Telemetry } from './telemetry'

/** A window's page, by name: panel, island, window or settings. */
export const pageOf = (wc: WebContents): string => {
  try {
    return basename(new URL(wc.getURL()).pathname, '.html') || 'unknown'
  } catch {
    return 'unknown'
  }
}

const errorOf = (e: unknown) => (e instanceof Error ? { message: e.message, stack: e.stack } : { message: String(e) })

export function developerMode(o: { dir: string; view: () => View; words: () => Messages }) {
  const telemetry = new Telemetry(join(o.dir, DEVELOPER_FILES.telemetry))
  const feedback = new FeedbackStore(join(o.dir, DEVELOPER_FILES.feedback))
  const record = (event: string, data: Record<string, unknown> = {}) => telemetry.record(event, data)
  let on = false

  observeHub((call) => record('hub.call', { ...call }))

  // Errors, wherever they happen. (A monitor only watches: the app still does what it would.)
  process.on('uncaughtExceptionMonitor', (e, origin) => record('main.error', { origin, ...errorOf(e) }))
  process.on('unhandledRejection', (reason) => {
    console.error('unhandled rejection:', reason)
    record('main.unhandled-rejection', errorOf(reason))
  })
  app.on('render-process-gone', (_, wc, details) => record('window.gone', { page: pageOf(wc), ...details }))
  app.on('child-process-gone', (_, details) => record('process.gone', { ...details }))
  app.on('web-contents-created', (_, wc) => {
    wc.on('console-message', (e) =>
      record('window.console', {
        page: pageOf(wc),
        level: e.level,
        message: e.message,
        source: e.sourceId,
        line: e.lineNumber,
      }),
    )
    wc.on('unresponsive', () => record('window.unresponsive', { page: pageOf(wc) }))
    wc.on('responsive', () => record('window.responsive', { page: pageOf(wc) }))
    wc.on('did-fail-load', (_e, code, description, url) =>
      record('window.failed-to-load', { page: pageOf(wc), code, description, url }),
    )
  })
  // How much the app's processes take, each minute.
  setInterval(() => {
    if (!on) return
    record('app.metrics', {
      processes: app.getAppMetrics().map((p) => ({
        type: p.type,
        name: p.name,
        pid: p.pid,
        cpu: Math.round(p.cpu.percentCPUUsage * 10) / 10,
        memoryKB: p.memory.workingSetSize,
      })),
    })
  }, 60_000).unref()

  hear('pico:telemetry', (e, event, data) => {
    if (typeof event !== 'string' || event.length > 100) return
    record(event, { page: pageOf(e.sender), ...(typeof data === 'object' && data !== null ? data : {}) })
  })
  respond('pico:feedback', () => (on ? feedback.list() : []))
  respond('pico:add-feedback', (e, key, comment) => {
    const t = o.words()
    if (!on) return t.developer.off
    const text = typeof comment === 'string' ? comment.trim() : ''
    if (!text) return t.developer.empty
    if (text.length > MAX_COMMENT) return t.developer.tooLong(MAX_COMMENT)
    try {
      const kept = feedback.add({
        card: String(key),
        comment: text,
        page: pageOf(e.sender),
        version: app.getVersion(),
        snapshot: o.view().cards.find((c) => c.key === key) ?? null,
      })
      record('feedback.added', { id: kept.id, card: kept.card, chars: text.length })
      for (const w of BrowserWindow.getAllWindows()) tell(w.webContents, 'pico:feedback', feedback.list())
      return null
    } catch (err) {
      return t.developer.couldntSave(err instanceof Error ? err.message : String(err))
    }
  })
  hear('pico:show-developer-file', (_, file) => {
    const path = join(o.dir, DEVELOPER_FILES[file] ?? DEVELOPER_FILES.telemetry)
    void telemetry.flush().then(() => {
      if (existsSync(path)) shell.showItemInFolder(path)
      else {
        mkdirSync(dirname(path), { recursive: true })
        void shell.openPath(dirname(path))
      }
    })
  })

  return {
    record,
    /** Settings applied: on or off as they say, and the settings logged. */
    apply(config: Config, notice: string | null) {
      const was = on
      on = config.developer.enabled
      telemetry.set(on)
      if (on && !was) {
        record('telemetry.started', {
          version: app.getVersion(),
          electron: process.versions.electron,
          chrome: process.versions.chrome,
          node: process.versions.node,
          os: `${type()} ${release()}`,
          arch: arch(),
          locale: app.getLocale(),
          languages: app.getPreferredSystemLanguages(),
          displays: screen.getAllDisplays().map((d) => ({
            id: d.id,
            bounds: d.bounds,
            scale: d.scaleFactor,
            internal: d.internal,
          })),
          dir: o.dir,
        })
        for (const w of BrowserWindow.getAllWindows()) tell(w.webContents, 'pico:feedback', feedback.list())
      }
      record('settings.applied', { config, notice })
    },
    /** The hub's stream, as the app follows it. */
    hub(e: FromHub) {
      if (!on) return
      if (e.kind === 'loaded') {
        record('hub.loaded', { cursor: e.view.cursor, cards: e.view.cards.length, requests: e.view.requests.length })
      } else if (e.kind === 'patch') {
        const v = e.patch.value
        record('hub.patch', {
          cursor: e.patch.cursor,
          key: e.patch.key,
          item: v?.item ?? null,
          ...(v?.item === 'card' ? { state: v.state, ...('until' in v ? { until: v.until } : {}) } : {}),
        })
      } else record('hub.away', { why: e.why })
    },
    quit() {
      record('app.quit')
      telemetry.flushNow()
    },
  }
}
