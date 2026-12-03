<script lang="ts" module>
  export type Part = { text: string; url?: string }

  /** `[label](url)`, or a bare http(s) URL (without the punctuation that ends its sentence). */
  const LINK = /\[([^\]\n]+)\]\((https?:\/\/[^\s)]+)\)|(https?:\/\/[^\s<>"'`]+[^\s<>"'`.,;:!?)\]])/g

  /** `text` split into plain runs and links. */
  export function linkParts(text: string): Part[] {
    const parts: Part[] = []
    let at = 0
    for (const m of text.matchAll(LINK)) {
      const start = m.index ?? 0
      if (start > at) parts.push({ text: text.slice(at, start) })
      const url = m[2] ?? m[3]!
      parts.push({ text: m[1] ?? shown(url), url })
      at = start + m[0].length
    }
    if (at < text.length) parts.push({ text: text.slice(at) })
    return parts
  }

  /** A URL as shown: no scheme or `www.`, and long ones keep their start and end. */
  function shown(url: string): string {
    const bare = url.replace(/^https?:\/\/(www\.)?/, '').replace(/\/$/, '')
    return bare.length > 64 ? `${bare.slice(0, 36)}…${bare.slice(-24)}` : bare
  }
</script>

<script lang="ts">
  // Text with its links clickable: whatever an agent can link to, you can go to in one click.
  let { text, onopen }: { text: string; onopen: (url: string) => void } = $props()

  const parts = $derived(linkParts(text))
</script>

{#each parts as p, i (i)}{#if p.url}<a
      class="inline-link"
      href={p.url}
      title={p.url}
      onclick={(e) => {
        e.preventDefault()
        e.stopPropagation()
        onopen(p.url ?? '')
      }}>{p.text}</a
    >{:else}{p.text}{/if}{/each}

<style>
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
