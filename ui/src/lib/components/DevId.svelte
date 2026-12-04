<script lang="ts">
  import { dev } from '../dev.svelte'

  // An id, in developer mode only: `c95`, `d12`, `t58`. One click selects it, to copy.
  let { id }: { id: string } = $props()
</script>

{#if dev.on}<span class="dev-id" data-testid="dev-id" title="{id} (developer mode)">{id}</span>{/if}

<style>
  .dev-id {
    flex: none;
    color: var(--dim);
    font: 11px var(--mono);
    user-select: all;
    -webkit-user-select: all;
  }
</style>
