// Changing one setting in config.toml, keeping everything else as you wrote it: comments, order,
// blank lines and the other settings. Settings uses this; the app then applies the file.

import type { IslandOpens, Mode, NoNotch, SurfaceName } from './config'

/** One setting, with its new value. */
export type Setting =
  | { kind: 'view'; value: SurfaceName }
  | { kind: 'islandOpens'; value: IslandOpens }
  | { kind: 'withoutNotch'; value: NoNotch }
  | { kind: 'hotkey'; value: string }
  | { kind: 'dockIcon'; value: boolean }
  | { kind: 'menuBarIcon'; value: boolean }
  | { kind: 'theme'; value: string }
  | { kind: 'mode'; value: Mode }
  | { kind: 'font'; value: string }
  | { kind: 'fontSize'; value: number }
  | { kind: 'automaticUpdates'; value: boolean }

type Value = string | number | boolean

/** `v` written as TOML. A setting comes from a window, so anything else is refused, not written. */
function toml(v: Value): string {
  if (typeof v === 'string') return JSON.stringify(v)
  if (typeof v === 'boolean' || Number.isFinite(v)) return String(v)
  throw new Error(`${JSON.stringify(v)} isn't a setting's value`)
}

/** Where `s` lives: its table and key, and its value written as TOML. */
function place(s: Setting): { table: string; key: string; value: string } {
  switch (s.kind) {
    case 'view':
      return { table: 'app', key: 'view', value: toml(s.value) }
    case 'islandOpens':
      return { table: 'app', key: 'island_opens', value: toml(s.value) }
    case 'withoutNotch':
      return { table: 'app', key: 'without_notch', value: toml(s.value) }
    case 'hotkey':
      return { table: 'app', key: 'hotkey', value: toml(s.value) }
    case 'dockIcon':
      return { table: 'app', key: 'dock_icon', value: toml(s.value) }
    case 'menuBarIcon':
      return { table: 'app', key: 'menu_bar_icon', value: toml(s.value) }
    case 'theme':
      return { table: 'appearance', key: 'theme', value: toml(s.value) }
    case 'mode':
      return { table: 'appearance', key: 'mode', value: toml(s.value) }
    case 'font':
      return { table: 'appearance', key: 'font', value: toml(s.value) }
    case 'fontSize':
      return { table: 'appearance', key: 'font_size', value: toml(s.value) }
    case 'automaticUpdates':
      return { table: 'updates', key: 'automatic', value: toml(s.value) }
  }
}

const header = /^\s*\[\s*([A-Za-z0-9_.-]+)\s*\]\s*(#.*)?$/
const assignment = (key: string) => new RegExp(`^(\\s*)${key.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*=`)

/** Where a `# comment` starts on a `key = value` line, outside any quoted string; -1 if none. */
function commentStart(line: string): number {
  let quote: string | null = null
  for (let i = 0; i < line.length; i++) {
    const c = line[i]
    if (quote) {
      if (c === '\\' && quote === '"') i++
      else if (c === quote) quote = null
    } else if (c === '"' || c === "'") quote = c
    else if (c === '#') return i
  }
  return -1
}

/** `text` with `s` set: the line changed in place, added to its table, or the table added. */
export function set(text: string, s: Setting): string {
  const { table, key, value } = place(s)
  const lines = text.split('\n')
  // The tables, by name: where each starts (its header) and ends (before the next header).
  let start = -1
  let end = lines.length
  let current: string | null = null
  for (let i = 0; i < lines.length; i++) {
    const h = header.exec(lines[i])
    if (!h) continue
    if (current === table) {
      end = i
      break
    }
    current = h[1]
    if (current === table) start = i
  }
  if (start !== -1) {
    const isKey = assignment(key)
    for (let i = start + 1; i < end; i++) {
      const m = isKey.exec(lines[i])
      if (!m) continue
      const at = commentStart(lines[i])
      const comment = at === -1 ? '' : ` ${lines[i].slice(at)}`
      lines[i] = `${m[1]}${key} = ${value}${comment}`
      return lines.join('\n')
    }
    // After the table's last setting, so it doesn't land under the next table's comments.
    let last = start
    for (let i = start + 1; i < end; i++) if (/^\s*[A-Za-z0-9_-]+\s*=/.test(lines[i])) last = i
    lines.splice(last + 1, 0, `${key} = ${value}`)
    return lines.join('\n')
  }
  const body = text.endsWith('\n') || text === '' ? text : `${text}\n`
  return `${body}${body === '' ? '' : '\n'}[${table}]\n${key} = ${value}\n`
}
