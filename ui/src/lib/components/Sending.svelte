<script lang="ts">
  import { Undo2 } from '@lucide/svelte'
  import type { Card } from '../api/types/Card'
  import { MOD } from '../format'

  // Replies you sent that haven't gone out yet: who they're to, how long until they go, and
  // Undo (⌘Z, for the last one). Each goes from here once it's out, or undone.
  let { cards, onundo }: { cards: Card[]; onundo: (card: Card) => void } = $props()

  let now = $state(Date.now())
  $effect(() => {
    if (cards.length === 0) return
    now = Date.now()
    const t = setInterval(() => (now = Date.now()), 200)
    return () => clearInterval(t)
  })

  /** "Anna in #eng", "Ken" (a DM), "#general" (a new message). */
  function to(card: Card): string {
    const r = card.reply!
    if (r.to === r.place) return r.place
    return r.place.endsWith('DM') ? r.to : `${r.to} in ${r.place}`
  }

  /** Whole seconds until it goes, at least 0. */
  function left(card: Card): number {
    const at = Date.parse(card.reply?.sends_at ?? '')
    return Number.isNaN(at) ? 0 : Math.max(0, Math.ceil((at - now) / 1000))
  }
</script>

{#if cards.length > 0}
  <ul class="sending" aria-label="Sending">
    {#each cards as card, i (card.id)}
      {@const secs = left(card)}
      <li role="status">
        <span class="what">
          {secs > 0 ? `Sending to ${to(card)} in ${secs} s` : `Sending to ${to(card)}…`}
        </span>
        <button
          type="button"
          class="undo"
          aria-label="Undo sending to {to(card)}"
          title={i === cards.length - 1 ? `Undo (${MOD}Z)` : 'Undo'}
          onclick={(e) => {
            e.stopPropagation()
            onundo(card)
          }}><Undo2 size={12} /> Undo</button
        >
      </li>
    {/each}
  </ul>
{/if}

<style>
  .sending {
    display: grid;
    gap: 6px;
    margin: 10px 16px 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    color: var(--muted);
  }
  .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .undo {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 4px;
    padding: 1px 6px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--accent);
    font: 500 inherit;
    font-family: var(--sans);
  }
  .undo:hover {
    background: var(--hover);
  }
</style>
