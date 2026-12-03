<script lang="ts">
  import { OctagonX } from '@lucide/svelte'
  import { Button } from 'bits-ui'
  import { MOD } from '../format'
  import type { Monism } from '../monism.svelte'

  let { monism, desktop }: { monism: Monism; desktop: boolean } = $props()

  const label = $derived({ connecting: 'connecting', live: 'live', offline: 'offline', unauthorized: 'signed out' }[monism.status])
</script>

<footer>
  <span class="hints">
    {#if monism.cards.length > 1}<span><kbd>↑↓</kbd> select</span>{/if}
    {#if monism.cards.length > 0}<span><kbd>{MOD}1–9</kbd> answer</span>{/if}
    <span><kbd>↵</kbd> send</span>
    <span><kbd>esc</kbd> {desktop ? 'close' : 'clear'}</span>
  </span>
  <span class="status {monism.status}"><span aria-hidden="true">●</span> {label}</span>
  <Button.Root
    class="stop"
    disabled={monism.brief.in_progress.length === 0}
    onclick={() => (monism.confirmingStop = true)}
    title="Stop every worker ({MOD}.)"
  >
    <OctagonX size={13} /> stop all
  </Button.Root>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 8px 12px 8px 16px;
    border-top: 1px solid var(--border);
    font: 11px var(--sans);
    color: var(--dim);
  }
  .hints {
    flex: 1;
    display: flex;
    gap: 14px;
    flex-wrap: wrap;
  }
  kbd {
    margin-right: 3px;
  }
  .status.live span {
    color: var(--green);
  }
  .status.offline span,
  .status.unauthorized span {
    color: var(--red);
  }
  footer :global(.stop) {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 3px 8px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: none;
    color: var(--muted);
    font: 11px var(--sans);
    cursor: pointer;
  }
  footer :global(.stop:hover:not(:disabled)) {
    color: var(--red);
    border-color: color-mix(in srgb, var(--red) 50%, transparent);
  }
  footer :global(.stop:disabled) {
    opacity: 0.4;
    cursor: default;
  }
</style>
