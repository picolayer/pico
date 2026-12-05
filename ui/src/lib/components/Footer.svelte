<script lang="ts">
  import { Monitor, Moon, Settings, Sun } from '@lucide/svelte'
  import { MOD } from '../format'
  import { type Monism, type View, VIEWS } from '../monism.svelte'

  let {
    monism,
    onsettings,
    part = 'all',
    theme = true,
  }: {
    monism: Monism
    onsettings: () => void
    /** All of it (the panel's bottom line), or its views or its controls alone (the island's top bar). */
    part?: 'all' | 'views' | 'controls'
    /** The theme button (none in the island's bar, which is kept short: Settings has it). */
    theme?: boolean
  } = $props()

  const label = $derived({ connecting: 'connecting', live: 'live', offline: 'offline', unauthorized: 'signed out' }[monism.status])
  const count = $derived<Record<View, number | null>>({
    cards: monism.items.length,
    notes: monism.brief.notes.filter((n) => n.status === 'open' && n.kind === 'todo').length,
    tasks: monism.brief.in_progress.length + monism.brief.blocked.length,
    history: null,
    chat: null,
    settings: null,
  })
  /** What each view is, for its tooltip. */
  const about: Record<View, string> = {
    cards: 'What needs you, or is worth knowing, now',
    notes: 'Your ideas, plans and to-dos, kept in your words',
    tasks: 'The work: running, waiting and finished',
    history: 'What you handled, and how',
    chat: 'What you said to monism, and its answers',
    settings: 'Settings',
  }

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

<footer class:part={part !== 'all'}>
  {#if part !== 'controls'}
    <nav class="views" aria-label="Views">
      {#each VIEWS as view (view)}
        <button
          type="button"
          class="view"
          data-view={view}
          class:bump={view === 'tasks' && bump}
          class:active={monism.view === view}
          aria-pressed={monism.view === view}
          title="{about[view]} (Tab switches views)"
          onclick={() => monism.showView(view, 'mouse')}
        >
          {view}{#if count[view]}<span class="count">{count[view]}</span>{/if}
        </button>
      {/each}
    </nav>
  {/if}
  {#if part !== 'views'}
    {#if theme}
      <button
        type="button"
        class="theme"
        data-testid="theme"
        aria-label="Theme: {monism.theme}"
        title="Theme: {monism.theme} (click for {({ dark: 'light', light: 'system', system: 'dark' } as const)[monism.theme]})"
        onclick={() => monism.cycleTheme('mouse')}
      >
        {#if monism.theme === 'dark'}<Moon size={12} />{:else if monism.theme === 'light'}<Sun
            size={12}
          />{:else}<Monitor size={12} />{/if}
      </button>
    {/if}
    <button
      type="button"
      class="theme"
      class:active={monism.view === 'settings'}
      aria-label="Settings"
      aria-pressed={monism.view === 'settings'}
      title="Settings ({MOD},)"
      onclick={onsettings}><Settings size={12} /></button
    >
    <!-- Only when something's wrong: live is the usual, and says nothing. -->
    {#if monism.status !== 'live'}
      <span class="status {monism.status}"><span aria-hidden="true">●</span> {label}</span>
    {/if}
  {/if}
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
  footer.part {
    gap: 8px;
    padding: 0;
    border-top: 0;
  }
  .part .views {
    flex: none;
  }
  .views {
    flex: 1;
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
  }
  .view:hover {
    color: var(--muted);
  }
  .view.active {
    background: var(--hover);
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
  .theme {
    display: inline-flex;
    margin: -4px -2px;
    padding: 7px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--dim);
  }
  .theme:hover,
  .theme.active {
    color: var(--text);
    background: var(--hover);
  }
  .status.live span {
    color: var(--green);
  }
  .status.offline span,
  .status.unauthorized span {
    color: var(--red);
  }
</style>
