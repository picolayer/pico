<script lang="ts">
  import { onMount } from 'svelte'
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

  const tasks = $derived([
    { label: 'in progress', items: monism.brief.in_progress },
    { label: 'done', items: monism.brief.done },
    { label: 'blocked', items: monism.brief.blocked },
  ])
  const quiet = $derived(
    monism.cards.length === 0 && tasks.every((s) => s.items.length === 0) && monism.feed.length === 0,
  )

  function onkeydown(e: KeyboardEvent) {
    if (monism.key(e)) e.preventDefault()
  }

  /** Keep typing going to the prompt after a click elsewhere in the panel. */
  function refocus() {
    if (!monism.confirmingStop) input?.focus()
  }
</script>

<svelte:window {onkeydown} />

<main class="panel" class:desktop class:stale={monism.status === 'offline'}>
  <Prompt {monism} bind:input />

  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="body" onclick={refocus}>
    {#if monism.status === 'offline'}
      <div class="banner" role="status">○ can't reach monism — retrying. Is <code>monism serve</code> running?</div>
    {/if}
    {#if monism.error}
      <div class="banner error" role="alert">{monism.error}</div>
    {/if}

    <Feed {monism} />

    {#if monism.cards.length > 0}
      <section aria-label="Needs you">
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

    {#if quiet && monism.status !== 'connecting'}
      <div class="empty">
        <p>Nothing needs you.</p>
        <p class="dim">Tell monism what to do, e.g. <code>in ~/code/app: fix the flaky ingest test</code></p>
      </div>
    {/if}
  </div>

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
    height: auto;
    max-height: calc(100vh - 16vh);
    margin: 8vh auto 0;
  }
  @media (max-width: 820px) {
    :global(body:not(.desktop)) .panel {
      margin: 0;
      max-height: 100vh;
      height: 100%;
      border-radius: 0;
      border: 0;
    }
  }
  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding-bottom: 10px;
    scrollbar-width: thin;
    scrollbar-color: var(--border-strong) transparent;
  }
  .stale section {
    opacity: 0.55;
  }
  section {
    padding-top: 10px;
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
    padding: 28px 16px;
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
