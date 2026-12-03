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
  {#if ref.kind === 'pr'}<GitPullRequest size={11} />{:else}<CircleDot size={11} />{/if}
  {ref.id}
</button>

<style>
  .ref {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 0 6px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: none;
    color: var(--muted);
    font: 500 11px/16px var(--sans);
    cursor: pointer;
  }
  .ref:hover:not(:disabled) {
    color: var(--text);
    border-color: var(--dim);
  }
  .ref.pr {
    color: var(--green);
  }
  .ref.linear {
    color: var(--linear);
  }
  .ref:disabled {
    cursor: default;
  }
</style>
