<script lang="ts">
  import { MOD } from '../format'
  import type { Monism } from '../monism.svelte'

  let { monism, input = $bindable() }: { monism: Monism; input?: HTMLInputElement } = $props()

  const placeholder = $derived(
    monism.takesText ? `Type an answer and press ${MOD}Return, or tell monism what to do…` : 'Tell monism what to do…',
  )

  function focusOnMount(node: HTMLInputElement) {
    node.focus()
  }
</script>

<label class="prompt">
  <span class="chevron" aria-hidden="true">❯</span>
  <span class="sr-only">Message to monism</span>
  <input
    bind:this={input}
    bind:value={monism.draft}
    use:focusOnMount
    {placeholder}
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
    border-top: 1px solid var(--border);
    background: var(--bg);
    cursor: text;
  }
  .chevron {
    color: var(--muted);
    font-size: 15px;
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
