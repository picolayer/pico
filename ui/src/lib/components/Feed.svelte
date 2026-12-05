<script lang="ts">
  import type { Exchange as X, Pico } from '../pico.svelte'
  import Exchange from './Exchange.svelte'

  let { pico, exchanges }: { pico: Pico; exchanges: X[] } = $props()
</script>

{#if exchanges.length > 0}
  <ol class="feed" aria-label="Conversation">
    {#each exchanges as x (x.id)}
      <li class="exchange"><Exchange {x} {pico} /></li>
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
