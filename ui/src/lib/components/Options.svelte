<script lang="ts" module>
  export type Option = {
    label: string
    /** One line under the label: what it does and why. */
    detail?: string
    /** Open its pros and cons in the reader (a decision's option, laid out). */
    onweigh?: () => void
    onpick: () => void
    /** The one to pick if unsure: shown first, starred. */
    recommended?: boolean
    /** Opens a page rather than doing something. */
    link?: boolean
    /** Already done (from here, or by other work since: then `doneBy` says what did it). */
    done?: boolean
    /** Other work is doing it now. */
    busy?: boolean
    doneBy?: string
    /** Open the whole proposal in the reader. */
    onread?: () => void
    /** Secondary (reply, dismiss): quieter. */
    quiet?: boolean
    /** Its keyboard shortcut, shown in a tooltip after hovering a moment. */
    keys?: string[]
    /** Words before the shortcut in the tooltip ("type, then"). */
    hint?: string
  }
</script>

<script lang="ts">
  import { Check, ExternalLink, LoaderCircle, Maximize2, Scale, Star } from '@lucide/svelte'
  import { ariaShortcut, shortcut } from '../format'

  // What you can do with a card: one per line, recommended first. Shortcuts stay out of sight
  // until you hover an option for a moment.
  let { options }: { options: Option[] } = $props()

  const tip = (o: Option) => (o.keys ? [o.hint, shortcut(o.keys)].filter(Boolean).join(' ') : undefined)
</script>

<ul class="options" aria-label="Options">
  {#each options as o, i (i)}
    <li>
      <button
        type="button"
        class="option"
        class:recommended={o.recommended}
        class:quiet={o.quiet}
        disabled={o.done || o.busy}
        title={o.done || o.busy ? o.doneBy : tip(o)}
        aria-keyshortcuts={o.keys ? ariaShortcut(o.keys) : undefined}
        onclick={(e) => {
          e.stopPropagation()
          o.onpick()
        }}
      >
        <span class="mark" aria-hidden="true">
          {#if o.done}<Check size={13} />{:else if o.busy}<LoaderCircle size={12} />{:else if o.recommended}<Star
              size={12}
            />{/if}
        </span>
        <span class="text">
          <span class="label"
            >{o.label}{#if o.link}&nbsp;<ExternalLink size={11} />{/if}{#if o.recommended}<span class="sr-only">
                (recommended)</span
              >{/if}{#if (o.done || o.busy) && o.doneBy}<span class="sr-only"> ({o.doneBy})</span>{/if}</span
          >
          {#if o.detail}<span class="detail">{o.detail}</span>{/if}
        </span>
      </button>
      {#if o.onweigh}
        <button
          type="button"
          class="read"
          aria-label="Pros and cons of “{o.label}”"
          title="Pros and cons"
          onclick={(e) => {
            e.stopPropagation()
            o.onweigh?.()
          }}><Scale size={13} /></button
        >
      {/if}
      {#if o.onread}
        <button
          type="button"
          class="read"
          aria-label="Read all of “{o.label}”"
          title="Read the whole proposal"
          onclick={(e) => {
            e.stopPropagation()
            o.onread?.()
          }}><Maximize2 size={12} /></button
        >
      {/if}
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
  li {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .read {
    flex: none;
    display: inline-flex;
    padding: 5px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--dim);
    cursor: pointer;
  }
  .read:hover {
    color: var(--text);
    background: var(--raised);
  }
  .option {
    flex: 1;
    min-width: 0;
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
    background: var(--hover);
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
  .option:disabled .mark {
    color: var(--green);
  }
  .text {
    display: grid;
    min-width: 0;
  }
  .label,
  .detail {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .label {
    font-size: 12px;
  }
  .detail {
    color: var(--dim);
    font: 11px var(--sans);
  }
  .option:disabled .label {
    text-decoration: line-through;
    text-decoration-color: var(--dim);
  }
  .option:disabled .detail {
    opacity: 0.6;
  }
  .recommended .label {
    font-weight: 600;
  }
  .quiet {
    color: var(--muted);
  }
</style>
