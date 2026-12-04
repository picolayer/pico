<script lang="ts">
  import { onMount } from 'svelte'
  import type { Notification } from '../api/types/Notification'
  import type { IslandHost, Notch, Rect } from '../host'
  import { type Mode, OPEN_WIDTH, ears, hotArea, shape } from '../island'
  import type { Monism } from '../monism.svelte'
  import Panel from './Panel.svelte'

  // monism in the notch. Closed, it's the notch itself, with points of light beside it: work
  // running on the left, what needs you on the right. A notification peeks out for a moment.
  // The pointer over it (or the hotkey) opens the whole panel, grown out of the notch; it closes
  // when the pointer leaves, unless you're typing or reading in it.
  let {
    monism,
    island,
    openUrl,
    onShown,
    onSettings,
  }: {
    monism: Monism
    island: IslandHost
    openUrl: (url: string) => void
    onShown?: (f: () => void) => () => void
    onSettings?: (f: () => void) => () => void
  } = $props()

  /** How long a notification stays out. */
  const PEEK_MS = 5000
  /** The pointer has to rest a moment before it opens (crossing the menu bar doesn't). */
  const OPEN_MS = 70
  /** And it closes a moment after the pointer leaves (a slip off the edge doesn't). */
  const CLOSE_MS = 280
  const HINTED = 'monism.island.hinted'

  let notch = $state<Notch>({ width: 190, height: 32, real: false })
  let mode = $state<Mode>('closed')
  let peeked = $state<Notification | null>(null)
  /** The open panel's natural height. */
  let content = $state(0)
  let width = $state(window.innerWidth)
  let room = $state(window.innerHeight)
  /** The pointer is over the island. */
  let over = false
  let timers: { open?: number; close?: number; peek?: number } = {}

  const lights = $derived(ears(monism.brief, monism.items.length))
  const s = $derived(shape(mode, notch, lights, content, room))

  function stop(which: keyof typeof timers) {
    clearTimeout(timers[which])
    timers[which] = undefined
  }

  function open(via: string) {
    stop('open')
    stop('close')
    stop('peek')
    peeked = null
    if (mode !== 'open') monism.track('island_opened', { via })
    mode = 'open'
  }

  /** Back into the notch; `release` gives the keyboard back to the app you were in. */
  function close(release: boolean) {
    stop('open')
    stop('close')
    stop('peek')
    peeked = null
    mode = 'closed'
    if (release && document.hasFocus()) island.release()
  }

  /** Typing, reading or choosing in it: it stays open when the pointer wanders off. */
  function busy(): boolean {
    if (!document.hasFocus()) return false
    return (
      monism.draft.trim() !== '' ||
      monism.reading !== null ||
      monism.confirmingStop ||
      document.querySelector('.card-menu') !== null
    )
  }

  function hover(inside: boolean) {
    over = inside
    stop('open')
    stop('close')
    if (inside) {
      if (mode !== 'open') timers.open = window.setTimeout(() => open('hover'), OPEN_MS)
    } else if (mode === 'open' && !busy()) {
      timers.close = window.setTimeout(() => close(true), CLOSE_MS)
    }
  }

  function peek(n: Notification) {
    if (mode === 'open') return
    peeked = n
    mode = 'peek'
    stop('peek')
    timers.peek = window.setTimeout(() => {
      if (mode === 'peek' && !over) close(false)
    }, PEEK_MS)
  }

  onMount(() => {
    void island.notch().then((n) => {
      if (n) notch = n
    })
    const resize = () => {
      width = window.innerWidth
      room = window.innerHeight
    }
    window.addEventListener('resize', resize)
    const stops = [
      island.onNotch((n) => (notch = n)),
      island.onHover(hover),
      island.onOpen(() => open('key')),
      island.onClose(() => close(true)),
      island.onBlur(() => {
        if (!over) close(false)
      }),
      island.onPeek(peek),
    ]
    // The first time: show where monism went.
    try {
      if (!localStorage.getItem(HINTED)) {
        localStorage.setItem(HINTED, '1')
        peek({ priority: 'P3', title: 'monism lives here now', body: 'Move the pointer up here to open it' })
      }
    } catch {
      // No storage (a private window): no hint, nothing else lost.
    }
    return () => {
      window.removeEventListener('resize', resize)
      for (const f of stops) f()
      for (const k of ['open', 'close', 'peek'] as const) stop(k)
    }
  })

  // The reader and the panel's height follow the island.
  $effect(() => {
    const root = document.documentElement.style
    root.setProperty('--island-w', `${s.w}px`)
    root.setProperty('--island-h', `${s.h}px`)
    root.setProperty('--island-r', `${s.r}px`)
    root.setProperty('--notch-h', `${notch.height}px`)
    root.setProperty('--panel-max', `${Math.max(120, room - notch.height - 12)}px`)
  })

  /** Where clicks are the island's: the island, and what opened out of it (a menu, a pop-up). */
  function report() {
    const rects: Rect[] = [hotArea(s, width)]
    if (mode === 'open') {
      for (const el of document.querySelectorAll('.card-menu, [data-bits-floating-content], [data-popover-content]')) {
        const r = el.getBoundingClientRect()
        if (r.width > 0 && r.height > 0) rects.push({ x: r.x, y: r.y, w: r.width, h: r.height })
      }
    }
    island.hot(rects)
  }

  $effect(() => {
    void [s.w, s.h, width, mode]
    report()
    if (mode !== 'open') return
    const t = setInterval(report, 300)
    return () => clearInterval(t)
  })

  const ahead = $derived(lights.urgent ? 'urgent' : lights.decisions > 0 ? 'decision' : 'card')
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="shape {mode}"
  data-testid="island"
  class:real={notch.real}
  style:--w="{s.w}px"
  style:--h="{s.h}px"
  style:--r="{s.r}px"
  style:--notch-w="{notch.width}px"
  onpointerenter={() => hover(true)}
  onpointerleave={() => hover(false)}
  data-mode={mode}
