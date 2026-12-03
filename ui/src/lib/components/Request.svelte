<script lang="ts">
  import { CircleX } from '@lucide/svelte'
  import type { FeedItem, Monism } from '../monism.svelte'
  import Status from './Status.svelte'
  import TaskChips from './TaskChips.svelte'

  let { r, monism }: { r: Extract<FeedItem, { kind: 'said' }>; monism: Monism } = $props()

  const state = $derived(monism.stateOf(r))

  // Once it has ended, give it a moment to be seen, then let it go where it belongs.
  $effect(() => {
    const phase = state.phase
    if (phase === 'working' || phase === 'failed') return
    const t = setTimeout(() => monism.settle(r.id), monism.settleAfter[phase])
    return () => clearTimeout(t)
  })
</script>

<div class="request {state.phase}" data-testid="request" data-phase={state.phase}>
  <div class="line">
    <span class="text"
      >{#if r.context}<span class="re">{`re: ${r.context} · `}</span>{/if}{r.text}</span
    >
    {#if state.phase === 'working'}
      <Status kind={state.kind} detail={state.detail} />
    {:else if state.phase === 'failed'}
      <span class="error"><CircleX size={13} /> {state.error}</span>
    {/if}
  </div>
  {#if state.phase === 'tasks'}
    <TaskChips tasks={state.tasks} onopen={() => monism.showView('tasks', 'mouse')} />
  {:else if state.phase === 'card'}
    <TaskChips
      tasks={[]}
      cards={state.cards}
      onopen={() => {}}
      onopencard={(c) => {
        monism.showView('cards', 'mouse')
        monism.selectNote(c.id)
      }}
    />
  {:else if state.phase === 'reply'}
    <div class="reply">{state.text}</div>
  {/if}
</div>

<style>
  .request {
    display: grid;
    gap: 5px;
    padding: 6px 16px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
  }
  .text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
  }
  .re {
    color: var(--dim);
  }
  .error {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--red);
  }
  .reply {
    color: var(--text);
    white-space: pre-wrap;
  }
  /* Chips sit flush with the request text here, not indented as in history. */
  .request :global(.chips) {
    padding: 0;
  }
</style>
