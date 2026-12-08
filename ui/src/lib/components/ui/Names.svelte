<script lang="ts">
  import { X } from '@lucide/svelte'

  // A few names picked from what there is (projects, contexts), as chips: type, and the first
  // name that starts so shows ahead of the caret; Tab or Return takes it (Return takes what you
  // typed when nothing matches). ⌫ in an empty box takes off the last one.
  let {
    label,
    names,
    options,
    placeholder = '',
    onchange,
  }: {
    label: string
    names: string[]
    options: string[]
    placeholder?: string
    onchange: (names: string[]) => void
  } = $props()

  let typed = $state('')
  const has = (n: string) => names.some((x) => x.toLowerCase() === n.toLowerCase())
  const match = $derived(
    typed.trim() === ''
      ? null
      : (options.find((o) => !has(o) && o.toLowerCase().startsWith(typed.trim().toLowerCase())) ?? null),
  )

  function add(name: string) {
    const n = name.trim()
    typed = ''
    if (n && !has(n)) onchange([...names, n])
  }

  function onkeydown(e: KeyboardEvent) {
    if ((e.key === 'Tab' && match) || e.key === 'Enter') {
      if (!match && !typed.trim()) return
      e.preventDefault()
      add(match ?? typed)
    } else if (e.key === 'Backspace' && typed === '' && names.length > 0) {
      onchange(names.slice(0, -1))
    }
  }
</script>

<div class="names" role="group" aria-label={label}>
  {#each names as n (n)}
    <span class="chip">
      {n}<button type="button" aria-label="Remove {n}" onclick={() => onchange(names.filter((x) => x !== n))}><X size={11} /></button>
    </span>
  {/each}
  <span class="entry">
    {#if match}<span class="ahead" aria-hidden="true"><span class="typed">{typed}</span>{match.slice(typed.trim().length)}</span>{/if}
    <input
      bind:value={typed}
      {onkeydown}
      onblur={() => typed.trim() && add(match ?? typed)}
      aria-label="Add to {label}"
      placeholder={names.length === 0 ? placeholder : ''}
      autocomplete="off"
      spellcheck="false"
    />
  </span>
</div>

<style>
  .names {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    min-height: 30px;
    box-sizing: border-box;
    padding: 3px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 1px 2px 1px 7px;
    border-radius: 5px;
    background: var(--hover);
    color: var(--text);
    font-size: 12px;
  }
  .chip button {
    display: inline-grid;
    place-items: center;
    width: 16px;
    height: 16px;
    padding: 0;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
  }
  .chip button:hover {
    color: var(--text);
  }
  .entry {
    position: relative;
    flex: 1;
    min-width: 90px;
  }
  .entry input,
  .ahead {
    box-sizing: border-box;
    width: 100%;
    padding: 2px 3px;
    border: 0;
    background: none;
    font: 13px var(--sans);
  }
  .entry input {
    position: relative;
    color: var(--text);
    outline: none;
  }
  .ahead {
    position: absolute;
    inset: 0;
    color: var(--muted);
    white-space: pre;
    pointer-events: none;
  }
  .ahead .typed {
    visibility: hidden;
  }
</style>
