<script lang="ts" module>
  export type Part = { text: string; url?: string; code?: boolean }

  /** `text` split into plain runs, `code` (shown as code, even if it holds a URL) and links. */
  export function parts(text: string): Part[] {
    const out: Part[] = []
    let at = 0
    for (const m of text.matchAll(/`([^`\n]+)`/g)) {
      const start = m.index ?? 0
      if (start > at) out.push(...linkParts(text.slice(at, start)))
      out.push({ text: m[1]!, code: true })
      at = start + m[0].length
    }
    if (at < text.length) out.push(...linkParts(text.slice(at)))
    return out
  }

  /** `[label](url)`, a bare http(s) URL (without the punctuation that ends its sentence), or a
   * link to GitHub, Linear, Jira, Slack or Better Stack written without its `https://`. */
  const LINK =
    /\[([^\]\n]+)\]\((https?:\/\/[^\s)]+)\)|(https?:\/\/[^\s<>"'`]+[^\s<>"'`.,;:!?)\]])|(?<![\w./])((?:www\.)?(?:github\.com|linear\.app|[\w-]+\.atlassian\.net|[\w-]+\.slack\.com|(?:[\w-]+\.)*console\.aws\.amazon\.com|(?:[\w-]+\.)?betterstack\.com|(?:[\w-]+\.)?betteruptime\.com)\/[^\s<>"'`]*[^\s<>"'`.,;:!?)\]])/g

  /** `text` split into plain runs and links. */
  export function linkParts(text: string): Part[] {
    const parts: Part[] = []
    let at = 0
    for (const m of text.matchAll(LINK)) {
      const start = m.index ?? 0
      if (start > at) parts.push({ text: text.slice(at, start) })
      const url = m[2] ?? m[3] ?? `https://${m[4]!}`
      parts.push({ text: m[1] ?? shown(url), url })
      at = start + m[0].length
    }
    if (at < text.length) parts.push({ text: text.slice(at) })
    return parts
  }

  /** Where links are in `text`: each one's span and URL (`https://` added when it was left out). */
  export function linkSpans(text: string): { start: number; end: number; url: string }[] {
    return [...text.matchAll(LINK)].map((m) => {
      const start = m.index ?? 0
      return { start, end: start + m[0].length, url: m[2] ?? m[3] ?? `https://${m[4]!}` }
    })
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
  import WebLink from './WebLink.svelte'
  import TaskChip from './TaskChip.svelte'

  // Text with its links clickable (whatever an agent can link to, you can go to in one click),
  // and `code` shown as code.
  let { text, onopen }: { text: string; onopen: (url: string) => void } = $props()

  const pieces = $derived(parts(text))
  const tasks = tasksHere()
</script>

{#snippet plain(text: string)}{#each taskParts(text, tasks) as t, k (k)}{#if 'task' in t}<TaskChip
        task={t.task}
        thread={tasks?.thread(t.task) ?? []}
      />{:else}{t.text}{/if}{/each}{/snippet}

{#each pieces as p, i (i)}{@const m = p.url ? mention(p.url) : null}{#if p.code}<code class="inline-code">{p.text}</code
    >{:else if p.url && m && (p.text === shownUrl(p.url) || p.text === p.url)}<Mention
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
    >{:else}{@render plain(p.text)}{/if}{/each}

<style>
  .inline-code {
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--hover);
    font-family: var(--mono);
    font-size: 0.92em;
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
