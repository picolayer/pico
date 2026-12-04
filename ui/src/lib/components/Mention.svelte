<script lang="ts" module>
  import { CircleDot, Cloud, GitPullRequest, Hash, MessageSquare, Siren, SquareKanban } from '@lucide/svelte'

  /** Each kind of link's icon. */
  export const MENTION_ICONS = {
    pr: GitPullRequest,
    issue: CircleDot,
    linear: SquareKanban,
    jira: Hash,
    slack: MessageSquare,
    incident: Siren,
    aws: Cloud,
  }
</script>

<script lang="ts">
  import type { Mention } from '../mentions'

  // A link to work, short: its icon and its number.
  let { m, url, onopen }: { m: Mention; url: string; onopen: (url: string) => void } = $props()

  const Icon = $derived(MENTION_ICONS[m.kind])
</script>

<a
  class="mention {m.kind}"
  href={url}
  title="{m.where}: {url}"
  onclick={(e) => {
    e.preventDefault()
    e.stopPropagation()
    onopen(url)
  }}><span class="icon"><Icon size={12} /></span>{m.text}</a
>

<style>
  .mention {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 0 6px 0 4px;
    border-radius: 999px;
    background: var(--hover);
    color: var(--text);
    font-weight: 500;
    text-decoration: none;
    white-space: nowrap;
    vertical-align: baseline;
  }
  .mention:hover {
    background: color-mix(in srgb, var(--text) 12%, transparent);
    color: var(--text);
  }
  .icon {
    display: inline-flex;
    color: var(--dim);
  }
  .pr .icon {
    color: var(--green);
  }
  .linear .icon {
    color: var(--linear);
  }
  .jira .icon {
    color: var(--blue);
  }
  .incident .icon {
    color: var(--red);
  }
  .aws .icon {
    color: var(--yellow);
  }
</style>
