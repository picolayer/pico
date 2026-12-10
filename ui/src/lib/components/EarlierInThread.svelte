<script lang="ts">
  import { ChevronRight } from '@lucide/svelte'
  import { getContext } from 'svelte'
  import type { Thread } from '../api/types/Thread'
  import type { Pico } from '../pico.svelte'
  import { before } from '../threads'
  import ThreadEntries from './ThreadEntries.svelte'

  // On an open card or decision: what came before it in its thread (what you asked, the work,
  // the cards before it and how you answered them), the last few, and the whole thread a click
  // away. Nothing when it's the first.
  let { item, onopen }: { item: string; onopen: (url: string) => void } = $props()
  const pico = getContext<Pico>('pico')

  /** How many of the latest show before "show all". */
  const SHOWN = 3
  let thread = $state<Thread | null>(null)
  let all = $state(false)
  $effect(() => {
    const key = item
    thread = null
    all = false
    let gone = false
    pico.api.thread(key).then(
      (t) => {
        if (!gone) thread = t
      },
      // Not in a thread yet (just put up): nothing to show.
      () => {},
    )
    return () => {
      gone = true
    }
  })
  // Pico's "On it." and the like say nothing about the card: what you, others and the work said.
  const earlier = $derived(thread ? before(thread, item).filter((e) => e.type !== 'pico') : [])
  const shown = $derived(all ? earlier : earlier.slice(-SHOWN))
</script>

{#if thread && earlier.length > 0}
  <section class="earlier" aria-label="Earlier in this thread">
    <div class="head">
      <span>Earlier in this thread</span>
      {#if earlier.length > SHOWN && !all}
        <button type="button" class="more" onclick={() => (all = true)}>Show all {earlier.length}</button>
      {/if}
      <button
        type="button"
        class="more"
        onclick={() => pico.read({ kind: 'thread', key: item, title: thread!.summary.title }, 'mouse')}
        >Open thread <ChevronRight size={11} /></button
      >
    </div>
    <ThreadEntries entries={shown} now={Date.now()} onopenkey={(key, title) => pico.openKey(key, title, 'mouse')} {onopen} />
  </section>
{/if}

<style>
  .earlier {
    margin-top: 10px;
    padding-top: 8px;
    border-top: 1px dashed var(--border);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 4px;
    color: var(--dim);
    font: 500 11.5px var(--sans);
  }
  .head span {
    flex: 1;
  }
  .more {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 0 4px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--muted);
    font: 500 11.5px var(--sans);
  }
  .more:hover {
    background: var(--hover);
    color: var(--text);
  }
</style>
