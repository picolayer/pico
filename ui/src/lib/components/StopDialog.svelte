<script lang="ts">
  import { AlertDialog } from 'bits-ui'
  import type { Monism } from '../monism.svelte'

  let { monism }: { monism: Monism } = $props()

  const running = $derived(monism.brief.in_progress.length)
</script>

<AlertDialog.Root open={monism.confirmingStop} onOpenChange={(open) => (open ? null : monism.cancelStop())}>
  <AlertDialog.Portal>
    <AlertDialog.Overlay class="stop-overlay" />
    <AlertDialog.Content class="stop-dialog">
      <AlertDialog.Title class="stop-title">Stop every worker?</AlertDialog.Title>
      <AlertDialog.Description class="stop-description">
        {running === 1 ? '1 worker' : `${running} workers`} will stop now. Their tasks stay in the log.
      </AlertDialog.Description>
      <div class="stop-actions">
        <AlertDialog.Cancel class="stop-button">cancel</AlertDialog.Cancel>
        <AlertDialog.Action class="stop-button danger" onclick={() => void monism.stopAll()}>stop all</AlertDialog.Action>
      </div>
    </AlertDialog.Content>
  </AlertDialog.Portal>
</AlertDialog.Root>

<style>
  :global(.stop-overlay) {
    position: fixed;
    inset: 0;
    background: var(--overlay);
  }
  :global(html.desktop .stop-overlay) {
    border-radius: var(--radius);
  }
  :global(.stop-dialog) {
    position: fixed;
    left: 50%;
    top: 30%;
    transform: translate(-50%, -50%);
    width: min(380px, calc(100vw - 32px));
    padding: 16px;
    background: var(--panel);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    color: var(--text);
    font: 13px/1.5 var(--sans);
  }
  :global(.stop-title) {
    margin: 0 0 6px;
    font: 600 14px var(--sans);
  }
  :global(.stop-description) {
    margin: 0;
    color: var(--muted);
  }
  .stop-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
  }
  :global(.stop-button) {
    padding: 4px 12px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
  }
  :global(.stop-button.danger) {
    color: var(--text);
    background: color-mix(in srgb, var(--red) 70%, black);
    border-color: transparent;
  }
  :global(.stop-button:hover) {
    border-color: var(--dim);
    background: var(--hover);
  }
  :global(.stop-button.danger:hover) {
    background: color-mix(in srgb, var(--red) 82%, black);
  }
</style>
