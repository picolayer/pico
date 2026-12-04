// The prompt's text as you see it and as it's sent: links to work, people and files show short
// (chips, like Notion's mentions), while what goes to monism keeps them whole.

import { mount, unmount } from 'svelte'
import { linkSpans } from './components/Linked.svelte'
import PromptChip from './components/PromptChip.svelte'
import type { LinkPreview } from './api/types/LinkPreview'
import { type Mention, mention } from './mentions'
import type { Previews } from './previews'

export type Chip =
  | { kind: 'link'; url: string; m: Mention }
  | { kind: 'person'; name: string; handle: string; avatar: string | null }
  | { kind: 'path'; path: string; name: string }
  | { kind: 'channel'; name: string; id: string; about: string | null }
  | { kind: 'web'; url: string }

export type Piece = { text: string } | { chip: Chip }

/** What a chip says when sent: the link, the person with their handle, the full path. */
export function sent(chip: Chip): string {
  if (chip.kind === 'link' || chip.kind === 'web') return chip.url
  if (chip.kind === 'person') return `${chip.name} (${chip.handle} on Slack)`
  if (chip.kind === 'channel') return `${chip.name} (Slack channel ${chip.id})`
  return chip.path
}

/** `text` split into plain runs and chips for its links: links to work by their short names,
 * pages as what they are (their site and title, once known). */
export function pieces(text: string): Piece[] {
  const out: Piece[] = []
  let at = 0
  for (const { start, end, url } of linkSpans(text)) {
    const m = mention(url)
    if (start > at) out.push({ text: text.slice(at, start) })
    out.push({ chip: m ? { kind: 'link', url, m } : { kind: 'web', url } })
    at = end
  }
  if (at < text.length) out.push({ text: text.slice(at) })
  return out
}

/** Whether `text` holds a link that shows as a chip. */
export function hasChips(text: string): boolean {
  return pieces(text).some((p) => 'chip' in p)
}

/** How a page chip learns what its page is (the prompt sets it; chips are mounted outside it). */
let chipPreviews: Previews | null = null
export function setChipPreviews(previews: Previews | null): void {
  chipPreviews = previews
}
export function previewFor(url: string): Promise<LinkPreview | null> {
  return chipPreviews ? chipPreviews(url) : Promise.resolve(null)
}

// Each chip is a small component; it goes when its chip leaves the prompt (`sweep`).
const mounted = new Map<HTMLElement, ReturnType<typeof mount>>()

/** A chip, as the prompt shows it: one unit you can't type inside, deleted whole. */
export function chipNode(chip: Chip): HTMLElement {
  const el = document.createElement('span')
  el.className = `chip ${chip.kind}`
  el.setAttribute('contenteditable', 'false')
  el.dataset.value = sent(chip)
  el.title =
    chip.kind === 'link'
      ? `${chip.m.where}: ${chip.url}`
      : chip.kind === 'web'
        ? chip.url
      : chip.kind === 'person'
        ? `${chip.name}, ${chip.handle} on Slack`
        : chip.kind === 'channel'
          ? [`${chip.name} on Slack`, chip.about].filter(Boolean).join(': ')
          : chip.path
  mounted.set(el, mount(PromptChip, { target: el, props: { chip } }))
  return el
}

/** Let go of the chips no longer in `root`. */
export function sweep(root: HTMLElement): void {
  for (const [el, c] of mounted) {
    if (!root.contains(el)) {
      void unmount(c)
      mounted.delete(el)
    }
  }
}

/** The nodes that show `pieces`: text (line breaks as `<br>`), and chips with a space after
 * them, so the caret has somewhere to go. */
export function nodes(parts: Piece[]): Node[] {
  const out: Node[] = []
  parts.forEach((p, i) => {
    if ('chip' in p) {
      out.push(chipNode(p.chip))
      const next = parts[i + 1]
      if (!next || !('text' in next) || !/^\s/.test(next.text)) out.push(document.createTextNode(' '))
      return
    }
    p.text.split('\n').forEach((line, j) => {
      if (j > 0) out.push(document.createElement('br'))
      if (line) out.push(document.createTextNode(line))
    })
  })
  return out
}

