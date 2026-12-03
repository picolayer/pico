<script lang="ts">
  import { ToggleGroup } from 'bits-ui'
  import type { NeedsYouItem } from '../api/types/NeedsYouItem'
  import type { Scope } from '../api/types/Scope'
  import { ago, splitQuestion, toolCall } from '../format'
  import { orderedOptions, type Reading } from '../monism.svelte'
  import Options, { type Option } from './Options.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import RefChip from './RefChip.svelte'

  // A decision waiting on you: the question, then its options, recommended first, and a reply.
  let {
    card,
    project,
    selected,
    scope,
    now,
    onselect,
    onchoose,
    onreply,
    onscope,
    onread,
    onopen,
  }: {
    card: NeedsYouItem
    /** The chip to show (none when the group already says it). */
    project: string | null
    selected: boolean
    scope: Scope
    now: number
    onselect: () => void
    /** Option `n` (1-based) as shown. */
    onchoose: (n: number) => void
    onreply: () => void
    onscope: (scope: Scope) => void
    /** Open something in the reader. */
    onread: (reading: Reading) => void
    onopen: (url: string) => void
  } = $props()

  const scopes: { value: Scope; label: string }[] = [
    { value: 'once', label: 'just this' },
    { value: 'task', label: 'this task' },
    { value: 'situation', label: 'this situation' },
    { value: 'standing', label: 'always' },
  ]
  const q = $derived(splitQuestion(card.question))
  const call = $derived(card.kind.type === 'permission' ? toolCall(card.kind.tool, card.kind.input) : null)
  const options = $derived<Option[]>([
    ...orderedOptions(card).map((label, i) => ({
      label,
      recommended: label === card.recommendation,
      detail: label === card.recommendation ? (card.recommendation_reason ?? undefined) : undefined,
      keys: i < 9 ? ['mod', String(i + 1)] : undefined,
      onpick: () => onchoose(i + 1),
    })),
    {
      label: card.kind.type === 'permission' ? 'No, instead…' : 'Ask or reply…',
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
  class="cardbox tone-decision"
  class:urgent={card.priority === 'P0'}
  class:selected
  role="option"
  aria-selected={selected}
  tabindex="-1"
  data-testid="card"
  onclick={onselect}
>
  <div class="head">
    {#if project}<ProjectChip name={project} />{/if}
    {#each card.refs ?? [] as r (r.url ?? r.id)}<RefChip ref={r} {onopen} />{/each}
    <span class="title">{q.title}</span>
    <span class="meta">{card.task_title ?? 'lead'} · {ago(card.created_at, now)}</span>
  </div>

  {#if selected}
    {#if call}
      <div class="section"><code>{call.line}</code></div>
      {#if call.note}<div class="body">{call.note}</div>{/if}
    {/if}
    {#if q.rest}
      {@const rest = q.rest}
      <div class="section more">
        <button
          type="button"
          class="more-button"
          onclick={(e) => {
            e.stopPropagation()
            onread({ kind: 'text', title: q.title, text: rest })
          }}>Details</button
        >
      </div>
    {/if}
    <Options {options} />
    <ToggleGroup.Root
      type="single"
      class="scopes"
      aria-label="Remember this answer for"
      value={scope}
      onValueChange={(v: string) => onscope((v || 'once') as Scope)}
    >
      <span class="remember">remember for</span>
      {#each scopes as s (s.value)}
        <ToggleGroup.Item value={s.value} class="scope">{s.label}</ToggleGroup.Item>
      {/each}
    </ToggleGroup.Root>
  {/if}
</div>

<style>
  code {
    font: inherit;
    color: var(--text);
    word-break: break-all;
  }
  .cardbox :global(.scopes) {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-top: 6px;
    font: 11px var(--sans);
  }
  .remember {
    margin-right: 6px;
    color: var(--dim);
  }
  .cardbox :global(.scope) {
    padding: 2px 7px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--dim);
    cursor: pointer;
  }
  .cardbox :global(.scope:hover) {
    color: var(--muted);
  }
  .cardbox :global(.scope[data-state='on']) {
    background: var(--raised);
    color: var(--text);
  }
</style>
