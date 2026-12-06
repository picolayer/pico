<script lang="ts">
  import type { ActivityKind } from '../api/types/ActivityKind'
  import Mark, { type Motion } from './Mark.svelte'

  // What the lead is doing for a request, in a few words, with the mark moving to match.
  let {
    kind,
    detail = null,
  }: {
    /** `working`: the tasks it started are at it; `waiting`: they need you. */
    kind: ActivityKind | 'queued' | 'sending' | 'looking' | 'working' | 'waiting'
    detail?: string | null
  } = $props()

  const motion: Record<typeof kind, Motion> = {
    sending: 'still',
    queued: 'still',
    looking: 'scan',
    thinking: 'orbit',
    reading: 'scan',
    searching: 'scan',
    handing_off: 'launch',
    carding: 'pulse',
    asking: 'pulse',
    retrying: 'reverse',
    working: 'scan',
    waiting: 'still',
  }
  const words: Record<typeof kind, string> = {
    sending: 'sending',
    queued: 'queued',
    looking: 'looking it up',
    thinking: 'thinking',
    reading: 'reading',
    searching: 'searching',
    handing_off: 'handing off',
    carding: 'putting up a card',
    asking: 'asking you',
    retrying: 'retrying',
    working: 'working',
    waiting: 'waiting on you',
  }
  /** Long paths keep their end: `…/lenstica/README.md`. */
  const short = (d: string) => (d.length > 48 ? `…${d.slice(-47)}` : d)
</script>

<span class="status" data-testid="status" data-kind={kind}>
  <Mark motion={motion[kind]} />
  <span class="words">{words[kind]}</span>
  {#if detail && kind !== 'carding'}<span class="detail">{short(detail)}</span>{/if}
</span>

<style>
  .status {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    color: var(--muted);
  }
  .detail {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--dim);
  }
</style>
