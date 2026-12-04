<script lang="ts">
  import { CircleDot, GitPullRequest } from '@lucide/svelte'
  import type { WorkRef } from '../api/types/WorkRef'

  // A PR or issue the card is about, next to its project: `⎇ #518`, `◉ ENG-123`. Opens it.
  let { ref, onopen }: { ref: WorkRef; onopen: (url: string) => void } = $props()

  const what = $derived(
    `${ref.provider === 'linear' ? 'Linear issue' : ref.kind === 'pr' ? 'GitHub PR' : 'GitHub issue'} ${ref.id}` +
      (ref.repo ? ` in ${ref.repo}` : ''),
  )
</script>

<button
  type="button"
  class="ref {ref.provider} {ref.kind}"
  data-testid="ref"
  title={what}
  aria-label={what}
  disabled={!ref.url}
  onclick={(e) => {
    e.stopPropagation()
    if (ref.url) onopen(ref.url)
  }}
>
  <span class="icon">{#if ref.kind === 'pr'}<GitPullRequest size={11} />{:else}<CircleDot size={11} />{/if}</span>
  {ref.id}
</button>

<style>
  .ref {
    flex: none;
    align-self: center;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: var(--chip-h);
    padding: 0 9px 0 7px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: 500 11px/1 var(--sans);
    cursor: pointer;
  }
  .ref:hover:not(:disabled) {
    color: var(--text);
    border-color: var(--dim);
  }
  .icon {
    display: inline-flex;
  }
  /* Colour on the icon only. */
  .ref.pr .icon {
    color: var(--green);
  }
  .ref.linear .icon {
    color: var(--linear);
  }
  .ref:disabled {
    cursor: default;
  }
</style>
