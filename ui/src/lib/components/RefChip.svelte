<script lang="ts">
  import {
    CircleCheck,
    CircleDot,
    CircleSlash,
    GitMerge,
    GitPullRequest,
    GitPullRequestClosed,
    GitPullRequestDraft,
  } from '@lucide/svelte'
  import type { WorkRef } from '../api/types/WorkRef'

  // A PR or issue the card is about, next to its project: `⎇ #518`, `◉ ENG-123`. Opens it.
  let { ref, onopen }: { ref: WorkRef; onopen: (url: string) => void } = $props()

  // Where it is, as GitHub last said: a PR open, a draft, merged or closed; an issue open, done
  // or not planned. Its icon says it (GitHub's own), and so does its title.
  const STATES = { open: 'open', draft: 'draft', merged: 'merged', closed: 'closed', done: 'done', canceled: 'not planned' }
  const what = $derived(
    `${ref.provider === 'linear' ? 'Linear issue' : ref.kind === 'pr' ? 'GitHub PR' : 'GitHub issue'} ${ref.id}` +
      (ref.repo ? ` in ${ref.repo}` : '') +
      (ref.state ? `, ${STATES[ref.state]}` : ''),
  )
</script>

<button
  type="button"
  class="ref {ref.provider} {ref.kind} {ref.state ?? ''}"
  data-testid="ref"
  title={what}
  aria-label={what}
  disabled={!ref.url}
  onclick={(e) => {
    e.stopPropagation()
    if (ref.url) onopen(ref.url)
  }}
>
  <span class="icon"
    >{#if ref.kind === 'pr'}{#if ref.state === 'merged'}<GitMerge size={11} />{:else if ref.state === 'closed'}<GitPullRequestClosed
          size={11}
        />{:else if ref.state === 'draft'}<GitPullRequestDraft size={11} />{:else}<GitPullRequest size={11} />{/if}{:else if ref.state === 'done'}<CircleCheck
        size={11}
      />{:else if ref.state === 'canceled'}<CircleSlash size={11} />{:else}<CircleDot size={11} />{/if}</span
  >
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
  .ref.github.open .icon {
    color: var(--green);
  }
  .ref.merged .icon,
  .ref.done .icon {
    color: var(--merged);
  }
  .ref.closed .icon {
    color: var(--red);
  }
  .ref.draft .icon,
  .ref.canceled .icon {
    color: var(--dim);
  }
  /* Over and done with: the chip steps back. */
  .ref.merged,
  .ref.closed,
  .ref.done,
  .ref.canceled {
    color: var(--dim);
  }
  .ref:disabled {
    cursor: default;
  }
</style>
