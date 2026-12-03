<script lang="ts">
  import { cubicIn } from 'svelte/easing'
  import type { Monism } from '../monism.svelte'
  import Request from './Request.svelte'

  let { monism, onopen }: { monism: Monism; onopen: (url: string) => void } = $props()

  /** A finished request flies to where it went: the tasks tab, or the card that answers it. */
  function leave(node: HTMLElement) {
    const phase = node.querySelector('[data-phase]')?.getAttribute('data-phase') ?? node.dataset.phase
    const target =
      phase === 'tasks'
        ? document.querySelector('[data-view="tasks"]')
        : phase === 'card'
          ? document.querySelector('[data-testid="card"][aria-selected="true"]')
          : null
    const from = node.getBoundingClientRect()
    const to = target?.getBoundingClientRect()
    const dx = to ? to.left + to.width / 2 - (from.left + from.width / 2) : 0
    const dy = to ? to.top + to.height / 2 - (from.top + from.height / 2) : 0
    return {
      duration: to ? 450 : 200,
      easing: cubicIn,
      css: (t: number, u: number) =>
        `transform: translate(${dx * u}px, ${dy * u}px) scale(${1 - 0.7 * u}); opacity: ${to ? 1 - 0.6 * u : t}`,
    }
  }
</script>

{#if monism.requests.length > 0}
  <section class="requests" aria-label="Requests">
    {#each monism.requests as r (r.id)}
      <div out:leave><Request {r} {monism} {onopen} /></div>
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
