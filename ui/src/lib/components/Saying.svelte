<script lang="ts">
  import { Undo2 } from '@lucide/svelte'
  import { MOD } from '../format'

  // What you just sent from the prompt, while it waits (Settings → Undo → What you tell Pico): a
  // chip at the start of the prompt counting down; a click (or ⌘Z) brings the text back.
  let { at, secs, onundo }: { at: number; secs: number; onundo: () => void } = $props()

  let now = $state(Date.now())
  $effect(() => {
    const t = setInterval(() => (now = Date.now()), 200)
    return () => clearInterval(t)
  })
  const left = $derived(Math.max(0, Math.ceil((at - now) / 1000)))
  const part = $derived(Math.min(1, Math.max(0, (at - now) / (secs * 1000))))
</script>

<button
  type="button"
  class="saying"
  data-testid="saying"
  aria-label="Undo sending, {left} seconds left"
  title="Undo ({MOD}Z): back in the prompt"
  onmousedown={(e) => e.stopPropagation()}
  onclick={(e) => {
    e.preventDefault()
    onundo()
  }}
>
  <Undo2 size={12} />
  <span>Sent · {left} s</span>
  <span class="fuse" style="width: {part * 100}%"></span>
</button>

<style>
  .saying {
    position: relative;
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 5px;
    align-self: center;
    height: 24px;
    margin-left: 6px;
    padding: 0 9px;
    overflow: hidden;
    border: 1px solid var(--accent);
    border-radius: 999px;
    background: none;
    color: var(--accent);
    font: 600 11.5px var(--sans);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .saying:hover {
    background: var(--hover);
  }
  .fuse {
    position: absolute;
    bottom: 0;
    left: 0;
    height: 2px;
    background: var(--accent);
    transition: width 0.2s linear;
  }
</style>