/** Show `text` in `root`, links to work as chips. */
export function fill(root: HTMLElement, text: string): void {
  root.replaceChildren(...nodes(pieces(text)))
  guardChips(root)
  sweep(root)
}

/** An invisible character before what can't hold the caret. */
const GUARD = '\u200b'

/** A chip at the start or the end of a line gets an invisible character beside it, so the caret
 * has text to sit in there: with none, WebKit drew it inside the chip (before it) or off at the
 * line's far end (after it). The caret, if it was between the chip and the line's edge, goes
 * into it: before a chip after the character, after a chip before it, so Backspace takes the
 * chip whole. (It's left out of what's sent.) */
export function guardChips(root: HTMLElement): void {
  const sel = root.ownerDocument.getSelection()
  const range = sel && sel.rangeCount > 0 ? sel.getRangeAt(0) : null
  const lineEdge = (n: Node | null) => !n || (n instanceof HTMLElement && (n.tagName === 'BR' || n.classList.contains('chip')))
  const skip = (n: Node | null, next: boolean) => {
    while (n?.nodeType === Node.TEXT_NODE && n.textContent === '') n = next ? n.nextSibling : n.previousSibling
    return n
  }
  const caretAt = (guard: Text) => range?.collapsed && range.startContainer === root && root.childNodes[range.startOffset] === guard
  const put = (node: Text, offset: number) => {
    const at = root.ownerDocument.createRange()
    at.setStart(node, offset)
    at.collapse(true)
    sel?.removeAllRanges()
    sel?.addRange(at)
  }
  for (const chip of root.querySelectorAll<HTMLElement>(':scope > .chip')) {
    if (lineEdge(skip(chip.previousSibling, false))) {
      const guard = root.ownerDocument.createTextNode(GUARD)
      root.insertBefore(guard, chip)
      if (caretAt(guard)) put(guard, 1)
    }
    if (lineEdge(skip(chip.nextSibling, true))) {
      const guard = root.ownerDocument.createTextNode(GUARD)
      root.insertBefore(guard, chip.nextSibling)
      if (caretAt(guard)) put(guard, 0)
    }
  }
}

/** Backspace just after the invisible character before a chip: it goes, and Backspace carries on
 * to what's before it (a line break), instead of taking only the character (which comes back,
 * leaving Backspace stuck). Returns whether there was nothing before it to take. */
export function backspaceGuard(root: HTMLElement): boolean {
  const sel = root.ownerDocument.getSelection()
  if (!sel || sel.rangeCount === 0 || !sel.isCollapsed) return false
  const { startContainer: node, startOffset: offset } = sel.getRangeAt(0)
  if (node.nodeType !== Node.TEXT_NODE || offset === 0 || !root.contains(node)) return false
  const before = (node.textContent ?? '').slice(0, offset)
  if (before.replaceAll(GUARD, '') !== '') return false
  const text = node as Text
  const prev = text.previousSibling
  if (!prev) return true
  text.deleteData(0, offset)
  const at = root.ownerDocument.createRange()
  at.setStart(text, 0)
  at.collapse(true)
  sel.removeAllRanges()
  sel.addRange(at)
  return false
}

/** What `root` says, as sent: chips as their full text. */
export function serialize(root: HTMLElement): string {
  let out = ''
  const walk = (node: Node) => {
    const kids = [...node.childNodes]
    kids.forEach((c, i) => {
      if (c.nodeType === Node.TEXT_NODE) out += c.textContent ?? ''
      else if (c instanceof HTMLElement) {
        if (c.dataset.value !== undefined) out += c.dataset.value
        else if (c.tagName === 'BR') {
          // The browser keeps a `<br>` at the very end of an editable line; it isn't a line.
          if (!(node === root && i === kids.length - 1)) out += '\n'
        } else {
          if ((c.tagName === 'DIV' || c.tagName === 'P') && out !== '' && !out.endsWith('\n')) out += '\n'
          walk(c)
        }
      }
    })
  }
  walk(root)
  return out.replace(/ /g, ' ').replace(/​/g, '')
}

