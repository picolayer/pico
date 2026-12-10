<script lang="ts">
  import PersonPill from './PersonPill.svelte'
  import { LoaderCircle, MessageCircleQuestion } from '@lucide/svelte'
  import type { NeedsYouItem } from '../api/types/NeedsYouItem'
  import { ago, selecting, splitQuestion, toolCall } from '../format'
  import { orderedOptions } from '../pico.svelte'
  import Linked from './Linked.svelte'
  import Options, { type Option } from './Options.svelte'
  import NewMark from './NewMark.svelte'
  import PriorityIcon from './PriorityIcon.svelte'
  import type { PriorityIcon as PriorityIconKind } from '../priorities'
  import DevId from './DevId.svelte'
  import FeedbackBox from './FeedbackBox.svelte'
  import EarlierInThread from './EarlierInThread.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import RefChip from './RefChip.svelte'
  import SourceChip from './SourceChip.svelte'

  // A decision waiting on you, brought complete: the question; why it needs deciding; what you
  // asked about it and the answers; then the options laid out (what each does, its pros and
  // cons, one click away), recommended first. "Ask about this…" opens its chat.
  let {
    involved = [],
    card,
    project,
    space = null,
    selected,
    fresh = false,
    priority = null,
    now,
    onselect,
    onchoose,
    onreply,
    onask,
    onweigh,
    onopen,
  }: {
    /** Who's in it (who sent it, who else is in its conversation, whom it names): pills. */
    involved?: string[]
    card: NeedsYouItem
    /** The chip to show (none when the group already says it). */
    project: string | null
    /** What its project is part of (`Amplified`). */
    space?: string | null
    selected: boolean
    /** Never opened: it says so. */
    fresh?: boolean
    /** Its priority's name and icon; none when its group says it. */
    priority?: { name: string; icon: PriorityIconKind } | null
    now: number
    onselect: () => void
    /** Option `n` (1-based) as shown. */
    onchoose: (n: number) => void
    onreply: () => void
    /** Open its chat. */
    onask: () => void
    /** Open option `option`'s pros and cons in the reader. */
    onweigh: (option: string) => void
    onopen: (url: string) => void
  } = $props()

  /** A few people, then how many more. */
  const PEOPLE_SHOWN = 3
  const shownPeople = $derived(involved.slice(0, PEOPLE_SHOWN))
  const morePeople = $derived(Math.max(0, involved.length - PEOPLE_SHOWN))

  const q = $derived(splitQuestion(card.question))
  // Why it needs deciding: never hidden behind a button.
  const why = $derived([q.rest, card.context].filter(Boolean).join('\n\n') || null)
  const call = $derived(card.kind.type === 'permission' ? toolCall(card.kind.tool, card.kind.input) : null)
  // Closed, its one line: the command it asks to run, else the start of why, else the suggestion.
  const gist = $derived(
    call?.line ??
      why?.split('\n').find((l) => l.trim()) ??
      (card.recommendation ? `Suggested: ${card.recommendation}` : null),
  )
  const options = $derived<Option[]>([
    ...orderedOptions(card).map((label, i) => {
      const recommended = label === card.recommendation
      const reason = recommended ? (card.recommendation_reason ?? undefined) : undefined
      const laid = card.choices.find((c) => c.option === label)
      const weighed = laid && (laid.pros.length > 0 || laid.cons.length > 0 || laid.one_way || reason)
      return {
        label,
        recommended,
        detail: laid?.does ?? reason,
        // The suggestion says why, in sight: not only behind ⚖.
        why: laid?.does ? reason : undefined,
        keys: i < 9 ? ['mod', String(i + 1)] : undefined,
        onpick: () => onchoose(i + 1),
        onweigh: weighed ? () => onweigh(label) : undefined,
      }
    }),
    { label: 'Ask about this…', quiet: true, onpick: onask },
    {
      label: card.kind.type === 'permission' ? 'No, instead…' : 'Something else…',
      quiet: true,
      hint: 'type, then',
      keys: ['mod', 'enter'],
      onpick: onreply,
    },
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
    // Its own buttons and links do their thing; anywhere else opens or closes it, unless it
    // ends a text selection in it, open (you were copying).
    if ((e.target as Element).closest('button, a, input')) return
    if (selected && selecting(e.currentTarget)) return
    onselect()
  }}
>
  <div class="head">
    {#if priority}<PriorityIcon icon={priority.icon} name={priority.name} />{/if}
    <span class="title">{q.title}</span>
    {#if !selected && card.asked.length > 0}
      <span class="tally asked-count" title="You asked about it {card.asked.length}×"><MessageCircleQuestion size={12} /> {card.asked.length}</span>
    {/if}
    {#if fresh}<NewMark />{/if}
    <DevId id="d{card.decision_id}" />{#if card.task_id !== null}<DevId id="t{card.task_id}" />{/if}
    <span class="meta">{card.task_title ?? 'lead'} · {ago(card.created_at, now)}</span>
  </div>
  <!-- Where it came from, its project and the PRs and issues it's about: under the title, so the
       title has the whole line. -->
  {#if card.source || project || space || (card.refs ?? []).length > 0 || involved.length > 0}
    <div class="pills">
      {#if card.source}<SourceChip source={card.source} {onopen} />{/if}
      {#if project || space}<ProjectChip name={project} {space} />{/if}
      {#each shownPeople as name (name)}<PersonPill {name} {onopen} />{/each}
      {#if morePeople > 0}<span class="more-people" title={involved.slice(PEOPLE_SHOWN).join(', ')}>+{morePeople}</span>{/if}
      {#each card.refs ?? [] as r (r.url ?? r.id)}<RefChip ref={r} {onopen} />{/each}
    </div>
  {/if}

  {#if !selected && gist}
    <!-- Closed: one line, so the list alone says what each decision is about. -->
    <div class="body clamped">{gist}</div>
  {/if}

  {#if selected}
    {#if call}
      <div class="section"><code>{call.line}</code></div>
      {#if call.note}<div class="body">{call.note}</div>{/if}
    {/if}
    {#if why}<p class="why"><Linked text={why} {onopen} /></p>{/if}
    {#if card.asked.length > 0}
      <dl class="asked" aria-label="What you asked">
        {#each card.asked as a, i (i)}
          <dt>{a.question}</dt>
          {#if a.answer}
            <dd><Linked text={a.answer} {onopen} /></dd>
          {:else if a.error}
            <dd class="failed">{a.error}</dd>
          {:else}
            <dd class="pending"><LoaderCircle size={12} /> looking into it…</dd>
          {/if}
        {/each}
      </dl>
    {/if}
    <Options {options} />
  {/if}
  {#if selected}<EarlierInThread item="d{card.decision_id}" {onopen} />{/if}
  {#if selected}<FeedbackBox about="d{card.decision_id}" />{/if}
</div>

<style>
  .more-people {
    align-self: center;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .why {
    margin: 4px 0 0;
    color: var(--muted);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .tally.asked-count {
    color: var(--dim);
  }
  /* Your questions and their answers, in sight: a question you asked is what you needed. */
  .asked {
    display: grid;
    gap: 2px;
    margin: 8px 0 0;
    padding: 6px 10px;
    border-radius: 6px;
    background: var(--tint);
  }
  .asked dt {
    color: var(--dim);
    font: 11px var(--sans);
  }
  .asked dt:not(:first-child) {
    margin-top: 6px;
  }
  .asked dd {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .asked dd.pending,
  .asked dd.failed {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .asked dd.failed {
    color: var(--red);
  }
  code {
    font: 12px var(--mono);
    color: var(--text);
    word-break: break-all;
  }
</style>
