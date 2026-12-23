// What each window may ask of the app, as `window.pico`: the hub's token, the files and the
// system stay in the main process.

import { contextBridge, ipcRenderer, type IpcRendererEvent, webUtils } from 'electron'
import type { PicoApi } from '../shared/api'
import type { Calls, Sent, Told } from '../shared/ipc'

const send = <K extends keyof Sent>(channel: K, ...args: Sent[K]): void => ipcRenderer.send(channel, ...args)

const call = <K extends keyof Calls>(channel: K, ...args: Calls[K]['args']): Promise<Calls[K]['answer']> =>
  ipcRenderer.invoke(channel, ...args)

/** Hear `channel` until the returned function is called. */
function on<K extends keyof Told>(channel: K, f: (...args: Told[K]) => void): () => void {
  const listener = (_: IpcRendererEvent, ...args: unknown[]) => f(...(args as Told[K]))
  ipcRenderer.on(channel, listener)
  return () => {
    ipcRenderer.removeListener(channel, listener)
  }
}

const api: PicoApi = {
  settings: () => call('pico:settings'),
  onSettings: (f) => on('pico:settings', f),
  say: (text, files = [], about = [], wroteMs = 0) => call('pico:say', text, files, about, wroteMs),
  upload: (file) => call('pico:upload', file),
  pathOf: (file) => {
    try {
      return webUtils.getPathForFile(file)
    } catch {
      return ''
    }
  },
  pickFiles: () => call('pico:pick-files'),
  capture: (kind) => call('pico:capture', kind),
  findFiles: (query) => call('pico:find-files', query),
  thumbnail: (path, size) => call('pico:thumbnail', path, size),
  linkPreview: (url) => call('pico:link-preview', url),
  fonts: () => call('pico:fonts'),
  dictators: () => call('pico:dictators'),
  startDictation: () => send('pico:start-dictation'),
  transcribe: (id, wav) => call('pico:transcribe', id, wav),
  fullText: (hash) => call('pico:full-text', hash),
  openCard: (key) => send('pico:open-card', key),
  answer: (key, answer) => call('pico:answer', key, answer),
  undo: (key) => call('pico:undo', key),
  snooze: (key, until) => call('pico:snooze', key, until),
  unsnooze: (key) => call('pico:unsnooze', key),
  retry: (key) => call('pico:retry', key),
  stopTask: (key) => call('pico:stop-task', key),
  change: (change) => call('pico:change', change),
  look: () => send('pico:look'),
  signIn: (agent) => call('pico:sign-in', agent),
  resume: (agent) => call('pico:resume', agent),
  runNow: (key) => call('pico:run-now', key),
  attend: (spent) => send('pico:attend', spent),
  spending: (days) => call('pico:spending', days),
  follow: (f) => {
    const off = on('pico:hub', f)
    send('pico:follow')
    return () => {
      off()
      send('pico:unfollow')
    }
  },
  dismiss: () => send('pico:dismiss'),
  onShown: (f) => on('pico:shown', f),
  openIsland: () => send('pico:open-island'),
  onIslandPointer: (f) => on('pico:island-pointer', f),
  islandShape: () => call('pico:island-shape'),
  onIslandShape: (f) => on('pico:island-shape', f),
  islandHot: (rect) => send('pico:island-hot', rect),
  onIslandOpen: (f) => on('pico:island-open', f),
  onIslandClose: (f) => on('pico:island-close', f),
  closed: () => send('pico:closed'),
  openSettings: (category, section) => send('pico:open-settings', category, section),
  set: (setting) => call('pico:set', setting),
  updates: () => call('pico:updates'),
  onUpdates: (f) => on('pico:updates', f),
  checkForUpdates: () => send('pico:check-updates'),
  restartToUpdate: () => send('pico:restart-update'),
  onCategory: (f) => on('pico:category', f),
  painted: () => send('pico:painted'),
  trace: (ms) => send('pico:trace', ms),
  telemetry: (event, data) => send('pico:telemetry', event, data),
  feedback: () => call('pico:feedback'),
  onFeedback: (f) => on('pico:feedback', f),
  addFeedback: (key, comment) => call('pico:add-feedback', key, comment),
  showDeveloperFile: (file) => send('pico:show-developer-file', file),
  openLink: (url) => send('pico:open-link', url),
  openPrivacy: (what) => send('pico:open-privacy', what),
  permissions: () => call('pico:permissions'),
  askPermission: (what) => call('pico:ask-permission', what),
}

contextBridge.exposeInMainWorld('pico', api)
