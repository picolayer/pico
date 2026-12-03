<script lang="ts">
  import { Hourglass, MessageCircleQuestion, ShieldAlert, Sparkles, Star } from '@lucide/svelte'
  import { Button, ToggleGroup } from 'bits-ui'
  import type { NeedsYouItem } from '../api/types/NeedsYouItem'
  import type { Scope } from '../api/types/Scope'
  import { MOD, ago, toolCall } from '../format'

  let {
    card,
    selected,
    scope,
    now,
    takesText,
    onselect,
    onchoose,
    onscope,
  }: {
    card: NeedsYouItem
    selected: boolean
    scope: Scope
    now: number
    takesText: boolean
    onselect: () => void
    onchoose: (n: number) => void
    onscope: (scope: Scope) => void
  } = $props()

  const scopes: { value: Scope; label: string }[] = [
    { value: 'once', label: 'just this' },
    { value: 'task', label: 'this task' },
    { value: 'situation', label: 'this situation' },
    { value: 'standing', label: 'always' },
  ]

  const Icon = $derived(
    { permission: ShieldAlert, worker_question: MessageCircleQuestion, lead_question: Sparkles, silent_worker: Hourglass }[
      card.kind.type
    ],
  )
  const call = $derived(card.kind.type === 'permission' ? toolCall(card.kind.tool, card.kind.input) : null)
</script>

<!-- Keyboard selection is the panel's ↑↓; clicking selects too. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class="card"
  class:selected
  role="option"
  aria-selected={selected}
  tabindex="-1"
  data-testid="card"
  onclick={onselect}
>
  <div class="head">
    <span class="badge" class:urgent={card.priority === 'P0'} aria-hidden="true"><Icon size={12} strokeWidth={2.25} /></span>
    <span class="question">{card.question}</span>
    <span class="meta">{card.task_title ?? 'lead'} · {ago(card.created_at, now)}</span>
  </div>

  {#if selected}
    <div class="detail">
      {#if call}
        <div class="sub"><span aria-hidden="true">⎿</span> <code>{call.line}</code></div>
        {#if call.note}<div class="sub note">{call.note}</div>{/if}
      {/if}
      {#if card.recommendation}
        <div class="sub">
          <span aria-hidden="true">⎿</span>
          <span>
            recommended: <b>{card.recommendation}</b>
            {#if card.recommendation_reason}<span class="dim">— {card.recommendation_reason}</span>{/if}
          </span>
        </div>
      {/if}
      <div class="actions">
        {#each card.options as option, i (option)}
          <Button.Root
            class="option{option === card.recommendation ? ' recommended' : ''}"
            onclick={(e: MouseEvent) => {
              e.stopPropagation()
              onchoose(i + 1)
            }}
          >
            {#if i < 9}<kbd>{MOD}{i + 1}</kbd>{/if}
            {option}
            {#if option === card.recommendation}<Star size={11} aria-label="recommended" />{/if}
          </Button.Root>
        {/each}
        <ToggleGroup.Root
          type="single"
          class="scopes"
          aria-label="Remember this answer for"
          value={scope}
          onValueChange={(v: string) => onscope((v || 'once') as Scope)}
        >
          {#each scopes as s (s.value)}
            <ToggleGroup.Item value={s.value} class="scope">{s.label}</ToggleGroup.Item>
          {/each}
        </ToggleGroup.Root>
      </div>
      {#if takesText}
        <div class="sub dim"><span aria-hidden="true">⎿</span> or type an answer and press {MOD}↵</div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .card {
    margin: 0 8px;
    padding: 6px 8px;
    border-radius: 8px;
    cursor: default;
    outline: none;
  }
  .card:hover:not(.selected) {
    background: var(--raised);
  }
  .card.selected {
    background: var(--selected);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .badge {
    flex: none;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 5px;
    background: var(--accent);
    color: var(--accent-text);
  }
  .badge.urgent {
    background: var(--red);
  }
  .question {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .selected .question {
    white-space: normal;
  }
  .meta {
    flex: none;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .detail {
    padding: 4px 0 4px 28px;
    display: grid;
    gap: 4px;
  }
  .sub {
    display: flex;
    gap: 1ch;
    color: var(--muted);
  }
  .note {
    padding-left: 2ch;
    color: var(--dim);
  }
  .dim {
    color: var(--dim);
  }
  code {
    font: inherit;
    color: var(--text);
    word-break: break-all;
  }
  b {
    color: var(--text);
    font-weight: 600;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
  .actions :global(.option) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--panel);
    cursor: pointer;
  }
  .actions :global(.option:hover) {
    border-color: var(--muted);
  }
  .actions :global(.option.recommended) {
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .actions :global(.option svg) {
    color: var(--accent);
  }
  .actions :global(.scopes) {
    margin-left: auto;
    display: inline-flex;
    gap: 2px;
    font: 11px var(--sans);
  }
  .actions :global(.scope) {
    padding: 2px 7px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--dim);
    cursor: pointer;
  }
  .actions :global(.scope:hover) {
    color: var(--muted);
  }
  .actions :global(.scope[data-state='on']) {
    background: var(--raised);
    color: var(--text);
  }
</style>
