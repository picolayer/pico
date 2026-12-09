// A small markdown reader for write-ups: headings, paragraphs, lists, quotes, code, tables (also as a
// database prints them), bold, italics, inline code and links. It returns plain data the reader renders
// with ordinary elements, never HTML: what a worker writes can't run as code in the panel. The one
// tag it reads is `<br>` (`<br/>`, `<br />`): a line break, as workers write one; on its own it's nothing.

export type Inline =
  | { kind: 'text' | 'bold' | 'italic' | 'code'; text: string }
  | { kind: 'link'; text: string; url: string }
  | { kind: 'break'; text: '\n' }

export type Block =
  | { kind: 'heading'; level: number; inline: Inline[] }
  | { kind: 'para'; inline: Inline[] }
  | List
  | { kind: 'quote'; inline: Inline[] }
  | { kind: 'code'; text: string }
  // `printed`: as a database printed it (values, not prose: each cell stays on one line).
  | { kind: 'table'; align: Align[]; head: Inline[][]; rows: Inline[][][]; printed?: boolean }
  | { kind: 'rule' }

/** A list; an item's own lists are the ones indented under it. */
export type List = { kind: 'list'; ordered: boolean; items: ListItem[] }
export type ListItem = { inline: Inline[]; lists: List[] }

export type Align = 'left' | 'center' | 'right' | null

/** `| --- | :---: | ---: |`: a table's line under its header. */
const TABLE_RULE = /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/

/** `----+----` (psql) or `+----+----+` (MySQL and others): the rule of a table as a database prints it. */
const TEXT_RULE = /^\s*\+?-+(\+-+)+\+?\s*$/

/** A number, as a database prints one (right-aligned, so the digits line up). */
const NUMBER = /^[-+]?(\d[\d,]*)?\.?\d+(e[-+]?\d+)?%?$/i

/** A table row's cells: split on `|` (not `\|`, not inside `code`), outer pipes dropped (`outer`;
 * psql prints none, so there a leading `|` is an empty first cell). */
function cells(line: string, outer = true): string[] {
  const out: string[] = []
  let cell = ''
  let code = false
  const t = outer ? line.trim().replace(/^\|/, '').replace(/(?<!\\)\|$/, '') : line.trim()
  for (let i = 0; i < t.length; i++) {
    const c = t[i]!
    if (c === '\\' && t[i + 1] === '|') {
      cell += '|'
      i += 1
    } else if (c === '`') {
      code = !code
      cell += c
    } else if (c === '|' && !code) {
      out.push(cell.trim())
      cell = ''
    } else cell += c
  }
  out.push(cell.trim())
  return out
}

function alignOf(spec: string): Align {
  const s = spec.trim()
  if (s.startsWith(':') && s.endsWith(':')) return 'center'
  if (s.endsWith(':')) return 'right'
  if (s.startsWith(':')) return 'left'
  return null
}

/** A list item: its indent, its marker (`-`, `*`, `+`, `1.`, `1)`), its text. */
const ITEM = /^([ \t]*)([-*+]|\d+[.)])\s+(.*)$/

/** How far in a line starts (a tab is four spaces). */
function width(indent: string): number {
  return [...indent].reduce((n, c) => n + (c === '\t' ? 4 : 1), 0)
}

/** The list starting at `lines[start]`, with the lists indented under its items, and the line
 * after it. A blank line between items doesn't end it. */
function list(lines: string[], start: number): { block: List; next: number } {
  const first = ITEM.exec(lines[start]!)!
  const indent = width(first[1]!)
  const ordered = /\d/.test(first[2]!)
  const items: ListItem[] = []
  let i = start
  while (i < lines.length) {
    const line = lines[i]!
    const m = ITEM.exec(line)
    if (m) {
      const at = width(m[1]!)
      if (at < indent) break
      const last = items[items.length - 1]
      if (at > indent && last) {
        const sub = list(lines, i)
        last.lists.push(sub.block)
        i = sub.next
        continue
      }
      if (/\d/.test(m[2]!) !== ordered) break
      items.push({ inline: trimmed(inline(m[3]!)), lists: [] })
      i += 1
      continue
    }
    const last = items[items.length - 1]
    if (line.trim() !== '' && width(/^[ \t]*/.exec(line)![0]) > indent && last && last.lists.length === 0) {
      // A wrapped item: its next line, indented.
      last.inline.push({ kind: 'text', text: ' ' }, ...inline(line.trim()))
      i += 1
      continue
    }
    if (line.trim() === '') {
      const next = lines.slice(i).findIndex((l) => l.trim() !== '')
      const after = next < 0 ? null : ITEM.exec(lines[i + next]!)
      if (after && width(after[1]!) >= indent) {
        i += next
        continue
      }
    }
    break
  }
  return { block: { kind: 'list', ordered, items }, next: i }
}

/** A table as a database prints it, starting at `lines[start]`: psql's header over `---+---`, or one
 * boxed in `+---+---+`. Its rows run to a blank line or one without a `|`; null when it isn't one. */
function textTable(lines: string[], start: number): { block: Block; next: number } | null {
  const at = (k: number) => lines[k] ?? ''
  const boxed = TEXT_RULE.test(at(start)) && at(start + 1).includes('|') && TEXT_RULE.test(at(start + 2))
  if (!boxed && !(at(start).includes('|') && TEXT_RULE.test(at(start + 1)))) return null
  const header = boxed ? start + 1 : start
  const head = cells(at(header), boxed)
  const rows: string[][] = []
  let i = header + 2
  for (; i < lines.length && at(i).trim() !== ''; i++) {
    if (TEXT_RULE.test(at(i))) continue
    if (!at(i).includes('|')) break
    const row = cells(at(i), boxed)
    rows.push(head.map((_, k) => row[k] ?? ''))
  }
  const numbers = (k: number) => rows.some((r) => r[k] !== '') && rows.every((r) => r[k] === '' || NUMBER.test(r[k]!))
  const align = head.map((_, k): Align => (numbers(k) ? 'right' : null))
  const block: Block = { kind: 'table', align, head: head.map(inline), rows: rows.map((r) => r.map(inline)) }
  return { block: { ...block, printed: true }, next: i }
}

