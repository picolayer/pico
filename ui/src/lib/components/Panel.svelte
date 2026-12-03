<script lang="ts">
  import { onMount, tick } from 'svelte'
  import type { Monism } from '../monism.svelte'
  import Card from './Card.svelte'
  import Feed from './Feed.svelte'
  import Footer from './Footer.svelte'
  import NoteCard from './NoteCard.svelte'
  import Prompt from './Prompt.svelte'
  import Requests from './Requests.svelte'
  import StopDialog from './StopDialog.svelte'
  import TaskRow from './TaskRow.svelte'

  let {
    monism,
    desktop = false,
    openUrl,
    onShown,
    fit = () => {},
  }: {
    monism: Monism
    desktop?: boolean
    openUrl: (url: string) => void
    onShown?: (f: () => void) => () => void
    /** Told the panel's natural height, so the desktop window can match it. */
    fit?: (height: number) => void
  } = $props()

  let input: HTMLInputElement | undefined = $state()
  let panel: HTMLElement | undefined = $state()
  let history: HTMLElement | undefined = $state()
  let now = $state(Date.now())

  $effect(() => {
    const t = setInterval(() => (now = Date.now()), 30_000)
    return () => clearInterval(t)
  })

  // Returning the unsubscribe removes the listener when the panel goes (and on hot reload).
  onMount(() =>
    onShown?.(() => {
      now = Date.now()
      input?.focus()
      monism.shown()
    }),
  )

  /** History keeps its newest message in view, unless you've scrolled up to read something older. */
  async function toBottom(force = false) {
    const el = history
    if (!el) return
    const near = el.scrollHeight - el.scrollTop - el.clientHeight < 80
    await tick()
    if (force || near) el.scrollTop = el.scrollHeight
  }

  $effect(() => {
    if (monism.view !== 'history') return
    void monism.exchanges.map((x) => [x.replies.length, x.said?.state, x.said && monism.thinking(x.said)])
    void toBottom()
  })

  $effect(() => {
    if (monism.view === 'history') void toBottom(true)
  })

  // The panel is as tall as what it shows (no empty space): report its natural height, i.e. with
  // the scrolling view at its full content height, whenever anything in it changes size.
  $effect(() => {
    const root = panel
    if (!root) return
    const measure = () => {
      const view = root.querySelector<HTMLElement>('.view')
      const extra = view ? view.scrollHeight - view.clientHeight : 0
      fit(root.offsetHeight + extra)
    }
    const observer = new ResizeObserver(measure)
    observer.observe(root)
    for (const el of root.querySelectorAll('.view > *')) observer.observe(el)
    const mutations = new MutationObserver(() => {
      for (const el of root.querySelectorAll('.view > *')) observer.observe(el)
      measure()
    })
    mutations.observe(root, { childList: true, subtree: true })
    measure()
    return () => {
      observer.disconnect()
      mutations.disconnect()
    }
  })

  const tasks = $derived([
    { label: 'in progress', items: monism.brief.in_progress },
    { label: 'done', items: monism.brief.done },
    { label: 'blocked', items: monism.brief.blocked },
  ])
  const hasTasks = $derived(tasks.some((s) => s.items.length > 0))

  function open(url: string, detail: Record<string, string | number | null>) {
    monism.track('opened_link', detail)
    openUrl(url)
  }

  function onkeydown(e: KeyboardEvent) {
    if (monism.key(e)) e.preventDefault()
  }

  /** Keep typing going to the prompt after a click elsewhere in the panel. */
  function refocus() {
    if (!monism.confirmingStop) input?.focus()
  }
</script>

<svelte:window {onkeydown} />

