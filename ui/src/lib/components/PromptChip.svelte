<script lang="ts">
  import { File, Folder, Globe, Hash, User } from '@lucide/svelte'
  import type { LinkPreview } from '../api/types/LinkPreview'
  import { type Chip, previewFor } from '../composer'
  import { shownUrl } from './Linked.svelte'
  import { MENTION_ICONS } from './Mention.svelte'

  // A chip in the prompt: a link to work, a person, a file; short, with its icon.
  let { chip }: { chip: Chip } = $props()

  let broken = $state(false)

  // A page: what it is, once known (its site's icon and name, its title).
  let page = $state<LinkPreview | null>(null)
  $effect(() => {
    if (chip.kind !== 'web') return
    let gone = false
    void previewFor(chip.url).then((p) => {
      if (!gone) page = p
    })
    return () => {
      gone = true
    }
  })
  const short = (s: string, n: number) => (s.length > n ? `${s.slice(0, n - 1)}…` : s)
</script>

{#if chip.kind === 'link'}
  {@const Icon = MENTION_ICONS[chip.m.kind]}
  <span class="icon {chip.m.kind}"><Icon size={12} /></span>{chip.m.text}
{:else if chip.kind === 'person'}
  {#if chip.avatar && !broken}
    <img class="avatar" src={chip.avatar} alt="" onerror={() => (broken = true)} />
  {:else}
    <span class="icon"><User size={12} /></span>
  {/if}{chip.name}
{:else if chip.kind === 'web'}
  {#if page}
    {#if page.icon}<img class="avatar favicon" src={page.icon} alt="" />{:else}<span class="icon"
        ><Globe size={12} /></span
      >{/if}<span class="site">{short(page.site, 28)}</span>{#if page.title}{' '}{short(page.title, 48)}{/if}
  {:else}
    <span class="icon"><Globe size={12} /></span>{short(shownUrl(chip.url), 48)}
  {/if}
{:else if chip.kind === 'channel'}
  <span class="icon"><Hash size={12} /></span>{chip.name.replace(/^#/, '')}
{:else}
  <span class="icon">
    {#if chip.path.endsWith('/')}<Folder size={12} />{:else}<File size={12} />{/if}
  </span>{chip.name}
{/if}

<style>
  .icon {
    display: inline-block;
    line-height: 0;
    color: var(--dim);
  }
  .pr {
    color: var(--green);
  }
  .linear {
    color: var(--linear);
  }
  .jira {
    color: var(--blue);
  }
  .incident {
    color: var(--red);
  }
  .aws {
    color: var(--yellow);
  }
  .avatar {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    object-fit: cover;
  }
  .favicon {
    border-radius: 3px;
    object-fit: contain;
  }
  .site {
    color: var(--muted);
  }
</style>
