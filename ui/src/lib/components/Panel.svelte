<script lang="ts">
  import { setContext } from 'svelte'
  import { onMount, tick } from 'svelte'
  import { slide } from 'svelte/transition'
  import { X } from '@lucide/svelte'
  import { providePreviews } from '../previews'
  import { provideTasks } from '../taskref'
  import { END, type Item, type Pico, TOP, goingKey, itemKey, priorityOf, projectOf, spaceOf } from '../pico.svelte'
  import { filtered } from '../inbox'
  import { level } from '../priorities'
  import InboxBar from './InboxBar.svelte'
  import { onCloseMenus } from '../menus'
  import PriorityIcon from './PriorityIcon.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import Card from './Card.svelte'
  import Feed from './Feed.svelte'
  import Footer from './Footer.svelte'
  import HistoryList from './HistoryList.svelte'
  import LaterList from './LaterList.svelte'
  import NoteCard from './NoteCard.svelte'
  import Prompt from './Prompt.svelte'
  import Requests from './Requests.svelte'
  import Reader from './Reader.svelte'
  import Going from './Going.svelte'
  import Settings from './Settings.svelte'
  import CardMenu from './CardMenu.svelte'
  import StopDialog from './StopDialog.svelte'
  import TaskRow from './TaskRow.svelte'
  import ThreadList from './ThreadList.svelte'
  import Mark from './Mark.svelte'
  import PicoSprite from './ui/PicoSprite.svelte'

  let {
    pico,
    desktop = false,
    footer = true,
    openUrl,
    onShown,
    fit = () => {},
    onSettings,
  }: {
    pico: Pico
    desktop?: boolean
    /** The views and Settings along the bottom (the island has them in its top bar instead). */
    footer?: boolean
    openUrl: (url: string) => void
    onShown?: (f: () => void) => () => void
    /** Told the panel's natural height, so the desktop window can match it. */
    fit?: (height: number) => void
    /** Call `f` when Settings is asked for from outside the panel (the menu bar). */
    onSettings?: (f: () => void) => () => void
  } = $props()
  // Who people are, for the pills on the cards (PersonPill).
  // svelte-ignore state_referenced_locally
  setContext('pico', pico)

  // Tasks named in text anywhere below ("t24") show as pills with what they did.
  provideTasks({ task: (id) => pico.task(id), thread: (t) => pico.thread(t) })
  // Links in what's shown say what they are (their site, their page's title).
  providePreviews((url) => pico.preview(url))

  // ⌥Space brought it up: start listening, if that's what you chose, once the prompt is back in
  // front (it isn't on Settings). Here, not in the prompt, which may not be there yet.
  $effect(() =>
    pico.host.onHotkey?.(() => {
      if (!pico.hotkey()) return
      setTimeout(() => {
        input?.focus()
        pico.dictate('hotkey')
      }, 80)
    }),
  )

  let input: HTMLElement | undefined = $state()
  /** The right-click menu, on the card it's for. */
  let menu = $state<{ item: Item; x: number; y: number } | null>(null)
  $effect(() => onCloseMenus(() => (menu = null)))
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
      pico.shown()
    }),
  )
  onMount(() => onSettings?.(() => pico.showView('settings', 'menu')))
  // A page opened at `#settings` (a browser) starts on Settings.
  onMount(() => {
    if (location.hash === '#settings') pico.showView('settings', 'link')
  })

  /** What scrolls around `el`: its nearest parent that scrolls. */
  function scroller(el: HTMLElement): HTMLElement | null {
    for (let p = el.parentElement; p; p = p.parentElement) {
      const y = getComputedStyle(p).overflowY
      if (y === 'auto' || y === 'scroll') return p
    }
    return null
  }

  /** The gear: Settings, or back to the cards when it's showing. */
  function settings(via: 'mouse' | 'key') {
    pico.showView(pico.view === 'settings' ? 'cards' : 'settings', via)
  }

  /** The chat keeps its newest message (at the top, under the prompt) in view, unless you've
   * scrolled down to read something older. */
  async function toBottom(force = false) {
    const el = history
    if (!el) return
    const near = el.scrollTop < 80
    await tick()
    if (force || near) el.scrollTop = 0
  }

  $effect(() => {
    if (pico.view !== 'chat') return
    void pico.exchanges.map((x) => [x.replies.length, x.said?.state, x.said && pico.thinking(x.said)])
    void toBottom()
  })

  $effect(() => {
    if (pico.view === 'chat') void toBottom(true)
  })

  // The card you open stays where it is: what's below it you scroll to. Only one out of sight
  // (reached with ↓ or ↑) comes into view, its top first. In the desktop panel, once the window
  // has grown to fit it; the island grows in the same frame, so there it's at once.
  $effect(() => {
    if (pico.selectedKey === null) return
    let gone = false
    const show = () => {
      if (gone) return
      const card = panel?.querySelector<HTMLElement>('.cards [role="option"][aria-selected="true"]')
      const list = card ? scroller(card) : null
      if (!card || !list) return
      const at = card.getBoundingClientRect()
      const view = list.getBoundingClientRect()
      // The list scrolls, nothing else: scrollIntoView moved whatever held the list too (the
      // island's frame), so the panel's top went out of sight, over the menu bar.
      if (at.top < view.top) list.scrollBy({ top: at.top - view.top })
      else if (at.top > view.bottom - 48) list.scrollBy({ top: Math.min(at.bottom - view.bottom, at.top - view.top) })
    }
    void tick().then(() => (desktop && !pico.host.island ? setTimeout(show, 120) : show()))
    return () => {
      gone = true
    }
  })

  // The panel is as tall as what it shows (no empty space): report its natural height, i.e. with
  // the scrolling view at its full content height, whenever anything in it changes size.
  $effect(() => {
    const root = panel
    if (!root) return
    const measure = () => {
      // Everything in it at full height: what spills out of the panel (the footer, when the rows
      // above the list grow), plus what the list scrolls past, plus the panel's border.
      const view = root.querySelector<HTMLElement>('.view')
      const scrolled = view ? view.scrollHeight - view.clientHeight : 0
      const border = root.offsetHeight - root.clientHeight
      fit(root.scrollHeight + scrolled + border)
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
    { label: 'in progress', items: pico.brief.in_progress },
    { label: 'done', items: pico.brief.done },
    { label: 'blocked', items: pico.brief.blocked },
  ])
  const hasTasks = $derived(tasks.some((s) => s.items.length > 0))

  function open(url: string, detail: Record<string, string | number | null>) {
    pico.track('opened_link', detail)
    openUrl(url)
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.defaultPrevented) return // handled already (the reader's esc)
    if (menu) {
      if (e.key === 'Escape') {
        e.preventDefault()
        menu = null
      }
      return
    }
    if ((e.metaKey || e.ctrlKey) && e.key === ',') {
      e.preventDefault()
      settings('key')
      return
    }
    // Typing in Settings stays there; Escape still goes back to the cards.
    if ((e.target as Element | null)?.closest?.('.settings') && e.key !== 'Escape') return
    // The find field handles its own keys (Esc, ↓, ↵); ⌘F there selects what's typed.
    if ((e.target as Element | null)?.closest?.('.inbox-find')) return
    if (pico.key(e)) e.preventDefault()
  }

  /** "Ask or reply…": what you type next goes to this card. */
  function reply(item: Item) {
    pico.startReply(item)
    input?.focus()
  }

  /** A click on a card opens it, or closes it if open (the card itself leaves out a click that
   * ends a text selection in it). */
  function toggle(item: Item) {
    pico.toggle(item)
  }

  /** Keep typing going to the prompt after a click elsewhere in the panel. */
  function refocus(e: MouseEvent) {
    // Not away from something you're typing in (a reply's draft, Settings).
    if ((e.target as Element | null)?.closest('textarea, input, label, .settings, .card-menu, .files')) return
    if (!pico.confirmingStop && !pico.reading) input?.focus()
  }