/** Where the caret is in `root`, as a collapsed range, or the end of `root`. */
function caret(root: HTMLElement): Range {
  const sel = root.ownerDocument.getSelection()
  const range = sel && sel.rangeCount > 0 ? sel.getRangeAt(0) : null
  if (range && root.contains(range.commonAncestorContainer)) return range
  const end = root.ownerDocument.createRange()
  end.selectNodeContents(root)
  end.collapse(false)
  return end
}

/** Put `ns` where the caret is (replacing what's selected), the caret after them. */
export function insert(root: HTMLElement, ns: Node[], at: Range = caret(root)): void {
  at.deleteContents()
  const frag = root.ownerDocument.createDocumentFragment()
  frag.append(...ns)
  const last = frag.lastChild
  at.insertNode(frag)
  if (last) placeAfter(root, last)
  // One run of text, not pieces of it: a word typed next to what was inserted is one word.
  mergeText(root)
  guardChips(root)
  sweep(root)
}

/** Join neighbouring text nodes, keeping the caret where it was. */
function mergeText(root: HTMLElement): void {
  const at = textCaret(root)
  let caretNode: Node | null = at?.node ?? null
  let caretOffset = at?.offset ?? 0
  for (let n = root.firstChild; n; n = n.nextSibling) {
    while (n.nodeType === Node.TEXT_NODE && n.nextSibling?.nodeType === Node.TEXT_NODE) {
      const next = n.nextSibling as Text
      if (caretNode === next) {
        caretNode = n
        caretOffset += n.textContent?.length ?? 0
      }
      ;(n as Text).appendData(next.data)
      next.remove()
    }
  }
  if (caretNode && at) {
    const sel = root.ownerDocument.getSelection()
    const range = root.ownerDocument.createRange()
    range.setStart(caretNode, caretOffset)
    range.collapse(true)
    sel?.removeAllRanges()
    sel?.addRange(range)
  }
}

/** The caret just after `node`. */
export function placeAfter(root: HTMLElement, node: Node): void {
  const sel = root.ownerDocument.getSelection()
  const range = root.ownerDocument.createRange()
  range.setStartAfter(node)
  range.collapse(true)
  sel?.removeAllRanges()
  sel?.addRange(range)
}

/** The caret at the end of `root`. */
export function placeAtEnd(root: HTMLElement): void {
  const sel = root.ownerDocument.getSelection()
  const range = root.ownerDocument.createRange()
  range.selectNodeContents(root)
  range.collapse(false)
  sel?.removeAllRanges()
  sel?.addRange(range)
}

/** The caret, in the text it's in: a caret between nodes counts as at the end of the text
 * before it. Null when there's a selection, or no text before the caret. */
export function textCaret(root: HTMLElement): { node: Text; offset: number } | null {
  const sel = root.ownerDocument.getSelection()
  if (!sel || sel.rangeCount === 0 || !sel.isCollapsed) return null
  let { startContainer: node, startOffset: offset } = sel.getRangeAt(0)
  if (node.nodeType !== Node.TEXT_NODE && offset > 0) {
    const before = node.childNodes[offset - 1]
    if (before?.nodeType === Node.TEXT_NODE) {
      node = before
      offset = before.textContent?.length ?? 0
    }
  }
  if (node.nodeType !== Node.TEXT_NODE || !root.contains(node)) return null
  return { node: node as Text, offset }
}

/** The word just before the caret (when the caret ends it): what suggestions complete. */
export type Word = { node: Text; start: number; end: number; text: string }

export function wordAtCaret(root: HTMLElement): Word | null {
  const at = textCaret(root)
  if (!at) return null
  const { node, offset: end } = at
  const all = node.textContent ?? ''
  // (The invisible guard before a chip isn't part of a word.)
  if (end < all.length && !/^[\s\u200b]/.test(all.slice(end))) return null
  const m = /([^\s\u200b]+)$/.exec(all.slice(0, end))
  if (!m) return null
  return { node, start: end - m[1]!.length, end, text: m[1]! }
}

/** Replace `word` with `ns`. */
export function replaceWord(root: HTMLElement, word: Word, ns: Node[]): void {
  const range = root.ownerDocument.createRange()
  range.setStart(word.node, word.start)
  range.setEnd(word.node, word.end)
  insert(root, ns, range)
}
