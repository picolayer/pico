<script lang="ts" module>
  /** The most lines a long message shows until you ask for all of it. */
  export const LINES = 8

  /** Longer than `lines` lines, by its line breaks or its length (what wraps at the panel's width
   * is measured once it's drawn). */
  export function long(text: string, lines = LINES): boolean {
    return text.split('\n').length > lines || text.length > lines * 110
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte'

  // A message someone wrote (a Slack message a card answers): its first lines, and a button for
  // the rest, so a long one doesn't push everything else out of the panel.
  let { text, lines = LINES, children }: { text: string; lines?: number; children: Snippet } = $props()

  let box = $state<HTMLElement>()
  let whole = $state(false)
  /** It doesn't fit in its lines at this width. */
  let overflows = $state(false)
  const more = $derived(whole || overflows || long(text, lines))

  $effect(() => {
    const el = box
    if (!el || whole) return
    const measure = () => (overflows = el.scrollHeight > el.clientHeight + 1)
    measure()
    const watch = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(measure)
    watch?.observe(el)
    return () => watch?.disconnect()
  })
</script>

<!-- Tight: the text keeps its line breaks, so any space here would show. -->
<div class="text" class:clamped={!whole} style:--lines={lines} bind:this={box} data-testid="long-text">{@render children()}</div>
{#if more}
  <button
    type="button"
    class="more"
    aria-expanded={whole}
    onclick={(e) => {
      e.stopPropagation()
      whole = !whole
    }}>{whole ? 'Show less' : 'Show the whole message'}</button
  >
{/if}

<style>
  .text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .clamped {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: var(--lines);
    line-clamp: var(--lines);
    overflow: hidden;
  }
  .more {
    justify-self: start;
    padding: 2px 0;
    border: 0;
    background: none;
    color: var(--dim);
    font: 12px var(--sans);
    cursor: pointer;
  }
  .more:hover {
    color: var(--text);
    text-decoration: underline;
    text-underline-offset: 2px;
  }
</style>
