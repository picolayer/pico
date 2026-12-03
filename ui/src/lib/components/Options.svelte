<script lang="ts" module>
  export type Option = {
    label: string
    onpick: () => void
    /** The one to pick if unsure: shown first, starred. */
    recommended?: boolean
    /** Opens a page rather than doing something. */
    link?: boolean
    /** Already done from here. */
    done?: boolean
    /** Secondary (reply, dismiss): quieter. */
    quiet?: boolean
    keys?: string[]
    /** A word before the keys ("type, then"). */
    hint?: string
  }
</script>

<script lang="ts">
  import { Check, ExternalLink, Star } from '@lucide/svelte'
  import Keys from './Keys.svelte'

  // What you can do with a card: one per line, recommended first, keys on the right.
  let { options }: { options: Option[] } = $props()
</script>

<ul class="options" aria-label="Options">
  {#each options as o, i (i)}
    <li>
      <button
        type="button"
        class="option"
        class:recommended={o.recommended}
        class:quiet={o.quiet}
        disabled={o.done}
        onclick={(e) => {
          e.stopPropagation()
          o.onpick()
        }}
      >
        <span class="mark" aria-hidden="true">
          {#if o.done}<Check size={13} />{:else if o.recommended}<Star size={12} />{/if}
        </span>
        <span class="label">{o.label}</span>
        {#if o.link}<ExternalLink size={11} />{/if}
        {#if o.recommended}<span class="sr-only">(recommended)</span>{/if}
        <span class="keys">
          {#if o.hint}<span class="hint">{o.hint}</span>{/if}
          {#if o.keys}<Keys keys={o.keys} />{/if}
        </span>
      </button>
    </li>
  {/each}
</ul>

<style>
  .options {
    list-style: none;
    margin: 8px 0 0;
    padding: 4px 0 0;
    border-top: 1px solid var(--border);
    display: grid;
    gap: 1px;
  }
  .option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 4px 6px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .option:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }
  .option:disabled {
    color: var(--muted);
    cursor: default;
  }
  .mark {
    flex: none;
    display: inline-flex;
    width: 14px;
    color: var(--accent);
  }
  .done .mark,
  .option:disabled .mark {
    color: var(--green);
  }
  .label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .recommended .label {
    font-weight: 600;
  }
  .quiet {
    color: var(--muted);
  }
  .keys {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .hint {
    color: var(--dim);
    font: 11px var(--sans);
  }
</style>
