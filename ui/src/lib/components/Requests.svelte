<script lang="ts">
  import type { Pico } from '../pico.svelte'
  import Request from './Request.svelte'

  let { pico, onopen }: { pico: Pico; onopen: (url: string) => void } = $props()
</script>

{#if pico.requests.length > 0}
  <section class="requests" aria-label="Requests">
    <!-- Newest first, right under the prompt, like the cards. -->
    {#each [...pico.requests].reverse() as r (r.id)}
      <!-- A finished request just goes: no flying to where it went, which was abrupt and confusing. -->
      <Request {r} {pico} {onopen} />
    {/each}
  </section>
{/if}

<style>
  .requests {
    flex: none;
    padding: 4px 0;
    border-bottom: 1px solid var(--border);
  }
</style>
