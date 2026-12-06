<script lang="ts">
  import type { HTMLInputAttributes, HTMLTextareaAttributes } from 'svelte/elements'

  // A text box, the same everywhere: one line, or several (`multiline`).
  type Props =
    | ({ multiline?: false; value?: string } & Omit<HTMLInputAttributes, 'value'>)
    | ({ multiline: true; value?: string } & Omit<HTMLTextareaAttributes, 'value'>)
  let { value = $bindable(''), multiline = false, class: extra = '', ...rest }: Props = $props()
</script>

{#if multiline}
  <textarea class="field {extra}" bind:value {...rest as HTMLTextareaAttributes}></textarea>
{:else}
  <input class="field {extra}" bind:value {...rest as HTMLInputAttributes} />
{/if}

<style>
  .field {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    padding: 6px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    font: 13px var(--sans);
    outline: none;
  }
  textarea.field {
    resize: vertical;
    line-height: 1.4;
  }
  .field:focus {
    border-color: var(--dim);
  }
  .field::placeholder {
    color: var(--dim);
  }
</style>
