<script lang="ts">
  // Where Pico shows on the screen: a panel in the middle, or an island in the notch.
  let { look }: { look: 'panel' | 'island' } = $props()
</script>

<span class="screen">
  <span class="bar"><span class="notch" class:island={look === 'island'}></span></span>
  {#if look === 'panel'}
    <span class="panel"><span class="line"></span><span class="line short"></span></span>
  {:else}
    <span class="drop"><span class="line"></span><span class="line short"></span></span>
  {/if}
</span>

<style>
  .screen {
    position: relative;
    display: block;
    width: 100%;
    height: 100%;
    background: linear-gradient(150deg, #3a3d46, #17181c);
  }
  .bar {
    position: absolute;
    inset: 0 0 auto;
    display: flex;
    justify-content: center;
    height: 6px;
    background: rgb(0 0 0 / 0.35);
  }
  .notch {
    width: 18px;
    height: 6px;
    border-radius: 0 0 4px 4px;
    background: #000;
  }
  .notch.island {
    width: 30px;
    height: 7px;
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.06);
  }
  .panel,
  .drop {
    position: absolute;
    display: grid;
    align-content: start;
    gap: 3px;
    padding: 5px;
    background: #000;
    box-shadow: 0 3px 8px rgb(0 0 0 / 0.45);
  }
  .panel {
    inset: 18px 22px 12px;
    border: 1px solid #2a2c32;
    border-radius: 5px;
  }
  .drop {
    top: 6px;
    left: 26px;
    right: 26px;
    height: 24px;
    border-radius: 0 0 8px 8px;
  }
  .line {
    height: 3px;
    border-radius: 2px;
    background: #2c2e35;
  }
  .line.short {
    width: 60%;
  }
</style>
