// Where updates stand, as Settings and the menus show it. Releases aren't published yet, so a
// check says so; electron-updater takes over with the first release (docs/releasing.md).

import type { Messages } from './i18n'
import { ago } from './time'

export type UpdateStatus =
  | { kind: 'notChecked' }
  | { kind: 'notPublished' }
  | { kind: 'checking' }
  | { kind: 'upToDate'; at: number }
  | { kind: 'downloading'; version: string }
  | { kind: 'ready'; version: string }
  | { kind: 'installing'; version: string }
  | { kind: 'failed'; why: string }

export const busy = (s: UpdateStatus) => s.kind === 'checking' || s.kind === 'downloading' || s.kind === 'installing'

export function updateLabel(t: Messages, s: UpdateStatus, now: number): string {
  switch (s.kind) {
    case 'notChecked':
      return t.updates.notChecked
    case 'notPublished':
      return t.updates.notPublished
    case 'checking':
      return t.updates.checking
    case 'upToDate':
      return now - s.at < 60_000 ? t.updates.upToDate : t.updates.upToDateAsOf(ago(t, s.at, now))
    case 'downloading':
      return t.updates.downloading(s.version)
    case 'ready':
      return t.updates.ready(s.version)
    case 'installing':
      return t.updates.installing(s.version)
    case 'failed':
      return t.updates.failed(s.why)
  }
}
