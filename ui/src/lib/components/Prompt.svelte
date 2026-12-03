<script lang="ts">
  import { CornerDownRight, X } from '@lucide/svelte'
  import { MOD } from '../format'
  import type { Item, Monism } from '../monism.svelte'

  let { monism, input = $bindable() }: { monism: Monism; input?: HTMLInputElement } = $props()

  const title = (item: Item) => (item.kind === 'note' ? item.note.title : item.decision.question)
  const placeholder = $derived(
    monism.replyTarget ? 'Ask about it, or say what to do instead…' : 'Tell monism what to do…',
  )
  const tip = $derived(
    monism.currentItem
      ? `Return sends to monism · ${MOD}Return replies to the open card`
      : 'Return sends · ↓ opens the cards',
  )

  function focusOnMount(node: HTMLInputElement) {
    node.focus()
  }
</script>

<!-- Clicking into the prompt closes the open card: typing here is a new request (unless replying). -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<label class="prompt" onmousedown={() => monism.deselect()}>
  <svg class="ring" viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><circle cx="8" cy="8" r="5.6" /></svg>
  {#if monism.replyTarget}
    <span class="replying" data-testid="replying">
      <CornerDownRight size={12} />
      <span class="to">{title(monism.replyTarget)}</span>
      <button
        type="button"
        aria-label="Stop replying"
        onclick={(e) => {
          e.preventDefault()
          monism.replyTarget = null
          input?.focus()
        }}><X size={12} /></button
      >
    </span>
  {/if}
  <input
    aria-label="Message to monism"
    bind:this={input}
    bind:value={monism.draft}
    use:focusOnMount
    {placeholder}
    title={tip}
    autocomplete="off"
    autocapitalize="off"
    spellcheck="false"
  />
</label>

<style>
  .prompt {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border);
    background: var(--bg);
    cursor: text;
  }
  /* monism's mark: a bold ring. */
  .ring {
    flex: none;
    fill: none;
    stroke: var(--accent);
    stroke-width: 2.6;
  }
  .replying {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 40%;
    padding: 2px 4px 2px 8px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--accent) 14%, transparent);
    color: var(--accent);
    font: 12px var(--sans);
  }
  .to {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .replying button {
    display: inline-flex;
    padding: 2px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  .replying button:hover {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
  }
  input {
    flex: 1;
    min-width: 0;
    background: none;
    border: 0;
    outline: none;
    color: var(--text);
    font: 15px/1.4 var(--mono);
    caret-color: var(--cursor);
  }
  input::placeholder {
    color: var(--dim);
  }
</style>
