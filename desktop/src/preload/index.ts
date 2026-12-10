// What each window may ask of the app, as `window.pico`: the hub's token, the files and the
// system stay in the main process.

import { contextBridge, ipcRenderer, type IpcRendererEvent } from 'electron'
import type { Category, FromHub, PicoApi, Settings } from '../shared/api'
import type { Setting } from '../shared/edit'
import type { Answer } from '../shared/protocol'
import type { IslandShape } from '../shared/surfaces'
import type { UpdateStatus } from '../shared/updates'

function on<T>(channel: string, f: (v: T) => void): () => void {
  const listener = (_: IpcRendererEvent, v: T) => f(v)
  ipcRenderer.on(channel, listener)
  return () => {
    ipcRenderer.removeListener(channel, listener)
  }
}

const api: PicoApi = {
  settings: () => ipcRenderer.invoke('pico:settings') as Promise<Settings>,
  onSettings: (f) => on<Settings>('pico:settings', f),
  say: (text) => ipcRenderer.invoke('pico:say', text) as Promise<{ key: string } | { error: string }>,
  openCard: (key) => ipcRenderer.send('pico:open-card', key),
  answer: (key, answer: Answer) => ipcRenderer.invoke('pico:answer', key, answer) as Promise<string | null>,
  undo: (key) => ipcRenderer.invoke('pico:undo', key) as Promise<string | null>,
  follow: (f) => {
    const off = on<FromHub>('pico:hub', f)
    ipcRenderer.send('pico:follow')
    return () => {
      off()
      ipcRenderer.send('pico:unfollow')
    }
  },
  dismiss: () => ipcRenderer.send('pico:dismiss'),
  onShown: (f) => on<void>('pico:shown', f),
  openIsland: (by) => ipcRenderer.send('pico:island-open-by', by),
  onIslandPointer: (f) => on<boolean>('pico:island-pointer', f),
  islandShape: () => ipcRenderer.invoke('pico:island-shape') as Promise<IslandShape>,
  onIslandShape: (f) => on<IslandShape>('pico:island-shape', f),
  islandHot: (rect) => ipcRenderer.send('pico:island-hot', rect),
  onIslandOpen: (f) => on<IslandShape>('pico:island-open', f),
  onIslandClose: (f) => on<void>('pico:island-close', f),
  closed: () => ipcRenderer.send('pico:closed'),
  openSettings: () => ipcRenderer.send('pico:open-settings'),
  set: (setting: Setting) => ipcRenderer.invoke('pico:set', setting) as Promise<string | null>,
  updates: () => ipcRenderer.invoke('pico:updates') as Promise<UpdateStatus>,
  onUpdates: (f) => on<UpdateStatus>('pico:updates', f),
  checkForUpdates: () => ipcRenderer.send('pico:check-updates'),
  restartToUpdate: () => ipcRenderer.send('pico:restart-update'),
  onCategory: (f) => on<Category>('pico:category', f),
  painted: () => ipcRenderer.send('pico:painted'),
  trace: (ms) => ipcRenderer.send('pico:trace', ms),
}

contextBridge.exposeInMainWorld('pico', api)
