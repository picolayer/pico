<script lang="ts">
  import { CircleCheck, CircleHelp, CircleMinus, CirclePause, CircleX, CornerDownRight, SquareStack, TriangleAlert } from '@lucide/svelte'
  import type { Card } from '../api/types/Card'
  import type { TaskLine } from '../api/types/TaskLine'
  import Mark from './Mark.svelte'

  let {
    tasks,
    cards = [],
    onopen,
    onopencard = () => {},
  }: { tasks: TaskLine[]; cards?: Card[]; onopen: (task: TaskLine) => void; onopencard?: (card: Card) => void } = $props()

  // Each state its own mark, as the t24 pill and the iPhone have them: only work going on moves;
  // paused isn't running, blocked isn't failed, waiting on you isn't waiting its turn.
  const state = (t: TaskLine) =>
    ({
      starting: 'working',
      running: 'working',
      idle: 'paused',
      awaiting_decision: 'asking',
      queued: 'paused',
      done: 'done',
      blocked: 'blocked',
      failed: 'failed',
      stopped: 'stopped',
    })[t.status]
</script>

<!-- What this message led to: the cards answering it, and each task handed off with its live state. -->
<div class="chips">
  {#each cards as c (c.id)}
    <button
      type="button"
      class="chip card {c.tone}"
      title="c{c.id}"
      onclick={(e) => {
        e.stopPropagation()
        onopencard(c)
      }}
    >
      <CornerDownRight size={12} class="arrow" />
      <span class="state" aria-label="card">
        {#if c.tone === 'done'}<CircleCheck size={13} />{:else if c.tone === 'alert'}<TriangleAlert size={13} />{:else}<SquareStack size={13} />{/if}
      </span>
      <span class="title">{c.title}</span>
    </button>
  {/each}
  {#each tasks as t (t.task_id)}
    <button
      type="button"
      class="chip {state(t)}"
      title="t{t.task_id}: {t.status.replace('_', ' ')}"
      onclick={(e) => {
        e.stopPropagation()
        onopen(t)
      }}
    >
      <CornerDownRight size={12} class="arrow" />
      <span class="state" aria-label={t.status.replace('_', ' ')}>
        {#if state(t) === 'done'}<CircleCheck size={13} />
        {:else if state(t) === 'blocked'}<TriangleAlert size={13} />
        {:else if state(t) === 'failed'}<CircleX size={13} />
        {:else if state(t) === 'asking'}<CircleHelp size={13} />
        {:else if state(t) === 'paused'}<CirclePause size={13} />
        {:else if state(t) === 'stopped'}<CircleMinus size={13} />
        {:else}<Mark motion="orbit" />{/if}
      </span>
      <span class="title">{t.title}</span>
    </button>
  {/each}
</div>

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 0 16px 0 calc(16px + 2ch);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    padding: 3px 9px 3px 7px;
    border: 1px solid var(--border-strong);
    border-radius: 7px;
    background: var(--panel);
    color: var(--text);
    font: 12px var(--sans);
  }
  .chip:hover {
    border-color: var(--muted);
  }
  .chip :global(.arrow) {
    color: var(--dim);
  }
  .state {
    display: inline-flex;
  }
  .done .state {
    color: var(--green);
  }
  .card .state {
    color: var(--accent);
  }
  .card.done .state {
    color: var(--green);
  }
  .card.alert .state {
    color: var(--red);
  }
  .blocked .state,
  .failed .state {
    color: var(--red);
  }
  .paused .state,
  .stopped .state {
    color: var(--muted);
  }
  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
