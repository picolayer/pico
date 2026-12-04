<script lang="ts">
  import { ArrowRight, ExternalLink, FolderInput, Layers, Pencil } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { type Item, type Monism, projectOf, spaceOf } from '../monism.svelte'

  // A card's right-click menu: put it in another project, or rename its project. monism
  // remembers both (and where things from the card's source belong).
  let {
    monism,
    item,
    x,
    y,
    onclose,
    onopen,
  }: {
    monism: Monism
    item: Item
    x: number
    y: number
    onclose: () => void
    onopen: (url: string) => void
  } = $props()

  const current = $derived(projectOf(item))
  const space = $derived(spaceOf(item))
  const source = $derived(item.kind === 'note' ? item.note.source : item.decision.source)
  const others = $derived(monism.projects.filter((p) => p !== current))

  let menu: HTMLElement | undefined = $state()
  let editing = $state<'move' | 'rename' | 'space' | null>(null)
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

  async function edit(what: 'move' | 'rename' | 'space') {
    editing = what
    name = what === 'rename' ? (current ?? '') : what === 'space' ? (space ?? '') : ''
    await tick()
    field?.focus()
    field?.select()
  }

  // What it's about is read before the menu closes: closing it lets go of them.
  async function move(project: string) {
    const it = item
    onclose()
    await monism.moveToProject(it, project, 'mouse')
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault()
    const value = name.trim()
    // An empty space takes the project out of the one you gave it.
    if (!value && editing !== 'space') return
    const [it, from, what] = [item, current, editing]
    onclose()
    if (what === 'rename' && from) await monism.renameProject(from, value, 'mouse')
    else if (what === 'space' && from) await monism.setSpace(from, value, 'mouse')
    else await monism.moveToProject(it, value, 'mouse')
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
        >{editing === 'rename' ? `Rename ${current}` : editing === 'space' ? `What ${current} is part of` : 'Move to project'}</label
      >
      <input
        id="card-menu-name"
        bind:this={field}
        bind:value={name}
        list={editing === 'space' ? 'card-menu-spaces' : 'card-menu-projects'}
        autocomplete="off"
        placeholder={editing === 'rename' ? 'New name' : editing === 'space' ? 'Space, like Amplified or Personal' : 'Project'}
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
        {#each monism.spaces as p (p)}<option value={p}></option>{/each}
      </datalist>
      <button type="submit" class="go" aria-label={editing === 'rename' ? 'Rename' : editing === 'space' ? 'Set space' : 'Move'}
        ><ArrowRight size={13} /></button
      >
    </form>
  {:else}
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
