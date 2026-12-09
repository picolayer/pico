<script lang="ts" module>
  // When each was first seen, for how much of its wait is left: kept across lines, since a line
  // moves when the card it sat before goes too. By the card and when its wait ends: taken back
  // and sent again, it's a new wait, from the start.
  const seen = new Map<string, number>()
</script>

<script lang="ts">
  import { Undo2 } from '@lucide/svelte'
  import type { Card as CardT } from '../api/types/Card'
  import { MOD } from '../format'
  import { goingKey, type Going } from '../pico.svelte'

  // What you sent or decided that's held before it counts (Settings → Undo), where the card was:
  // the card folds into one quiet line ("Sent to Sam · 4 s · Undo"), a fuse under it burning
  // down, and the next card right below. Undo brings the card back, open; ⌘Z takes back the
  // last one (`last`). It goes once it counts.
  let {
    items,
    last,
    ontakeback,
  }: {
    items: Going[]
    /** The one ⌘Z takes back. */
    last: string | null
    ontakeback: (item: Going) => void
  } = $props()

  let now = $state(Date.now())
  $effect(() => {
    if (items.length === 0) return
    now = Date.now()
    const t = setInterval(() => (now = Date.now()), 200)
    return () => clearInterval(t)
  })

  function left(i: Going): number {
    const k = `${goingKey(i)}@${i.at}`
    const start = seen.get(k) ?? (seen.set(k, Date.now()), Date.now())
    for (const old of seen.keys()) if (old !== k && old.startsWith(`${goingKey(i)}@`)) seen.delete(old)
    const whole = Math.max(1, i.at - start)
    return Math.min(1, Math.max(0, (i.at - now) / whole))
  }

  /** "Anna in #eng", "Ken" (a DM), "#general" (a new message). */
  function to(card: CardT): string {
    const r = card.reply!
    if (r.to === r.place) return r.place
    return r.place.endsWith('DM') ? r.to : `${r.to} in ${r.place}`
  }

  /** "Sent to Anna in #eng", "Chose “Allow”". */
  function what(i: Going): string {
    return i.kind === 'reply' ? `Sent to ${to(i.card)}` : `Chose “${i.card.held?.answer ?? ''}”`
  }

  const secs = (i: Going) => Math.max(0, Math.ceil((i.at - now) / 1000))
</script>

{#each items as i (goingKey(i))}
  {@const s = secs(i)}
  {@const key = goingKey(i)}
  <div class="going" role="status" data-testid="going">
    <Undo2 size={13} />
    <span class="what">{what(i)}</span>
    <span class="secs">{s > 0 ? `${s} s` : '…'}</span>
    <button
      type="button"
      class="back"
      aria-label="Undo: {what(i).charAt(0).toLowerCase() + what(i).slice(1)}"
      title={key === last ? `Undo (${MOD}Z)` : 'Undo'}
      onclick={(e) => {
        e.stopPropagation()
        ontakeback(i)
      }}>Undo{#if key === last}<span class="key">{MOD}Z</span>{/if}</button
    >
    <span class="fuse" style="width: {left(i) * 100}%"></span>
  </div>
{/each}

<style>
  .going {
    position: relative;
    display: flex;
    align-items: center;
    gap: 7px;
    min-height: 32px;
    /* In line with the cards. */
    margin: 0 10px 8px;
    padding: 0 4px 0 10px;
    border: 1px dashed var(--border-strong);
    border-radius: 8px;
    color: var(--muted);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    overflow: hidden;
  }
  .going :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .what {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .secs {
    flex: 1;
    color: var(--dim);
  }
  .back {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 8px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--text);
    font: 600 12px var(--sans);
  }
  .back:hover {
    background: var(--hover);
  }
  .key {
    color: var(--dim);
    font-weight: 500;
  }
  /* How much of the wait is left, as a hairline along the bottom. */
  .fuse {
    position: absolute;
    bottom: 0;
    left: 0;
    height: 2px;
    background: var(--accent);
    transition: width 0.2s linear;
  }
</style>
