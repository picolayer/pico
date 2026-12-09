<script lang="ts">
  import { CircleCheck, Layers, MessageSquareX, Search, Send, SquareCheck, Workflow } from '@lucide/svelte'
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
  // Find something: every word in its title, project or what became of it.
  let query = $state('')
  const words = $derived(query.toLowerCase().split(/\s+/).filter(Boolean))
  const shown = $derived(
    words.length === 0
      ? items
      : items.filter((it) => {
          const text = [it.title, it.project ?? '', it.outcome].join(' ').toLowerCase()
          return words.every((w) => text.includes(w))
        }),
  )
  const days = $derived.by(() => {
    const out: { label: string; items: HistoryItem[] }[] = []
    for (const it of shown) {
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
  <label class="find">
    <Search size={13} aria-hidden="true" />
    <input
      type="search"
      placeholder="Find in history"
      aria-label="Find in history"
      bind:value={query}
      onkeydown={(e) => {
        // Typing here is the search: the panel's keys stay out of it; esc leaves it.
        if (e.key === 'Escape') {
          if (query) query = ''
          else (e.currentTarget as HTMLInputElement).blur()
        }
        e.stopPropagation()
      }}
    />
  </label>
  {#if shown.length === 0}
    <div class="empty"><p>Nothing you handled matches “{query.trim()}”.</p></div>
  {/if}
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
  .find {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 4px 16px 8px;
    padding: 0 10px;
    height: var(--pill-h);
    border: 1px solid var(--border);
    border-radius: 999px;
    color: var(--dim);
  }
  .find input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
    font: 12px var(--sans);
  }
  .find input::-webkit-search-cancel-button {
    display: none;
  }
</style>
