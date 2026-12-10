// What each window may ask of the app, as `window.pico`: the hub's token, the files and the
// system stay in the main process.

import { contextBridge, ipcRenderer, type IpcRendererEvent } from 'electron'
import type { PicoApi } from '../shared/api'

function on<T>(channel: string, f: (v: T) => void): () => void {
  const listener = (_: IpcRendererEvent, v: T) => f(v)
  ipcRenderer.on(channel, listener)
  return () => {
    ipcRenderer.removeListener(channel, listener)
  }
}

const api: PicoApi = {
  settings: () => ipcRenderer.invoke('pico:settings'),
  onSettings: (f) => on('pico:settings', f),
  say: (text) => ipcRenderer.invoke('pico:say', text),
  openCard: (key) => ipcRenderer.send('pico:open-card', key),
  answer: (key, answer) => ipcRenderer.invoke('pico:answer', key, answer),
  undo: (key) => ipcRenderer.invoke('pico:undo', key),
  follow: (f) => {
    const off = on('pico:hub', f)
    ipcRenderer.send('pico:follow')
    return () => {
      off()
      ipcRenderer.send('pico:unfollow')
    }
  },
  dismiss: () => ipcRenderer.send('pico:dismiss'),
  onShown: (f) => on('pico:shown', f),
  openIsland: () => ipcRenderer.send('pico:open-island'),
  onIslandPointer: (f) => on('pico:island-pointer', f),
  islandShape: () => ipcRenderer.invoke('pico:island-shape'),
  onIslandShape: (f) => on('pico:island-shape', f),
  islandHot: (rect) => ipcRenderer.send('pico:island-hot', rect),
  onIslandOpen: (f) => on('pico:island-open', f),
  onIslandClose: (f) => on('pico:island-close', f),
  closed: () => ipcRenderer.send('pico:closed'),
  openSettings: () => ipcRenderer.send('pico:open-settings'),
  set: (setting) => ipcRenderer.invoke('pico:set', setting),
  updates: () => ipcRenderer.invoke('pico:updates'),
  onUpdates: (f) => on('pico:updates', f),
  checkForUpdates: () => ipcRenderer.send('pico:check-updates'),
  restartToUpdate: () => ipcRenderer.send('pico:restart-update'),
  onCategory: (f) => on('pico:category', f),
  painted: () => ipcRenderer.send('pico:painted'),
  trace: (ms) => ipcRenderer.send('pico:trace', ms),
}

contextBridge.exposeInMainWorld('pico', api)
