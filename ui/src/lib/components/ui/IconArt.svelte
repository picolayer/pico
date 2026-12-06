<script lang="ts">
  import { ACCENTS, type Accent, type IconStyle } from '../../pico.svelte'

  // The app icon in a style and accent, on a Dock: as `ui/scripts/dock-icons.swift` draws it.
  let { style, accent }: { style: IconStyle; accent: Accent } = $props()

  const FACES: Record<IconStyle, [string, number][]> = {
    graphite: [
      ['#5a5d66', 0],
      ['#24262b', 0.45],
      ['#0b0b0d', 0.8],
      ['#050506', 1],
    ],
    black: [
      ['#15161b', 0],
      ['#060607', 0.5],
      ['#000000', 1],
    ],
    light: [
      ['#ffffff', 0],
      ['#f1f2f5', 0.6],
      ['#e3e5ea', 1],
    ],
  }
  const ring = $derived(style === 'light' ? ACCENTS[accent].light : ACCENTS[accent].dark)
  const id = `face-${Math.random().toString(36).slice(2, 8)}`
</script>

<span class="dock">
  <svg viewBox="100 100 824 824" aria-hidden="true">
    <defs>
      <linearGradient {id} x1="0" y1="0" x2="0" y2="1">
        {#each FACES[style] as [color, at] (at)}<stop offset={at} stop-color={color} />{/each}
      </linearGradient>
    </defs>
    <rect
      x="104"
      y="104"
      width="816"
      height="816"
      rx="183"
      fill="url(#{id})"
      stroke={style === 'light' ? 'rgb(0 0 0 / 0.14)' : 'rgb(255 255 255 / 0.16)'}
      stroke-width="8"
    />
    <circle cx="512" cy="512" r="210" fill="none" stroke={ring} stroke-width="92" />
  </svg>
</span>

<style>
  .dock {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    background: linear-gradient(150deg, #3a3d46, #17181c);
  }
  svg {
    width: 40px;
    height: 40px;
    filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.35));
  }
</style>
