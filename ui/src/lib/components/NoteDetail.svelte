<script lang="ts" module>
  import type { Note } from '../api/types/Note'
  import type { NoteKind } from '../api/types/NoteKind'

  const KIND: Record<NoteKind, string> = { todo: 'To-do', idea: 'Idea', note: 'Note' }

  /** What `note` is and where it stands, in a few words: "To-do · reminds you at 14:30". */
  export function standing(note: Note, now: Date, whenBack: (iso: string, now: Date) => string): string {
    const parts = [KIND[note.kind]]
    if (note.status === 'done') parts.push('done')
    else if (note.status === 'dropped') parts.push('not needed')
    else {
      if (note.remind_at) parts.push(`reminds you ${whenBack(note.remind_at, now)}`)
      if (note.due_at) parts.push(`due ${whenBack(note.due_at, now)}`)
    }
    return parts.join(' · ')
  }
</script>

<script lang="ts">
  import { ArrowUp } from '@lucide/svelte'
  import { ago } from '../format'
  import Linked from './Linked.svelte'
  import Markdown from './Markdown.svelte'
  import Mark from './Mark.svelte'
  import { whenBack } from './LaterList.svelte'

  // One note in full: every entry, oldest first, each saying who wrote it (you, in your words, or
  // monism) and when; then a line to add to it, in your words.
  let {
    note,
    onopen,
    onadd,
  }: {
    note: Note
    onopen: (url: string) => void
    /** Your words, added to it. Whether they were kept. */
    onadd: (text: string) => Promise<boolean>
  } = $props()

  let text = $state('')
  let adding = $state(false)

  async function add(e: SubmitEvent) {
    e.preventDefault()
    const words = text.trim()
    if (!words || adding) return
    adding = true
    if (await onadd(words)) text = ''
    adding = false
  }
</script>

<p class="from">{standing(note, new Date(), whenBack)}</p>
<ol class="entries" aria-label="What's in it">
  {#each note.entries as e, i (i)}
    {@const mine = e.by === 'user'}
    {#if e.kind === 'event'}
      <li class="event" data-by={e.by}>
        <span>{mine ? 'You' : 'monism'}: {e.text}</span>{#if e.task_id}
          <Linked text="t{e.task_id}" {onopen} />{/if}
        <span class="at" title={new Date(e.at).toLocaleString()}>{ago(e.at, Date.now())}</span>
      </li>
    {:else}
      <li class="entry" class:mine data-by={e.by} data-kind={e.kind}>
        <div class="who">
          {#if mine}<span class="by">You</span>{:else}<Mark size={11} /><span class="by">monism</span>{/if}
          {#if e.kind === 'found'}<span class="what">found</span>{/if}
          {#if e.via}<span class="what">via {e.via}</span>{/if}
          {#if e.task_id}<Linked text="t{e.task_id}" {onopen} />{/if}
          <span class="at" title={new Date(e.at).toLocaleString()}>{ago(e.at, Date.now())}</span>
        </div>
        <!-- Your words exactly as you wrote them; monism's in markdown. -->
        {#if mine}<p class="said"><Linked text={e.text} {onopen} /></p>{:else}<Markdown text={e.text} {onopen} compact />{/if}
        {#if (e.links ?? []).length > 0}
          <p class="links">{#each e.links ?? [] as l, k (k)}<Linked text={l} {onopen} />{' '}{/each}</p>
        {/if}
      </li>
    {/if}
  {/each}
</ol>
<form class="add" onsubmit={add}>
  <input
    bind:value={text}
    aria-label="Add to it"
    placeholder="Add to it, in your words…"
    autocomplete="off"
    onkeydown={(e) => e.stopPropagation()}
  />
  <button type="submit" class="send" aria-label="Add" title="Add (Return)" disabled={!text.trim() || adding}><ArrowUp size={14} /></button>
</form>

<style>
  .from {
    margin: 0 0 10px;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .entries {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 10px;
  }
  .who {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 2px;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .by {
    color: var(--muted);
    font-weight: 600;
  }
  .mine .by {
    color: var(--text);
  }
  .at {
    margin-left: auto;
    color: var(--dim);
    font: 11px var(--sans);
  }
  /* Your words: set apart as yours, on a raised ground. */
  .said {
    margin: 0;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--raised);
    white-space: pre-wrap;
  }
  .links {
    margin: 4px 0 0;
    font-size: 12px;
  }
  .event {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .add {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 14px;
  }
  .add input {
    width: 100%;
    box-sizing: border-box;
    padding: 7px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--raised);
    color: var(--text);
    font: 13px var(--sans);
    outline: none;
  }
  .add input:focus {
    border-color: var(--dim);
  }
  .send {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: var(--text);
    color: var(--panel);
  }
  .send:disabled {
    background: var(--hover);
    color: var(--dim);
  }
</style>
