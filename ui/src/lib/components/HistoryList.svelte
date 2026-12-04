<script lang="ts">
  import { CircleCheck, Layers, MessageSquareX, Send, SquareCheck, Workflow } from '@lucide/svelte'
  import type { HistoryItem } from '../api/types/HistoryItem'
  import { ago } from '../format'
  import ProjectChip from './ProjectChip.svelte'
  import DevId from './DevId.svelte'

  // What you handled, and how: cards put away and decisions made, newest first, by day. Each
  // opens in full (its checks, details, what the work did).
  let { items, now, onopen }: { items: HistoryItem[]; now: number; onopen: (item: HistoryItem) => void } = $props()

  const day = (iso: string) => {
    const d = new Date(iso)
    const today = new Date(now)
    const start = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime()
    const days = Math.round((start(today) - start(d)) / 86_400_000)
    if (days === 0) return 'Today'
    if (days === 1) return 'Yesterday'
    return d.toLocaleDateString([], { weekday: 'long', month: 'short', day: 'numeric' })
  }
  const days = $derived.by(() => {
    const out: { label: string; items: HistoryItem[] }[] = []
    for (const it of items) {
      const label = day(it.at)
      const last = out[out.length - 1]
      if (last?.label === label) last.items.push(it)
      else out.push({ label, items: [it] })
    }
    return out
  })
  const icon = (h: HistoryItem) =>
    h.key.startsWith('d')
      ? SquareCheck
      : h.outcome.startsWith('Sent')
        ? Send
        : h.outcome.startsWith('Not needed')
          ? MessageSquareX
          : h.outcome.startsWith('Started')
            ? Workflow
            : h.outcome.startsWith('Went on its own')
              ? Layers
              : CircleCheck
</script>

{#if items.length === 0}
  <div class="empty"><p>Nothing handled yet. Cards you finish and decisions you make show here.</p></div>
{:else}
  {#each days as d (d.label)}
    <section class="day" aria-label={d.label}>
      <h2>{d.label}</h2>
      <ul>
        {#each d.items as h (h.key)}
          {@const Icon = icon(h)}
          <li data-testid="handled">
            <button type="button" class="row" onclick={() => onopen(h)}>
              <span class="icon" aria-hidden="true"><Icon size={13} /></span>
              <span class="what">
                <span class="title">{h.title}</span>
                <span class="outcome">{h.outcome}</span>
              </span>
              {#if h.project}<ProjectChip name={h.project} />{/if}
              <DevId id={h.key} />
              <span class="when">{ago(h.at, now)}</span>
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
{/if}

<style>
  .empty {
    padding: 24px 16px;
    color: var(--dim);
    text-align: center;
  }
  h2 {
    margin: 10px 0 2px;
    padding: 0 16px;
    font: 500 12px var(--sans);
    color: var(--dim);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 8px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-width: 0;
    padding: 6px 8px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .row:hover {
    background: var(--hover);
  }
  .icon {
    flex: none;
    display: inline-flex;
    color: var(--dim);
  }
  .what {
    flex: 1;
    min-width: 0;
    display: grid;
  }
  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 500 13px var(--sans);
  }
  .outcome {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    font: 12px var(--sans);
  }
  .when {
    flex: none;
    color: var(--dim);
    font: 12px var(--sans);
  }
</style>
