<script lang="ts" module>
  export type Part = {
    text: string
    url?: string
    code?: boolean
    /** A code block (```…```), on lines of its own. */
    block?: boolean
    bold?: boolean
    italic?: boolean
    strike?: boolean
  }

  /** Emphasis as Slack writes it (`*bold*`, `_italic_`, `~struck~`) and as Markdown does
   * (`**bold**`, `~~struck~~`). Only around words: a `*`, `_` or `~` inside one (snake_case,
   * 2*3) stays as it is, and so does one with a space inside the mark (`2 * 3`). */
  const EMPHASIS =
    /(?<![\w*])(\*\*|\*)(?=[^\s*])([^\n]*?[^\s*])\1(?![\w*])|(?<![\w_])_(?=[^\s_])([^\n]*?[^\s_])_(?![\w_])|(?<![\w~])(~~|~)(?=[^\s~])([^\n]*?[^\s~])\4(?![\w~])/g
  const BOLD = 1
  const ITALIC = 2
  const STRIKE = 4
  /** A mark of emphasis, not shown. */
  const MARK = 8

  /** `text` split into plain runs, `code` (shown as code, even if it holds a URL) and links,
   * each bold, italic or struck through as it's marked. */
  export function parts(text: string): Part[] {
    // A ```block``` (Slack's code block, on its lines or in the middle of one), then `code` outside
    // them. A block's `start..<end` takes in the line breaks around it (it's a block of its own);
    // `from..<to` is what it shows.
    const blocks = [...text.matchAll(/```\n?([\s\S]*?[^`\n][\s\S]*?)\n?```/g)].map((m) => {
      const at = m.index ?? 0
      const start = text[at - 1] === '\n' ? at - 1 : at
      const end = text[at + m[0].length] === '\n' ? at + m[0].length + 1 : at + m[0].length
      return { start, end, from: at, to: at + m[0].length, inner: m[1]!, block: true }
    })
    const inBlock = (i: number) => blocks.some((b) => i >= b.start && i < b.end)
    const spans = [...text.matchAll(/`([^`\n]+)`/g)]
      .filter((m) => !inBlock(m.index ?? 0))
      .map((m) => {
        const start = m.index ?? 0
        const end = start + m[0].length
        return { start, end, from: start, to: end, inner: m[1]!, block: false }
      })
    const codes = [...blocks, ...spans].sort((a, b) => a.start - b.start)
    // Where emphasis can be: not inside code or a link (a URL's `_` isn't emphasis), though it
    // can be around them.
    let masked = text
    const mask = (start: number, end: number) => {
      masked = masked.slice(0, start) + 'x'.repeat(end - start) + masked.slice(end)
    }
    for (const c of codes) mask(c.from + 1, c.to - 1)
    for (const l of linkSpans(masked)) mask(l.start, l.end)
    const style = new Array<number>(text.length).fill(0)
    for (const m of masked.matchAll(EMPHASIS)) {
      const start = m.index ?? 0
      const end = start + m[0].length
      const [bit, mark] = m[1] ? [BOLD, m[1].length] : m[3] !== undefined ? [ITALIC, 1] : [STRIKE, m[4]!.length]
      for (let i = start; i < end; i++) style[i]! |= i < start + mark || i >= end - mark ? MARK : bit
    }
    const styled = (s: number): Pick<Part, 'bold' | 'italic' | 'strike'> => ({
      ...(s & BOLD ? { bold: true } : {}),
      ...(s & ITALIC ? { italic: true } : {}),
      ...(s & STRIKE ? { strike: true } : {}),
    })
    const out: Part[] = []
    /** `text[from..<to]`, outside code: runs of the same emphasis, without their marks. */
    const runs = (from: number, to: number) => {
      let run = ''
      let now = 0
      const flush = () => {
        if (run) out.push(...linkParts(run).map((p) => ({ ...p, ...styled(now) })))
        run = ''
      }
      for (let i = from; i < to; i++) {
        const s = style[i]!
        if (s & MARK) continue
        if (s !== now) {
          flush()
          now = s
        }
        run += text[i]
      }
      flush()
    }
    let at = 0
    for (const c of codes) {
      runs(at, c.start)
      out.push(
        c.block ? { text: c.inner, code: true, block: true } : { text: c.inner, code: true, ...styled(style[c.from + 1]!) },
      )
      at = c.end
    }
    runs(at, text.length)
    return out
  }

  /** `[label](url)` (a page, a `mailto:` or a `tel:`), a bare http(s) URL (without the punctuation
   * that ends its sentence), a link to GitHub, Linear, Jira, Slack or Better Stack written without
   * its `https://`, or a phone number written with its country code (`+44 7700 900123`). Never
   * ending in a `*` (Slack's bold around it). */
  const LINK =
    /\[([^\]\n]+)\]\(((?:https?:\/\/|mailto:|tel:)[^\s)]+)\)|(https?:\/\/[^\s<>"'`]+[^\s<>"'`.,;:!?)\]*])|(?<![\w./])((?:www\.)?(?:github\.com|linear\.app|[\w-]+\.atlassian\.net|[\w-]+\.slack\.com|(?:[\w-]+\.)*console\.aws\.amazon\.com|(?:[\w-]+\.)?betterstack\.com|(?:[\w-]+\.)?betteruptime\.com)\/[^\s<>"'`]*[^\s<>"'`.,;:!?)\]*])|(?<![\w+:/=])(\+\d[\d ().-]{6,18}\d)(?!\d)/g

  /** `text` split into plain runs and links. */
  export function linkParts(text: string): Part[] {
    const parts: Part[] = []
    let at = 0
    for (const m of text.matchAll(LINK)) {
      const url = urlOf(m)
      if (!url) continue
      const start = m.index ?? 0
      if (start > at) parts.push({ text: text.slice(at, start) })
      parts.push({ text: m[1] ?? m[5] ?? shown(url), url })
      at = start + m[0].length
    }
    if (at < text.length) parts.push({ text: text.slice(at) })
    return parts
  }

  /** Where links are in `text`: each one's span and URL (`https://` added when it was left out). */
  export function linkSpans(text: string): { start: number; end: number; url: string }[] {
    return [...text.matchAll(LINK)].flatMap((m) => {
      const url = urlOf(m)
      const start = m.index ?? 0
      return url ? [{ start, end: start + m[0].length, url }] : []
    })
  }

  /** Where a match of LINK goes; null for what only looks like a phone number (too few digits). */
  function urlOf(m: RegExpMatchArray): string | null {
    if (m[5] !== undefined) {
      const digits = m[5].replace(/\D/g, '')
      return digits.length >= 8 ? `tel:+${digits}` : null
    }
    return m[2] ?? m[3] ?? `https://${m[4]!}`
  }

  /** A URL as shown: no scheme or `www.`, and long ones keep their start and end. */
  export function shownUrl(url: string): string {
    return shown(url)
  }

  function shown(url: string): string {
    const bare = url.replace(/^https?:\/\/(www\.)?/, '').replace(/\/$/, '')
    return bare.length > 64 ? `${bare.slice(0, 36)}…${bare.slice(-24)}` : bare
  }
