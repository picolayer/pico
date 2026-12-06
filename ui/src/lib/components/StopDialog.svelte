<script lang="ts">
  import { AlertDialog } from 'bits-ui'
  import type { Pico } from '../pico.svelte'

  let { pico }: { pico: Pico } = $props()

  const running = $derived(pico.brief.in_progress.length)
</script>

<AlertDialog.Root open={pico.confirmingStop} onOpenChange={(open) => (open ? null : pico.cancelStop())}>
  <AlertDialog.Portal>
    <AlertDialog.Overlay class="stop-overlay" />
    <AlertDialog.Content class="stop-dialog">
      <AlertDialog.Title class="stop-title">Stop every worker?</AlertDialog.Title>
      <AlertDialog.Description class="stop-description">
        {running === 1 ? '1 worker' : `${running} workers`} will stop now. Their tasks stay in the log.
      </AlertDialog.Description>
      <div class="stop-actions">
        <AlertDialog.Cancel class="btn">Cancel</AlertDialog.Cancel>
        <AlertDialog.Action class="btn danger" onclick={() => void pico.stopAll()}>Stop all</AlertDialog.Action>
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
</style>
