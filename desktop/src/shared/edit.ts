// Changing one setting in config.toml, keeping everything else as you wrote it: comments, order,
// blank lines and the other settings. Settings uses this; the app then applies the file.

import type { CardIcon, CardLook, CardPart } from './cards'
import type { Contrast, IslandOpens, Mode, Motion, NoNotch, SurfaceName } from './config'
import type { Vision } from './legible'
import type { CardKind } from './protocol'
import { MAX_OPTIONS, type SnoozeOption, parseSnooze, snoozeText } from './snooze'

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
  | { kind: 'language'; value: string }
  | { kind: 'contrast'; value: Contrast }
  | { kind: 'colorVision'; value: Vision }
  | { kind: 'motion'; value: Motion }
  | { kind: 'cardParts'; value: CardPart[] }
  | { kind: 'cardIcon'; type: CardKind; value: CardIcon }
  /** How cards look, all of it at once (Restore Defaults). */
  | { kind: 'cardLook'; value: CardLook }
  /** What a snooze menu offers. */
  | { kind: 'snoozeOptions'; value: SnoozeOption[] }
  | { kind: 'developerMode'; value: boolean }

type Value = string | number | boolean

/** `v` written as TOML. A setting comes from a window, so anything else is refused, not written. */
function toml(v: Value): string {
  if (typeof v === 'string') return JSON.stringify(v)
  if (typeof v === 'boolean' || Number.isFinite(v)) return String(v)
  throw new Error(`${JSON.stringify(v)} isn't a setting's value`)
}

/** A list of names written as TOML; anything else is refused, as by `toml`. */
function tomlList(v: string[]): string {
  if (!Array.isArray(v) || !v.every((x) => typeof x === 'string')) {
    throw new Error(`${JSON.stringify(v)} isn't a list of names`)
  }
  return `[${v.map(toml).join(', ')}]`
}

/** Snooze options as config.toml writes them; anything that isn't one is refused. */
function snoozeTexts(v: SnoozeOption[]): string[] {
  if (!Array.isArray(v) || v.length > MAX_OPTIONS)
    throw new Error(`${JSON.stringify(v)} isn't a list of snooze options`)
  return v.map((o) => {
    const text = typeof o === 'object' && o !== null ? snoozeText(o) : ''
    if (!parseSnooze(text)) throw new Error(`${JSON.stringify(o)} isn't a snooze option`)
    return text
  })
}

interface Place {
  table: string
  key: string
  /** Written as TOML. */
  value: string
}

/** Where `s` lives: its table and key, and its value written as TOML (more than one, for a setting
 * made of several). */
function places(s: Setting): Place[] {
  const cards = 'inbox.cards'
  switch (s.kind) {
    case 'cardParts':
      return [{ table: cards, key: 'show', value: tomlList(s.value) }]
    case 'cardIcon':
      return [{ table: cards, key: s.type === 'choice' ? 'decision_icon' : 'note_icon', value: toml(s.value) }]
    case 'cardLook':
      return [
        { table: cards, key: 'show', value: tomlList(s.value.show) },
        { table: cards, key: 'decision_icon', value: toml(s.value.decision_icon) },
        { table: cards, key: 'note_icon', value: toml(s.value.note_icon) },
      ]
    case 'snoozeOptions':
      return [{ table: 'inbox.snooze', key: 'options', value: tomlList(snoozeTexts(s.value)) }]
    default:
      return [place(s)]
  }
}

/** Where a setting of one value lives. */
function place(s: Exclude<Setting, { kind: 'cardParts' | 'cardIcon' | 'cardLook' | 'snoozeOptions' }>): Place {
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
    case 'developerMode':
      return { table: 'developer', key: 'enabled', value: toml(s.value) }
    case 'automaticUpdates':
      return { table: 'updates', key: 'automatic', value: toml(s.value) }
    case 'language':
      return { table: 'app', key: 'language', value: toml(s.value) }
    case 'contrast':
      return { table: 'accessibility', key: 'contrast', value: toml(s.value) }
    case 'colorVision':
      return { table: 'accessibility', key: 'color_vision', value: toml(s.value) }
    case 'motion':
      return { table: 'accessibility', key: 'motion', value: toml(s.value) }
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

/** The last line of the value set on line `i`: a list, a table or a string may run on over more. */
function valueEnd(lines: string[], i: number): number {
  let depth = 0
  let long: string | null = null
  for (let j = i; j < lines.length; j++) {
    const line = j === i ? lines[j].slice(lines[j].indexOf('=') + 1) : lines[j]
    let quote: string | null = null
    for (let k = 0; k < line.length; k++) {
      const c = line[k]
      if (long) {
        if (line.startsWith(long, k)) {
          long = null
          k += 2
        }
      } else if (quote) {
        if (c === '\\' && quote === '"') k++
        else if (c === quote) quote = null
      } else if (line.startsWith('"""', k) || line.startsWith("'''", k)) {
        long = line.slice(k, k + 3)
        k += 2
      } else if (c === '"' || c === "'") quote = c
      else if (c === '#') break
      else if (c === '[' || c === '{') depth++
      else if (c === ']' || c === '}') depth--
    }
    if (depth <= 0 && !long) return j
  }
  return lines.length - 1
}

/** `text` with `s` set: each line changed in place, added to its table, or the table added. */
export function set(text: string, s: Setting): string {
  return places(s).reduce(setOne, text)
}

function setOne(text: string, { table, key, value }: Place): string {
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
      // Its whole value, however many lines it ran over, becomes the one line; what's after it
      // (a comment) stays.
      const last = valueEnd(lines, i)
      const at = commentStart(lines[last])
      const comment = at === -1 ? '' : ` ${lines[last].slice(at)}`
      lines.splice(i, last - i + 1, `${m[1]}${key} = ${value}${comment}`)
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
