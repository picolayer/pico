// The messages between a window and the main process, by name, with what each carries: one map for
// each way they go. Both sides send and hear them only through helpers typed by these maps
// (src/main/ipc.ts, the preload), so a name spelled differently on the two sides, or a message
// carrying the wrong thing, doesn't compile.

import type { AgentId, Attended, Spending } from './agents'
import type {
  Access,
  Captured,
  Category,
  Dictator,
  FoundFile,
  FromHub,
  LinkPreview,
  Privacy,
  Settings,
  Upload,
} from './api'
import type { DeveloperFile, Feedback } from './developer'
import type { Setting } from './edit'
import type { Answer, Attachment, Change, Problem } from './protocol'
import type { IslandShape, Rect } from './surfaces'
import type { UpdateStatus } from './updates'

/** What a window tells the main process. */
export interface Sent {
  'pico:open-card': [key: string]
  'pico:follow': []
  'pico:unfollow': []
  'pico:dismiss': []
  'pico:open-island': []
  'pico:island-hot': [rect: Rect | null]
  'pico:closed': []
  'pico:open-settings': [category?: Category, section?: string]
  'pico:check-updates': []
  'pico:restart-update': []
  'pico:painted': []
  'pico:trace': [ms: number]
  'pico:telemetry': [event: string, data: Record<string, unknown>]
  'pico:show-developer-file': [file: DeveloperFile]
  'pico:open-link': [url: string]
  'pico:start-dictation': []
  'pico:open-privacy': [what: Privacy]
  'pico:look': []
  'pico:attend': [spent: Attended]
}

/** What a window asks the main process, and what the answer is. */
export interface Calls {
  'pico:settings': { args: []; answer: Settings }
  'pico:say': {
    args: [text: string, files: Attachment[], about: string[], wroteMs: number]
    answer: { key: string } | { error: Problem }
  }
  'pico:upload': { args: [file: Upload]; answer: { file: Attachment } | { error: Problem } }
  'pico:pick-files': { args: []; answer: string[] }
  'pico:permissions': { args: []; answer: Record<Privacy, Access> }
  'pico:ask-permission': { args: [what: Privacy]; answer: Access }
  'pico:capture': { args: [kind: 'screenshot' | 'recording']; answer: Captured }
  'pico:find-files': { args: [query: string]; answer: FoundFile[] }
  'pico:thumbnail': { args: [path: string, size: number]; answer: string | null }
  'pico:link-preview': { args: [url: string]; answer: LinkPreview | null }
  'pico:fonts': { args: []; answer: string[] }
  'pico:dictators': { args: []; answer: Dictator[] }
  'pico:transcribe': { args: [id: string, wav: Uint8Array]; answer: { text: string } | { error: string } }
  'pico:full-text': { args: [hash: string]; answer: { text: string } | { error: Problem } }
  'pico:answer': { args: [key: string, answer: Answer]; answer: Problem | null }
  'pico:undo': { args: [key: string]; answer: Problem | null }
  'pico:snooze': { args: [key: string, until: number | null]; answer: Problem | null }
  'pico:unsnooze': { args: [key: string]; answer: Problem | null }
  'pico:retry': { args: [key: string]; answer: Problem | null }
  'pico:stop-task': { args: [key: string]; answer: Problem | null }
  'pico:change': { args: [change: Change]; answer: Problem | null }
  'pico:sign-in': { args: [agent: AgentId]; answer: Problem | null }
  'pico:resume': { args: [agent: AgentId]; answer: Problem | null }
  'pico:run-now': { args: [key: string]; answer: Problem | null }
  'pico:spending': { args: [days: number]; answer: { spending: Spending } | { error: Problem } }
  'pico:island-shape': { args: []; answer: IslandShape }
  'pico:set': { args: [setting: Setting]; answer: string | null }
  'pico:updates': { args: []; answer: UpdateStatus }
  'pico:feedback': { args: []; answer: Feedback[] }
  'pico:add-feedback': { args: [key: string, comment: string]; answer: string | null }
}

/** What the main process tells a window. */
export interface Told {
  'pico:settings': [settings: Settings]
  'pico:hub': [message: FromHub]
  'pico:shown': []
  'pico:island-shape': [shape: IslandShape]
  'pico:island-pointer': [inside: boolean]
  'pico:island-open': [shape: IslandShape]
  'pico:island-close': []
  'pico:category': [category: Category, section?: string]
  'pico:updates': [status: UpdateStatus]
  'pico:feedback': [all: Feedback[]]
}
