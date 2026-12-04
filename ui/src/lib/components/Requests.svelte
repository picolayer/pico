<script lang="ts">
  import type { Monism } from '../monism.svelte'
  import Request from './Request.svelte'

  let { monism, onopen }: { monism: Monism; onopen: (url: string) => void } = $props()
</script>

{#if monism.requests.length > 0}
  <section class="requests" aria-label="Requests">
    <!-- Newest first, right under the prompt, like the cards. -->
    {#each [...monism.requests].reverse() as r (r.id)}
      <!-- A finished request just goes: no flying to where it went, which was abrupt and confusing. -->
      <Request {r} {monism} {onopen} />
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
