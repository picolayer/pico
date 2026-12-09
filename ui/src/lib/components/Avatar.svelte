<script lang="ts">
  import { initials } from '../people'

  // Someone's photo, round; their initials when there's none (or it won't load).
  let { name, src = null, size = 16 }: { name: string; src?: string | null; size?: number } = $props()
  let broken = $state(false)
</script>

<span class="avatar" style:width="{size}px" style:height="{size}px" style:font-size="{Math.round(size * 0.42)}px" aria-hidden="true">
  {#if src && !broken}<img {src} alt="" onerror={() => (broken = true)} />{:else}{initials(name)}{/if}
</span>

<style>
  .avatar {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    border-radius: 50%;
    background: var(--hover);
    color: var(--muted);
    font-weight: 600;
    line-height: 1;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
