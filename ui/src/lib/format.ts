// Small text helpers shared by the components.

import type { JsonValue } from './api/types/serde_json/JsonValue'

/** "now", "4m", "3h", "2d" since `iso`. */
export function ago(iso: string, now: number): string {
  const seconds = Math.max(0, (now - Date.parse(iso)) / 1000)
  if (seconds < 45) return 'now'
  const minutes = Math.round(seconds / 60)
  if (minutes < 60) return `${minutes}m`
  const hours = Math.round(minutes / 60)
  if (hours < 48) return `${hours}h`
  return `${Math.round(hours / 24)}d`
}

/** The last path segment: `/code/app` → `app`. */
export function basename(path: string): string {
  return path.replace(/\/+$/, '').split('/').pop() || path
}

/** What a tool call would do, in one line, plus the agent's own description if it gave one. */
export function toolCall(tool: string, input: JsonValue): { line: string; note: string | null } {
  const fields = input && typeof input === 'object' && !Array.isArray(input) ? input : {}
  const str = (k: string) => (typeof fields[k] === 'string' ? (fields[k] as string) : null)
  const note = str('description')
  if (tool === 'Bash' && str('command')) return { line: `$ ${str('command')}`, note }
  const path = str('file_path') ?? str('path') ?? str('notebook_path')
  if (path) return { line: `${tool} ${path}`, note }
  if (str('url')) return { line: `${tool} ${str('url')}`, note }
  const { description: _, ...rest } = fields as Record<string, JsonValue>
  return { line: `${tool} ${JSON.stringify(rest)}`, note }
}

export function isUrl(s: string): boolean {
  return /^https?:\/\/\S+$/.test(s.trim())
}

export const IS_MAC = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.userAgent)

/** The modifier key's name in text: ⌘ on Apple platforms, Ctrl elsewhere. */
export const MOD = IS_MAC ? '⌘' : 'Ctrl+'
