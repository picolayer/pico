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

/** How long until `iso`: "2d 3h", "2h 10m", "45m", "1m" (never "0m": it's about to). */
export function until(iso: string, now: number): string {
  const minutes = Math.max(1, Math.ceil((Date.parse(iso) - now) / 60_000))
  if (minutes < 60) return `${minutes}m`
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `${hours}h ${String(minutes % 60).padStart(2, '0')}m`
  return `${Math.floor(hours / 24)}d ${hours % 24}h`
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

const KEY_TEXT: Record<string, string> = {
  mod: MOD,
  shift: IS_MAC ? '⇧' : 'Shift+',
  enter: 'Return',
  backspace: IS_MAC ? 'Delete' : 'Backspace',
  up: '↑',
  down: '↓',
  tab: 'Tab',
  esc: 'Esc',
}
const KEY_ARIA: Record<string, string> = {
  mod: IS_MAC ? 'Meta' : 'Control',
  shift: 'Shift',
  enter: 'Enter',
  backspace: 'Backspace',
  up: 'ArrowUp',
  down: 'ArrowDown',
  tab: 'Tab',
  esc: 'Escape',
}

/** A shortcut as text for a tooltip: `['mod', '1']` is "⌘1" (Ctrl+1 off the Mac). */
export function shortcut(keys: string[]): string {
  return keys.map((k) => KEY_TEXT[k] ?? k).join('')
}

/** A shortcut for `aria-keyshortcuts`: `['mod', '1']` is "Meta+1". */
export function ariaShortcut(keys: string[]): string {
  return keys.map((k) => KEY_ARIA[k] ?? k).join('+')
}

/** A long question as a headline and the rest: "Which cleanup should I run? (1) Delete … (2) …"
 * becomes "Which cleanup should I run?" with the explanation below it, one numbered point per
 * line. A short question stays whole. */
export function splitQuestion(question: string): { title: string; rest: string | null } {
  const q = question.trim().replace(/\s+/g, ' ')
  if (q.length <= 110) return { title: q, rest: null }
  // The first sentence that ends in "?" (or failing that "." or ":"), if it's short enough.
  const end = q.search(/\?(\s|$)/)
  const cut = end >= 0 && end < 160 ? end + 1 : q.search(/[.:](\s|$)/) + 1
  if (cut <= 0 || cut > 160 || cut >= q.length) return { title: q, rest: null }
  const rest = q
    .slice(cut)
    .trim()
    .replace(/\s*\((\d+)\)\s+/g, '\n($1) ')
    .trim()
  return { title: q.slice(0, cut), rest: rest || null }
}

/** Text is selected inside `el` (a click there ended a selection, not a tap). */
export function selecting(el: Element): boolean {
  const sel = window.getSelection?.()
  return !!sel && sel.toString() !== '' && !!sel.anchorNode && el.contains(sel.anchorNode)
}