>
  <div class="clip">
    <header class="strip" style:height="{notch.height}px" aria-label="monism">
      <span class="ear left">
        {#if lights.running > 0}
          <span class="point running" aria-hidden="true"></span>
          <span class="count" aria-label="{lights.running} running"
            >{lights.running}<span class="label" aria-hidden="true">running</span></span
          >
        {:else}
          <span class="label">monism</span>
        {/if}
      </span>
      <span class="ear right">
        {#if lights.waiting > 0}
          <span class="count" aria-label="{lights.waiting} waiting on you"
            >{lights.waiting}<span class="label" aria-hidden="true">need you</span></span
          >
          <span class="point {ahead}" aria-hidden="true"></span>
        {:else}
          <span class="point quiet" aria-hidden="true"></span>
        {/if}
      </span>
    </header>

    {#if peeked}
      <div class="notice" role="status">
        <span class="point {peeked.priority === 'P0' ? 'urgent' : 'decision'}" aria-hidden="true"></span>
        <span class="notice-title">{peeked.title}</span>
        {#if peeked.body}<span class="notice-body">{peeked.body}</span>{/if}
      </div>
    {/if}

    <div class="inside" style:width="{OPEN_WIDTH}px" inert={mode !== 'open'} aria-hidden={mode !== 'open'}>
      <Panel {monism} desktop {openUrl} {onShown} {onSettings} fit={(h) => (content = h)} />
    </div>
  </div>
</div>

<style>
  /* Grows out of the notch: centred at the top, flush with the screen's edge, round below. */
  .shape {
    --spring: cubic-bezier(0.3, 1.32, 0.5, 1);
    --ease: cubic-bezier(0.4, 0, 0.2, 1);
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    margin-inline: auto;
    width: var(--w);
    height: var(--h);
    border-radius: 0 0 var(--r) var(--r);
    background: #000;
    transition:
      width 0.3s var(--ease),
      height 0.3s var(--ease),
      border-radius 0.3s var(--ease),
      box-shadow 0.3s var(--ease);
  }
  .shape.open,
  .shape.peek {
    transition-duration: 0.46s;
    transition-timing-function: var(--spring);
    box-shadow:
      0 18px 50px rgb(0 0 0 / 0.55),
      0 0 0 1px rgb(255 255 255 / 0.05);
  }
  /* The flare where the island meets the top edge, like the notch's own. */
  .shape::before,
  .shape::after {
    content: '';
    position: absolute;
    top: 0;
    width: 10px;
    height: 10px;
    pointer-events: none;
  }
  .shape::before {
    left: -10px;
    background: radial-gradient(circle at 0 100%, transparent 9.5px, #000 10px);
  }
  .shape::after {
    right: -10px;
    background: radial-gradient(circle at 100% 100%, transparent 9.5px, #000 10px);
  }
  .clip {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: inherit;
  }

  /* The top line: the ears beside the notch, closed; monism and its counts, open. */
  .strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
    color: #f4f4f6;
    font: 600 12px/1 var(--sans);
    font-variant-numeric: tabular-nums;
  }
  .ear {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    white-space: nowrap;
  }
  .label {
    color: var(--muted);
    font-weight: 500;
    letter-spacing: 0.02em;
    opacity: 0;
    transition: opacity 0.15s var(--ease);
  }
  .open .label {
    opacity: 1;
    transition-delay: 0.12s;
  }
  .count .label {
    margin-left: 0.35em;
  }
  .closed .label,
  .peek .label,
  .closed .point.quiet,
  .peek .point.quiet {
    display: none;
  }

  /* Points of light: neon, glowing, the only colour in the island. */
  .point {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--c);
    box-shadow:
      0 0 4px var(--c),
      0 0 10px color-mix(in srgb, var(--c) 70%, transparent);
  }
  .point.running {
    --c: var(--neon);
    animation: breathe 1.8s ease-in-out infinite;
  }
  .point.card {
    --c: var(--neon-amber);
  }
  .point.decision {
    --c: var(--neon-pink);
  }
  .point.urgent {
    --c: var(--neon-red);
    animation: breathe 0.9s ease-in-out infinite;
  }
  .point.quiet {
    --c: color-mix(in srgb, var(--neon) 55%, transparent);
    box-shadow: none;
  }
  @keyframes breathe {
    50% {
      opacity: 0.45;
      box-shadow: 0 0 2px var(--c);
    }
  }

  /* A notification, for a moment, under the notch. */
  .notice {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 50px;
    padding: 0 18px 4px;
    color: #f4f4f6;
    font: 13px/1.3 var(--sans);
    animation: rise 0.36s var(--spring) both;
  }
  .notice-title {
    flex: none;
    max-width: 60%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .notice-body {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(-8px);
      filter: blur(3px);
    }
  }

  /* The panel: laid out at its full width all along (nothing reflows as the island grows), and
     shown once there's room for it. */
  .inside {
    position: absolute;
    top: var(--notch-h);
    left: 50%;
    translate: -50% 0;
    opacity: 0;
    filter: blur(6px);
    scale: 0.97;
    transform-origin: 50% 0;
    pointer-events: none;
    transition:
      opacity 0.12s var(--ease),
      filter 0.16s var(--ease),
      scale 0.2s var(--ease);
  }
  .open .inside {
    opacity: 1;
    filter: none;
    scale: 1;
    pointer-events: auto;
    transition:
      opacity 0.24s var(--ease) 0.1s,
      filter 0.3s var(--ease) 0.08s,
      scale 0.42s var(--spring) 0.04s;
  }

  /* The panel inside has no frame of its own: the island is its frame. */
  :global(html.island body .panel.panel) {
    max-width: none;
    max-height: var(--panel-max);
    margin: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
  }
  /* The reader opens within the island. */
  :global(html.island .reader-overlay) {
    left: calc(50% - var(--island-w) / 2);
    right: auto;
    width: var(--island-w);
    height: var(--island-h);
    border-radius: 0 0 var(--island-r) var(--island-r);
  }
  :global(html.island .reader) {
    top: calc(var(--notch-h) + 10px);
    transform: translateX(-50%);
    width: min(600px, calc(var(--island-w) - 24px));
    max-height: calc(var(--island-h) - var(--notch-h) - 20px);
  }

  @media (prefers-reduced-motion: reduce) {
    .shape,
    .inside,
    .open .inside,
    .label {
      transition: none;
    }
    .notice,
    .point {
      animation: none;
    }
  }
</style>
