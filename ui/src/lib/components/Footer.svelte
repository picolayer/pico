<script lang="ts">
  import { Monitor, Moon, Settings, Sun } from '@lucide/svelte'
  import { MOD } from '../format'
  import { type Pico, type View, VIEWS } from '../pico.svelte'

  let {
    pico,
    onsettings,
    part = 'all',
    theme = true,
  }: {
    pico: Pico
    onsettings: () => void
    /** All of it (the panel's bottom line), or its views or its controls alone (the island's top bar). */
    part?: 'all' | 'views' | 'controls'
    /** The theme button (none in the island's bar, which is kept short: Settings has it). */
    theme?: boolean
  } = $props()

  const label = $derived({ connecting: 'connecting', live: 'live', offline: 'offline', unauthorized: 'signed out' }[pico.status])
  const count = $derived<Record<View, number | null>>({
    cards: pico.items.length,
    tasks: pico.brief.in_progress.length + pico.brief.blocked.length,
    history: null,
    chat: null,
    settings: null,
  })
  /** What each view is, for its tooltip. */
  const about: Record<View, string> = {
    cards: 'What needs you, or is worth knowing, now',
    tasks: 'The work: running, waiting and finished',
    history: 'What you handled, and how',
    chat: 'What you said to pico, and its answers',
    settings: 'Settings',
  }

  // The tasks tab bumps when work lands in it.
  let bump = $state(false)
  let lastTasks = 0
  $effect(() => {
    const n = pico.brief.in_progress.length + pico.brief.done.length + pico.brief.blocked.length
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
          class:active={pico.view === view}
          aria-pressed={pico.view === view}
          title="{about[view]} (Tab switches views)"
          onclick={() => pico.showView(view, 'mouse')}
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
        aria-label="Theme: {pico.theme}"
        title="Theme: {pico.theme} (click for {({ dark: 'light', light: 'system', system: 'dark' } as const)[pico.theme]})"
        onclick={() => pico.cycleTheme('mouse')}
      >
        {#if pico.theme === 'dark'}<Moon size={12} />{:else if pico.theme === 'light'}<Sun
            size={12}
          />{:else}<Monitor size={12} />{/if}
      </button>
    {/if}
    <button
      type="button"
      class="theme"
      class:active={pico.view === 'settings'}
      aria-label="Settings"
      aria-pressed={pico.view === 'settings'}
      title="Settings ({MOD},)"
      onclick={onsettings}><Settings size={12} /></button
    >
    <!-- Only when something's wrong: live is the usual, and says nothing. -->
    {#if pico.status !== 'live'}
      <span class="status {pico.status}"><span aria-hidden="true">●</span> {label}</span>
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
