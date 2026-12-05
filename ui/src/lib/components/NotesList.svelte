<script lang="ts" module>
  import type { Note } from '../api/types/Note'

  /** The last thing said in `note` (an event isn't), and who said it, on one line (monism's
   * without its markdown's marks). */
  export function lastSaid(note: Note): { by: 'You' | 'monism'; text: string } | null {
    const e = [...note.entries].reverse().find((x) => x.kind !== 'event')
    if (!e) return null
    const text = e.by === 'user' ? e.text : e.text.replace(/\*\*|__|`|^#+ /gm, '')
    return { by: e.by === 'user' ? 'You' : 'monism', text: text.replace(/\s+/g, ' ').trim() }
  }
</script>

<script lang="ts">
  import { AlarmClock, CalendarClock, Lightbulb, Square, SquareCheck, StickyNote } from '@lucide/svelte'
  import type { NoteKind } from '../api/types/NoteKind'
  import { ago } from '../format'
  import DevId from './DevId.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import { whenBack } from './LaterList.svelte'

  // Your notes: to-dos first (a box to check off), then ideas, then the rest, then what's finished.
  // Each opens in full: every entry, yours and monism's, apart.
  let {
    notes,
    now,
    onopen,
    oncheck,
  }: {
    notes: Note[]
    now: number
    onopen: (note: Note) => void
    /** A to-do's box: checked off, or back on the list. */
    oncheck: (note: Note) => void
  } = $props()

  const GROUPS: { kind: NoteKind; label: string }[] = [
    { kind: 'todo', label: 'To do' },
    { kind: 'idea', label: 'Ideas' },
    { kind: 'note', label: 'Notes' },
  ]
  const groups = $derived([
    ...GROUPS.map((g) => ({ key: g.kind, label: g.label, notes: notes.filter((n) => n.status === 'open' && n.kind === g.kind) })),
    { key: 'finished', label: 'Finished', notes: notes.filter((n) => n.status !== 'open') },
  ])
  const icon = (kind: NoteKind) => (kind === 'idea' ? Lightbulb : StickyNote)
  /** What's next for it: its reminder, else its deadline, else how long since it changed. */
  const when = (n: Note) =>
    n.status !== 'open'
      ? { label: n.status === 'done' ? 'done' : 'not needed', title: n.done_at ?? n.updated_at }
      : n.remind_at
        ? { label: whenBack(n.remind_at, new Date(now)), title: new Date(n.remind_at).toLocaleString(), remind: true }
        : n.due_at
          ? { label: `due ${whenBack(n.due_at, new Date(now)).replace(/^at /, 'today at ')}`, title: new Date(n.due_at).toLocaleString(), due: true }
          : { label: ago(n.updated_at, now), title: new Date(n.updated_at).toLocaleString() }
</script>

{#if notes.length === 0}
  <div class="empty">
    <p>No notes yet.</p>
    <p class="hint">Tell monism an idea, a plan or something to do (“remind me to get groceries tonight”) and it keeps it here, in your words.</p>
  </div>
{:else}
  {#each groups as g (g.key)}
    {#if g.notes.length > 0}
      <section aria-label={g.label}>
        <h2>{g.label} <span class="count">{g.notes.length}</span></h2>
        <ul>
          {#each g.notes as n (n.id)}
            {@const Icon = icon(n.kind)}
            {@const last = lastSaid(n)}
            {@const w = when(n)}
            <li data-testid="note" class:finished={n.status !== 'open'}>
              {#if n.kind === 'todo'}
                <button
                  type="button"
                  class="check"
                  role="checkbox"
                  aria-checked={n.status === 'done'}
                  aria-label={n.status === 'done' ? `Put “${n.title}” back on the list` : `Check off “${n.title}”`}
                  title={n.status === 'done' ? 'Back on the list' : 'Done'}
                  onclick={() => oncheck(n)}
                  >{#if n.status === 'done'}<SquareCheck size={14} />{:else}<Square size={14} />{/if}</button
                >
              {:else}
                <span class="icon" aria-hidden="true"><Icon size={13} /></span>
              {/if}
              <button type="button" class="row" onclick={() => onopen(n)}>
                <span class="what">
                  <span class="title">{n.title}</span>
                  {#if last && last.text !== n.title}<span class="last">{last.by}: {last.text}</span>{/if}
                </span>
                {#if n.project}<ProjectChip name={n.project} />{/if}
                <DevId id="n{n.id}" />
                <span class="when" class:soon={w.remind || w.due} title={w.title}
                  >{#if w.remind}<AlarmClock size={11} />{:else if w.due}<CalendarClock size={11} />{/if}{w.label}</span
                >
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/each}
{/if}

<style>
  .empty {
    padding: 24px 16px;
    color: var(--dim);
    text-align: center;
  }
  .empty p {
    margin: 0;
  }
  .empty .hint {
    margin-top: 4px;
    font-size: 12px;
  }
  section {
    padding-top: 4px;
  }
  h2 {
    margin: 6px 0 2px;
    padding: 0 16px;
    font: 500 12px var(--sans);
    color: var(--dim);
  }
  .count {
    margin-left: 4px;
    color: var(--muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 8px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 0;
    border-radius: 8px;
  }
  li:hover {
    background: var(--hover);
  }
  .check,
  .icon {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    color: var(--dim);
  }
  .check {
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
  }
  .check:hover {
    color: var(--text);
  }
  .row {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding: 6px 8px 6px 2px;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .what {
    flex: 1;
    min-width: 0;
    display: grid;
  }
  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 500 13px var(--sans);
  }
  .finished .title {
    color: var(--muted);
    text-decoration: line-through;
    text-decoration-color: var(--dim);
  }
  .last {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    font: 12px var(--sans);
  }
  .when {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .when.soon {
    color: var(--muted);
  }
</style>
