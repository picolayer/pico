<script lang="ts">
  import { Bell, CircleDot, ExternalLink, SquareCheck } from '@lucide/svelte'
  import type { ThreadEntry } from '../api/types/ThreadEntry'
  import { ago } from '../format'
  import { entryKey } from '../threads'
  import Linked from './Linked.svelte'
  import { STATUS, statusIcon } from './TaskChip.svelte'

  // A thread's entries in the order they happened, down a rail: what you said, what came from
  // Slack, what Pico said, the work and the cards. Work and cards open; the one you're on is
  // marked.
  let {
    entries,
    current = null,
    now,
    onopenkey,
    onopen,
  }: {
    entries: ThreadEntry[]
    /** The card or decision you came from (`c5`). */
    current?: string | null
    now: number
    /** Open a card, decision or task by its key. */
    onopenkey: (key: string, title: string) => void
    onopen: (url: string) => void
  } = $props()
</script>

<ol class="thread">
  {#each entries as e, i (i)}
    {@const key = entryKey(e)}
    <li class={e.type} class:current={key !== null && key === current} data-testid="thread-entry">
      {#if e.type === 'you'}
        <span class="who">You</span>
        <p class="text"><Linked text={e.text} {onopen} /></p>
      {:else if e.type === 'pico'}
        <span class="who">Pico</span>
        <p class="text"><Linked text={e.text} {onopen} /></p>
      {:else if e.type === 'slack'}
        <span class="who"
          >{e.from} <span class="dim">· {e.place}</span>{#if e.url}<button
              type="button"
              class="out"
              aria-label="Open in Slack"
              title="Open in Slack"
              onclick={() => onopen(e.url!)}><ExternalLink size={11} /></button
            >{/if}</span
        >
        <p class="text"><Linked text={e.text} {onopen} /></p>
      {:else if e.type === 'task'}
        {@const Icon = statusIcon(e.status)}
        <button type="button" class="item" onclick={() => onopenkey(`t${e.task_id}`, e.title)}>
          <span class="icon {e.status}"><Icon size={13} /></span>
          <span class="what"
            ><span class="title">{e.title}</span>{' '}<span class="sub">{e.summary ?? STATUS[e.status]}</span></span
          >
        </button>
      {:else if e.type === 'card'}
        <button type="button" class="item" onclick={() => onopenkey(e.key, e.title)} disabled={e.key === current}>
          <span class="icon" class:up={e.outcome === null}
            >{#if e.key.startsWith('d')}<SquareCheck size={13} />{:else}<CircleDot size={13} />{/if}</span
          >
          <span class="what"
            ><span class="title">{e.title}</span>{' '}{#if e.outcome}<span class="sub">{e.outcome}</span>{:else}<span
                class="sub badge">{e.key === current ? 'this one' : 'up now'}</span
              >{/if}</span
          >
        </button>
      {:else}
        <span class="note"><Bell size={11} /> {e.text}</span>
      {/if}
      <span class="when">{ago(e.at, now)}</span>
    </li>
  {/each}
</ol>

<style>
  .thread {
    list-style: none;
    margin: 0;
    padding: 0 0 0 10px;
    border-left: 1px solid var(--border);
  }
  li {
    position: relative;
    display: grid;
    grid-template-columns: 1fr auto;
    column-gap: 8px;
    padding: 5px 0 5px 10px;
    font: 12.5px/1.45 var(--sans);
  }
  /* A dot on the rail for each. */
  li::before {
    content: '';
    position: absolute;
    left: -14px;
    top: 11px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--panel);
    border: 1px solid var(--border-strong);
  }
  li.you::before,
  li.current::before {
    background: var(--accent);
    border-color: var(--accent);
  }
  li.current {
    background: color-mix(in srgb, var(--accent) 8%, transparent);
    border-radius: 6px;
  }
  .who {
    grid-column: 1;
    color: var(--muted);
    font-weight: 600;
    font-size: 11.5px;
  }
  .dim {
    color: var(--dim);
    font-weight: 400;
  }
  .text {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--text);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .pico .text {
    color: var(--muted);
  }
  .when {
    grid-column: 2;
    grid-row: 1;
    color: var(--dim);
    font-size: 11.5px;
  }
  .item {
    grid-column: 1;
    display: flex;
    align-items: flex-start;
    gap: 7px;
    min-width: 0;
    margin: -2px -6px;
    padding: 2px 6px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .item:not(:disabled):hover {
    background: var(--hover);
  }
  .item:disabled {
    cursor: default;
  }
  .icon {
    flex: none;
    display: inline-flex;
    padding-top: 2px;
    color: var(--dim);
  }
  .icon.up,
  .icon.running,
  .icon.starting {
    color: var(--accent);
  }
  .icon.blocked,
  .icon.failed {
    color: var(--red);
  }
  .what {
    display: grid;
    min-width: 0;
  }
  .title {
    font-weight: 500;
    overflow-wrap: anywhere;
  }
  .sub {
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .badge {
    justify-self: start;
    color: var(--accent);
    font-weight: 500;
  }
  .note {
    grid-column: 1;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--dim);
  }
  .out {
    display: inline-flex;
    margin-left: 4px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--dim);
    vertical-align: -1px;
  }
  .out:hover {
    color: var(--text);
  }
</style>
