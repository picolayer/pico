<script lang="ts">
  import { File, Folder, User } from '@lucide/svelte'
  import type { Chip } from '../composer'
  import { MENTION_ICONS } from './Mention.svelte'

  // A chip in the prompt: a link to work, a person, a file; short, with its icon.
  let { chip }: { chip: Chip } = $props()

  let broken = $state(false)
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
{:else}
  <span class="icon">
    {#if chip.path.endsWith('/')}<Folder size={12} />{:else}<File size={12} />{/if}
  </span>{chip.name}
{/if}

<style>
  .icon {
    display: inline-flex;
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
</style>
