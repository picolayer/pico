// Changing one setting in config.toml, keeping everything else as you wrote it: comments, order,
// blank lines and the other settings. Settings uses this; the app then applies the file.

import type { CardLook } from './cards'
import { FIELDS, type FieldName, type FieldValue } from './config'

/** One setting, with its new value: any of config.ts's FIELDS, or several of how cards look at
 * once (a section's restore). */
export type Setting =
  | { [K in FieldName]: { kind: K; value: FieldValue<K> } }[FieldName]
  | { kind: 'cardLook'; value: Partial<CardLook> }

/** `v` written as TOML: a string, a number, true or false, or a list of strings (or of lists of
 * them). */
function toml(v: unknown): string {
  if (typeof v === 'string') return JSON.stringify(v)
  if (typeof v === 'boolean' || (typeof v === 'number' && Number.isFinite(v))) return String(v)
  if (Array.isArray(v) && v.every((x) => typeof x === 'string'))
    return `[${v.map((x) => JSON.stringify(x)).join(', ')}]`
  if (Array.isArray(v) && v.every((x) => Array.isArray(x) && x.every((y) => typeof y === 'string')))
    return `[${v.map(toml).join(', ')}]`
  throw new Error(`${JSON.stringify(v)} isn't a setting's value`)
}

interface Place {
  table: string
  key: string
  /** Written as TOML. */
  value: string
}

/** Where setting `kind` lives, and `value` as it's written there. A setting comes from a window,
 * so it's read back by its own field first: what isn't one Pico could read is refused, never
 * written. */
function place(kind: FieldName, value: unknown): Place {
  if (!Object.hasOwn(FIELDS, kind)) throw new Error(`there's no setting ${JSON.stringify(kind)}`)
  const f = FIELDS[kind] as {
    table: string
    key: string
    read: (v: unknown, where: string) => unknown
    written?: (v: never) => unknown
  }
  let plain: unknown = value
  try {
    if (f.written) plain = f.written(value as never)
  } catch {
    throw new Error(`${JSON.stringify(value)} isn't a setting's value`)
  }
  f.read(plain, `${f.table}.${f.key}`)
  return { table: f.table, key: f.key, value: toml(plain) }
}

function places(s: Setting): Place[] {
  if (s.kind === 'cardLook') {
    const v = s.value
    return [
      ...(v.show ? [place('cardParts', v.show)] : []),
      ...(v.decision_icon ? [place('decisionIcon', v.decision_icon)] : []),
      ...(v.note_icon ? [place('noteIcon', v.note_icon)] : []),
      ...(v.people ? [place('cardPeople', v.people)] : []),
    ]
  }
  return [place(s.kind, s.value)]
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
