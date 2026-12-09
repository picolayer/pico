<script lang="ts">
  import { Box, Check, ChevronDown } from '@lucide/svelte'
  import { Popover } from 'bits-ui'
  import { onCloseMenus } from '../menus'
  import { lookOf, PROJECT_COLORS, PROJECT_ICONS, projectColor, projectIcon } from '../looks.svelte'
  import type { Pico } from '../pico.svelte'

  // A project's colour and icon (Settings → Projects): the button shows them; it opens the
  // colours and the icons, each kept as soon as it's picked, on every device.
  let { pico, project }: { pico: Pico; project: string } = $props()

  let open = $state(false)
  $effect(() => onCloseMenus(() => (open = false)))

  const look = $derived(lookOf(project))
  const Icon = $derived(projectIcon(project) ?? Box)
  const color = $derived(projectColor(project))
</script>

<Popover.Root bind:open>
  <Popover.Trigger class="look-button" aria-label="Colour and icon for {project}" title="Colour and icon">
    <span class="art" style:color><Icon size={14} /></span>
    <ChevronDown size={12} />
  </Popover.Trigger>
  <Popover.Content
    class="menu look-picker"
    align="end"
    sideOffset={6}
    aria-label="Colour and icon for {project}"
    onOpenAutoFocus={(e) => {
      e.preventDefault()
      ;(e.currentTarget as HTMLElement | null)?.focus()
    }}
  >
    <div class="title">Colour</div>
    <div class="swatches" role="radiogroup" aria-label="Colour">
      {#each PROJECT_COLORS as c (c.value)}
        {@const on = look?.color === c.value}
        <button
          type="button"
          class="swatch"
          role="radio"
          aria-checked={on}
          aria-label={c.label}
          title={c.label}
          style:background={c.hex}
          onclick={() => void pico.setProjectLook(project, { color: on ? null : c.value }, 'mouse')}
          >{#if on}<Check size={11} strokeWidth={3} />{/if}</button
        >
      {/each}
    </div>
    <div class="title">Icon</div>
    <div class="icons" role="radiogroup" aria-label="Icon">
      {#each PROJECT_ICONS as i (i.value)}
        {@const on = look?.icon === i.value}
        <button
          type="button"
          class="icon"
          class:on
          role="radio"
          aria-checked={on}
          aria-label={i.label}
          title={i.label}
          style:color={on ? color : undefined}
          onclick={() => void pico.setProjectLook(project, { icon: on ? null : i.value }, 'mouse')}><i.icon size={15} /></button
        >
      {/each}
    </div>
    {#if look}
      <button type="button" class="reset" onclick={() => void pico.setProjectLook(project, { color: null, icon: null }, 'mouse')}
        >Back to its own</button
      >
    {/if}
  </Popover.Content>
</Popover.Root>

<style>
  :global(.look-button) {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 6px 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 7px;
    background: var(--hover);
    color: var(--dim);
  }
  :global(.look-button:hover) {
    border-color: var(--dim);
  }
  .art {
    display: inline-flex;
  }
  :global(.look-picker) {
    display: grid;
    gap: 6px;
    width: 236px;
    padding: 10px;
    outline: none;
  }
  .title {
    color: var(--dim);
    font: 500 11px var(--sans);
  }
  .swatches {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    gap: 4px;
  }
  .swatch {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    aspect-ratio: 1;
    padding: 0;
    border: 0;
    border-radius: 50%;
    color: #fff;
  }
  .swatch:hover {
    filter: brightness(1.15);
  }
  .icons {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
  }
  .icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    aspect-ratio: 1;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--muted);
  }
  .icon:hover {
    background: var(--hover);
    color: var(--text);
  }
  .icon.on {
    background: var(--hover);
  }
  .reset {
    justify-self: start;
    padding: 4px 0;
    border: 0;
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
  }
  .reset:hover {
    color: var(--text);
  }
</style>
