<script lang="ts">
  import { CircleCheck, CircleX, ExternalLink } from '@lucide/svelte'
  import type { Card } from '../api/types/Card'
  import { ago } from '../format'
  import Checks from './Checks.svelte'
  import Disclosure from './Disclosure.svelte'
  import Facts from './Facts.svelte'
  import Options, { type Option } from './Options.svelte'
  import VisualBlock from './VisualBlock.svelte'

  // A card the lead or a rule put up: a headline; checks and details one click away; then what
  // you can do about it, recommended first.
  let {
    note,
    selected,
    now,
    acted,
    onselect,
    onact,
    onreply,
    ondismiss,
    onopen,
  }: {
    note: Card
    selected: boolean
    now: number
    /** Indexes of next steps already started from here. */
    acted: number[]
    onselect: () => void
    onact: (index: number) => void
    onreply: () => void
    ondismiss: () => void
    onopen: (url: string) => void
  } = $props()

  const failed = $derived(note.checks.filter((c) => c.status === 'fail').length)
  const passed = $derived(note.checks.filter((c) => c.status === 'pass').length)
  const options = $derived<Option[]>([
    ...note.actions.map((step, i) => ({
      label: step.label,
      recommended: i === 0 && note.actions.length > 1,
      link: !!step.url && !step.instructions,
      done: acted.includes(i),
      keys: i < 9 ? ['mod', String(i + 1)] : undefined,
      onpick: () => onact(i),
    })),
    { label: 'Reply…', quiet: true, hint: 'type, then', keys: ['mod', 'enter'], onpick: onreply },
    { label: 'Dismiss', quiet: true, keys: ['mod', 'backspace'], onpick: ondismiss },
  ])
</script>

<!-- Keyboard selection is the panel's ↑↓; clicking selects too. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class="cardbox tone-{note.tone}"
  class:selected
  role="option"
  aria-selected={selected}
  tabindex="-1"
  data-testid="card"
  onclick={onselect}
>
  <div class="head">
    <span class="title">{note.title}</span>
    <span class="meta">{note.task_id === null ? '' : `t${note.task_id} · `}{ago(note.updated_at, now)}</span>
  </div>
  {#if note.body}
    <div class="body" class:clamped={!selected}>{note.body}</div>
  {/if}

  {#if !selected && note.checks.length > 0}
    <div class="section"><Checks checks={note.checks} {onopen} /></div>
  {/if}

  {#if selected}
    {#if note.visual}
      <div class="section"><VisualBlock visual={note.visual} /></div>
    {/if}
    {#if note.checks.length > 0}
      <div class="section">
        <Disclosure title="Checks">
          {#snippet summary()}
            {#if passed}<span class="count ok"><CircleCheck size={12} /> {passed}</span>{/if}
            {#if failed}<span class="count bad"><CircleX size={12} /> {failed}</span>{/if}
          {/snippet}
          <Checks checks={note.checks} open {onopen} />
        </Disclosure>
      </div>
    {/if}
    {#if note.facts.length > 0}
      <div class="section">
        <Disclosure title="Details">
          {#snippet summary()}{note.facts.length} facts{/snippet}
          <Facts facts={note.facts} />
        </Disclosure>
      </div>
    {/if}
    {#if note.links.length > 0}
      <div class="section links">
        {#each note.links as url (url)}
          <a
            href={url}
            onclick={(e) => {
              e.preventDefault()
              e.stopPropagation()
              onopen(url)
            }}>{url.replace(/^https?:\/\//, '')} <ExternalLink size={11} /></a
          >
        {/each}
      </div>
    {/if}
    <Options {options} />
  {/if}
</div>

<style>
  .count {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .count.ok {
    color: var(--green);
  }
  .count.bad {
    color: var(--red);
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
  }
  .links a {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
