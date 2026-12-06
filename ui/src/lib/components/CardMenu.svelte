<script lang="ts">
  import { AlarmClock, ArrowRight, Check, ExternalLink, FolderInput, Layers, MessageSquare, MessageSquareX, Pencil, Reply } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { type Item, type Pico, projectOf, spaceOf } from '../pico.svelte'
  import { laterTimes } from './DismissChoices.svelte'

  // A card's right-click menu: quick actions first (done, ask, later, not needed), then put it in
  // another project or rename its project. Pico remembers both (and where things from the card's
  // source belong).
  let {
    pico,
    item,
    x,
    y,
    onclose,
    onopen,
    onreply,
  }: {
    pico: Pico
    item: Item
    x: number
    y: number
    onclose: () => void
    onopen: (url: string) => void
    /** Open the card's reply box: ask about it, or answer in your own words. */
    onreply: (item: Item) => void
  } = $props()

  const times = laterTimes(new Date())

  const current = $derived(projectOf(item))
  const space = $derived(spaceOf(item))
  const source = $derived(item.kind === 'note' ? item.note.source : item.decision.source)
  const others = $derived(pico.projects.filter((p) => p !== current))

  let menu: HTMLElement | undefined = $state()
  let editing = $state<'move' | 'rename' | 'space' | 'why' | null>(null)
  let name = $state('')
  let field: HTMLInputElement | undefined = $state()
  // Kept on screen: moved up or left when it would run off the window.
  let at = $state({ left: 0, top: 0 })

  $effect(() => {
    void editing
    if (!menu) return
    const r = menu.getBoundingClientRect()
    at = {
      left: Math.max(4, Math.min(x, window.innerWidth - r.width - 4)),
      top: Math.max(4, Math.min(y, window.innerHeight - r.height - 4)),
    }
  })

  async function edit(what: 'move' | 'rename' | 'space' | 'why') {
    editing = what
    name = what === 'rename' ? (current ?? '') : what === 'space' ? (space ?? '') : ''
    await tick()
    field?.focus()
    field?.select()
  }

  // What it's about is read before the menu closes: closing it lets go of them.
  function done() {
    const it = item
    onclose()
    if (it.kind === 'note') void pico.dismiss(it.note, 'mouse')
  }

  function later(at: Date) {
    const it = item
    onclose()
    if (it.kind === 'note') void pico.putOff(it.note, at, 'mouse')
    else void pico.putOffDecision(it.decision, at, 'mouse')
  }

  function ask() {
    const it = item
    onclose()
    // A decision has its own chat; a card's questions go in its reply box.
    if (it.kind === 'decision') pico.openChat(it.decision, 'mouse')
    else onreply(it)
  }

  function replyTo() {
    const it = item
    onclose()
    onreply(it)
  }

  async function move(project: string) {
    const it = item
    onclose()
    await pico.moveToProject(it, project, 'mouse')
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault()
    const value = name.trim()
    const [it, from, what] = [item, current, editing]
    // Not needed: why, if you like (Pico learns from it).
    if (what === 'why') {
      onclose()
      if (it.kind === 'note') await pico.dismiss(it.note, 'mouse', value || undefined)
      return
    }
    // An empty space takes the project out of the one you gave it.
    if (!value && editing !== 'space') return
    onclose()
    if (what === 'rename' && from) await pico.renameProject(from, value, 'mouse')
    else if (what === 'space' && from) await pico.setSpace(from, value, 'mouse')
    else await pico.moveToProject(it, value, 'mouse')
  }

  /** On the page itself, not inside the panel: in the island the panel sits in a moved box, and a
   * fixed menu inside it opened down and to the right of the pointer, not at it. */
  function onPage(node: HTMLElement) {
    document.body.appendChild(node)
    return { destroy: () => node.remove() }
  }
</script>

<svelte:window
  onmousedown={(e) => {
    if (menu && !menu.contains(e.target as Node)) onclose()
  }}
  onblur={onclose}
/>

<div
  class="card-menu"
  role="menu"
  aria-label="Card"
  tabindex="-1"
  bind:this={menu}
  use:onPage
  style:left="{at.left}px"
  style:top="{at.top}px"
