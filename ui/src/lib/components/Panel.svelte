<script lang="ts">
  import { onMount, tick } from 'svelte'
  import type { Monism } from '../monism.svelte'
  import Card from './Card.svelte'
  import Feed from './Feed.svelte'
  import Footer from './Footer.svelte'
  import Prompt from './Prompt.svelte'
  import StopDialog from './StopDialog.svelte'
  import TaskRow from './TaskRow.svelte'

  let {
    monism,
    desktop = false,
    openUrl,
    onShown,
  }: {
    monism: Monism
    desktop?: boolean
    openUrl: (url: string) => void
    onShown?: (f: () => void) => () => void
  } = $props()

  let input: HTMLInputElement | undefined = $state()
  let conversation: HTMLElement | undefined = $state()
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
      void toBottom(true)
    }),
  )

  /** Keep the newest message in view, unless you've scrolled up to read something older. */
  async function toBottom(force = false) {
    const el = conversation
    if (!el) return
    const near = el.scrollHeight - el.scrollTop - el.clientHeight < 80
    await tick()
    if (force || near) el.scrollTop = el.scrollHeight
  }

  $effect(() => {
    // Track what changes the conversation's height.
    void monism.exchanges.map((x) => [x.replies.length, x.said?.state, x.said && monism.thinking(x.said)])
    void toBottom()
  })

  const tasks = $derived([
    { label: 'in progress', items: monism.brief.in_progress },
    { label: 'done', items: monism.brief.done },
    { label: 'blocked', items: monism.brief.blocked },
  ])
  const working = $derived(tasks.some((s) => s.items.length > 0))
  const quiet = $derived(monism.cards.length === 0 && !working && monism.exchanges.length === 0)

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
<main class="panel" class:desktop class:stale={monism.status === 'offline'} onclick={refocus}>
  {#if working}
    <div class="tasks">
      {#each tasks as section (section.label)}
        {#if section.items.length > 0}
          <section aria-label={section.label}>
            <h2>{section.label} <span class="count">{section.items.length}</span></h2>
            {#each section.items as task (task.task_id)}
              <TaskRow
                {task}
                {now}
                onopen={(url) => {
                  monism.track('opened_link', { task_id: task.task_id })
                  openUrl(url)
                }}
              />
            {/each}
          </section>
        {/if}
      {/each}
    </div>
  {/if}

  <div class="conversation" bind:this={conversation}>
    <div class="bottom">
    {#if monism.status === 'offline'}
      <div class="banner" role="status">○ can't reach monism — retrying. Is <code>monism serve</code> running?</div>
    {/if}
    {#if monism.error}
      <div class="banner error" role="alert">{monism.error}</div>
    {/if}
    {#if quiet && monism.status !== 'connecting'}
      <div class="empty">
        <p>Nothing needs you.</p>
        <p class="dim">Tell monism what to do, e.g. <code>what's the status of lenstica?</code></p>
      </div>
    {/if}
    <Feed {monism} />
    </div>
  </div>

  {#if monism.cards.length > 0}
    <section class="cards" aria-label="Needs you">
      <h2>needs you <span class="count">{monism.cards.length}</span></h2>
      <div role="listbox" aria-label="Decision cards">
        {#each monism.cards as card, i (card.decision_id)}
          <Card
            {card}
            {now}
            selected={i === monism.selected}
            scope={monism.scope}
            takesText={i === monism.selected && monism.takesText}
            onselect={() => monism.selectCard(card.decision_id)}
            onchoose={(n) => {
              monism.selectCard(card.decision_id)
              void monism.choose(n, 'mouse')
            }}
            onscope={(s) => (monism.scope = s)}
          />
        {/each}
      </div>
    </section>
  {/if}

  <Prompt {monism} bind:input />
  <Footer {monism} {desktop} />
  <StopDialog {monism} />
</main>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    max-height: 100vh;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }
  :global(body:not(.desktop)) .panel {
    max-width: 780px;
    height: min(84vh, 760px);
    margin: 6vh auto 0;
  }
  @media (max-width: 820px) {
    :global(body:not(.desktop)) .panel {
      margin: 0;
      height: 100%;
      max-height: 100vh;
      border-radius: 0;
      border: 0;
    }
  }
  /* Where things stand: compact, at the top, scrolls on its own when long. */
  .tasks {
    flex: none;
    max-height: 38%;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border);
    scrollbar-width: thin;
    scrollbar-color: var(--border-strong) transparent;
  }
  /* The conversation: oldest at the top, newest just above the prompt. */
  .conversation {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    display: flex;
    flex-direction: column;
    padding: 6px 0 10px;
    scrollbar-width: thin;
    scrollbar-color: var(--border-strong) transparent;
  }
  /* Short conversations sit at the bottom, by the prompt; long ones scroll. */
  .bottom {
    margin-top: auto;
  }
  /* What needs you, right above where you type, like a permission prompt. */
  .cards {
    flex: none;
    max-height: 45%;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 8px 0 6px;
    border-top: 1px solid var(--border);
  }
  .stale .tasks,
  .stale .cards {
    opacity: 0.55;
  }
  section {
    padding-top: 10px;
  }
  .cards {
    padding-top: 8px;
  }
  h2 {
    margin: 0 0 2px;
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
    padding: 16px;
    color: var(--muted);
  }
  .empty p {
    margin: 0 0 4px;
  }
  .dim {
    color: var(--dim);
  }
  code {
    font: inherit;
    color: var(--muted);
  }
</style>
