// Where updates stand, as Settings and the menus show it. Releases aren't published yet, so a
// check says so; electron-updater takes over with the first release (docs/releasing.md).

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

export function updateLabel(s: UpdateStatus, now: number): string {
  switch (s.kind) {
    case 'notChecked':
      return 'Not checked yet.'
    case 'notPublished':
      return 'Updates start with the first release.'
    case 'checking':
      return 'Checking…'
    case 'upToDate': {
      const a = ago(s.at, now)
      return a === 'now' ? 'Up to date.' : `Up to date, as of ${a} ago.`
    }
    case 'downloading':
      return `Downloading ${s.version}…`
    case 'ready':
      return `${s.version} is ready: restart to update.`
    case 'installing':
      return `Installing ${s.version}…`
    case 'failed':
      return `Couldn't update: ${s.why}`
  }
}
