<script module lang="ts">
  // monism's mark: a ring with one dot. How the dot moves says what's happening:
  // orbit = thinking, scan = looking through files, launch = handing work off,
  // pulse = putting something in front of you, reverse = trying again, still = waiting.
  export type Motion = 'still' | 'orbit' | 'scan' | 'launch' | 'pulse' | 'reverse'
</script>

<script lang="ts">
  let { motion = 'still', size = 14 }: { motion?: Motion; size?: number } = $props()
</script>

<svg viewBox="0 0 16 16" width={size} height={size} aria-hidden="true" class={motion}>
  <circle class="ring" cx="8" cy="8" r="5.5" />
  <circle class="dot" cx="8" cy="2.5" r="2" />
</svg>

<style>
  svg {
    flex: none;
    overflow: visible;
  }
  .ring {
    fill: none;
    stroke: color-mix(in srgb, var(--dim) 70%, var(--panel));
    stroke-width: 1.5;
  }
  .dot {
    fill: var(--accent);
    transform-origin: 8px 8px;
  }
  .still {
    opacity: 0.55;
  }
  .orbit .dot {
    animation: orbit 1.6s linear infinite;
  }
  .reverse .dot {
    animation: orbit 1.6s linear infinite reverse;
  }
  .scan .dot {
    animation: scan 0.9s ease-in-out infinite alternate;
  }
  .launch .dot {
    animation: launch 1s ease-in infinite;
  }
  .pulse .dot {
    transform-origin: 8px 2.5px;
    animation: pulse 0.9s ease-in-out infinite alternate;
  }
  @keyframes orbit {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes scan {
    from {
      transform: rotate(-70deg);
    }
    to {
      transform: rotate(70deg);
    }
  }
  @keyframes launch {
    0% {
      transform: translate(0, 0);
      opacity: 1;
    }
    70% {
      opacity: 1;
    }
    100% {
      transform: translate(7px, -7px);
      opacity: 0;
    }
  }
  @keyframes pulse {
    to {
      transform: scale(1.6);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .dot {
      animation: none !important;
    }
  }
</style>
