<script lang="ts">
  import { Gauge, History, Hourglass, Inbox, ListTodo, MessageSquare, MessagesSquare, Monitor, Moon, Settings, Sun } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import type { AgentUsage } from '../api/types/AgentUsage'
  import { MOD, until } from '../format'
  import { filtered as filteredBy } from '../inbox'
  import type { Pico, View } from '../pico.svelte'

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
    cards: pico.tally.total,
    tasks: pico.brief.in_progress.length + pico.brief.blocked.length,
    history: null,
    chat: null,
    // Threads waiting on you are the cards Now counts.
    threads: null,
    settings: null,
  })
  /** The inbox's count is of what the filters let through. */
  const filtered = $derived(pico.display.unreadOnly || filteredBy(pico.filters))
  /** What each view is called, and its icon. The cards are the inbox (Now, beside Threads). */
  const named: Record<Exclude<View, 'settings'>, { name: string; icon: typeof Inbox }> = $derived({
    cards: { name: pico.layout === 'threads' ? 'now' : 'inbox', icon: Inbox },
    tasks: { name: 'tasks', icon: ListTodo },
    history: { name: 'history', icon: History },
    chat: { name: 'chat', icon: MessageSquare },
    threads: { name: 'threads', icon: MessagesSquare },
  })
  /** What each view is, for its tooltip. */
  const about: Record<View, string> = {
    cards: 'What needs you, or is worth knowing, now',
    tasks: 'The work: running, waiting and finished',
    history: 'What you handled, and how',
    chat: 'What you said to Pico, and its answers',
    threads: 'Everything about one thing together: what started it, the work, the cards and how you answered',
    settings: 'Settings',
  }

  // How much usage is used (or left), beside the gear: looked at now and every minute.
  onMount(() => {
    void pico.loadUsage()
    const t = setInterval(() => void pico.loadUsage(), 60_000)
    return () => clearInterval(t)
  })
  const accounts = $derived((pico.usage?.agents ?? []).filter((a) => a.kind === 'claude'))
  /** The account Pico works on now: the first with usage and a plan it has reported. */
  const working = $derived(accounts.find((a) => !a.limit && (a.five_hour || a.seven_day)) ?? null)
  const used = (a: AgentUsage) => Math.max(a.five_hour?.used ?? 0, a.seven_day?.used ?? 0)
  const left = $derived(working ? Math.max(0, Math.round((1 - used(working)) * 100)) : null)
  const allOut = $derived(accounts.length > 0 && accounts.every((a) => a.limit))
  /** What it says: how much is used (the default), or how much is left (Settings → Usage). */
  const shown = $derived(left === null ? null : pico.usageShows === 'used' ? 100 - left : left)
  // A clock for the countdown once it's all used.
  let now = $state(Date.now())
  $effect(() => {
    const t = setInterval(() => (now = Date.now()), 20_000)
    return () => clearInterval(t)
  })
  /** When it's all used, when it's back: the first account out to come back, or, when the one
   *  Pico works on is full, its full windows' last reset. Null while there's usage left. */
  const backAt = $derived.by(() => {
    if (allOut) {
      const at = accounts.flatMap((a) => (a.limit?.resets_at ? [a.limit.resets_at] : [])).sort()
      return at[0] ?? null
    }
    if (!working || left !== 0) return null
    const full = [working.five_hour, working.seven_day].filter((w) => w && w.used >= 0.995 && w.resets_at)
    return full.map((w) => w!.resets_at!).sort().at(-1) ?? null
  })
  const full = $derived(allOut || left === 0)
  const usageName = $derived(
    full && backAt
      ? `${allOut ? 'Out of usage' : 'Usage: all used'}, back in ${until(backAt, now)}`
      : allOut
        ? 'Out of usage'
        : shown === null
          ? 'Usage: not known yet'
          : `Usage: ${shown}% ${pico.usageShows}`,
  )
  /** Beside the gear: the share, or, once it's all used, how long until it's back. */
  const usageShort = $derived(
    full && backAt ? until(backAt, now) : allOut ? 'out' : shown === null ? '–' : `${shown}%`,
  )
  const clock = (iso: string) => new Date(iso).toLocaleString([], { weekday: 'short', hour: 'numeric', minute: '2-digit' })
  /** Each account's windows, in a line each. */
  const usageTip = $derived(
    accounts
      .map((a) => {
        const who = a.account ? `${a.name} (${a.account})` : a.name
        if (a.limit) return `${who}: out of usage${a.limit.resets_at ? ` until ${clock(a.limit.resets_at)}` : ''}`
        const w = [
          ['5-hour', a.five_hour],
          ['weekly', a.seven_day],
        ] as const
        const parts = w.flatMap(([label, x]) =>
          x ? [`${label} ${Math.round(x.used * 100)}% used${x.resets_at ? `, resets ${clock(x.resets_at)}` : ''}`] : [],
        )
        return `${who}: ${parts.length ? parts.join(' · ') : 'not reported yet'}`
      })
      .join('\n'),
  )
  /** Settings, on Usage. */
  function openUsage() {
    try {
      localStorage.setItem('pico.settings.tab', 'usage')
    } catch {
      // No storage: Settings opens where it was.
    }
    onsettings()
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
      {#each pico.views as view (view)}
        {@const v = named[view as Exclude<View, 'settings'>]}
        <button
          type="button"
          class="view"
          data-view={view}
          class:bump={view === 'tasks' && bump}
          class:active={pico.view === view}
          aria-pressed={pico.view === view}
          title="{part === 'views' ? `${v.name.charAt(0).toUpperCase()}${v.name.slice(1)}: ` : ''}{about[view]} (Tab switches views)"
          onclick={() => pico.showView(view, 'mouse')}
        >
          <!-- In the island's bar, beside the notch, there's room for the icons only. -->
          <v.icon size={12} />{#if part === 'views'}<span class="sr">{v.name}</span>{:else}{v.name}{/if}{#if view === 'cards' && pico.tally.fresh > 0}<span
              class="count"
              aria-label="{pico.tally.fresh} new of {pico.tally.total}"
              title="{pico.tally.fresh} new of {pico.tally.total}{filtered ? ', as filtered' : ''}"
              ><span class="fresh">{pico.tally.fresh}</span><span class="of">/{pico.tally.total}</span></span
            >{:else if count[view]}<span
              class="count"
              title={view === 'cards' && filtered ? `${count[view]}, as filtered` : undefined}>{count[view]}</span
            >{/if}
        </button>
      {/each}
    </nav>
  {/if}
  {#if part !== 'views'}
    {#if accounts.length > 0}
      <!-- Before Claude Code has said how much is used (it does with each answer): a dash. -->
      <button
        type="button"
        class="usage"
        class:low={left !== null && left < 25}
        class:out={full || (left !== null && left < 10)}
        data-testid="usage"
        aria-label={usageName}
        title={left === null && !allOut ? `How much is used shows once Claude Code has answered.\n${usageTip}` : usageTip}
        onclick={openUsage}
        >{#if full && backAt}<Hourglass size={12} />{:else}<Gauge size={12} />{/if} {usageShort}</button
      >
    {/if}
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
    display: inline-flex;
    align-items: center;
    gap: 4px;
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
    margin-left: 0;
    color: var(--muted);
  }
  /* What you haven't opened, in the accent (as the unread dot); of how many, quietly. */
  .fresh {
    color: var(--accent);
    font-weight: 600;
  }
  .of {
    color: var(--dim);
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
  /* How much is left: quiet, unless it's running low. */
  .usage {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin: -4px 0;
    padding: 5px 6px;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--dim);
    font: 11px var(--sans);
    font-variant-numeric: tabular-nums;
  }
  .usage:hover {
    color: var(--text);
    background: var(--hover);
  }
  .usage.low {
    color: var(--yellow);
  }
  .usage.out {
    color: var(--red);
  }
  .status.live span {
    color: var(--green);
  }
  .status.offline span,
  .status.unauthorized span {
    color: var(--red);
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
