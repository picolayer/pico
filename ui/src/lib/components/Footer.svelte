<script lang="ts">
  import { OctagonX } from '@lucide/svelte'
  import { Button } from 'bits-ui'
  import { MOD } from '../format'
  import Keys from './Keys.svelte'
  import { type Monism, type View, VIEWS } from '../monism.svelte'

  let { monism, desktop }: { monism: Monism; desktop: boolean } = $props()

  const label = $derived({ connecting: 'connecting', live: 'live', offline: 'offline', unauthorized: 'signed out' }[monism.status])
  const count = $derived<Record<View, number | null>>({
    cards: monism.items.length,
    tasks: monism.brief.in_progress.length + monism.brief.blocked.length,
    history: null,
  })
  const selectedIsCard = $derived(monism.currentItem?.kind === 'note')

  // The tasks tab bumps when work lands in it.
  let bump = $state(false)
  let lastTasks = 0
  $effect(() => {
    const n = monism.brief.in_progress.length + monism.brief.done.length + monism.brief.blocked.length
    if (n > lastTasks && lastTasks > 0) {
      bump = true
      setTimeout(() => (bump = false), 700)
    }
    lastTasks = n
  })
</script>

<footer>
  <nav class="views" aria-label="Views">
    {#each VIEWS as view (view)}
      <button
        type="button"
        class="view"
        data-view={view}
        class:bump={view === 'tasks' && bump}
        class:active={monism.view === view}
        aria-pressed={monism.view === view}
        onclick={() => monism.showView(view, 'mouse')}
      >
        {view}{#if count[view]}<span class="count">{count[view]}</span>{/if}
      </button>
    {/each}
    <span class="hint"><Keys keys={['tab']} /></span>
  </nav>
  <span class="hints">
    {#if monism.view === 'cards' && monism.items.length > 1}<span><Keys keys={['up', 'down']} /> select</span>{/if}
    {#if monism.view === 'cards' && monism.items.length > 0}
      <span><Keys keys={['mod', '1–9']} /> {selectedIsCard ? 'do' : 'answer'}</span>
      {#if selectedIsCard}<span><Keys keys={['mod', 'backspace']} /> dismiss</span>{/if}
    {/if}
    <span><Keys keys={['enter']} /> send</span>
    <span><Keys keys={['esc']} /> {monism.view !== 'cards' ? 'back' : desktop ? 'close' : 'clear'}</span>
  </span>
  <span class="status {monism.status}"><span aria-hidden="true">●</span> {label}</span>
  <Button.Root
    class="stop"
    disabled={monism.brief.in_progress.length === 0}
    onclick={() => monism.askToStop('mouse')}
    title="Stop every worker ({MOD}.)"
  >
    <OctagonX size={13} /> stop all
  </Button.Root>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 6px 12px 6px 10px;
    border-top: 1px solid var(--border);
    font: 11px var(--sans);
    color: var(--dim);
  }
  .views {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .view {
    padding: 2px 7px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--dim);
    font: 11px var(--sans);
    cursor: pointer;
  }
  .view:hover {
    color: var(--muted);
  }
  .view.active {
    background: var(--raised);
    color: var(--text);
  }
  .view.bump {
    animation: bump 0.7s ease-out;
  }
  @keyframes bump {
    30% {
      transform: scale(1.25);
      color: var(--accent);
    }
  }
  .count {
    margin-left: 4px;
    color: var(--muted);
  }
  .hint {
    margin-left: 4px;
  }
  .hints {
    flex: 1;
    display: flex;
    gap: 14px;
    flex-wrap: wrap;
  }
  .hints > span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .status.live span {
    color: var(--green);
  }
  .status.offline span,
  .status.unauthorized span {
    color: var(--red);
  }
  footer :global(.stop) {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 3px 8px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: none;
    color: var(--muted);
    font: 11px var(--sans);
    cursor: pointer;
  }
  footer :global(.stop:hover:not(:disabled)) {
    color: var(--red);
    border-color: color-mix(in srgb, var(--red) 50%, transparent);
  }
  footer :global(.stop:disabled) {
    opacity: 0.4;
    cursor: default;
  }
</style>
