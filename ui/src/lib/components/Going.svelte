<script lang="ts">
  import { Undo2 } from '@lucide/svelte'
  import type { Card as CardT } from '../api/types/Card'
  import type { NeedsYouItem } from '../api/types/NeedsYouItem'
  import { MOD } from '../format'
  import Card from './Card.svelte'
  import NoteCard from './NoteCard.svelte'

  // What you sent or decided that's held before it counts (Settings → Undo): each card stays on
  // top, hazed, with how long until it goes under it and a button to take it back (⌘Z, the last
  // one). It goes from here once it counts, or is taken back.
  type Going = { kind: 'reply'; card: CardT; at: number } | { kind: 'answer'; card: NeedsYouItem; at: number }
  let {
    items,
    ontakeback,
  }: {
    items: Going[]
    ontakeback: (item: Going) => void
  } = $props()

  let now = $state(Date.now())
  $effect(() => {
    if (items.length === 0) return
    now = Date.now()
    const t = setInterval(() => (now = Date.now()), 200)
    return () => clearInterval(t)
  })

  // When each was first seen here, for how much of its wait is left.
  const seen = new Map<string, number>()
  const key = (i: Going) => (i.kind === 'reply' ? `c${i.card.id}` : `d${i.card.decision_id}`)
  function left(i: Going): number {
    const start = seen.get(key(i)) ?? (seen.set(key(i), Date.now()), Date.now())
    const whole = Math.max(1, i.at - start)
    return Math.min(1, Math.max(0, (i.at - now) / whole))
  }

  /** "Anna in #eng", "Ken" (a DM), "#general" (a new message). */
  function to(card: CardT): string {
    const r = card.reply!
    if (r.to === r.place) return r.place
    return r.place.endsWith('DM') ? r.to : `${r.to} in ${r.place}`
  }

  /** "Sending to Anna in #eng", "Answering “Allow”". */
  function what(i: Going): string {
    return i.kind === 'reply' ? `Sending to ${to(i.card)}` : `Answering “${i.card.held?.answer ?? ''}”`
  }

  const secs = (i: Going) => Math.max(0, Math.ceil((i.at - now) / 1000))
  const noop = () => {}
</script>

{#if items.length > 0}
  <ul class="going" aria-label="On its way">
    {#each items as i, n (key(i))}
      {@const s = secs(i)}
      <li>
        <!-- The card as it was, hazed: nothing on it can be used until it's taken back. -->
        <div class="hazed" inert>
          {#if i.kind === 'answer'}
            <Card card={i.card} project={i.card.project ?? null} selected={false} {now} onselect={noop} onchoose={noop} onreply={noop} onask={noop} onweigh={noop} onopen={noop} />
          {:else}
            <NoteCard
              note={i.card}
              project={i.card.project ?? null}
              selected={false}
              {now}
              acted={[]}
              onselect={noop}
              onact={noop}
              onreply={noop}
              ondismiss={noop}
              onlater={noop}
              onopen={noop}
              onread={noop}
              onsend={noop}
            />
          {/if}
        </div>
        <div class="when" role="status">
          <span class="left" style="width: {left(i) * 100}%"></span>
          <span class="what">{s > 0 ? `${what(i)} in ${s} s` : `${what(i)}…`}</span>
          <button
            type="button"
            class="back"
            aria-label="Take back: {what(i).charAt(0).toLowerCase() + what(i).slice(1)}"
            title={n === items.length - 1 ? `Take back (${MOD}Z)` : 'Take back'}
            onclick={(e) => {
              e.stopPropagation()
              ontakeback(i)
            }}><Undo2 size={14} /></button
          >
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .going {
    display: grid;
    gap: 10px;
    margin: 0 0 12px;
    padding: 0;
    list-style: none;
  }
  .hazed {
    opacity: 0.45;
    filter: saturate(0.4) blur(0.4px);
    pointer-events: none;
    user-select: none;
  }
  .when {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
    padding: 2px 2px 4px 4px;
    color: var(--muted);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }
  /* How much of the wait is left, as a hairline under the line. */
  .left {
    position: absolute;
    bottom: 0;
    left: 4px;
    max-width: calc(100% - 8px);
    height: 1px;
    background: var(--accent);
    transition: width 0.2s linear;
  }
  .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .back {
    display: inline-grid;
    flex: none;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--accent);
  }
  .back:hover {
    background: var(--hover);
  }
</style>