</script>

<!-- The lines for what's on its way that show at `at` (a card's key, END or TOP): pico.goingAt. -->
{#snippet going(at: string)}
  {@const here = pico.goingAt.get(at)}
  {#if here}
    <Going
      items={here}
      last={pico.saying ? null : pico.going.length > 0 ? goingKey(pico.going.at(-1)!) : null}
      ontakeback={(i) => void (i.kind === 'reply' ? pico.undoSend(i.card, 'mouse') : pico.takeBack(i.card, 'mouse'))}
    />
  {/if}
{/snippet}

<svelte:window {onkeydown} />

<!-- Clicking anywhere sends typing back to the prompt; the keys work without it. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<main class="panel" class:reading={pico.reading !== null} class:desktop class:stale={pico.status === 'offline'} onclick={refocus} bind:this={panel}>
  {#if pico.status === 'offline'}
    <div class="banner" role="status">○ can't reach Pico — retrying. Is <code>pico serve</code> running?</div>
  {/if}
  <!-- A source Pico can't reach: said, so an empty list means nothing's waiting. Settings fixes it. -->
  {#each pico.brief.sources_down ?? [] as down (down.source)}
    <div class="banner" role="status">
      <span class="what">○ {down.source} can't be reached: {down.problem}</span>
      <button type="button" class="again" onclick={() => settings('mouse')}>Settings</button>
    </div>
  {/each}
  {#if pico.error}
    <div class="banner error" role="alert">
      <span class="what">{pico.error}</span>
      {#if pico.canRetry}<button type="button" class="again" onclick={() => void pico.retry('mouse')}>Try again</button>{/if}
      <button type="button" class="close" aria-label="Dismiss the error" title="Dismiss" onclick={() => pico.dismissError('mouse')}
        ><X size={13} /></button
      >
    </div>
  {/if}

  <!-- The prompt stays at the top, like Spotlight: opening a card never moves it. -->
  <!-- Settings is its own place: no prompt while it's open. -->
  {#if pico.view !== 'settings'}<Prompt {pico} bind:input />{/if}
  <Requests {pico} onopen={(url) => open(url, { from: 'request' })} />

  {#if pico.view === 'cards'}
    <div class="view">
      <!-- Now: the work going on, in a line, over what needs you; it opens in Threads. -->
      {#if pico.layout === 'threads' && pico.brief.in_progress.length + pico.brief.blocked.length > 0}
        {@const going = pico.brief.in_progress.length}
        {@const blocked = pico.brief.blocked.length}
        <button type="button" class="working" data-testid="working" onclick={() => pico.showThreads('working', 'mouse')}>
          <Mark motion={going > 0 ? 'orbit' : 'still'} size={12} />
          <span
            >{[going > 0 ? `${going} working` : '', blocked > 0 ? `${blocked} blocked` : ''].filter(Boolean).join(' · ')}</span
          >
          <span class="dim">{pico.brief.in_progress.map((t) => t.title).join(', ')}</span>
        </button>
      {/if}
      {#if pico.allItems.length > 0 || pico.finding}<InboxBar {pico} />{/if}
      <!-- What you sent or decided waits a few seconds before it counts, as a line where its card
           was (Going); here when where it was isn't shown. -->
      {@render going(TOP)}
      {#if pico.items.length > 0}
        <section aria-label="Inbox">
          <div role="listbox" aria-label="Inbox" class="cards">
            {#each pico.groups as group (group.key)}
              <div role="group" aria-label={group.label || 'Cards'} class="group">
                {#if group.label}
                  <div class="group-head">
                    {#if pico.display.groupBy === 'project' && group.key !== '' && group.key !== 'quarantine'}
                      <ProjectChip name={group.label} />
                    {:else}
                      {#if group.level !== null}<PriorityIcon icon={pico.priorities.icons[group.level] ?? 'none'} />{/if}
                      <span class="label {group.key}">{group.label}</span>
                    {/if}
                    <span class="count">{group.items.length}</span>
                  </div>
                {/if}
                {#each group.items as item (itemKey(item))}
                  {@const selected = pico.selectedKey === itemKey(item)}
                  {@const project = pico.display.groupBy === 'project' ? null : projectOf(item)}
                  {@const space = pico.display.groupBy === 'project' ? null : spaceOf(item)}
                  <!-- Its priority's icon, unless its group already says it. -->
                  {@const priority = pico.display.groupBy === 'priority' ? null : level(priorityOf(item), pico.priorities)}
                  {@const fresh = pico.isNew(item)}
                  {@const people = pico.facts(item).people}
                  {@render going(itemKey(item))}
                  <!-- A card you've acted on folds away; the next one opens in its place (pico.leave). -->
                  <div
                    role="presentation"
                    out:slide={{ duration: 180 }}
                    oncontextmenu={(e) => {
                      e.preventDefault()
                      menu = { item, x: e.clientX, y: e.clientY }
                      pico.track('card_menu', { kind: item.kind })
                    }}
                  >
                    {#if item.kind === 'decision'}
                      <Card
                        card={item.decision}
                        {project}
                        {space}
                        {now}
                        {selected}
                        {fresh}
                        {priority}
                        involved={people}
                        onselect={() => toggle(item)}
                        onchoose={(n) => {
                          pico.selectCard(item.decision.decision_id)
                          void pico.choose(n, 'mouse')
                        }}
                        onreply={() => reply(item)}
                        onask={() => pico.openChat(item.decision, 'mouse')}
                        onweigh={(option) => pico.read({ kind: 'choice', decisionId: item.decision.decision_id, option }, 'mouse')}
                        onopen={(url) => open(url, { decision: item.decision.decision_id })}
                      />
                    {:else}
                      <NoteCard
                        note={item.note}
                        {project}
                        {space}
                        {now}
                        {selected}
                        {fresh}
                        {priority}
                        involved={people}
                        acted={pico.acted.filter((k) => k.startsWith(`${item.note.id}:`)).map((k) => Number(k.split(':')[1]))}
                        onselect={() => toggle(item)}
                        onact={(index) => {
                          pico.selectNote(item.note.id)
                          void pico.act(item.note, index, 'mouse')
                        }}
                        onreply={() => reply(item)}
                        ondismiss={(why) => void pico.dismiss(item.note, 'mouse', why)}
                        onlater={(at) => void pico.putOff(item.note, at, 'mouse')}
                        onopen={(url) => open(url, { card: item.note.id, task_id: item.note.task_id })}
                        onread={(r) => pico.read(r, 'mouse')}
                        onsend={(text) => void pico.sendReply(item.note, text, 'mouse')}
                        onreact={(emoji) => void pico.react(item.note, emoji, 'mouse')}
                        ondanger={() => void pico.markDanger(item.note, 'mouse')}
                        onsafe={() => void pico.markSafe(item.note, 'mouse')}
                        onadversary={() => void pico.treatAsAdversarial(item.note, 'mouse')}
                        suggest={(q) => pico.api.suggest(q)}
                      />
                    {/if}
                  </div>
                {/each}
              </div>
            {/each}
            {@render going(END)}
          </div>
        </section>
      {:else if pico.allItems.length > 0}
        <!-- Everything's filtered out: said, so it isn't taken for nothing waiting. -->
        <div class="empty">
          <span
            >{pico.query.trim() && !filtered(pico.filters) && !pico.display.unreadOnly
              ? `No card has “${pico.query.trim()}”.`
              : pico.display.unreadOnly && !filtered(pico.filters) && !pico.query.trim()
                ? 'Nothing unread.'
                : 'No card matches the filters.'}</span
          >
          <button
            type="button"
            class="btn quiet"
            onclick={() => {
              pico.clearFilters('mouse')
              if (pico.display.unreadOnly) pico.setDisplay({ unreadOnly: false }, 'mouse')
              pico.stopFinding('mouse')
            }}>Show everything</button
          >
        </div>
      {:else if pico.requests.length === 0 && pico.going.length === 0 && pico.status !== 'connecting'}
        <div class="empty calm"><PicoSprite pose={pico.brief.done.length > 0 ? 'done' : 'idle'} accent={pico.accent} size={36} /><span>Nothing needs you.</span></div>
      {/if}
      {#if pico.brief.later.length > 0 && pico.display.showLater}
        <LaterList items={pico.brief.later} {now} oncancel={(key) => void pico.cancelLater(key, 'mouse')} />
      {/if}
    </div>
  {:else if pico.view === 'settings'}
    <div class="view">
      <Settings {pico} onopen={(url) => open(url, { from: 'settings' })} />
    </div>
  {:else if pico.view === 'tasks'}
    <div class="view">
      {#each tasks as section (section.label)}
        {#if section.items.length > 0}
          <section aria-label={section.label}>
            <h2>{section.label} <span class="count">{section.items.length}</span></h2>
            {#each section.items as task (task.task_id)}
              <TaskRow
                {task}
                {now}
                onopen={(url) => open(url, { task_id: task.task_id })}
                onread={() => pico.read({ kind: 'task', taskId: task.task_id, title: task.title }, 'mouse')}
              />
            {/each}
          </section>
        {/if}
      {/each}
      {#if !hasTasks}
        <div class="empty"><p>No tasks yet.</p></div>
      {/if}
    </div>
  {:else if pico.view === 'threads'}
    <div class="view">
      <ThreadList
        threads={pico.threads}
        filter={pico.threadFilter}
        {now}
        onfilter={(f) => pico.showThreads(f, 'mouse')}
        onopen={(t) => pico.read({ kind: 'thread', key: t.key, title: t.title }, 'mouse')}
        onlink={(url) => open(url, { from: 'threads' })}
      />
    </div>
  {:else if pico.view === 'history'}
    <div class="view">
      <HistoryList
        items={pico.handled}
        {now}
        onopen={(h) => pico.read({ kind: 'history', key: h.key, title: h.title }, 'mouse')}
      />
    </div>
  {:else}
    <div class="view chat" bind:this={history}>
      <div>
        {#if pico.exchanges.length === 0}
          <div class="empty"><p>No conversation yet.</p></div>
        {/if}
        <Feed {pico} exchanges={[...pico.exchanges].reverse()} />
      </div>
    </div>
  {/if}

  {#if footer}<Footer {pico} onsettings={() => settings('mouse')} />{/if}
  <StopDialog {pico} />
  <Reader {pico} onopen={(url) => open(url, { from: 'reader' })} />
  {#if menu}
    <CardMenu {pico} {...menu} onclose={() => (menu = null)} onopen={(url) => open(url, { from: 'card_menu' })} onreply={reply} />
  {/if}
</main>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    max-height: 100vh;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    /* Clipped, never scrolled (a focused reply, a card brought into view): its top, the prompt,
       stays put; only its lists scroll. */
    overflow: clip;
  }
  /* The reader needs room to read in: the panel grows (and the window with it), so its overlay
     never covers anything but the panel. */
  .panel.reading {
    min-height: min(520px, 100vh);
  }
  /* The desktop window's edge is macOS's own (its rim, with the window's shadow): no second one. */
  :global(body.desktop) .panel {
    max-height: var(--panel-max, 100vh);
    border: 0;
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
  .chat {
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
  .group-head .count {
    color: var(--dim);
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
    display: flex;
    align-items: flex-start;
    gap: 8px;
    color: var(--red);
    border-color: color-mix(in srgb, var(--red) 40%, transparent);
  }
  .banner.error .what {
    flex: 1;
    min-width: 0;
  }
  .banner.error button {
    flex: none;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    padding: 0 4px;
    border-radius: 4px;
  }
  .banner.error button:hover {
    background: var(--hover);
  }
  .banner.error .close {
    display: inline-flex;
    align-items: center;
    height: 18px;
    color: var(--dim);
  }
  .banner.error .again {
    font-weight: 500;
  }
  /* Now's line for the work going on: quiet, one line, opens Threads on Working. */
  .working {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    margin: 0 10px 8px;
    padding: 5px 10px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: none;
    color: var(--muted);
    font: 500 12px var(--sans);
    text-align: left;
  }
  .working:hover {
    background: var(--hover);
    color: var(--text);
  }
  .working span {
    flex: none;
  }
  .working .dim {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--dim);
    font-weight: 400;
  }
  .empty {
    padding: 8px 16px;
    color: var(--muted);
  }
  .empty p {
    margin: 0;
  }
  /* Nothing needs you: Pico, content, and a word. */
  .empty.calm {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 16px;
  }
  code {
    font: inherit;
    color: var(--muted);
  }
</style>
