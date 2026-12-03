<script lang="ts">
  import { ChevronRight } from '@lucide/svelte'
  import type { Snippet } from 'svelte'

  // A section that's one line until you open it: "Checks ✓ 6 ✗ 1 ›".
  let { title, summary, children }: { title: string; summary?: Snippet; children: Snippet } = $props()
  let open = $state(false)
</script>

<div class="disclosure">
  <button
    type="button"
    class="head"
    aria-expanded={open}
    onclick={(e) => {
      e.stopPropagation()
      open = !open
    }}
  >
    <span class="chevron" class:down={open}><ChevronRight size={12} /></span>
    <span class="title">{title}</span>
    {#if summary}<span class="summary">{@render summary()}</span>{/if}
  </button>
  {#if open}<div class="body">{@render children()}</div>{/if}
</div>

<style>
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 0;
    border: 0;
    background: none;
    color: var(--muted);
    font: inherit;
    cursor: pointer;
  }
  .head:hover .title {
    color: var(--text);
  }
  .chevron {
    display: inline-flex;
    color: var(--dim);
    transition: transform 0.12s;
  }
  .chevron.down {
    transform: rotate(90deg);
  }
  .summary {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--dim);
  }
  .body {
    padding: 4px 0 4px 20px;
  }
</style>
