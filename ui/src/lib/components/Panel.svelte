<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { slide } from 'svelte/transition'
  import { ToggleGroup } from 'bits-ui'
  import { MOD } from '../format'
  import { type GroupBy, type Item, type Monism, itemKey, projectOf } from '../monism.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import Card from './Card.svelte'
  import Feed from './Feed.svelte'
  import Footer from './Footer.svelte'
  import NoteCard from './NoteCard.svelte'
  import Prompt from './Prompt.svelte'
  import Requests from './Requests.svelte'
  import Reader from './Reader.svelte'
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

  /** History keeps its newest message (at the top, under the prompt) in view, unless you've
   * scrolled down to read something older. */
  async function toBottom(force = false) {
    const el = history
    if (!el) return
    const near = el.scrollTop < 80
    await tick()
    if (force || near) el.scrollTop = 0
  }

  $effect(() => {
    if (monism.view !== 'history') return
    void monism.exchanges.map((x) => [x.replies.length, x.said?.state, x.said && monism.thinking(x.said)])
    void toBottom()
  })

  $effect(() => {
    if (monism.view === 'history') void toBottom(true)
  })

  // The card you open comes into view, options and all.
  $effect(() => {
    if (monism.selectedKey === null) return
    void tick().then(() =>
      panel?.querySelector<HTMLElement>('[role="option"][aria-selected="true"]')?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' }),
    )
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
    if (e.defaultPrevented) return // handled already (the reader's esc)
    if (monism.key(e)) e.preventDefault()
  }

  /** "Ask or reply…": what you type next goes to this card. */
  function reply(item: Item) {
    monism.startReply(item)
    input?.focus()
  }

  /** A click on a card opens it, or closes it if open; not when it ends a text selection. */
  function toggle(item: Item) {
    if (window.getSelection?.()?.toString()) return
    monism.toggle(item)
  }

  /** Keep typing going to the prompt after a click elsewhere in the panel. */
  function refocus() {
    if (!monism.confirmingStop && !monism.reading) input?.focus()
  }
</script>

<svelte:window {onkeydown} />

<!-- Clicking anywhere sends typing back to the prompt; the keys work without it. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<main class="panel" class:reading={monism.reading !== null} class:desktop class:stale={monism.status === 'offline'} onclick={refocus} bind:this={panel}>
  {#if monism.status === 'offline'}
    <div class="banner" role="status">○ can't reach monism — retrying. Is <code>monism serve</code> running?</div>
  {/if}
  {#if monism.error}
    <div class="banner error" role="alert">{monism.error}</div>
  {/if}

  <!-- The prompt stays at the top, like Spotlight: opening a card never moves it. -->
  <Prompt {monism} bind:input />
  <Requests {monism} onopen={(url) => open(url, { from: 'request' })} />

  {#if monism.view === 'cards'}
    <div class="view">
      {#if monism.items.length > 0}
        <section aria-label="Cards">
          <div role="listbox" aria-label="Cards" class="cards">
            {#each monism.groups as group, gi (group.key)}
              <div role="group" aria-label={group.label} class="group">
                {#if monism.items.length > 1}
                  <div class="group-head">
                    {#if monism.groupBy === 'project' && group.key !== ''}
                      <ProjectChip name={group.label} />
                    {:else}
                      <span class="label {group.key}">{group.label}</span>
                    {/if}
                    <span class="count">{group.items.length}</span>
                    {#if gi === 0}
                      <ToggleGroup.Root
                        type="single"
                        class="grouping"
                        aria-label="Group cards by"
                        value={monism.groupBy}
                        onValueChange={(v: string) => v && monism.setGroupBy(v as GroupBy, 'mouse')}
                      >
                        <ToggleGroup.Item value="urgency" class="by" title="Group by urgency ({MOD}G)">urgency</ToggleGroup.Item>
                        <ToggleGroup.Item value="project" class="by" title="Group by project ({MOD}G)">project</ToggleGroup.Item>
                      </ToggleGroup.Root>
                    {/if}
                  </div>
                {/if}
                {#each group.items as item (itemKey(item))}
                  {@const selected = monism.selectedKey === itemKey(item)}
                  {@const project = monism.groupBy === 'project' ? null : projectOf(item)}
                  {@const fresh = monism.isNew(item)}
                  <!-- A card you've acted on folds away; the next one doesn't open in its place. -->
                  <div role="presentation" out:slide={{ duration: 180 }}>
                    {#if item.kind === 'decision'}
                      <Card
                        card={item.decision}
                        {project}
                        {now}
                        {selected}
                        {fresh}
                        onselect={() => toggle(item)}
                        onchoose={(n) => {
                          monism.selectCard(item.decision.decision_id)
                          void monism.choose(n, 'mouse')
                        }}
                        onreply={() => reply(item)}
                        onask={() => monism.openChat(item.decision, 'mouse')}
                        onweigh={(option) => monism.read({ kind: 'choice', decisionId: item.decision.decision_id, option }, 'mouse')}
                        onopen={(url) => open(url, { decision: item.decision.decision_id })}
                      />
                    {:else}
                      <NoteCard
                        note={item.note}
                        {project}
                        {now}
                        {selected}
                        {fresh}
                        acted={monism.acted.filter((k) => k.startsWith(`${item.note.id}:`)).map((k) => Number(k.split(':')[1]))}
                        onselect={() => toggle(item)}
                        onact={(index) => {
                          monism.selectNote(item.note.id)
                          void monism.act(item.note, index, 'mouse')
                        }}
                        onreply={() => reply(item)}
                        ondismiss={() => void monism.dismiss(item.note, 'mouse')}
                        onopen={(url) => open(url, { card: item.note.id, task_id: item.note.task_id })}
                        onread={(r) => monism.read(r, 'mouse')}
                      />
                    {/if}
                  </div>
                {/each}
              </div>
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
      <div>
        {#if monism.exchanges.length === 0}
          <div class="empty"><p>No conversation yet.</p></div>
        {/if}
        <Feed {monism} exchanges={[...monism.exchanges].reverse()} />
      </div>
    </div>
  {/if}

  <Footer {monism} />
  <StopDialog {monism} />
  <Reader {monism} onopen={(url) => open(url, { from: 'reader' })} />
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
  /* The reader needs room to read in: the panel grows (and the window with it), so its overlay
     never covers anything but the panel. */
  .panel.reading {
    min-height: min(520px, 100vh);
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
  /* The view: scrolls on its own (no scrollbar; see app.css); the page never does. */
  .view {
    flex: 0 1 auto;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 6px 0 10px;
  }
  /* History: newest at the top, right under the prompt. */
  .history {
    display: flex;
    flex-direction: column;
  }
  .stale .view {
    opacity: 0.55;
  }
  section {
    padding-top: 4px;
  }
  /* Cards never grow past the panel: long lines ellipsize instead. */
  .cards,
  .group {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }
  .cards {
    gap: 12px;
  }
  .group-head {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 12px -2px;
    font: 500 11px var(--sans);
    color: var(--dim);
  }
  .group-head .label {
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }
  .group-head .count {
    color: var(--dim);
  }
  .group-head :global(.grouping) {
    display: flex;
    gap: 2px;
    margin-left: auto;
  }
  .group-head :global(.by) {
    padding: 1px 7px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--dim);
    font: 11px var(--sans);
    cursor: pointer;
  }
  .group-head :global(.by:hover) {
    color: var(--muted);
  }
  .group-head :global(.by[data-state='on']) {
    background: var(--raised);
    color: var(--text);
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
