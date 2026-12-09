<script lang="ts">
  import { projectColor, projectIcon } from '../looks.svelte'

  // The project a card is about, after the space it's part of: `Amplified › monorepo`. Either
  // can be missing: a Slack message about no project is just in its space. In the project's
  // colour, with its icon, as you picked them (Settings → Projects).
  let { name, space = null }: { name: string | null; space?: string | null } = $props()

  const said = $derived([space, name].filter(Boolean).join(' › '))
  const Icon = $derived(projectIcon(name))
</script>

<span class="chip" style:--c={projectColor(name ?? space ?? '')} data-testid="project" title={said} aria-label={said}>
  {#if space}<span class="space">{space}</span>{#if name}<span class="sep" aria-hidden="true">›</span>{/if}{/if}{#if name}{#if Icon}<Icon
        size={11}
        aria-hidden="true"
      />{/if}<span class="name">{name}</span>{/if}
</span>

<style>
  /* Pills: every chip (project, PR, issue) the same height, on the same line. */
  .chip {
    flex: none;
    align-self: center;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: var(--chip-h);
    max-width: 20em;
    padding: 0 9px;
    border: 1px solid transparent;
    border-radius: 999px;
    background: color-mix(in srgb, var(--c) 14%, transparent);
    color: color-mix(in srgb, var(--c) var(--chip-ink), #000);
    font: 500 11px/1 var(--sans);
    overflow: hidden;
    white-space: nowrap;
  }
  .space {
    flex: none;
    opacity: 0.75;
  }
  .sep {
    flex: none;
    opacity: 0.5;
  }
  .chip :global(svg) {
    flex: none;
  }
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
