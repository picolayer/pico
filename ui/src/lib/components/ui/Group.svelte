<script lang="ts">
  import type { Snippet } from 'svelte'

  // A group of settings (docs/ui.md, Settings): a heading, its rows in one rounded box, and a hint
  // under it. `aside` sits at the heading's right (a status, say).
  let {
    title,
    hint,
    aside,
    label,
    children,
  }: {
    title?: string
    hint?: string
    aside?: Snippet
    /** What it's called for screen readers when it has no title. */
    label?: string
    children: Snippet
  } = $props()
</script>

<section class="group" aria-label={title ?? label}>
  {#if title || aside}
    <div class="head">
      {#if title}<h3>{title}</h3>{/if}
      {#if aside}<span class="aside">{@render aside()}</span>{/if}
    </div>
  {/if}
  <div class="box">{@render children()}</div>
  {#if hint}<p class="hint">{hint}</p>{/if}
</section>

<style>
  .group {
    margin: 0 0 18px;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    margin: 0 2px 7px;
  }
  h3 {
    margin: 0;
    color: var(--text);
    font: 600 13px var(--sans);
  }
  .aside {
    min-width: 0;
    color: var(--dim);
    font-size: 12px;
  }
  .box {
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--group);
  }
  .hint {
    margin: 7px 2px 0;
    color: var(--dim);
    font-size: 12px;
    line-height: 1.45;
  }
</style>
