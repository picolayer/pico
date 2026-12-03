<script lang="ts">
  // A keyboard shortcut drawn as keycaps, with icons for the symbol keys: fonts render ⌘ and ⌫
  // badly at small sizes (monospace fonts often lack them altogether).
  import { ArrowDown, ArrowUp, ArrowBigUp, ArrowRightToLine, Command, CornerDownLeft, Delete } from '@lucide/svelte'
  import { IS_MAC } from '../format'

  /** Keys in order: `mod` (⌘, or Ctrl off the Mac), `shift`, `enter`, `backspace`, `tab`, `up`,
   * `down`, or any text (`1`, `1–9`, `esc`). */
  let { keys }: { keys: string[] } = $props()

  const icons = {
    shift: ArrowBigUp,
    enter: CornerDownLeft,
    backspace: Delete,
    tab: ArrowRightToLine,
    up: ArrowUp,
    down: ArrowDown,
  } as const
  const names: Record<string, string> = {
    mod: IS_MAC ? 'Command' : 'Control',
    shift: 'Shift',
    enter: 'Return',
    backspace: 'Delete',
    tab: 'Tab',
    up: 'Up',
    down: 'Down',
  }
</script>

<span class="keys" aria-label={keys.map((k) => names[k] ?? k).join(' ')}>
  {#each keys as key, i (i)}
    <kbd aria-hidden="true">
      {#if key === 'mod' && IS_MAC}<Command size={10} strokeWidth={2.25} />
      {:else if key === 'mod'}Ctrl
      {:else if key in icons}
        {@const Icon = icons[key as keyof typeof icons]}
        <Icon size={10} strokeWidth={2.25} />
      {:else}{key}{/if}
    </kbd>
  {/each}
</span>

<style>
  .keys {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    vertical-align: middle;
  }
  kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 16px;
    height: 16px;
    padding: 0 4px;
    border: 1px solid var(--border-strong);
    border-bottom-width: 2px;
    border-radius: 4px;
    background: var(--bg);
    color: var(--muted);
    font: 500 10px/1 var(--sans);
  }
</style>
