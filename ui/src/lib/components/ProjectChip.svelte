<script lang="ts" module>
  // Each project keeps its colour everywhere, so you learn to spot it.
  const HUES = ['#7aa2f7', '#bb9af7', '#e0af68', '#7dcfff', '#f7768e', '#9ece6a', '#ff9e64', '#c099ff']

  export function projectColor(name: string): string {
    let h = 0
    for (const c of name) h = (h * 31 + c.charCodeAt(0)) >>> 0
    return HUES[h % HUES.length]!
  }
</script>

<script lang="ts">
  let { name }: { name: string } = $props()
</script>

<span class="chip" style:--c={projectColor(name)} data-testid="project">{name}</span>

<style>
  .chip {
    flex: none;
    display: inline-flex;
    align-items: center;
    max-width: 14em;
    padding: 0 6px;
    border-radius: 4px;
    background: color-mix(in srgb, var(--c) 14%, transparent);
    color: color-mix(in srgb, var(--c) var(--chip-ink), #000);
    font: 500 11px/18px var(--sans);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
