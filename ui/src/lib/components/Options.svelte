<script lang="ts" module>
  export type Option = {
    label: string
    /** One line under the label: what it does and why. */
    detail?: string
    /** Why it's the one to pick, in a few words (the recommended one), under its detail. */
    why?: string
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
    /** Can be picked together with others (a checkbox): sending a reply, starting a step. */
    together?: boolean
    /** Done after the others picked with it (sending, which puts the card away). */
    last?: boolean
  }
</script>

<script lang="ts">
  import { Check, ExternalLink, ListChecks, LoaderCircle, Maximize2, Scale, Square, SquareCheck, Star } from '@lucide/svelte'
  import { ariaShortcut, shortcut } from '../format'

  // What you can do with a card: one per line, recommended first. Shortcuts stay out of sight
  // until you hover an option for a moment.
  // Options that can go together get a checkbox, when there are two or more of them: tick some,
  // then do them in one go.
  let { options }: { options: Option[] } = $props()

  const tip = (o: Option) => (o.keys ? [o.hint, shortcut(o.keys)].filter(Boolean).join(' ') : undefined)
  const joinable = (o: Option) => !!o.together && !o.done && !o.busy
  const several = $derived(options.filter(joinable).length >= 2)
  let chosen = $state<string[]>([])
  // Only what's still there and can still be done.
  const picked = $derived(options.filter((o) => joinable(o) && chosen.includes(o.label)))

  function toggle(o: Option) {
    chosen = chosen.includes(o.label) ? chosen.filter((l) => l !== o.label) : [...chosen, o.label]
  }

  function doPicked() {
    const all = [...picked.filter((o) => !o.last), ...picked.filter((o) => o.last)]
    chosen = []
    for (const o of all) o.onpick()
  }
</script>

<ul class="options" aria-label="Options">
  {#each options as o, i (i)}
    <li>
      {#if several}
        {#if joinable(o)}
          <button
            type="button"
            class="tick"
            role="checkbox"
            aria-checked={chosen.includes(o.label)}
            aria-label="Pick “{o.label}”"
            title="Pick it, to do with others"
            onclick={(e) => {
              e.stopPropagation()
              toggle(o)
            }}
            >{#if chosen.includes(o.label)}<SquareCheck size={14} />{:else}<Square size={14} />{/if}</button
          >
        {:else}
          <span class="tick-space" aria-hidden="true"></span>
        {/if}
      {/if}
      <button
        type="button"
        class="option"
        class:recommended={o.recommended}
        class:quiet={o.quiet}
        class:link={o.link}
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
          {#if o.why}<span class="detail why">{o.why}</span>{/if}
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
  {#if picked.length > 0}
    <li class="together">
      <button
        type="button"
        class="do"
        onclick={(e) => {
          e.stopPropagation()
          doPicked()
        }}
        ><ListChecks size={13} />
        {picked.length === 1 ? `Do “${picked[0]!.label}”` : `Do these ${picked.length}`}</button
      >
      <button
        type="button"
        class="clear"
        onclick={(e) => {
          e.stopPropagation()
          chosen = []
        }}>Clear</button
      >
    </li>
  {/if}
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
  .tick,
  .tick-space {
    flex: none;
    width: 22px;
  }
  .tick {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 22px;
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--dim);
  }
  .tick:hover,
  .tick[aria-checked='true'] {
    color: var(--text);
  }
  .tick:hover {
    background: var(--hover);
  }
  .together {
    gap: 8px;
    padding: 6px 0 2px 24px;
  }
  .do {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: var(--pill-h);
    padding: 0 12px;
    border: 0;
    border-radius: 999px;
    background: var(--text);
    color: var(--panel);
    font: 500 12px var(--sans);
  }
  .clear {
    height: var(--pill-h);
    padding: 0 10px;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .clear:hover {
    background: var(--hover);
    color: var(--text);
  }
  .read {
    flex: none;
    display: inline-flex;
    padding: 7px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--dim);
  }
  .read:hover {
    color: var(--text);
    background: var(--hover);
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
  }
  /* The hand is for links only: an option that opens a page. */
  .option.link {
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
