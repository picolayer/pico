<script lang="ts">
  import { ArrowDown, ArrowUp, Flame, TriangleAlert } from '@lucide/svelte'
  import type { PriorityIcon } from '../priorities'

  // A priority's mark: bars like a signal (more filled, more urgent), red for what's urgent.
  // `name` is what it says to a screen reader and in its tooltip; none, it's only drawn.
  let { icon, name = null, size = 14 }: { icon: PriorityIcon; name?: string | null; size?: number } = $props()

  const filled = $derived(icon === 'bars3' ? 3 : icon === 'bars2' ? 2 : icon === 'bars1' ? 1 : 0)
  /** The red ones: what's urgent. */
  const hot = $derived(icon === 'urgent' || icon === 'alert' || icon === 'flame')
</script>

{#if icon !== 'none'}
  <span
    class="priority"
    class:hot
    role={name ? 'img' : undefined}
    aria-label={name ?? undefined}
    aria-hidden={name ? undefined : 'true'}
    title={name ? `${name} priority` : undefined}
    style:width="{size}px"
    style:height="{size}px"
  >
    {#if icon === 'urgent'}
      <svg viewBox="0 0 14 14" width={size} height={size} aria-hidden="true">
        <rect x="1" y="1" width="12" height="12" rx="3" fill="var(--red)" />
        <rect x="6.25" y="3.5" width="1.5" height="4.75" rx="0.75" fill="var(--panel)" />
        <circle cx="7" cy="10.1" r="0.9" fill="var(--panel)" />
      </svg>
    {:else if icon === 'alert'}
      <TriangleAlert size={size} />
    {:else if icon === 'flame'}
      <Flame size={size} />
    {:else if icon === 'arrow-up'}
      <ArrowUp size={size} />
    {:else if icon === 'arrow-down'}
      <ArrowDown size={size} />
    {:else if icon === 'dot'}
      <svg viewBox="0 0 14 14" width={size} height={size} aria-hidden="true"><circle cx="7" cy="7" r="3" fill="currentColor" /></svg>
    {:else if icon === 'dashes'}
      <svg viewBox="0 0 14 14" width={size} height={size} aria-hidden="true">
        {#each [1.5, 5.75, 10] as x (x)}<rect {x} y="6.25" width="2.5" height="1.5" rx="0.5" fill="currentColor" />{/each}
      </svg>
    {:else}
      <svg viewBox="0 0 14 14" width={size} height={size} aria-hidden="true">
        {#each [0, 1, 2] as i (i)}
          <rect
            x={1.5 + i * 4}
            y={9 - i * 3}
            width="3"
            height={4 + i * 3}
            rx="0.75"
            fill={i < filled ? 'currentColor' : 'var(--border-strong)'}
          />
        {/each}
      </svg>
    {/if}
  </span>
{/if}

<style>
  .priority {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
  }
  .hot {
    color: var(--red);
  }
</style>
