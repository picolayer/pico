<script lang="ts" module>
  import { Asterisk, CircleDot, Cloud, GitPullRequest, Hash, MessageSquare, Siren, SquareKanban } from '@lucide/svelte'

  /** Each kind of link's icon. */
  export const MENTION_ICONS = {
    pr: GitPullRequest,
    issue: CircleDot,
    linear: SquareKanban,
    jira: Hash,
    slack: MessageSquare,
    incident: Siren,
    aws: Cloud,
    artifact: Asterisk,
  }
</script>

<script lang="ts">
  import { type Mention, mentionTitled } from '../mentions'
  import { previewsHere } from '../previews'

  // A link to work, short: its icon and its number. A Claude artifact by its title: `title` when
  // the link came with one, else its page's title once known (never waited for), else
  // "Claude artifact".
  let { m, url, onopen, title }: { m: Mention; url: string; onopen: (url: string) => void; title?: string | null } =
    $props()

  const previews = previewsHere()
  let fetched = $state<string | null>(null)

  $effect(() => {
    fetched = null
    if (m.kind !== 'artifact' || mentionTitled(url, title)?.text !== m.text || !previews) return
    let gone = false
    void previews(url).then((p) => {
      if (!gone) fetched = p?.title ?? null
    })
    return () => {
      gone = true
    }
  })

  const shown = $derived(m.kind === 'artifact' ? (mentionTitled(url, title ?? fetched) ?? m) : m)
  const Icon = $derived(MENTION_ICONS[m.kind])
</script>

<a
  class="mention {m.kind}"
  href={url}
  title="{shown.where}: {url}"
  onclick={(e) => {
    e.preventDefault()
    e.stopPropagation()
    onopen(url)
  }}><span class="icon"><Icon size={12} /></span><span class="text">{shown.text}</span></a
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
  .artifact .icon {
    color: var(--claude);
  }
  /* A title can be long: cut it rather than the line. */
  .artifact .text {
    max-width: 32ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
