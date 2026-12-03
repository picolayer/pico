<script lang="ts">
  import { Folder, FolderOpen } from '@lucide/svelte'
  import type { Visual } from '../api/types/Visual'
  import { drawTree } from '../visual'
  import Facts from './Facts.svelte'

  let { visual }: { visual: Visual } = $props()
</script>

{#if visual.type === 'tree'}
  <ul class="tree" aria-label="Tree">
    {#each drawTree(visual.rows) as row, i (i)}
      <li>
        <span class="guides" aria-hidden="true">{row.guides}</span>
        <span class="icon" aria-hidden="true">
          {#if row.parent}<FolderOpen size={13} />{:else}<Folder size={13} />{/if}
        </span>
        <span class="label {row.tone ?? ''}">{row.label}</span>
        {#if row.note}<span class="note">{row.note}</span>{/if}
      </li>
    {/each}
  </ul>
{:else}
  <Facts facts={visual.facts} />
{/if}

<style>
  /* A file tree reads like `tree` output: monospace, so the guides line up. */
  .tree {
    list-style: none;
    margin: 0;
    padding: 0;
    font: 12px var(--mono);
  }
  li {
    display: flex;
    align-items: center;
    white-space: pre;
    line-height: 1.6;
  }
  .guides {
    color: var(--dim);
  }
  .icon {
    display: inline-flex;
    margin-right: 6px;
    color: var(--accent);
  }
  .label {
    color: var(--text);
  }
  .label.warn {
    color: var(--yellow);
  }
  .label.bad {
    color: var(--red);
  }
  .note {
    margin-left: 12px;
    color: var(--dim);
    font: 12px var(--sans);
  }
</style>