</script>

<script lang="ts">
  import { mention } from '../mentions'
  import { taskParts, tasksHere } from '../taskref'
  import Mention from './Mention.svelte'
  import PhoneNumber from './PhoneNumber.svelte'
  import WebLink from './WebLink.svelte'
  import TaskChip from './TaskChip.svelte'

  // Text with its links clickable (whatever an agent can link to, you can go to in one click),
  // `code` shown as code, and bold, italic and struck-through text (Slack's `*bold*` too) as such.
  let { text, onopen }: { text: string; onopen: (url: string) => void } = $props()

  const pieces = $derived(parts(text))
  const tasks = tasksHere()
</script>

{#snippet plain(text: string)}{#each taskParts(text, tasks) as t, k (k)}{#if 'task' in t}<TaskChip
        task={t.task}
        thread={tasks?.thread(t.task) ?? []}
      />{:else}{t.text}{/if}{/each}{/snippet}

{#snippet piece(p: Part)}{@const m = p.url ? mention(p.url) : null}{#if p.block}<code class="code-block">{p.text}</code
    >{:else if p.code}<code class="inline-code">{p.text}</code
    >{:else if p.url?.startsWith('tel:')}<PhoneNumber text={p.text} url={p.url} {onopen} />{:else if p.url && m && (p.text === shownUrl(p.url) || p.text === p.url)}<Mention
      {m}
      url={p.url}
      {onopen}
    />{:else if p.url && (p.text === shownUrl(p.url) || p.text === p.url)}<WebLink url={p.url} text={p.text} {onopen} />{:else if p.url}<a
      class="inline-link"
      href={p.url}
      title={p.url}
      onclick={(e) => {
        e.preventDefault()
        e.stopPropagation()
        onopen(p.url ?? '')
      }}>{p.text}</a
    >{:else}{@render plain(p.text)}{/if}{/snippet}

{#each pieces as p, i (i)}{#if p.bold || p.italic || p.strike}<span class:bold={p.bold} class:italic={p.italic} class:strike={p.strike}
      >{@render piece(p)}</span
    >{:else}{@render piece(p)}{/if}{/each}

<style>
  .bold {
    font-weight: 600;
  }
  .italic {
    font-style: italic;
  }
  .strike {
    text-decoration: line-through;
  }
  .inline-code {
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--hover);
    font-family: var(--mono);
    font-size: 0.92em;
    overflow-wrap: anywhere;
  }
  /* Slack's code block: on lines of its own, its line breaks kept, long lines wrapping. */
  .code-block {
    display: block;
    margin: 4px 0;
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--hover);
    font-family: var(--mono);
    font-size: 0.88em;
    line-height: 1.45;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .inline-link {
    color: inherit;
    text-decoration: underline;
    text-decoration-color: var(--dim);
    text-underline-offset: 2px;
    overflow-wrap: anywhere;
  }
  .inline-link:hover {
    color: var(--text);
    text-decoration-color: var(--text);
  }
</style>
