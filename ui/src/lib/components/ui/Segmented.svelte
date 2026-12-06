<script lang="ts" generics="T extends string">
  import { RadioGroup } from 'bits-ui'
  import type { Component } from 'svelte'

  // A few choices side by side, one picked (macOS's segmented control). Arrow keys move the pick.
  type Option = { value: T; label: string; icon?: Component<{ size?: number }>; title?: string }
  let {
    label,
    options,
    value,
    onchange,
  }: { label: string; options: readonly Option[]; value: T | null; onchange: (value: T) => void } = $props()
</script>

<RadioGroup.Root
  class="segmented"
  aria-label={label}
  orientation="horizontal"
  loop
  value={value ?? ''}
  onValueChange={(v) => {
    if (v) onchange(v as T)
  }}
>
  {#each options as o (o.value)}
    <RadioGroup.Item value={o.value} class="segment" title={o.title}>
      {#if o.icon}<o.icon size={13} />{/if}<span>{o.label}</span>
    </RadioGroup.Item>
  {/each}
</RadioGroup.Root>

<style>
  :global(.segmented) {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 2px;
    padding: 2px;
    border-radius: 8px;
    background: var(--hover);
  }
  :global(.segment) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
    white-space: nowrap;
  }
  :global(.segment:hover) {
    color: var(--text);
  }
  :global(.segment[data-state='checked']) {
    border-color: var(--border-strong);
    background: var(--segment-on);
    color: var(--text);
  }
  :global(.segment:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
</style>