>
  {#if editing}
    <form onsubmit={submit}>
      <label for="card-menu-name"
        >{editing === 'rename'
          ? `Rename ${current}`
          : editing === 'space'
            ? `What ${current} is part of`
            : editing === 'why'
              ? 'Not needed'
              : 'Move to project'}</label
      >
      <input
        id="card-menu-name"
        bind:this={field}
        bind:value={name}
        list={editing === 'space' ? 'card-menu-spaces' : editing === 'why' ? undefined : 'card-menu-projects'}
        autocomplete="off"
        placeholder={editing === 'rename'
          ? 'New name'
          : editing === 'space'
            ? 'Space, like Amplified or Personal'
            : editing === 'why'
              ? 'Why? (optional) Pico learns from it'
              : 'Project'}
        onkeydown={(e) => {
          if (e.key === 'Escape') {
            e.preventDefault()
            onclose()
          }
        }}
      />
      <datalist id="card-menu-projects">
        {#each others as p (p)}<option value={p}></option>{/each}
      </datalist>
      <datalist id="card-menu-spaces">
        {#each pico.spaces as p (p)}<option value={p}></option>{/each}
      </datalist>
      <button
        type="submit"
        class="go"
        aria-label={editing === 'rename' ? 'Rename' : editing === 'space' ? 'Set space' : editing === 'why' ? 'Put away' : 'Move'}
        ><ArrowRight size={13} /></button
      >
    </form>
  {:else}
    {#if item.kind === 'note'}
      <button type="button" role="menuitem" onclick={done}><Check size={13} /> Done</button>
    {/if}
    <button type="button" role="menuitem" onclick={ask}
      ><MessageSquare size={13} /> {item.kind === 'decision' ? 'Ask about it…' : 'Ask or reply…'}</button
    >
    {#if item.kind === 'decision'}
      <button type="button" role="menuitem" onclick={replyTo}><Reply size={13} /> Answer in your words…</button>
    {/if}
    <div class="label">Later</div>
    {#each times as t (t.label)}
      <button type="button" role="menuitem" onclick={() => later(t.at)}><AlarmClock size={13} /> {t.label}</button>
    {/each}
    {#if item.kind === 'note'}
      <button type="button" role="menuitem" onclick={() => void edit('why')}><MessageSquareX size={13} /> Not needed…</button>
    {/if}
    <div class="sep"></div>
    {#if others.length > 0}
      <div class="label">Move to</div>
      {#each others.slice(0, 8) as p (p)}
        <button type="button" role="menuitem" onclick={() => void move(p)}><FolderInput size={13} /> {p}</button>
      {/each}
    {/if}
    <button type="button" role="menuitem" onclick={() => void edit('move')}><FolderInput size={13} /> Another project…</button>
    {#if current}
      <div class="sep"></div>
      <button type="button" role="menuitem" onclick={() => void edit('rename')}><Pencil size={13} /> Rename “{current}”…</button>
      <button type="button" role="menuitem" onclick={() => void edit('space')}
        ><Layers size={13} /> {space ? `“${current}” is part of ${space}…` : `What “${current}” is part of…`}</button
      >
    {/if}
    {#if source?.url}
      <div class="sep"></div>
      <button
        type="button"
        role="menuitem"
        onclick={() => {
          const url = source.url!
          onclose()
          onopen(url)
        }}><ExternalLink size={13} /> Open in Slack</button
      >
    {/if}
  {/if}
</div>

<style>
  .card-menu {
    position: fixed;
    z-index: 30;
    min-width: 200px;
    max-width: 280px;
    max-height: calc(100vh - 8px);
    overflow-y: auto;
    padding: 4px;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--panel);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.2);
    font: 13px var(--sans);
  }
  .label {
    padding: 4px 8px 2px;
    color: var(--dim);
    font-size: 11px;
  }
  button[role='menuitem'] {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 8px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  button[role='menuitem'] :global(svg) {
    flex: none;
    color: var(--dim);
  }
  button[role='menuitem']:hover,
  button[role='menuitem']:focus-visible {
    background: var(--hover);
    outline: none;
  }
  .sep {
    height: 1px;
    margin: 4px 6px;
    background: var(--border);
  }
  form {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px;
    padding: 4px;
  }
  form label {
    grid-column: 1 / -1;
    color: var(--dim);
    font-size: 11px;
  }
  input {
    min-width: 0;
    padding: 5px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--raised);
    color: var(--text);
    font: 13px var(--sans);
    outline: none;
  }
  .go {
    display: inline-flex;
    align-items: center;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: var(--text);
  }
  .go:hover {
    background: var(--hover);
  }
</style>
