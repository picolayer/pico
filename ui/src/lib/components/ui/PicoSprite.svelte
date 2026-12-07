<script lang="ts">
  import { cellsSvg, ICON_ACCENTS, picoSprite, type IconAccent, type Pose } from '../../icons/art'

  // Pico, the mascot, in a pose, in pixels (`icons/art.ts`), in the accent: the ring with a face.
  let { pose = 'idle', accent = 'teal', size = 48 }: { pose?: Pose; accent?: IconAccent; size?: number } = $props()
  const cells = $derived(cellsSvg(picoSprite(pose, ICON_ACCENTS[accent]), 0, 0, 1))
</script>

<svg class="pico" viewBox="0 0 24 24" width={size} height={size} shape-rendering="crispEdges" role="img" aria-label="Pico">
  {@html cells}
</svg>

<style>
  .pico {
    display: block;
    flex: none;
  }
</style>
