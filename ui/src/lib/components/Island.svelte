<script lang="ts">
  import { closeMenus } from '../menus'
  import { onMount } from 'svelte'
  import type { Notification } from '../api/types/Notification'
  import type { IslandHost, Notch, Rect } from '../host'
  import { type Mode, OPEN_WIDTH, earWidth, ears, hotArea, shape } from '../island'
  import type { Pico } from '../pico.svelte'
  import Footer from './Footer.svelte'
  import Panel from './Panel.svelte'
  import PicoSprite from './ui/PicoSprite.svelte'

  // Pico in the notch. Closed, it's the notch itself, with points of light beside it: work
  // running on the left, what needs you on the right. With Pico, the mascot, on (Settings), Pico
  // sits on the left in its pose (working, needs you, blocked, just done), as in the iPhone's
  // Dynamic Island. A notification peeks out for a moment.
  // The pointer over it (or the hotkey) opens the whole panel, grown out of the notch; it closes
  // when the pointer leaves, unless you're typing or reading in it.
  let {
    pico,
    island,
    openUrl,
    onShown,
    onSettings,
  }: {
    pico: Pico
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
  const CLOSE_MS = 90
  /** Shown this long after it's laid out, if no frame has been drawn by then. */
  const READY_MS = 150
  const HINTED = 'pico.island.hinted'

  let notch = $state<Notch>({ width: 190, height: 32, real: false })
  let mode = $state<Mode>('closed')
  let peeked = $state<Notification | null>(null)
  /** The open panel's natural height. */
  let content = $state(0)
  let width = $state(window.innerWidth)
  let room = $state(window.innerHeight)
  /** The pointer is over the island. */
  let over = false
  /** macOS is showing the desktops (Mission Control): nothing of the island answers. */
  let desktops = false
  let timers: { open?: number; close?: number; peek?: number } = {}
  /** Open for a moment (done growing): it follows its contents quickly. */
  let settled = $state(false)
  $effect(() => {
    if (mode !== 'open') {
      settled = false
      return
    }
    const t = setTimeout(() => (settled = true), 280)
    return () => clearTimeout(t)
  })

  /** The black frame around the panel: thick in the light theme (a white panel in a black
   * island), none in the dark one. Set in app.css (`--frame`); read again when the theme changes. */
  let frame = $state(0)
  $effect(() => {
    void pico.theme
    const read = () => (frame = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--frame')) || 0)
    read()
    // "system" follows macOS, light or dark, as it changes.
    const light = window.matchMedia?.('(prefers-color-scheme: light)')
    light?.addEventListener('change', read)
    return () => light?.removeEventListener('change', read)
  })

  // The same count as the inbox's tab: new, of what the inbox's filters show.
  const lights = $derived(ears(pico.brief, pico.tally.total))
  /** Pico, the mascot, beside the notch: on, and with something to show (idle, the notch alone). */
  const mascot = $derived(pico.trayPico && pico.pose !== 'idle')
  /** How wide what each ear shows is (closed: Pico and the count; the point and the count). */
  // Measured to the fraction (`offsetWidth` rounds: 31.4 wide was 31, and the count reached 0.4px
  // toward the notch; `earWidth` rounds up).
  let leftBox = $state<DOMRectReadOnly>()
  let rightBox = $state<DOMRectReadOnly>()
  const leftWidth = $derived(leftBox?.width ?? 0)
  const rightWidth = $derived(rightBox?.width ?? 0)
  const s = $derived(shape(mode, notch, lights, content + frame, room, mascot, earWidth(leftWidth, rightWidth)))

  function stop(which: keyof typeof timers) {
    clearTimeout(timers[which])
    timers[which] = undefined
  }

  function open(via: string) {
    if (desktops) return
    stop('open')
    stop('close')
    stop('peek')
    peeked = null
    if (mode !== 'open') pico.track('island_opened', { via })
    // Opened by the pointer or a click: Pico in front, the prompt ready to type (the hotkey's
    // own way in already does this).
    if (mode !== 'open' && via !== 'key') island.take?.()
    mode = 'open'
  }

  /** Back into the notch; `release` gives the keyboard back to the app you were in. */
  function close(release: boolean) {
    stop('open')
    stop('close')
    stop('peek')
    peeked = null
    mode = 'closed'
    // What opened out of it (a menu, a popover) goes back with it.
    closeMenus()
    if (release && document.hasFocus()) island.release()
  }

  /** A menu that opened out of it (the prompt's +, the shield, a card's): on the page, so the
   * pointer on it is outside the island. */
  const MENUS = '.card-menu, .menu, [data-bits-floating-content]'
  const menuOpen = () => document.querySelector(MENUS) !== null

  /** Typing, reading or choosing in it: it stays open when the pointer wanders off. */
  function busy(): boolean {
    if (!document.hasFocus()) return false
    return pico.draft.trim() !== '' || pico.reading !== null || pico.confirmingStop || menuOpen()
  }

  /** A menu was open last time it looked. */
  let hadMenu = false
  /** A menu closed with the pointer outside: it goes, as it would have when the pointer left. */
  function afterMenu() {
    const now = menuOpen()
    if (hadMenu && !now && mode === 'open' && !over && !busy() && timers.close === undefined) {
      timers.close = window.setTimeout(() => close(true), CLOSE_MS)
    }
    hadMenu = now
  }

  function hover(inside: boolean) {
    over = inside && !desktops
    stop('open')
    stop('close')
    if (desktops) return
    if (inside) {
      if (mode !== 'open' && pico.islandOpens === 'hover') timers.open = window.setTimeout(() => open('hover'), OPEN_MS)
    } else if (mode === 'open' && !busy()) {
      timers.close = window.setTimeout(() => close(true), CLOSE_MS)
    }
  }

  function peek(n: Notification) {
    if (mode === 'open' || desktops) return
    peeked = n
    mode = 'peek'
    stop('peek')
    timers.peek = window.setTimeout(() => {
      if (mode === 'peek' && !over) close(false)
    }, PEEK_MS)
  }

  onMount(() => {
    // Laid out: now it can be shown (never a half-loaded frame). A window that's never been on
    // screen may draw no frames at all, so a timer stands in for the first one: else the island
    // waits for a frame that never comes, and Pico is nowhere to be seen.
    let shown = false
    const ready = () => {
      if (shown) return
      shown = true
      island.ready?.()
    }
    requestAnimationFrame(ready)
    const readyLate = window.setTimeout(ready, READY_MS)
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
      island.onDesktops?.((up) => {
        desktops = up
        // Out of the way of the desktops (what's typed stays in it).
        if (up) close(mode === 'open')
      }) ?? (() => {}),
    ]
    // The first time: show where Pico went.
    try {
      if (!localStorage.getItem(HINTED)) {
        localStorage.setItem(HINTED, '1')
        peek({ priority: 'P3', title: 'Pico lives here now', body: 'Move the pointer up here to open it' })
      }
    } catch {
      // No storage (a private window): no hint, nothing else lost.
    }
    return () => {
      window.clearTimeout(readyLate)
      window.removeEventListener('resize', resize)
      for (const f of stops) f()
      for (const k of ['open', 'close', 'peek'] as const) stop(k)
    }
  })

  // Closed, it keeps what was open in it (a file in the reader): hidden with it, back as you left
  // it when it opens again. (The reader is drawn over the island, not in it.)
  $effect(() => {
    document.documentElement.classList.toggle('island-shut', mode !== 'open')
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
    island.hot(rects, mode === 'open')
  }

  $effect(() => {
    void [s.w, s.h, width, mode]
    report()
    if (mode !== 'open') return
    const t = setInterval(() => {
      report()
      afterMenu()
    }, 300)
    return () => clearInterval(t)
  })

  const ahead = $derived(lights.urgent ? 'urgent' : lights.decisions > 0 ? 'decision' : 'card')

  /** The gear: Settings, or back to the cards when it's showing. */
  function settings() {
    pico.showView(pico.view === 'settings' ? 'cards' : 'settings', 'mouse')
  }
</script>

<!-- Its keyboard way in is ⌥Space; the pointer opens it by resting on it, or a click. -->
<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div
  class="shape {mode}"
  data-testid="island"
  class:real={notch.real}
  class:settled
  class:framed={frame > 0}
  style:--w="{s.w}px"
  style:--h="{s.h}px"
  style:--r="{s.r}px"
  style:--notch-w="{notch.width}px"
  onpointerenter={() => hover(true)}
  onpointerleave={() => hover(false)}
  onclick={() => {
    // Set to open on click (Settings), or clicked before the pointer's rest opened it.
    if (mode !== 'open') open('click')
  }}
  data-mode={mode}
>
  <div class="clip">
    <!-- Open, the top bar beside the notch also has the views (left) and Settings (right): what
         the panel has along its bottom. -->
    <header class="strip on-black" style:height="{notch.height}px" aria-label="pico">
      <span class="ear left" data-testid="island-ear">
        <span class="shows" bind:contentRect={leftBox}>
          {#if mascot}
            <span class="mascot" data-testid="island-pico" data-pose={pico.pose}
              ><PicoSprite pose={pico.pose} accent={pico.accent} size={20} /></span
            >
          {/if}
          {#if lights.running > 0}
            {#if !mascot}<span class="point running" aria-hidden="true"></span>{/if}
            <span class="count" aria-label="{lights.running} running" title="{lights.running} running"
              >{lights.running}<span class="label" aria-hidden="true">running</span></span
            >
          {:else}
            <span class="label">Pico</span>
          {/if}
        </span>
        {#if mode === 'open'}
          <span class="bar"><Footer {pico} part="views" onsettings={settings} /></span>
        {/if}
      </span>
      <span class="ear right" data-testid="island-ear">
        {#if mode === 'open'}
          <span class="bar"><Footer {pico} part="controls" theme={false} onsettings={settings} /></span>
        {/if}
        <span class="shows" bind:contentRect={rightBox}>
          {#if lights.waiting > 0}
            <span
              class="count"
              aria-label={pico.tally.fresh > 0 ? `${pico.tally.fresh} new of ${lights.waiting} in the inbox` : `${lights.waiting} in the inbox`}
              >{#if pico.tally.fresh > 0}<span class="fresh">{pico.tally.fresh}</span><span class="of">/{lights.waiting}</span>{:else}{lights.waiting}{/if}<span
                class="label"
                aria-hidden="true">in inbox</span
              ></span
            >
            <span class="point {pico.unseen > 0 ? ahead : 'quiet'}" aria-hidden="true"></span>
          {:else}
            <span class="point quiet" aria-hidden="true"></span>
          {/if}
        </span>
      </span>
    </header>

    {#if peeked}
      <div class="notice on-black" role="status">
        <span class="point {peeked.priority === 'P0' ? 'urgent' : 'decision'}" aria-hidden="true"></span>
        <span class="notice-title">{peeked.title}</span>
        {#if peeked.body}<span class="notice-body">{peeked.body}</span>{/if}
      </div>
    {/if}

    <div class="inside" style:width="{OPEN_WIDTH}px" inert={mode !== 'open'} aria-hidden={mode !== 'open'}>
      <Panel {pico} desktop footer={false} {openUrl} {onShown} {onSettings} fit={(h) => (content = h)} />
    </div>
  </div>
</div>

<style>
  .count .fresh {
    color: var(--accent);
    font-weight: 600;
  }
  .count .of {
    opacity: 0.6;
  }
  /* Grows out of the notch: centred at the top, flush with the screen's edge, round below. */
  .shape {
    /* Out of the notch quickly, settling without going past where it ends up. */
    --glide: cubic-bezier(0.32, 0.72, 0, 1);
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
    /* No shadow: black on the screen, like the notch it grows out of. */
    transition:
      width 0.2s var(--glide),
      height 0.2s var(--glide),
      border-radius 0.2s var(--glide);
  }
  /* Open a moment, its height follows what's inside (a card opening) in the same frame: easing
     after it showed the card cut off for a few frames, then the rest. */
  .shape.open.settled {
    transition-duration: 0.2s, 0s, 0.2s;
  }
  .shape.open,
  .shape.peek {
    transition-duration: 0.26s;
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
  /* Clipped, never scrolled: with overflow hidden it could still be scrolled from code (a card
     brought into view, a focused reply), which slid the panel's top out of the island and left it
     there, over the menu bar. */
  .clip {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: clip;
    border-radius: inherit;
  }

  /* The top line: the ears beside the notch, closed; pico and its counts, open. Three columns,
     the notch in the middle, so nothing in the ears is ever under it (the island is centred on
     it); the gap keeps them clear of its curved corners (CLEAR in island.ts, the padding EDGE). */
  .strip {
    display: grid;
    grid-template-columns: minmax(0, 1fr) var(--notch-w) minmax(0, 1fr);
    column-gap: 6px;
    align-items: center;
    padding: 0 12px;
    color: #f4f4f6;
    font: 600 12px/1 var(--sans);
    font-variant-numeric: tabular-nums;
  }
  .ear,
  .shows {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    white-space: nowrap;
  }
  .ear.left {
    grid-column: 1;
  }
  .ear.right {
    grid-column: 3;
    justify-content: flex-end;
  }
  /* What the ear shows closed, as wide as it is: the island's ears are made that wide. */
  .shows {
    display: inline-flex;
    flex: none;
  }
  .mascot {
    display: inline-flex;
    margin-left: -2px;
  }
  .label {
    color: var(--muted);
    font-weight: 500;
    letter-spacing: 0.02em;
  }
  /* The top bar's views and Settings, open. */
  .bar {
    display: inline-flex;
    margin: 0 4px;
  }
  /* What only shows open fades in with the panel, as the island finishes growing. */
  .bar,
  .open .label {
    animation: show 0.18s linear 0.04s both;
  }
  .bar :global(footer) {
    color: var(--muted);
  }
  .ear.right .bar {
    margin-right: 10px;
  }
  @keyframes show {
    from {
      opacity: 0;
    }
  }
  .count .label {
    margin-left: 0.35em;
  }
  .closed .label,
  .peek .label,
  /* Open, the views follow Pico and the count: "running" too and the last of them was under the
     notch (the views say how many tasks there are). */
  .open .ear.left .count .label,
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
    animation: rise 0.26s var(--glide) both;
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
      transform: translateY(-6px);
    }
  }

  /* The panel: laid out at its full width all along (nothing reflows as the island grows), and
     shown once there's room for it. In the light theme it's white, framed in the island's black. */
  .inside {
    position: absolute;
    top: var(--notch-h);
    left: 50%;
    translate: -50% 0;
    padding: 0 var(--frame) var(--frame);
    opacity: 0;
    pointer-events: none;
    /* Its own layer: growing the island around it doesn't repaint it. */
    will-change: opacity;
    transition: opacity 0.1s linear;
  }
  .open .inside {
    opacity: 1;
    pointer-events: auto;
    transition: opacity 0.18s linear 0.04s;
  }

  /* The panel inside has no frame of its own: the island is its frame. */
  :global(html.island body .panel.panel) {
    max-width: none;
    max-height: calc(var(--panel-max) - var(--frame));
    margin: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
  }
  /* In the light theme, what's in it is on white, set in the island's black: the prompt (with
     what you asked under it), then the cards, black between them. */
  .framed .inside :global(.panel > .prompt) {
    margin: 0 0 var(--frame);
    border-color: transparent;
    border-radius: 14px;
    background: var(--panel);
  }
  .framed .inside :global(.panel > .prompt:has(+ .requests)) {
    margin-bottom: 0;
    border-radius: 14px 14px 0 0;
  }
  .framed .inside :global(.panel > .requests) {
    margin-bottom: var(--frame);
    border-top: 1px solid var(--border);
    border-bottom: 0;
    border-radius: 0 0 14px 14px;
    background: var(--panel);
  }
  .framed .inside :global(.panel > .banner) {
    margin: 0 0 var(--frame);
    border-color: transparent;
    background: var(--panel);
  }
  /* Its lower corners follow the island's (24px, less the frame). */
  .framed .inside :global(.panel > .view) {
    border-radius: 14px 14px 16px 16px;
    background: var(--panel);
  }
  /* Nothing in it (only what you asked, above): no empty white strip. */
  .framed .inside :global(.panel > .view:not(:has(*))) {
    display: none;
  }
  /* Offline, what's in it fades, not the white it's on. */
  .framed .inside :global(.panel.stale > .view) {
    opacity: 1;
  }
  .framed .inside :global(.panel.stale > .view > *) {
    opacity: 0.55;
  }
  /* Closed, what's open in it stays, out of sight. */
  :global(html.island-shut .reader-overlay),
  :global(html.island-shut .reader) {
    visibility: hidden;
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
    .open .inside {
      transition: none;
    }
    .notice,
    .bar,
    .open .label,
    .point {
      animation: none;
    }
  }
</style>
