<script lang="ts">
  import { LinkPreview } from 'bits-ui'
  import { ChevronRight } from '@lucide/svelte'
  import { getContext } from 'svelte'
  import type { Pico } from '../pico.svelte'
  import Avatar from './Avatar.svelte'

  // Someone on a card, as a pill: their photo (or initials) and name. Hovering shows who they are
  // (position, Slack and GitHub); a click, or "More", opens all Pico knows about them.
  let { name, onopen }: { name: string; onopen: (url: string) => void } = $props()
  // The panel's: who people are, and the reader.
  const pico = getContext<Pico | undefined>('pico')

  const person = $derived(pico?.personOf(name) ?? null)
  const shown = $derived(person?.name ?? name)
  const slack = $derived(pico?.slackPersonUrl(person?.slack_id) ?? null)

  function more(e: Event) {
    e.stopPropagation()
    if (person) pico?.read({ kind: 'person', id: person.id, title: person.name }, 'mouse')
  }
</script>

<LinkPreview.Root openDelay={350} closeDelay={120}>
  <LinkPreview.Trigger>
    {#snippet child({ props })}
      <button {...props} type="button" class="person" data-testid="person" aria-label="About {shown}" onclick={more}>
        <Avatar name={shown} src={person?.avatar} size={14} />
        <span class="name">{shown}</span>
      </button>
    {/snippet}
  </LinkPreview.Trigger>
  <LinkPreview.Portal>
    <LinkPreview.Content class="menu person-card" side="bottom" align="start" sideOffset={6}>
      <div class="who">
        <Avatar name={shown} src={person?.avatar} size={32} />
        <div class="lines">
          <span class="full">{shown}</span>
          {#if person?.title}<span class="title">{person.title}</span>{/if}
        </div>
      </div>
      {#if person}
        <dl>
          {#if person.slack_handle}
            <dt>Slack</dt>
            <dd>
              {#if slack}<button type="button" class="link" onclick={() => onopen(slack)}>@{person.slack_handle}</button>{:else}@{person.slack_handle}{/if}
            </dd>
          {/if}
          {#if person.github}
            <dt>GitHub</dt>
            <dd><button type="button" class="link" onclick={() => onopen(`https://github.com/${person.github}`)}>{person.github}</button></dd>
          {/if}
          {#if person.current_goal}
            <dt>Now</dt>
            <dd>{person.current_goal}</dd>
          {/if}
        </dl>
        <button type="button" class="more" onclick={more}>More about {shown.split(' ')[0]}<ChevronRight size={12} /></button>
      {:else}
        <p class="unknown">Not in Slack's directory: Pico knows only the name.</p>
      {/if}
    </LinkPreview.Content>
  </LinkPreview.Portal>
</LinkPreview.Root>

<style>
  .person {
    flex: none;
    align-self: center;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: var(--chip-h);
    max-width: 14em;
    padding: 0 8px 0 3px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font: 500 11px/1 var(--sans);
  }
  .person:hover {
    background: var(--hover);
    color: var(--text);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  :global(.person-card) {
    display: grid;
    gap: 10px;
    width: 260px;
    padding: 12px;
  }
  .who {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .lines {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .full {
    color: var(--text);
    font: 600 13px var(--sans);
  }
  .title {
    color: var(--muted);
    font-size: 12px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 10px;
    margin: 0;
    font-size: 12px;
  }
  dt {
    color: var(--dim);
  }
  dd {
    margin: 0;
    min-width: 0;
    color: var(--muted);
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--blue);
    font: inherit;
  }
  .link:hover {
    text-decoration: underline;
  }
  .more {
    justify-self: start;
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
  }
  .more:hover {
    color: var(--text);
  }
  .unknown {
    margin: 0;
    color: var(--dim);
    font-size: 12px;
  }
</style>
