// The main process's side of the messages in src/shared/ipc.ts. What a window sends is taken as
// the map says; whatever writes from it (a setting) checks it again (src/shared/edit.ts).

import { type IpcMain, type IpcMainEvent, type IpcMainInvokeEvent, type WebContents, ipcMain } from 'electron'
import type { Calls, Sent, Told } from '../shared/ipc'

/** Hear `channel` from every window, or only from the one whose `ipc` is `from`. */
export function hear<K extends keyof Sent>(
  channel: K,
  f: (e: IpcMainEvent, ...args: Sent[K]) => void,
  from: IpcMain = ipcMain,
): void {
  from.on(channel, (e, ...args) => f(e, ...(args as Sent[K])))
}

/** Answer `channel` for every window, or only for the one whose `ipc` is `from`. */
export function respond<K extends keyof Calls>(
  channel: K,
  f: (e: IpcMainInvokeEvent, ...args: Calls[K]['args']) => Calls[K]['answer'] | Promise<Calls[K]['answer']>,
  from: IpcMain = ipcMain,
): void {
  from.handle(channel, (e, ...args) => f(e, ...(args as Calls[K]['args'])))
}

/** Tell the window showing `to` something. */
export function tell<K extends keyof Told>(to: WebContents, channel: K, ...args: Told[K]): void {
  to.send(channel, ...args)
}