/** `breaks`: a line break is kept (a plain text file), not run into the line before. */
export function blocks(md: string, { breaks = false }: { breaks?: boolean } = {}): Block[] {
  const out: Block[] = []
  const lines = md.replace(/\r\n?/g, '\n').split('\n')
  let para: string[] = []
  const flush = () => {
    const parts = para.length > 0 ? trimmed(inline(para.join(breaks ? '\n' : ' '))) : []
    if (parts.length > 0) out.push({ kind: 'para', inline: parts })
    para = []
  }
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]!
    if (line.trimStart().startsWith('```')) {
      flush()
      const code: string[] = []
      for (i += 1; i < lines.length && !lines[i]!.trimStart().startsWith('```'); i++) code.push(lines[i]!)
      out.push({ kind: 'code', text: code.join('\n') })
      continue
    }
    const printed = textTable(lines, i)
    if (printed) {
      flush()
      out.push(printed.block)
      i = printed.next - 1
      continue
    }
    // A table: a row of cells, the rule under it, then rows until a line without a `|`.
    if (line.includes('|') && i + 1 < lines.length && TABLE_RULE.test(lines[i + 1]!) && lines[i + 1]!.includes('-')) {
      flush()
      const head = cells(line)
      const align = cells(lines[i + 1]!).map(alignOf)
      const rows: Inline[][][] = []
      for (i += 2; i < lines.length && lines[i]!.includes('|') && lines[i]!.trim() !== ''; i++) {
        const row = cells(lines[i]!)
        rows.push(head.map((_, k) => inline(row[k] ?? '')))
      }
      i -= 1
      out.push({ kind: 'table', align: head.map((_, k) => align[k] ?? null), head: head.map(inline), rows })
      continue
    }
    const heading = /^(#{1,6})\s+(.*)$/.exec(line)
    if (heading) {
      flush()
      out.push({ kind: 'heading', level: heading[1]!.length, inline: inline(heading[2]!.trim()) })
      continue
    }
    if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(line)) {
      flush()
      out.push({ kind: 'rule' })
      continue
    }
    if (ITEM.test(line)) {
      flush()
      const { block, next } = list(lines, i)
      out.push(block)
      i = next - 1
      continue
    }
    if (line.startsWith('>')) {
      flush()
      out.push({ kind: 'quote', inline: inline(line.replace(/^>\s?/, '')) })
      continue
    }
    if (line.trim() === '') flush()
    else para.push(breaks ? line.trimEnd() : line.trim())
  }
  flush()
  return out
}

/** `**bold**`, `*italic*` / `_italic_`, `` `code` ``, `[text](url)`, bare http(s) URLs, `<br>`. */
const INLINE =
  /(<[bB][rR]\s*\/?>)|\*\*([^*]+)\*\*|`([^`]+)`|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|(https?:\/\/[^\s<>"'`]+[^\s<>"'`.,;:!?)\]])|(?<![\w*])\*([^*\s][^*]*)\*(?!\w)|(?<!\w)_([^_\s][^_]*)_(?!\w)/g

/** Bold or italic text, with the links and code in it still links and code: `**Issue
 * https://github.com/o/r/issues/1 has no assignee**` keeps its link. */
function styled(text: string, kind: 'bold' | 'italic'): Inline[] {
  return inline(text).map((p) => (p.kind === 'link' || p.kind === 'code' || p.kind === 'break' ? p : { kind, text: p.text }))
}

export function inline(s: string): Inline[] {
  const out: Inline[] = []
  let at = 0
  for (const m of s.matchAll(INLINE)) {
    const start = m.index ?? 0
    if (start > at) out.push({ kind: 'text', text: s.slice(at, start) })
    if (m[1] !== undefined) out.push({ kind: 'break', text: '\n' })
    else if (m[2] !== undefined) out.push(...styled(m[2], 'bold'))
    else if (m[3] !== undefined) out.push({ kind: 'code', text: m[3] })
    else if (m[4] !== undefined) out.push({ kind: 'link', text: m[4], url: m[5]! })
    else if (m[6] !== undefined) out.push({ kind: 'link', text: m[6].replace(/^https?:\/\/(www\.)?/, ''), url: m[6] })
    else out.push(...styled((m[7] ?? m[8])!, 'italic'))
    at = start + m[0].length
  }
  if (at < s.length) out.push({ kind: 'text', text: s.slice(at) })
  return out
}

/** `parts` without the line breaks (and blank text) at its ends: a `<br>` closing a paragraph, or
 * one on a line of its own, adds nothing. */
function trimmed(parts: Inline[]): Inline[] {
  const blank = (p: Inline | undefined) => p !== undefined && (p.kind === 'break' || (p.kind === 'text' && p.text.trim() === ''))
  let a = 0
  let b = parts.length
  while (a < b && blank(parts[a])) a += 1
  while (b > a && blank(parts[b - 1])) b -= 1
  return parts.slice(a, b)
}

/** `doc` without its first heading when that only says `title` again (the reader shows it). */
export function withoutTitle(doc: Block[], title: string | undefined): Block[] {
  const first = doc[0]
  if (!title || first?.kind !== 'heading') return doc
  const plain = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim()
  return plain(first.inline.map((p) => p.text).join('')) === plain(title) ? doc.slice(1) : doc
}
