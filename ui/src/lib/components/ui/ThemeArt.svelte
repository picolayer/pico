<script lang="ts">
  // A small window in a theme: light, dark, or both split (following the system).
  let { theme }: { theme: 'dark' | 'light' | 'system' } = $props()
</script>

<span class="scene">
  {#if theme === 'system'}
    <span class="window light half-left"><span class="dots"><i></i><i></i><i></i></span><span class="panes"><b></b><b></b><b></b></span></span>
    <span class="window dark half-right"><span class="dots"><i></i><i></i><i></i></span><span class="panes"><b></b><b></b><b></b></span></span>
  {:else}
    <span class="window {theme}"><span class="dots"><i></i><i></i><i></i></span><span class="panes"><b></b><b></b><b></b></span></span>
  {/if}
</span>

<style>
  .scene {
    position: relative;
    display: block;
    width: 100%;
    height: 100%;
    background: linear-gradient(150deg, #3a3d46, #17181c);
  }
  .window {
    position: absolute;
    inset: 12px 16px 10px;
    display: grid;
    grid-template-rows: auto 1fr;
    gap: 3px;
    padding: 4px;
    border-radius: 5px;
    box-shadow: 0 2px 6px rgb(0 0 0 / 0.35);
  }
  .light {
    background: #f6f7f9;
  }
  .dark {
    background: #050506;
    border: 1px solid #2a2c32;
  }
  .half-left {
    clip-path: polygon(0 0, 62% 0, 38% 100%, 0 100%);
  }
  .half-right {
    clip-path: polygon(62% 0, 100% 0, 100% 100%, 38% 100%);
  }
  .dots {
    display: flex;
    gap: 2px;
  }
  .dots i {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: #ff5f57;
  }
  .dots i:nth-child(2) {
    background: #febc2e;
  }
  .dots i:nth-child(3) {
    background: #28c840;
  }
  .panes {
    display: grid;
    grid-template: 1fr 1fr / 1fr 1fr;
    gap: 3px;
  }
  .panes b:first-child {
    grid-column: 1 / -1;
  }
  .panes b {
    border-radius: 2px;
  }
  .light .panes b {
    border: 1px solid #d8dbe1;
    background: #fff;
  }
  .dark .panes b {
    border: 1px solid #23252b;
    background: #0d0e10;
  }
</style>
