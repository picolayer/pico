<script lang="ts">
  import type { Exchange as X, Monism } from '../monism.svelte'
  import Exchange from './Exchange.svelte'

  let { monism, exchanges }: { monism: Monism; exchanges: X[] } = $props()
</script>

{#if exchanges.length > 0}
  <ol class="feed" aria-label="Conversation">
    {#each exchanges as x (x.id)}
      <li class="exchange"><Exchange {x} {monism} /></li>
    {/each}
  </ol>
{/if}

<style>
  .feed {
    list-style: none;
    margin: 0;
    padding: 4px 0 0;
    display: grid;
    gap: 10px;
  }
  .exchange {
    display: grid;
    gap: 6px;
  }
</style>
