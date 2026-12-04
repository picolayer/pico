<script lang="ts">
  import { ChevronRight, CircleCheck, CircleMinus, CircleX, ExternalLink, Wrench } from '@lucide/svelte'
  import type { Check } from '../api/types/Check'
  import Linked from './Linked.svelte'

  let { checks, open = false, onopen }: { checks: Check[]; open?: boolean; onopen: (url: string) => void } = $props()

  /** Which checks have their evidence showing. */
  let shown = $state<number[]>([])
  const failed = $derived(checks.filter((c) => c.status === 'fail').length)
  const passed = $derived(checks.filter((c) => c.status === 'pass').length)
  const summary = $derived(
    failed > 0
      ? `${failed} of ${checks.length} check${checks.length === 1 ? '' : 's'} failed`
      : `${passed} check${passed === 1 ? '' : 's'} passed`,
  )
  const Icon = { pass: CircleCheck, fail: CircleX, skip: CircleMinus }

  function toggle(i: number) {
    shown = shown.includes(i) ? shown.filter((s) => s !== i) : [...shown, i]
  }
</script>

<!-- Proof at two levels: what was checked and how it came out, then the evidence on demand. -->
{#if !open}
  <div class="summary {failed > 0 ? 'fail' : 'pass'}">
    {#if failed > 0}<CircleX size={13} />{:else}<CircleCheck size={13} />{/if}
    {summary}
  </div>
{:else}
  <ul class="checks" aria-label="Checks">
    {#each checks as c, i (i)}
      {@const StatusIcon = Icon[c.status]}
      <li class={c.status}>
        <button
          type="button"
          class="row"
          aria-expanded={c.detail ? shown.includes(i) : undefined}
          disabled={!c.detail}
          onclick={(e) => {
            e.stopPropagation()
            toggle(i)
          }}
        >
          <span class="status" aria-label={c.status}><StatusIcon size={13} /></span>
          <span class="name">{c.name}</span>
          {#if c.summary}<span class="result">{c.summary}</span>{/if}
          {#if c.detail}<span class="chevron" class:down={shown.includes(i)}><ChevronRight size={12} /></span>{/if}
        </button>
        {#if c.url}
          <a
            href={c.url}
            aria-label="Open the run"
            title="Open the run"
            onclick={(e) => {
              e.preventDefault()
              e.stopPropagation()
              onopen(c.url ?? '')
            }}><ExternalLink size={11} /></a
          >
        {/if}
        <!-- What failed comes with how to fix it, in sight. -->
        {#if c.fix && c.status === 'fail'}
          <p class="fix"><Wrench size={12} /> <span><Linked text={c.fix} {onopen} /></span></p>
        {/if}
        {#if c.detail && shown.includes(i)}
          <pre class="detail">{c.detail}</pre>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  .summary {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
  }
  .summary.pass :global(svg) {
    color: var(--green);
  }
  .summary.fail {
    color: var(--red);
  }
  .checks {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 2px;
  }
  li {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 2px 6px 2px 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
  }
  .row:disabled {
    cursor: default;
  }
  .status {
    display: inline-flex;
  }
  .pass .status {
    color: var(--green);
  }
  .fail .status {
    color: var(--red);
  }
  .skip .status {
    color: var(--dim);
  }
  .name {
    flex: none;
  }
  .result {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
  }
  .chevron {
    display: inline-flex;
    color: var(--dim);
    transition: transform 0.12s;
  }
  .chevron.down {
    transform: rotate(90deg);
  }
  a {
    display: inline-flex;
    padding: 2px 4px;
  }
  .fix {
    grid-column: 1 / -1;
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin: 0 0 4px 21px;
    color: var(--text);
    font: 12px/1.5 var(--sans);
  }
  .fix :global(svg) {
    flex: none;
    color: var(--dim);
    transform: translateY(1px);
  }
  .detail {
    grid-column: 1 / -1;
    margin: 4px 0 6px 21px;
    padding: 8px 10px;
    max-height: 240px;
    overflow: auto;
    overscroll-behavior: contain;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--muted);
    font: 12px/1.5 var(--mono);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