<!-- Clicking anywhere sends typing back to the prompt; the keys work without it. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<main class="panel" class:desktop class:stale={monism.status === 'offline'} onclick={refocus} bind:this={panel}>
  {#if monism.status === 'offline'}
    <div class="banner" role="status">○ can't reach monism — retrying. Is <code>monism serve</code> running?</div>
  {/if}
  {#if monism.error}
    <div class="banner error" role="alert">{monism.error}</div>
  {/if}

  {#if monism.view === 'cards'}
    <div class="view">
      {#if monism.items.length > 0}
        <section aria-label="Cards">
          <div role="listbox" aria-label="Cards">
            {#each monism.items as item, i (item.kind === 'decision' ? `d${item.decision.decision_id}` : `c${item.note.id}`)}
              {#if item.kind === 'decision'}
                <Card
                  card={item.decision}
                  {now}
                  selected={i === monism.selected}
                  scope={monism.scope}
                  takesText={i === monism.selected && monism.takesText}
                  onselect={() => monism.selectCard(item.decision.decision_id)}
                  onchoose={(n) => {
                    monism.selectCard(item.decision.decision_id)
                    void monism.choose(n, 'mouse')
                  }}
                  onscope={(s) => (monism.scope = s)}
                />
              {:else}
                <NoteCard
                  note={item.note}
                  {now}
                  selected={i === monism.selected}
                  acted={monism.acted.filter((k) => k.startsWith(`${item.note.id}:`)).map((k) => Number(k.split(':')[1]))}
                  onselect={() => monism.selectNote(item.note.id)}
                  onact={(index) => {
                    monism.selectNote(item.note.id)
                    void monism.act(item.note, index, 'mouse')
                  }}
                  ondismiss={() => void monism.dismiss(item.note, 'mouse')}
                  onopen={(url) => open(url, { card: item.note.id, task_id: item.note.task_id })}
                />
              {/if}
            {/each}
          </div>
        </section>
      {:else if monism.requests.length === 0 && monism.status !== 'connecting'}
        <div class="empty">Nothing needs you.</div>
      {/if}
    </div>
  {:else if monism.view === 'tasks'}
    <div class="view">
      {#each tasks as section (section.label)}
        {#if section.items.length > 0}
          <section aria-label={section.label}>
            <h2>{section.label} <span class="count">{section.items.length}</span></h2>
            {#each section.items as task (task.task_id)}
              <TaskRow {task} {now} onopen={(url) => open(url, { task_id: task.task_id })} />
            {/each}
          </section>
        {/if}
      {/each}
      {#if !hasTasks}
        <div class="empty"><p>No tasks yet.</p></div>
      {/if}
    </div>
  {:else}
    <div class="view history" bind:this={history}>
      <div class="bottom">
        {#if monism.exchanges.length === 0}
          <div class="empty"><p>No conversation yet.</p></div>
        {/if}
        <Feed {monism} exchanges={monism.exchanges} />
      </div>
    </div>
  {/if}

  <Requests {monism} />
  <Prompt {monism} bind:input />
  <Footer {monism} {desktop} />
  <StopDialog {monism} />
</main>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    max-height: 100vh;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }
  :global(body:not(.desktop)) .panel {
    max-width: 780px;
    max-height: 84vh;
    margin: 6vh auto 0;
  }
  @media (max-width: 820px) {
    :global(body:not(.desktop)) .panel {
      margin: 0;
      max-height: 100vh;
      border-radius: 0;
      border: 0;
    }
  }
  /* The view: scrolls on its own; the page never does. */
  .view {
    flex: 0 1 auto;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 6px 0 10px;
    scrollbar-width: thin;
    scrollbar-color: var(--border-strong) transparent;
  }
  /* History: oldest at the top, newest just above the prompt. */
  .history {
    display: flex;
    flex-direction: column;
  }
  .bottom {
    margin-top: auto;
  }
  .stale .view {
    opacity: 0.55;
  }
  section {
    padding-top: 4px;
  }
  h2 {
    margin: 6px 0 2px;
    padding: 0 16px;
    font: 500 12px var(--sans);
    color: var(--dim);
  }
  .count {
    margin-left: 4px;
    color: var(--muted);
  }
  .banner {
    margin: 10px 16px 0;
    padding: 6px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    color: var(--muted);
  }
  .banner.error {
    color: var(--red);
    border-color: color-mix(in srgb, var(--red) 40%, transparent);
  }
  .empty {
    padding: 8px 16px;
    color: var(--muted);
  }
  .empty p {
    margin: 0;
  }
  code {
    font: inherit;
    color: var(--muted);
  }
</style>
