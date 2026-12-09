<script lang="ts" generics="T extends string">
  import { ChevronsUpDown } from '@lucide/svelte'

  // One of a longer list (macOS's pop-up button): the choice, then up-and-down chevrons. The
  // system's own menu opens.
  let {
    label,
    options,
    value,
    onchange,
    id,
  }: {
    label: string
    options: readonly { value: T; label: string }[]
    value: T | null
    onchange: (value: T) => void
    id?: string
  } = $props()

  // WebKit counts a select as focused from the keyboard even when it was clicked or focused by
  // a popover opening, so its ring showed without a key pressed: it shows only once one is.
  let keyed = $state(false)
</script>

<span class="select">
  <select
    {id}
    aria-label={label}
    class:keyed
    onpointerdown={() => (keyed = false)}
    onkeydown={() => (keyed = true)}
    onkeyup={() => (keyed = true)}
    onblur={() => (keyed = false)}
    value={value ?? options[0]?.value ?? ''}
    onchange={(e) => onchange(e.currentTarget.value as T)}
  >
    {#each options as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
  </select>
  <ChevronsUpDown size={13} />
</span>

<style>
  .select {
    position: relative;
    display: inline-flex;
    align-items: center;
  }
  select {
    appearance: none;
    height: 26px;
    padding: 0 26px 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 7px;
    background: var(--hover);
    color: var(--text);
    font: 12px var(--sans);
    outline: none;
  }
  select:hover {
    border-color: var(--dim);
  }
  select.keyed:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .select :global(svg) {
    position: absolute;
    right: 8px;
    color: var(--dim);
    pointer-events: none;
  }
</style>
