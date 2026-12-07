<script lang="ts">
  import { macIconSvg, type IconColour, type IconStyle } from '../../icons/art'
  import { svgUrl } from '../../icons/raster'

  // The app icon in a style and colour, on a Dock: as the Dock shows it (`icons/art.ts`).
  let { style, colour }: { style: IconStyle; colour: IconColour | null } = $props()
  const src = $derived(svgUrl(macIconSvg(style, colour)))
</script>

<span class="dock">
  <img {src} alt="" width="48" height="48" />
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
  img {
    width: 48px;
    height: 48px;
  }
</style>
