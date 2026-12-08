<script lang="ts">
  import type { Snippet } from 'svelte'

  // One setting in a Group: what it is on the left (and a line about it), its control on the right.
  // `stacked`: the control goes under the label, across the row (tiles, a text box, a list).
  let {
    label,
    detail,
    for: forId,
    stacked = false,
    children,
  }: {
    label?: string
    detail?: string
    /** The control's id, so clicking the label reaches it. */
    for?: string
    stacked?: boolean
    children?: Snippet
  } = $props()
</script>

<div class="row" class:stacked>
  {#if label || detail}
    <div class="text">
      {#if label}
        {#if forId}<label class="label" for={forId}>{label}</label>{:else}<span class="label">{label}</span>{/if}
      {/if}
      {#if detail}<span class="detail">{detail}</span>{/if}
    </div>
  {/if}
  {#if children}<div class="control">{@render children()}</div>{/if}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 44px;
    padding: 9px 14px;
    box-sizing: border-box;
  }
  /* Rows in a group are parted by a hairline. */
  .row:not(:first-child) {
    border-top: 1px solid var(--border);
  }
  .stacked {
    flex-direction: column;
    align-items: stretch;
    gap: 10px;
    padding: 12px 14px;
  }
  .text {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .label {
    color: var(--text);
    font: 13px var(--sans);
  }
  .detail {
    color: var(--dim);
    font-size: 12px;
    line-height: 1.4;
    /* A detail of more than one line keeps its lines. */
    white-space: pre-line;
  }
  .control {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    min-width: 0;
  }
  /* Stacked, what's in it goes down the row: a text, then what to do with it. */
  .stacked .control {
    flex: auto;
    flex-direction: column;
    align-items: stretch;
    justify-content: flex-start;
  }
</style>
