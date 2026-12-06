<script lang="ts" generics="T extends string">
  import { RadioGroup } from 'bits-ui'
  import type { Snippet } from 'svelte'

  // Choices you can see (a theme, a look): a small picture of each, its name under it, the pick
  // ringed in the accent. Arrow keys move the pick.
  let {
    label,
    tiles,
    value,
    onchange,
    art,
  }: {
    label: string
    tiles: readonly { value: T; label: string; title?: string }[]
    value: T | null
    onchange: (value: T) => void
    /** The picture of a choice. */
    art: Snippet<[T]>
  } = $props()
</script>

<RadioGroup.Root
  class="tiles"
  aria-label={label}
  orientation="horizontal"
  loop
  value={value ?? ''}
  onValueChange={(v) => {
    if (v) onchange(v as T)
  }}
>
  {#each tiles as t (t.value)}
    <RadioGroup.Item value={t.value} class="tile" aria-label={t.label} title={t.title}>
      <span class="art">{@render art(t.value)}</span>
      <span class="name">{t.label}</span>
    </RadioGroup.Item>
  {/each}
</RadioGroup.Root>

<style>
  :global(.tiles) {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
  }
  :global(.tile) {
    display: grid;
    justify-items: center;
    gap: 6px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
  }
  :global(.tile .art) {
    display: block;
    width: 88px;
    height: 58px;
    overflow: hidden;
    border: 1px solid var(--border-strong);
    border-radius: 9px;
    outline: 2px solid transparent;
    outline-offset: 2px;
    transition: outline-color 0.12s;
  }
  :global(.tile:hover .art) {
    border-color: var(--dim);
  }
  :global(.tile[data-state='checked'] .art) {
    outline-color: var(--accent);
  }
  :global(.tile[data-state='checked'] .name) {
    color: var(--text);
    font-weight: 600;
  }
  :global(.tile:focus-visible) {
    outline: none;
  }
  :global(.tile:focus-visible .art) {
    outline-color: var(--dim);
  }
</style>
