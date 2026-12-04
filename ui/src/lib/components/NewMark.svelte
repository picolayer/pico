<script lang="ts" module>
  /** How a card you haven't opened yet is marked: a bell with a dot, or the "new" pill. The one
   * place to change it. */
  export const NEW_MARK: 'icon' | 'pill' = 'icon'
</script>

<script lang="ts">
  import { BellDot } from '@lucide/svelte'

  let { look = NEW_MARK }: { look?: 'icon' | 'pill' } = $props()
</script>

{#if look === 'pill'}
  <span class="new pill" role="img" aria-label="new" title="New: not opened yet">new</span>
{:else}
  <span class="new icon" role="img" aria-label="new" title="New: not opened yet"><BellDot size={14} /></span>
{/if}

<style>
  .new {
    flex: none;
    align-self: center;
    display: inline-flex;
    align-items: center;
  }
  .icon {
    color: var(--text);
  }
  .pill {
    padding: 0 8px;
    border-radius: 999px;
    background: var(--text);
    color: var(--panel);
    font: 600 10px/16px var(--sans);
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
</style>
