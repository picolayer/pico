<script lang="ts">
  import { ExternalLink, X } from '@lucide/svelte'
  import { Dialog } from 'bits-ui'
  import { projectOf, type Monism } from '../monism.svelte'
  import Checks from './Checks.svelte'
  import Facts from './Facts.svelte'
  import ProjectChip from './ProjectChip.svelte'

  // The reader: one panel in the middle, over everything, for reading something in full (a next
  // step's whole proposal, a question's explanation, a card's facts or checks), so cards stay
  // short instead of unfolding into each other.
  let { monism, onopen }: { monism: Monism; onopen: (url: string) => void } = $props()

  const r = $derived(monism.reading)
  const note = $derived(r?.kind === 'step' ? monism.brief.cards.find((c) => c.id === r.cardId) : undefined)
  const step = $derived(r?.kind === 'step' ? note?.actions[r.index] : undefined)
  const project = $derived(note ? projectOf({ kind: 'note', note }) : null)
  const title = $derived(r === null ? '' : r.kind === 'step' ? (step?.label ?? 'This step is gone') : r.title)
  const done = $derived(r?.kind === 'step' && note ? monism.acted.includes(`${note.id}:${r.index}`) : false)

  function start() {
    if (r?.kind !== 'step' || !note) return
    const [card, index] = [note, r.index]
    monism.closeReader()
    void monism.act(card, index, 'mouse')
  }
</script>

<Dialog.Root open={r !== null} onOpenChange={(open) => (open ? null : monism.closeReader())}>
  <Dialog.Portal>
    <Dialog.Overlay class="reader-overlay" />
    <Dialog.Content
      class="reader"
      aria-describedby={undefined}
      onEscapeKeydown={(e) => {
        // Esc closes the reader only, not the card or the panel behind it.
        e.preventDefault()
        monism.closeReader()
      }}
    >
      <header>
        {#if project}<ProjectChip name={project} />{/if}
        <Dialog.Title class="reader-title">{title}</Dialog.Title>
        <Dialog.Close class="reader-close" aria-label="Close"><X size={14} /></Dialog.Close>
      </header>
      <div class="reader-body">
        {#if r?.kind === 'step' && step}
          {#if note}<p class="from">from “{note.title}”</p>{/if}
          {#if step.detail}<p class="lede">{step.detail}</p>{/if}
          {#if step.instructions}
            <h3>What the worker will be asked</h3>
            <pre>{step.instructions}</pre>
          {/if}
          {#if step.url}
            <a
              class="link"
              href={step.url}
              onclick={(e) => {
                e.preventDefault()
                onopen(step.url ?? '')
              }}>{step.url.replace(/^https?:\/\//, '')} <ExternalLink size={11} /></a
            >
          {/if}
        {:else if r?.kind === 'text'}
          <pre class="text">{r.text}</pre>
        {:else if r?.kind === 'facts'}
          <Facts facts={r.facts} />
        {:else if r?.kind === 'checks'}
          <Checks checks={r.checks} open {onopen} />
        {/if}
      </div>
      {#if r?.kind === 'step' && step && (step.instructions || step.continue_on !== undefined)}
        <footer>
          <Dialog.Close class="reader-button">close</Dialog.Close>
          <button type="button" class="reader-button primary" disabled={done} onclick={start}>
            {done ? 'started' : step.label}
          </button>
        </footer>
      {/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  :global(.reader-overlay) {
    position: fixed;
    inset: 0;
    background: var(--overlay);
  }
  /* The desktop window is the panel: dim it to its rounded corners, not past them. */
  :global(html.desktop .reader-overlay) {
    border-radius: var(--radius);
  }
  :global(.reader) {
    position: fixed;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    width: min(600px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    background: var(--panel);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    box-shadow: 0 12px 40px var(--shadow);
    color: var(--text);
    font: 13px/1.5 var(--mono);
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 14px 8px;
  }
  :global(.reader-title) {
    flex: 1;
    min-width: 0;
    margin: 0;
    font: 600 13px/1.4 var(--mono);
  }
  :global(.reader-close) {
    display: inline-flex;
    padding: 4px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--dim);
    cursor: pointer;
  }
  :global(.reader-close:hover) {
    color: var(--text);
    background: var(--raised);
  }
  .reader-body {
    overflow: auto;
    padding: 0 14px 14px;
  }
  .from {
    margin: 0 0 8px;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .lede {
    margin: 0 0 12px;
  }
  h3 {
    margin: 0 0 4px;
    color: var(--dim);
    font: 500 11px var(--sans);
  }
  pre {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    color: var(--muted);
    font: 12px/1.55 var(--mono);
  }
  pre.text {
    color: var(--text);
    font-size: 13px;
  }
  .link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-top: 10px;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 10px 14px;
    border-top: 1px solid var(--border);
  }
  :global(.reader-button) {
    padding: 4px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
    cursor: pointer;
  }
  :global(.reader-button.primary) {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
  }
  :global(.reader-button:disabled) {
    opacity: 0.5;
    cursor: default;
  }
</style>
