<script lang="ts">
  import { LoaderCircle, Search } from '@lucide/svelte'
  import type { ThreadSummary } from '../api/types/ThreadSummary'
  import { ago } from '../format'
  import type { ThreadFilter } from '../pico.svelte'
  import { THREAD_FILTERS, listed } from '../threads'
  import Mark from './Mark.svelte'
  import PersonPill from './PersonPill.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import DevId from './DevId.svelte'

  // Every thread, the one with the newest activity first: what it's about, how it stands (up for
  // you, at work, done) and what happened last. Each opens in full.
  let {
    threads,
    filter,
    now,
    onfilter,
    onopen,
    onlink,
  }: {
    /** Null until they've loaded. */
    threads: ThreadSummary[] | null
    filter: ThreadFilter
    now: number
    onfilter: (filter: ThreadFilter) => void
    onopen: (thread: ThreadSummary) => void
    /** Open a link (the person's Slack). */
    onlink: (url: string) => void
  } = $props()

  let query = $state('')
  const words = $derived(query.toLowerCase().split(/\s+/).filter(Boolean))
  const all = $derived(threads ?? [])
  const shown = $derived(all.filter((t) => listed(t, filter, words)))
  const counts = $derived(Object.fromEntries(THREAD_FILTERS.map((f) => [f.value, all.filter((t) => listed(t, f.value)).length])))
  const STATE = { needs_you: 'needs you', working: 'working', done: 'done' } as const
</script>

<div class="bar">
  <div class="filters" role="radiogroup" aria-label="Show">
    {#each THREAD_FILTERS as f (f.value)}
      <button
        type="button"
        role="radio"
        class="filter"
        aria-checked={filter === f.value}
        title={f.title}
        onclick={() => onfilter(f.value)}>{f.label}{#if f.value === 'needs_you' || f.value === 'working'}{#if counts[f.value]}<span
              class="n">{counts[f.value]}</span
            >{/if}{/if}</button
      >
    {/each}
  </div>
  <label class="find">
    <Search size={13} aria-hidden="true" />
    <input
      type="search"
      placeholder="Find a thread"
      aria-label="Find a thread"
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
</div>

{#if threads === null}
  <div class="empty"><p><LoaderCircle size={12} /> loading threads…</p></div>
{:else if threads.length === 0}
  <div class="empty"><p>No threads yet. What you ask, and what comes in for you, starts one.</p></div>
{:else if shown.length === 0}
  <div class="empty">
    <p>{words.length ? `No thread has “${query.trim()}”.` : 'None right now.'}</p>
  </div>
{:else}
  <ul aria-label="Threads">
    {#each shown as t (t.key)}
      <li data-testid="thread">
        <div class="row {t.state}">
          <button type="button" class="open" onclick={() => onopen(t)} aria-label="{t.title}, {STATE[t.state]}">
            <span class="mark" title={STATE[t.state]}
              ><Mark motion={t.state === 'working' ? 'orbit' : t.state === 'needs_you' ? 'pulse' : 'still'} size={13} /></span
            >
            <span class="what">
              <span class="title">{t.title}</span>
              <span class="latest">{t.latest}</span>
            </span>
          </button>
          {#if t.with}<PersonPill name={t.with} onopen={onlink} />{/if}
          {#if t.project}<ProjectChip name={t.project} />{/if}
          <DevId id={t.key} />
          <span class="when">{ago(t.updated_at, now)}</span>
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 4px 16px 6px;
    flex-wrap: wrap;
  }
  .filters {
    display: flex;
    gap: 2px;
    flex-wrap: wrap;
  }
  .filter {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: var(--pill-h);
    padding: 0 9px;
    border: 1px solid transparent;
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: 500 12px var(--sans);
  }
  .filter:hover {
    background: var(--hover);
  }
  .filter[aria-checked='true'] {
    border-color: var(--border-strong);
    color: var(--text);
  }
  .n {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
  }
  .find {
    flex: 1;
    min-width: 120px;
    display: flex;
    align-items: center;
    gap: 6px;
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
  .empty {
    padding: 24px 16px;
    color: var(--dim);
    text-align: center;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 8px 8px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 0 8px 0 0;
    border-radius: 8px;
  }
  .row:hover {
    background: var(--hover);
  }
  .open {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding: 6px 0 6px 8px;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .mark {
    flex: none;
    display: inline-flex;
  }
  .row.done .mark {
    opacity: 0.45;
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
  .row.done .title {
    color: var(--muted);
  }
  .latest {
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
