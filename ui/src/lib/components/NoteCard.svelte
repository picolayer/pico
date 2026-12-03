<script lang="ts">
  import { CircleCheck, CircleX, ExternalLink, TriangleAlert } from '@lucide/svelte'
  import type { Card } from '../api/types/Card'
  import { ago } from '../format'
  import { shownLinks, shownSteps, type Reading } from '../monism.svelte'
  import Linked from './Linked.svelte'
  import Options, { type Option } from './Options.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import RefChip from './RefChip.svelte'
  import VisualBlock from './VisualBlock.svelte'

  // A card the lead or a rule put up: a headline; checks and details one click away; then what
  // you can do about it, recommended first.
  let {
    note,
    project,
    selected,
    fresh = false,
    now,
    acted,
    onselect,
    onact,
    onreply,
    ondismiss,
    onopen,
    onread,
  }: {
    note: Card
    /** The chip to show (none when the group already says it). */
    project: string | null
    selected: boolean
    /** Never opened: it says so. */
    fresh?: boolean
    now: number
    /** Indexes of next steps already started from here. */
    acted: number[]
    onselect: () => void
    onact: (index: number) => void
    onreply: () => void
    ondismiss: () => void
    onopen: (url: string) => void
    /** Open something in the reader. */
    onread: (reading: Reading) => void
  } = $props()

  const failed = $derived(note.checks.filter((c) => c.status === 'fail').length)
  const passed = $derived(note.checks.filter((c) => c.status === 'pass').length)
  // Steps that only open a PR or issue whose chip is right there are left out.
  const steps = $derived(shownSteps(note).map((i) => ({ step: note.actions[i]!, i })))
  const links = $derived(shownLinks(note))
  // The first step nothing has done yet is the one to pick, when there's a choice.
  const open = $derived(steps.filter(({ step, i }) => !acted.includes(i) && !step.taken).map(({ i }) => i))
  const pick = $derived(open.length > 1 ? open[0] : -1)
  /** "t7 did this 9h ago, after this card went up." */
  const takenBy = (step: Card['actions'][number]) =>
    step.taken &&
    (step.taken.status === 'done'
      ? `Already done ${ago(step.taken.at, now)} ago, after this card went up`
      : 'Already being done')
  const options = $derived<Option[]>([
    ...steps.map(({ step, i }, n) => ({
      label: step.label,
      detail: step.detail ?? step.instructions?.split('\n')[0],
      recommended: i === pick,
      link: !!step.url && !step.instructions,
      done: acted.includes(i) || step.taken?.status === 'done',
      busy: !!step.taken && step.taken.status !== 'done',
      doneBy: takenBy(step) ?? undefined,
      keys: n < 9 ? ['mod', String(n + 1)] : undefined,
      onpick: () => onact(i),
      onread: step.instructions || step.detail ? () => onread({ kind: 'step', cardId: note.id, index: i }) : undefined,
    })),
    { label: 'Ask or reply…', quiet: true, hint: 'type, then', keys: ['mod', 'enter'], onpick: onreply },
    { label: 'Dismiss', quiet: true, keys: ['mod', 'backspace'], onpick: ondismiss },
  ])
</script>

<!-- Keyboard selection is the panel's ↑↓; clicking selects too. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class="cardbox"
  class:selected
  role="option"
  aria-selected={selected}
  tabindex="-1"
  data-testid="card"
  onclick={(e) => {
    // Its own buttons and links do their thing; anywhere else opens or closes it.
    if (!(e.target as Element).closest('button, a, input')) onselect()
  }}
>
  <div class="head">
    {#if note.priority === 'P0'}<span class="urgent" role="img" aria-label="urgent" title="Urgent"><TriangleAlert size={14} /></span>{/if}
    {#if project}<ProjectChip name={project} />{/if}
    {#each note.refs as r (r.url ?? r.id)}<RefChip ref={r} {onopen} />{/each}
    <span class="title">{note.title}</span>
    {#if !selected && note.checks.length > 0}
      {@const said = failed > 0 ? `${failed} of ${note.checks.length} checks failed` : `${passed} checks passed`}
      <span class="tally" class:fail={failed > 0} aria-label={said} title={said}>
        {#if failed > 0}<CircleX size={12} /> {failed}{:else}<CircleCheck size={12} /> {passed}{/if}
      </span>
    {/if}
    <!-- The task's number stays out of sight (it means nothing to you), in the tooltip. -->
    {#if fresh}<span class="new">new</span>{/if}
    <span class="meta" title={note.task_id === null ? undefined : `t${note.task_id}`}>{ago(note.updated_at, now)}</span>
  </div>
  {#if selected && note.origin}
    <div class="origin">came up in “{note.origin}”</div>
  {/if}
  {#if note.body}
    <div class="body" class:clamped={!selected}><Linked text={note.body} {onopen} /></div>
  {/if}

  {#if selected}
    {#if note.visual}
      <div class="section"><VisualBlock visual={note.visual} /></div>
    {/if}
    {#if note.checks.length > 0 || note.facts.length > 0}
      <div class="section more">
        {#if note.checks.length > 0}
          <button
            type="button"
            class="more-button"
            onclick={(e) => {
              e.stopPropagation()
              onread({ kind: 'checks', title: `Checks: ${note.title}`, checks: note.checks })
            }}
          >
            Checks
            {#if passed}<span class="count ok"><CircleCheck size={12} /> {passed}</span>{/if}
            {#if failed}<span class="count bad"><CircleX size={12} /> {failed}</span>{/if}
          </button>
        {/if}
        {#if note.facts.length > 0}
          <button
            type="button"
            class="more-button"
            onclick={(e) => {
              e.stopPropagation()
              onread({ kind: 'facts', title: note.title, facts: note.facts })
            }}>Details <span class="count">{note.facts.length} facts</span></button
          >
        {/if}
      </div>
    {/if}
    {#if links.length > 0}
      <div class="section links">
        {#each links as url (url)}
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
  .origin {
    margin-top: 2px;
    color: var(--dim);
    font: 11px var(--sans);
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
