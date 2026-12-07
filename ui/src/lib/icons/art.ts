// Pico's app icons, drawn as SVG: every style Settings → Appearance → App icon offers, in any of
// its colours (the design and every option tried are in `design/icon-explorations/` on the
// `design/icon-explorations` branch; the numbers below are its C1–C50). The Mac draws the Dock's
// icon from here while it runs (`desktop.ts`); `ui/scripts/app-icons.ts` draws the Mac's own icon,
// the iPhone's icon sets and their previews from here too. Plain TypeScript, no Svelte, so the
// script can import it.

/** The accents' bright shades (the dark theme's, `ACCENTS` in `pico.svelte.ts`), which the icons use. */
export const ICON_ACCENTS = {
  teal: '#00f0c8',
  blue: '#4db8ff',
  violet: '#a78bfa',
  pink: '#ff5cc8',
  orange: '#ffa84d',
  lime: '#b8f548',
} as const
export type IconAccent = keyof typeof ICON_ACCENTS
/** Their deeper shades (the light theme's): the tiles a white ring sits on, which white reads on. */
export const ICON_ACCENTS_DEEP = {
  teal: '#0e9682',
  blue: '#2563d6',
  violet: '#6d4fd8',
  pink: '#c4258f',
  orange: '#c26a00',
  lime: '#4d7c0f',
} as const satisfies Record<IconAccent, string>
const ACCENT_NAMES = Object.keys(ICON_ACCENTS) as IconAccent[]

/** The gradients a ring or a tile can take, each with its deepest colour (its shade and shadow). */
export const ICON_GRADIENTS = {
  sunset: { stops: ['#9b7bff', '#f06fc0', '#ff9a5c'], patches: ['#8a8cff', '#ffb36b'], deep: '#7a2f6e', ringDeep: '#5c1f5a', tint: '#f3dcea' },
  aurora: { stops: ['#2ff0cf', '#3fa9e8', '#7b5cf0'], patches: ['#6ff7dc', '#8f63ff'], deep: '#2a2f7a', ringDeep: '#241f6a', tint: '#dde3f5' },
  ocean: { stops: ['#7cf2d6', '#27b8c9', '#2d63e0'], patches: ['#a6ffe8', '#3456e8'], deep: '#123a77', ringDeep: '#0e2f66', tint: '#d8e8f1' },
} as const
type Gradient = keyof typeof ICON_GRADIENTS
const GRADIENT_NAMES = Object.keys(ICON_GRADIENTS) as Gradient[]

/** A colour an icon can take: an accent, white, or a gradient. */
export type IconColour = IconAccent | 'white' | Gradient

/** How each colour shows in a picker: one colour, or a gradient's colours. */
export function swatch(colour: IconColour): string {
  if (colour === 'white') return '#ffffff'
  if (colour in ICON_GRADIENTS) {
    const [a, b, c] = ICON_GRADIENTS[colour as Gradient].stops
    return `linear-gradient(135deg, ${a}, ${b}, ${c})`
  }
  return ICON_ACCENTS[colour as IconAccent]
}

/**
 * The styles, in the order Settings shows them. `colours` is what each can take: none for the ones
 * that have their own (the blueprints, the metal). `design` names the option it ships from.
 */
export const ICON_STYLES = {
  'soft-3d': { label: 'Soft 3D', title: 'The ring in soft 3D on black: Pico’s own icon', design: 'C31–C34', colours: [...ACCENT_NAMES, 'white', 'aurora', 'sunset', 'ocean'] },
  ring: { label: 'Classic', title: 'The flat neon ring and its glow, as Pico first shipped', design: 'C1', colours: ACCENT_NAMES },
  'ring-3d': { label: '3D', title: 'A lit, solid ring, as macOS icons are', design: 'C2', colours: ACCENT_NAMES },
  bevel: { label: 'Bevel', title: 'The ring with a soft bevel', design: 'C3', colours: ACCENT_NAMES },
  pixel: { label: 'Pixel', title: 'The ring in pixels, raised', design: 'C11', colours: ACCENT_NAMES },
  'white-3d': { label: 'White 3D', title: 'A white ring in soft 3D on a tile of colour', design: 'C17–C23', colours: [...ACCENT_NAMES, ...GRADIENT_NAMES] },
  neon: { label: 'Neon tube', title: 'A neon tube on a brick wall', design: 'C40', colours: ACCENT_NAMES },
  metal: { label: 'Metal', title: 'A machined aluminium ring', design: 'C41', colours: [] },
  halftone: { label: 'Halftone', title: 'The ring and its glow in dots', design: 'C46', colours: ACCENT_NAMES },
  crt: { label: 'CRT', title: 'The ring glowing on a CRT screen', design: 'C49', colours: ACCENT_NAMES },
  eclipse: { label: 'Eclipse', title: 'The ring as an eclipse’s corona', design: 'C50', colours: ACCENT_NAMES },
  blueprint: { label: 'Blueprint', title: 'The ring drawn on a blueprint', design: 'C35', colours: [] },
  'blueprint-3d': { label: 'Blueprint 3D', title: 'A white ring on a blueprint: developer builds’ own', design: 'C36', colours: [] },
  pico: { label: 'Pico', title: 'Pico, the mascot, in pixels', design: 'mascot', colours: ACCENT_NAMES },
  'pico-3d': { label: 'Pico 3D', title: 'Pico in soft 3D on black', design: 'mascot', colours: [...ACCENT_NAMES, 'white'] },
  'pico-tile': { label: 'Pico tile', title: 'Pico in white on a tile of colour', design: 'mascot', colours: ACCENT_NAMES },
} as const satisfies Record<string, { label: string; title: string; design: string; colours: readonly IconColour[] }>
export type IconStyle = keyof typeof ICON_STYLES
export const ICON_STYLE_IDS = Object.keys(ICON_STYLES) as IconStyle[]

/** What's chosen: a style, and its colour (`accent` follows the app's accent). */
export interface IconChoice {
  style: IconStyle
  colour: IconColour | 'accent'
}
/** Pico's icon: the ring in soft 3D on black, in the accent (teal: C31). */
export const DEFAULT_ICON: IconChoice = { style: 'soft-3d', colour: 'accent' }
/** A developer build's (not released through GitHub): the white ring on a blueprint (C36). */
export const DEVELOPER_ICON: IconChoice = { style: 'blueprint-3d', colour: 'accent' }

/** The colours `style` can take. */
export function coloursOf(style: IconStyle): readonly IconColour[] {
  return ICON_STYLES[style].colours
}

/**
 * The colour `style` is drawn in: the one chosen, or the accent for `accent`. A colour the style
 * can't take falls back to the accent, then to its first. Null for a style with its own colours.
 */
export function iconColour(style: IconStyle, colour: IconColour | 'accent', accent: IconAccent): IconColour | null {
  const list = coloursOf(style)
  if (!list.length) return null
  const want = colour === 'accent' ? accent : colour
  return list.includes(want) ? want : list.includes(accent) ? accent : list[0]!
}

/** The icon's name, as the iPhone's icon sets are named: `soft-3d-teal`, `metal`. */
export function iconName(style: IconStyle, colour: IconColour | null): string {
  return colour ? `${style}-${colour}` : style
}

// ── Drawing ───────────────────────────────────────────────────────────────────────────────────────
// Everything is drawn on a 1024 square, full bleed (the iPhone masks it; the Mac frames it).

const S = 1024
const C = 512
const K = S / 824 // the shipped icon is drawn on macOS's 824 grid
const RING = { r: 210 * K, w: 92 * K }
const RO = RING.r + RING.w / 2 // the shipped ring's edges: 318 and 204
const RI = RING.r - RING.w / 2
const TW = RING.w * 1.08 // a 3D ring's tube is a little wider
const T_RO = RING.r + TW / 2
const T_RI = RING.r - TW / 2

interface Art {
  defs: string
  body: string
}

const f1 = (v: number) => v.toFixed(1)
/** `a` mixed `t` of the way to `b`, both `#rrggbb`. */
export function mix(a: string, b: string, t: number): string {
  const ch = (s: string, i: number) => parseInt(s.slice(i, i + 2), 16)
  return `#${[1, 3, 5].map((i) => Math.round(ch(a, i) * (1 - t) + ch(b, i) * t).toString(16).padStart(2, '0')).join('')}`
}
const lighter = (c: string, t: number) => mix(c, '#ffffff', t)
const darker = (c: string, t: number) => mix(c, '#000000', t)
const stops = (list: readonly (readonly [number, string, number?])[]) =>
  list.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a === undefined ? '' : ` stop-opacity="${a}"`}/>`).join('')
const bg = (fill: string) => `<rect width="${S}" height="${S}" fill="${fill}"/>`
/** The face: a gradient top to bottom (or towards `x2`, `y2`), as `#face`. */
const face = (list: readonly (readonly [number, string])[], x2 = 0, y2 = 1) =>
  `<linearGradient id="face" x1="0" y1="0" x2="${x2}" y2="${y2}">${stops(list)}</linearGradient>`
/** A faint light from the top, as `#sheen`. */
const sheen = (opacity: number) =>
  `<radialGradient id="sheen" cx="0.5" cy="0" r="0.8"><stop offset="0" stop-color="#ffffff" stop-opacity="${opacity}"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>`
const blur = (id: string, sd: number, pad = 50) =>
  `<filter id="${id}" x="-${pad}%" y="-${pad}%" width="${100 + 2 * pad}%" height="${100 + 2 * pad}%"><feGaussianBlur stdDeviation="${sd}"/></filter>`
const ring = (r: number, w: number, attrs: string) =>
  `<circle cx="${C}" cy="${C}" r="${f1(r)}" fill="none" stroke-width="${f1(w)}" ${attrs}/>`
const annulus = (ro: number, ri: number) => {
  const c = (rad: number, sweep: number) =>
    `M${f1(C - rad)} ${C}a${f1(rad)} ${f1(rad)} 0 1 ${sweep} ${f1(2 * rad)} 0a${f1(rad)} ${f1(rad)} 0 1 ${sweep} ${f1(-2 * rad)} 0z`
  return c(ro, 1) + c(ri, 0)
}
/** A point round the centre, by angle in degrees clockwise from 12 o'clock. */
const polar = (r: number, a: number): [number, number] => [C + r * Math.sin((a * Math.PI) / 180), C - r * Math.cos((a * Math.PI) / 180)]
const pt = ([x, y]: [number, number]) => `${f1(x)} ${f1(y)}`
const sector = (ro: number, ri: number, a0: number, a1: number) => {
  const large = a1 - a0 > 180 ? 1 : 0
  return `M${pt(polar(ro, a0))}A${f1(ro)} ${f1(ro)} 0 ${large} 1 ${pt(polar(ro, a1))}L${pt(polar(ri, a1))}A${f1(ri)} ${f1(ri)} 0 ${large} 0 ${pt(polar(ri, a0))}Z`
}
const BLACK_FACE = [[0, '#15161b'], [0.5, '#060607'], [1, '#000000']] as const
const LIFTED_BLACK = [[0, '#1c2120'], [0.55, '#0a0c0c'], [1, '#000000']] as const

// ── The 3D ring ──────────────────────────────────────────────────────────────────────────────────

interface Torus {
  faceDefs: string
  over?: string
  w?: number
  body: readonly (readonly [number, string])[]
  diagonal?: boolean
  tube: { dark: string; inner: number; crest: number; outer: number }
  streak?: number
  rim: { color: string; opacity: number }
  cast?: { color: string; opacity: number }
  shadow: { color: string; opacity: number; dy: number }
  contact: { color: string; opacity: number; dy: number }
  extra?: string
}
/**
 * The ring as a solid, lit torus: `body` runs light to dark from the top (or the top left),
 * `tube` shades across it (dark at its edges, light along its crest), an optional highlight on the
 * upper left, a rim of light along the lower right, and its shadows on the face. The tube's dark
 * and light each fade in their own colour: dark straight into white passes through grey.
 */
function torus(t: Torus): Art {
  const r = RING.r, w = t.w ?? TW, rin = r - w / 2, rout = r + w / 2
  const f = (x: number) => (x / rout).toFixed(3)
  const arc = (rad: number, a0: number, a1: number) => {
    const p = (a: number) => [C + rad * Math.cos((a * Math.PI) / 180), C + rad * Math.sin((a * Math.PI) / 180)].map(f1)
    const [x0, y0] = p(a0), [x1, y1] = p(a1)
    return `M${x0} ${y0} A${f1(rad)} ${f1(rad)} 0 0 1 ${x1} ${y1}`
  }
  const streak = t.streak ?? 0
  const defs = `${t.faceDefs}
    <linearGradient id="body" gradientUnits="userSpaceOnUse" x1="${t.diagonal ? f1(C - rout) : 0}" y1="${f1(C - rout)}" x2="${t.diagonal ? f1(C + rout) : 0}" y2="${f1(C + rout)}">${stops(t.body)}</linearGradient>
    <radialGradient id="tube" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${f1(rout)}">
      <stop offset="${f(rin)}" stop-color="${t.tube.dark}" stop-opacity="${t.tube.inner}"/>
      <stop offset="${f(rin + w * 0.22)}" stop-color="${t.tube.dark}" stop-opacity="0"/>
      <stop offset="${f(rin + w * 0.22)}" stop-color="#ffffff" stop-opacity="0"/>
      <stop offset="${f(r + w * 0.05)}" stop-color="#ffffff" stop-opacity="${t.tube.crest}"/>
      <stop offset="${f(rout - w * 0.22)}" stop-color="#ffffff" stop-opacity="0"/>
      <stop offset="${f(rout - w * 0.22)}" stop-color="${t.tube.dark}" stop-opacity="0"/>
      <stop offset="1" stop-color="${t.tube.dark}" stop-opacity="${t.tube.outer}"/>
    </radialGradient>
    <linearGradient id="streak" gradientUnits="userSpaceOnUse" x1="${f1(C - r)}" y1="${C}" x2="${C}" y2="${f1(C - r)}">${stops([[0, '#ffffff', 0], [0.5, '#ffffff', streak], [1, '#ffffff', 0]])}</linearGradient>
    ${blur('shadow', 26)}${blur('contact', 8)}${blur('cast', 48)}${blur('soft', 7)}`
  const body = `${bg('url(#face)')}${t.over ?? ''}
  ${t.cast ? ring(r, w, `stroke="${t.cast.color}" opacity="${t.cast.opacity}" filter="url(#cast)"`) : ''}
  <g transform="translate(0 ${t.shadow.dy})">${ring(r, w, `stroke="${t.shadow.color}" opacity="${t.shadow.opacity}" filter="url(#shadow)"`)}</g>
  <g transform="translate(0 ${t.contact.dy})">${ring(r, w * 0.96, `stroke="${t.contact.color}" opacity="${t.contact.opacity}" filter="url(#contact)"`)}</g>
  ${ring(r, w, 'stroke="url(#body)"')}
  ${ring(r, w, 'stroke="url(#tube)"')}
  ${streak ? `<path d="${arc(r - w * 0.12, 192, 262)}" fill="none" stroke="url(#streak)" stroke-width="${f1(w * 0.2)}" stroke-linecap="round" filter="url(#soft)"/>` : ''}
  <path d="${arc(rout - 3, 20, 110)}" fill="none" stroke="${t.rim.color}" stroke-opacity="${t.rim.opacity}" stroke-width="4" filter="url(#contact)"/>${t.extra ?? ''}`
  return { defs, body }
}

/**
 * The soft 3D fill (C17–C34): the torus with no gloss, shaded across its tube in `deep`, a little
 * light along its crest, a rim of light, and a soft shadow in `deep`.
 */
function softTorus(o: {
  faceDefs: string
  over?: string
  body: readonly (readonly [number, string])[]
  diagonal?: boolean
  deep: string
  edge?: [number, number]
  crest?: number
  rim?: { color: string; opacity: number }
  shadow?: { color?: string; opacity?: number; dy?: number }
  contact?: { color?: string; opacity?: number; dy?: number }
  extra?: string
}): Art {
  const [inner, outer] = o.edge ?? [0.32, 0.38]
  return torus({
    faceDefs: o.faceDefs,
    over: o.over,
    body: o.body,
    diagonal: o.diagonal,
    tube: { dark: o.deep, inner, crest: o.crest ?? 0.5, outer },
    rim: o.rim ?? { color: '#ffffff', opacity: 0.5 },
    shadow: { color: o.shadow?.color ?? o.deep, opacity: o.shadow?.opacity ?? 0.5, dy: o.shadow?.dy ?? 28 },
    contact: { color: o.contact?.color ?? o.deep, opacity: o.contact?.opacity ?? 0.35, dy: o.contact?.dy ?? 9 },
    extra: o.extra,
  })
}

/** The ring's body in a colour, a gradient (top left to bottom right) or white, on black. */
function ringBody(colour: IconColour) {
  if (colour === 'white') return { body: [[0, '#ffffff'], [0.45, '#f3f5f5'], [1, '#c9cfce']] as const, deep: '#1e2423', crest: 0.5, rim: '#ffffff', edge: [0.4, 0.46] as [number, number] }
  if (colour in ICON_GRADIENTS) {
    const g = ICON_GRADIENTS[colour as Gradient]
    return { body: g.stops.map((c, i) => [i / 2, c] as const), deep: g.ringDeep, crest: 0.28, rim: '#ffffff', edge: [0.42, 0.48] as [number, number], diagonal: true }
  }
  const c = ICON_ACCENTS[colour as IconAccent]
  return { body: [[0, lighter(c, 0.55)], [0.45, c], [1, darker(c, 0.25)]] as const, deep: darker(c, 0.79), crest: 0.28, rim: lighter(c, 0.78), edge: [0.42, 0.48] as [number, number] }
}
const ON_BLACK = { faceDefs: `${face(LIFTED_BLACK, 0.35, 1)}${sheen(0.05)}`, over: bg('url(#sheen)') }

/** A tile in a colour (its deeper shade, so a white ring stands out) or a gradient. */
function tile(colour: IconColour): { faceDefs: string; over: string; deep: string; tint: string } {
  if (colour in ICON_GRADIENTS) {
    const g = ICON_GRADIENTS[colour as Gradient]
    return {
      faceDefs: `<linearGradient id="face" x1="0" y1="0" x2="1" y2="1">${stops(g.stops.map((c, i) => [i / 2, c] as const))}</linearGradient>
    <radialGradient id="patch1" cx="0.12" cy="0.2" r="0.6"><stop offset="0" stop-color="${g.patches[0]}" stop-opacity="0.85"/><stop offset="1" stop-color="${g.patches[0]}" stop-opacity="0"/></radialGradient>
    <radialGradient id="patch2" cx="0.92" cy="0.9" r="0.6"><stop offset="0" stop-color="${g.patches[1]}" stop-opacity="0.85"/><stop offset="1" stop-color="${g.patches[1]}" stop-opacity="0"/></radialGradient>
    ${sheen(0.18)}`,
      over: `${bg('url(#patch1)')}${bg('url(#patch2)')}${bg('url(#sheen)')}`,
      deep: g.deep,
      tint: g.tint,
    }
  }
  const c = ICON_ACCENTS_DEEP[colour as IconAccent]
  return {
    faceDefs: `${face([[0, lighter(c, 0.18)], [0.55, c], [1, darker(c, 0.25)]], 0.35, 1)}${sheen(0.16)}`,
    over: bg('url(#sheen)'),
    deep: darker(c, 0.7),
    tint: mix('#ffffff', c, 0.14),
  }
}
const WHITE_BODY = (tint: string) => [[0, '#ffffff'], [0.45, '#f8fbfa'], [1, tint]] as const

// ── The soft bevel (C3, C11) ─────────────────────────────────────────────────────────────────────

/** A shape raised with the soft bevel: its shadows, its body (or `paint`) and the bevel's light and shade. */
function raised(o: {
  d: string
  top: number
  bot: number
  body?: readonly (readonly [number, string])[]
  paint?: string
  shade: string
  glow?: string
  soften?: number
}): Art {
  const u = (v: number) => f1((v * 79.71) / 100) // lengths in hundredths of a petal's width (the design's unit)
  const soft = o.soften ?? 1
  const defs = `${o.body ? `<linearGradient id="body" gradientUnits="userSpaceOnUse" x1="0" y1="${f1(o.top)}" x2="0" y2="${f1(o.bot)}">${stops(o.body)}</linearGradient>` : ''}
    <filter id="drop" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${u(14)}"/></filter>
    <filter id="contact" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${u(14 * 0.3)}"/></filter>
    <filter id="bevel" x="-10%" y="-10%" width="120%" height="120%">
      <feOffset in="SourceAlpha" dy="-${u(8)}" result="up"/><feComposite in="SourceAlpha" in2="up" operator="out" result="low"/>
      <feGaussianBlur in="low" stdDeviation="${u(8 * 0.7 * soft)}" result="lowB"/><feFlood flood-color="${o.shade}" flood-opacity="0.45"/><feComposite in2="lowB" operator="in" result="shade"/>
      <feOffset in="SourceAlpha" dy="${u(8)}" result="down"/><feComposite in="SourceAlpha" in2="down" operator="out" result="high"/>
      <feGaussianBlur in="high" stdDeviation="${u(8 * 0.5 * soft)}" result="highB"/><feFlood flood-color="#ffffff" flood-opacity="0.5"/><feComposite in2="highB" operator="in" result="light"/>
      <feMerge><feMergeNode in="shade"/><feMergeNode in="light"/></feMerge><feComposite in2="SourceAlpha" operator="in"/>
    </filter>
    ${o.glow ? `<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${u(40)}"/></filter>` : ''}`
  const body = `${o.glow ? `<path d="${o.d}" fill="${o.glow}" opacity="0.14" filter="url(#glow)"/>` : ''}
  <path d="${o.d}" fill="#000" opacity="0.6" filter="url(#drop)" transform="translate(0 ${u(12)})"/>
  <path d="${o.d}" fill="#000" opacity="0.36" filter="url(#contact)" transform="translate(0 ${u(3)})"/>
  ${o.paint ?? '<path d="' + o.d + '" fill="url(#body)"/>'}
  <path d="${o.d}" fill="#000" filter="url(#bevel)"/>`
  return { defs, body }
}
const DARK_FACE = `${face([[0, '#0b1210'], [0.6, '#050c0a'], [1, '#020605']])}${sheen(0.035)}`
const ON_DARK = (art: Art, under = ''): Art => ({ defs: `${DARK_FACE}${art.defs}`, body: `${bg('url(#face)')}${bg('url(#sheen)')}${under}${art.body}` })

// ── Pixel rings (C11) ────────────────────────────────────────────────────────────────────────────

/** The ring on a grid of `cell` px cells (offset half a cell so it comes out symmetric), with a dim glow of cells round it. */
function pixelRing(cell: number, rin: number, rout: number, colourTop: string, colourBot: string) {
  const X0 = S / 2 - cell / 2 - Math.ceil((S / 2 - cell / 2) / cell) * cell
  const n = Math.ceil((S - X0) / cell)
  const solid = new Set<string>()
  const rows: { r: number; cells: number[] }[] = []
  for (let r = 0; r < n; r++) {
    const cells: number[] = []
    for (let c = 0; c < n; c++) {
      let cov = 0
      for (let i = 0; i < 4; i++)
        for (let j = 0; j < 4; j++) {
          const d = Math.hypot(X0 + c * cell + ((i + 0.5) * cell) / 4 - C, X0 + r * cell + ((j + 0.5) * cell) / 4 - C)
          if (d >= rin && d <= rout) cov++
        }
      if (cov >= 8) {
        cells.push(c)
        solid.add(`${r},${c}`)
      }
    }
    if (cells.length) rows.push({ r, cells })
  }
  const halo: { r: number; cells: number[] }[] = []
  for (let r = 0; r < n; r++) {
    const cells: number[] = []
    for (let c = 0; c < n; c++) {
      if (solid.has(`${r},${c}`)) continue
      if (Math.hypot(X0 + (c + 0.5) * cell - C, X0 + (r + 0.5) * cell - C) < (rin + rout) / 2) continue
      let near = false
      for (let dr = -1; dr <= 1 && !near; dr++) for (let dc = -1; dc <= 1; dc++) if (solid.has(`${r + dr},${c + dc}`)) near = true
      if (near) cells.push(c)
    }
    if (cells.length) halo.push({ r, cells })
  }
  const r0 = rows[0]!.r, r1 = rows[rows.length - 1]!.r
  const colour = (r: number) => mix(colourTop, colourBot, Math.max(0, Math.min(1, (r - r0) / (r1 - r0))))
  const rects = (list: typeof rows, extra = '') =>
    list
      .flatMap(({ r, cells }) => {
        const runs: [number, number][] = []
        for (const c of cells) {
          const last = runs[runs.length - 1]
          if (last && last[1] === c - 1) last[1] = c
          else runs.push([c, c])
        }
        return runs.map(([a, b]) => `<rect x="${X0 + a * cell}" y="${X0 + r * cell}" width="${(b - a + 1) * cell}" height="${cell}" fill="${colour(r)}"${extra}/>`)
      })
      .join('')
  const path = rows.map(({ r, cells }) => cells.map((c) => `M${X0 + c * cell} ${X0 + r * cell}h${cell}v${cell}h-${cell}z`).join('')).join('')
  return { rects: rects(rows), glow: rects(halo, ' opacity="0.2"'), path }
}

// ── Blueprint (C35, C36) ─────────────────────────────────────────────────────────────────────────

const BLUEPRINT = { stops: ['#2a66b3', '#1d4f93', '#143b73'] as const, deep: '#0a2346', line: '#d4e6ff' }
function blueprintFace() {
  const { stops: [a, b, c], line } = BLUEPRINT
  const y = C + RO + 66, ext = y + 22, ah = 18
  const marks = `<g fill="none" stroke="${line}" stroke-opacity="0.6" stroke-width="4">
    <path d="M${f1(C - RO - 52)} ${C}H${f1(C + RO + 52)}M${C} ${f1(C - RO - 52)}V${f1(C + RO + 52)}" stroke-dasharray="34 10 6 10"/>
    <circle cx="${C}" cy="${C}" r="${f1(RING.r)}" stroke-dasharray="14 12"/>
    <path d="M${f1(C - RO)} ${C + 40}V${f1(ext)}M${f1(C + RO)} ${C + 40}V${f1(ext)}M${f1(C - RO)} ${f1(y)}H${f1(C + RO)}"/>
  </g>
  <path d="M${f1(C - RO)} ${f1(y)}l${ah} -${f1(ah / 2.6)}v${f1((2 * ah) / 2.6)}zM${f1(C + RO)} ${f1(y)}l-${ah} -${f1(ah / 2.6)}v${f1((2 * ah) / 2.6)}z" fill="${line}" fill-opacity="0.6"/>
  <text x="${C}" y="${f1(y - 14)}" text-anchor="middle" font-family="'JetBrains Mono', ui-monospace, Menlo, monospace" font-size="34" font-weight="500" fill="${line}" fill-opacity="0.6">Ø ${Math.round(2 * RO)}</text>`
  return {
    faceDefs: `${face([[0, a], [0.55, b], [1, c]], 0.35, 1)}${sheen(0.1)}
    <pattern id="minor" width="32" height="32" patternUnits="userSpaceOnUse"><rect width="32" height="2" fill="${line}" fill-opacity="0.13"/><rect width="2" height="32" fill="${line}" fill-opacity="0.13"/></pattern>
    <pattern id="major" width="128" height="128" patternUnits="userSpaceOnUse"><rect width="128" height="3" fill="${line}" fill-opacity="0.26"/><rect width="3" height="128" fill="${line}" fill-opacity="0.26"/></pattern>`,
    over: `${bg('url(#minor)')}${bg('url(#major)')}${bg('url(#sheen)')}${marks}`,
  }
}

// ── Pico, the mascot ─────────────────────────────────────────────────────────────────────────────

/** What Pico is doing: as the brief says. */
export type Pose = 'idle' | 'working' | 'needs' | 'blocked' | 'done' | 'asleep'
export const POSES: readonly Pose[] = ['idle', 'working', 'needs', 'blocked', 'done', 'asleep']
/** One cell of a sprite: where, its colour, how opaque. */
export type Cell = [x: number, y: number, colour: string, opacity: number]

const angleAt = (x: number, y: number, mid: number) => ((Math.atan2(y - mid, x - mid) * 180) / Math.PI + 450) % 360
/** While Pico works, a dark arc runs round its ring with a faded tail; `spin` turns it (degrees). */
const arcAt = (a: number, spin: number) => {
  const r = (a - spin + 360) % 360
  return r > 250 ? 'dark' : r > 210 ? 'tail' : null
}
const broken = (a: number) => a >= 26 && a <= 60

/**
 * Pico as a 24×24 sprite in a pose, in `colour` (its ring steps a little darker row by row; its
 * eyes are the colour's palest). `spin` turns the working arc, in degrees.
 */
export function picoSprite(pose: Pose, colour: string = ICON_ACCENTS.teal, spin = 0): Cell[] {
  const cells: Cell[] = []
  const N = 24, MID = 11.5
  const rowColour = (y: number) => mix(colour, darker(colour, 0.25), Math.min(7, Math.floor(y / 3)) / 7)
  const hole = mix('#050c0a', colour, 0.06)
  for (let y = 0; y < N; y++)
    for (let x = 0; x < N; x++) {
      const d = Math.hypot(x - MID, y - MID)
      if (d <= 8.4) cells.push([x, y, hole, 1])
      else if (d <= 10.7) {
        const a = angleAt(x, y, MID)
        let col = rowColour(y), op = 1
        if (pose === 'asleep') col = darker(colour, 0.62)
        if (pose === 'working') {
          const k = arcAt(a, spin)
          if (k === 'dark') col = darker(colour, 0.67)
          if (k === 'tail') op = 0.55
        }
        if (pose === 'blocked' && broken(a)) continue
        cells.push([x, y, col, op])
      }
    }
  const limb = pose === 'asleep' ? darker(colour, 0.62) : darker(colour, 0.22)
  for (const [x, y] of [[0, 13], [23, 13], [0, 14], [23, 14], [7, 23], [8, 23], [15, 23], [16, 23]] as const) cells.push([x, y, limb, 1])
  const eye = lighter(colour, 0.9)
  const put = (pts: readonly (readonly [number, number])[], col = eye) => pts.forEach(([x, y]) => cells.push([x, y, col, 1]))
  if (pose === 'idle') {
    put([[8, 9], [8, 10], [8, 11], [9, 9], [9, 10], [9, 11], [14, 9], [14, 10], [14, 11], [15, 9], [15, 10], [15, 11]])
    put([[10, 14], [13, 14], [11, 15], [12, 15]])
  }
  if (pose === 'working') {
    put([[9, 10], [10, 10], [9, 11], [10, 11], [15, 10], [16, 10], [15, 11], [16, 11]])
    put([[11, 15], [12, 15], [13, 15]])
  }
  if (pose === 'needs') {
    put([[7, 8], [8, 8], [9, 8], [7, 9], [8, 9], [9, 9], [7, 10], [8, 10], [9, 10], [14, 8], [15, 8], [16, 8], [14, 9], [15, 9], [16, 9], [14, 10], [15, 10], [16, 10]])
    put([[11, 14], [12, 14], [11, 15], [12, 15]])
  }
  if (pose === 'done') {
    put([[7, 11], [8, 10], [9, 10], [10, 11], [13, 11], [14, 10], [15, 10], [16, 11]])
    put([[9, 14], [14, 14], [10, 15], [11, 15], [12, 15], [13, 15]])
  }
  if (pose === 'asleep') {
    const dim = lighter(darker(colour, 0.1), 0.2)
    put([[7, 11], [8, 11], [9, 11], [14, 11], [15, 11], [16, 11]], dim)
    put([[11, 15], [12, 15]], dim)
  }
  if (pose === 'blocked') {
    put([[7, 8], [8, 9], [9, 10], [8, 11], [7, 12], [16, 8], [15, 9], [14, 10], [15, 11], [16, 12]])
    put([[9, 15], [10, 14], [11, 15], [12, 15], [13, 14], [14, 15]])
  }
  return cells
}
/** A sprite's cells as SVG rects, `s` px each, from (`ox`, `oy`). */
export const cellsSvg = (cells: readonly Cell[], ox: number, oy: number, s: number) =>
  cells.map(([x, y, col, op]) => `<rect x="${ox + x * s}" y="${oy + y * s}" width="${s}" height="${s}" fill="${col}"${op < 1 ? ` fill-opacity="${op}"` : ''}/>`).join('')

/** Pico's face, smooth, in the ring's hole: two eyes and a smile in `ink`, and feet and arms in `limb`. */
function picoFace(ink: string, limb: string) {
  const eye = (x: number) => `<rect x="${x - 30}" y="${C - 88}" width="60" height="86" rx="30" fill="${ink}"/>`
  const limbs = `<g fill="${limb}">
    <rect x="${C - 128}" y="${f1(C + T_RO - 30)}" width="84" height="56" rx="28"/><rect x="${C + 44}" y="${f1(C + T_RO - 30)}" width="84" height="56" rx="28"/>
    <rect x="${f1(C - T_RO - 58)}" y="${C - 2}" width="90" height="46" rx="23"/><rect x="${f1(C + T_RO - 32)}" y="${C - 2}" width="90" height="46" rx="23"/>
  </g>`
  const face = `${eye(C - 74)}${eye(C + 74)}
  <path d="M${C - 58} ${C + 46}Q${C} ${C + 104} ${C + 58} ${C + 46}" fill="none" stroke="${ink}" stroke-width="24" stroke-linecap="round"/>`
  return { limbs, face }
}

// ── Each style ───────────────────────────────────────────────────────────────────────────────────

function draw(style: IconStyle, colour: IconColour | null): Art {
  const c = colour && colour in ICON_ACCENTS ? ICON_ACCENTS[colour as IconAccent] : ICON_ACCENTS.teal
  switch (style) {
    case 'ring':
      return {
        defs: `${face(BLACK_FACE)}${blur('glow', 27.3)}`,
        body: `${bg('url(#face)')}${ring(RING.r, RING.w, `stroke="${c}" opacity="0.55" filter="url(#glow)"`)}${ring(RING.r, RING.w, `stroke="${c}"`)}`,
      }
    case 'ring-3d':
      return torus({
        faceDefs: `${face([[0, '#0a0d0c'], [0.55, '#030504'], [1, '#000000']])}<radialGradient id="sheen" cx="0.5" cy="0" r="0.75"><stop offset="0" stop-color="#ffffff" stop-opacity="0.04"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>`,
        over: bg('url(#sheen)'),
        body: [[0, lighter(c, 0.55)], [0.3, c], [0.7, darker(c, 0.22)], [1, darker(c, 0.53)]],
        tube: { dark: darker(c, 0.82), inner: 0.55, crest: 0.1, outer: 0.6 },
        streak: 0.85,
        cast: { color: c, opacity: 0.22 },
        shadow: { color: '#000', opacity: 0.65, dy: 34 },
        contact: { color: '#000', opacity: 0.5, dy: 12 },
        rim: { color: lighter(c, 0.7), opacity: 0.18 },
      })
    case 'bevel':
      return ON_DARK(
        raised({
          d: annulus(RO, RI),
          top: C - RO,
          bot: C + RO,
          body: [[0, lighter(c, 0.3)], [0.55, c], [1, darker(c, 0.23)]],
          shade: darker(c, 0.79),
          glow: c,
        }),
      )
    case 'pixel': {
      const p = pixelRing(48, 190, 310, c, darker(c, 0.34))
      return ON_DARK(
        raised({ d: p.path, top: 0, bot: S, paint: `<g shape-rendering="crispEdges">${p.rects}</g>`, shade: darker(c, 0.79), soften: 0.35 }),
        `<g shape-rendering="crispEdges">${p.glow}</g>`,
      )
    }
    case 'soft-3d': {
      const b = ringBody(colour ?? 'teal')
      return softTorus({
        ...ON_BLACK,
        body: b.body,
        diagonal: b.diagonal,
        deep: b.deep,
        edge: b.edge,
        crest: b.crest,
        rim: { color: b.rim, opacity: 0.45 },
        shadow: { color: '#000000', opacity: 0.75 },
        contact: { color: '#000000', opacity: 0.5 },
      })
    }
    case 'white-3d': {
      const t = tile(colour ?? 'teal')
      return softTorus({ faceDefs: t.faceDefs, over: t.over, deep: t.deep, body: WHITE_BODY(t.tint) })
    }
    case 'blueprint':
    case 'blueprint-3d': {
      const b = blueprintFace()
      if (style === 'blueprint-3d') return softTorus({ ...b, deep: BLUEPRINT.deep, body: [[0, '#ffffff'], [0.45, '#f6f9fd'], [1, '#cfdcef']] })
      return {
        defs: `${b.faceDefs}<pattern id="hatch" width="22" height="22" patternUnits="userSpaceOnUse" patternTransform="rotate(45 ${C} ${C})"><rect width="22" height="6" fill="${BLUEPRINT.line}" fill-opacity="0.55"/></pattern>`,
        body: `${bg('url(#face)')}${b.over}
  <path d="${annulus(RO, RI)}" fill="${BLUEPRINT.line}" fill-opacity="0.3"/><path d="${annulus(RO, RI)}" fill="url(#hatch)"/>
  <circle cx="${C}" cy="${C}" r="${f1(RO)}" fill="none" stroke="${BLUEPRINT.line}" stroke-width="12"/>
  <circle cx="${C}" cy="${C}" r="${f1(RI)}" fill="none" stroke="${BLUEPRINT.line}" stroke-width="12"/>`,
      }
    }
    case 'neon': {
      const r = RING.r, tw = 84, gap = [163, 197] as const
      const tube = `M${pt(polar(r, gap[1]))}A${r} ${r} 0 1 1 ${pt(polar(r, gap[0]))}`
      const out = (a0: number, a1: number) => `M${pt(polar(r, a0))}A${r} ${r} 0 0 1 ${pt(polar(r, a1))}`
      return {
        defs: `${face([[0, '#1d2122'], [0.6, '#131617'], [1, '#0b0d0d']], 0.35, 1)}
    <pattern id="bricks" width="128" height="128" patternUnits="userSpaceOnUse">
      <rect width="128" height="4" fill="#000" opacity="0.55"/><rect y="64" width="128" height="4" fill="#000" opacity="0.55"/>
      <rect width="4" height="64" fill="#000" opacity="0.55"/><rect x="64" y="64" width="4" height="64" fill="#000" opacity="0.55"/>
      <rect y="4" width="128" height="2" fill="#fff" opacity="0.04"/><rect y="68" width="128" height="2" fill="#fff" opacity="0.04"/>
    </pattern>
    <radialGradient id="spill" cx="0.5" cy="0.5" r="0.55">${stops([[0, c, 0.38], [0.6, c, 0.1], [1, c, 0]])}</radialGradient>
    ${blur('wide', 70)}${blur('near', 22)}${blur('core', 4, 20)}`,
        body: `${bg('url(#face)')}${bg('url(#bricks)')}${bg('url(#spill)')}
  <path d="${tube}" fill="none" stroke="${c}" stroke-width="${tw * 2}" opacity="0.45" filter="url(#wide)"/>
  <path d="${tube}" fill="none" stroke="${c}" stroke-width="${tw}" opacity="0.8" filter="url(#near)"/>
  <path d="${tube}" fill="none" stroke="#000" stroke-width="${tw}" opacity="0.5" filter="url(#near)" transform="translate(0 26)"/>
  <path d="${tube}" fill="none" stroke="${c}" stroke-width="${tw}"/>
  <path d="${tube}" fill="none" stroke="${lighter(c, 0.9)}" stroke-width="30" filter="url(#core)"/>
  <path d="${out(gap[1], gap[1] + 12)}" fill="none" stroke="#141717" stroke-width="${tw + 2}"/>
  <path d="${out(gap[0] - 12, gap[0])}" fill="none" stroke="#141717" stroke-width="${tw + 2}"/>
  ${gap.map((a) => { const [x, y] = polar(r, a); return `<circle cx="${f1(x)}" cy="${f1(y)}" r="${tw / 2 + 1}" fill="#141717"/><circle cx="${f1(x)}" cy="${f1(y)}" r="18" fill="#050606"/>` }).join('')}`,
      }
    }
    case 'metal': {
      const ro = T_RO, ri = T_RI
      // Light runs round turned metal: bright at the top right and bottom left. SVG has no conic
      // gradient, so it's a slice a degree, each outlined in its own colour so no seams show.
      const slices = Array.from({ length: 360 }, (_, i) => {
        const v = 0.5 + 0.5 * Math.cos(4 * Math.PI * (i / 360 - 0.125))
        const col = mix('#6b7378', '#f3f5f6', Math.pow(v, 1.4))
        return `<path d="${sector(ro + 2, ri - 2, i, i + 1.5)}" fill="${col}" stroke="${col}" stroke-width="1.5"/>`
      }).join('')
      return {
        defs: `${face([[0, '#2b3033'], [0.55, '#181b1d'], [1, '#0c0e0f']], 0.35, 1)}${sheen(0.06)}
    <clipPath id="part"><path d="${annulus(ro, ri)}" clip-rule="evenodd"/></clipPath>
    <radialGradient id="grooves" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="7" spreadMethod="repeat">${stops([[0, '#ffffff', 0], [0.5, '#ffffff', 0.12], [1, '#000000', 0.08]])}</radialGradient>
    <linearGradient id="light" x1="0" y1="0" x2="0" y2="1">${stops([[0, '#ffffff', 0.12], [0.5, '#ffffff', 0], [1, '#000000', 0.28]])}</linearGradient>
    <linearGradient id="chamfer" x1="0" y1="0" x2="1" y2="1">${stops([[0, '#ffffff', 0.95], [0.5, '#ffffff', 0.25], [1, '#ffffff', 0.6]])}</linearGradient>
    ${blur('drop', 20, 30)}`,
        body: `${bg('url(#face)')}${bg('url(#sheen)')}
  <path d="${annulus(ro, ri)}" fill="#000" fill-rule="evenodd" opacity="0.7" filter="url(#drop)" transform="translate(0 22)"/>
  <g clip-path="url(#part)">${slices}<rect width="${S}" height="${S}" fill="url(#grooves)"/><rect width="${S}" height="${S}" fill="url(#light)"/></g>
  <circle cx="${C}" cy="${C}" r="${f1(ro - 4)}" fill="none" stroke="url(#chamfer)" stroke-width="8"/>
  <circle cx="${C}" cy="${C}" r="${f1(ri + 4)}" fill="none" stroke="url(#chamfer)" stroke-width="8"/>
  <circle cx="${C}" cy="${C}" r="${f1(ro - 9)}" fill="none" stroke="#000" stroke-opacity="0.25" stroke-width="2"/>
  <circle cx="${C}" cy="${C}" r="${f1(ri + 9)}" fill="none" stroke="#000" stroke-opacity="0.25" stroke-width="2"/>`,
      }
    }
    case 'halftone': {
      const cell = 38, X0 = C - cell / 2 - Math.ceil((C - cell / 2) / cell) * cell, rmax = cell * 0.6
      const dots: string[] = []
      for (let y = X0 + cell / 2; y < S; y += cell)
        for (let x = X0 + cell / 2; x < S; x += cell) {
          const d = Math.hypot(x - C, y - C), out = Math.max(RI - d, d - RO)
          const r = out <= -cell * 0.3 ? rmax : cell * 0.5 * Math.exp(-(out + cell * 0.3) / (d < RI ? 34 : 64))
          if (r >= 1.2) dots.push(`<circle cx="${f1(x)}" cy="${f1(y)}" r="${f1(r)}"/>`)
        }
      return { defs: face([[0, '#101314'], [0.55, '#060707'], [1, '#000000']]), body: `${bg('url(#face)')}<g fill="${c}">${dots.join('')}</g>` }
    }
    case 'crt': {
      const m = 96, sw = S - 2 * m, sr = 150, k = 0.8, r = RING.r * k, w = RING.w * k
      return {
        defs: `${face([[0, '#34363a'], [0.55, '#222326'], [1, '#141517']], 0.35, 1)}${sheen(0.08)}
    <clipPath id="screen"><rect x="${m}" y="${m}" width="${sw}" height="${sw}" rx="${sr}"/></clipPath>
    <radialGradient id="tube" cx="0.5" cy="0.48" r="0.62">${stops([[0, mix('#050807', c, 0.12)], [0.7, mix('#030504', c, 0.06)], [1, '#010504']])}</radialGradient>
    <pattern id="scan" width="8" height="8" patternUnits="userSpaceOnUse"><rect y="5" width="8" height="3" fill="#000" opacity="0.42"/></pattern>
    <linearGradient id="glare" x1="0" y1="0" x2="1" y2="1">${stops([[0, '#ffffff', 0.13], [0.35, '#ffffff', 0.03], [0.36, '#ffffff', 0]])}</linearGradient>
    ${blur('bloom', 30)}${blur('near', 7)}${blur('inset', 16, 10)}`,
        body: `${bg('url(#face)')}${bg('url(#sheen)')}
  <rect x="${m - 10}" y="${m - 10}" width="${sw + 20}" height="${sw + 20}" rx="${sr + 10}" fill="#0b0c0d"/>
  <g clip-path="url(#screen)">
    <rect width="${S}" height="${S}" fill="url(#tube)"/>
    ${ring(r, w, `stroke="${c}" opacity="0.7" filter="url(#bloom)"`)}
    <g style="mix-blend-mode:screen"><g transform="translate(-5 0)">${ring(r, w, 'stroke="#ff3b6b" opacity="0.35"')}</g><g transform="translate(5 0)">${ring(r, w, 'stroke="#3b6bff" opacity="0.35"')}</g></g>
    ${ring(r, w, `stroke="${lighter(c, 0.5)}" filter="url(#near)"`)}
    ${ring(r, w * 0.92, `stroke="${c}"`)}
    ${ring(r, w * 0.3, `stroke="${lighter(c, 0.9)}" opacity="0.6" filter="url(#near)"`)}
    <rect width="${S}" height="${S}" fill="url(#scan)"/>
    <rect x="${m}" y="${m}" width="${sw}" height="${sw}" rx="${sr}" fill="none" stroke="#000" stroke-width="40" opacity="0.8" filter="url(#inset)"/>
    <rect width="${S}" height="${S}" fill="url(#glare)"/>
  </g>`,
      }
    }
    case 'eclipse': {
      // The corona: brightest in a band at the moon's edge, streaming out unevenly beyond it, as a
      // thin ray every 3 degrees as long as it reaches there, softened together.
      const moon = RI + 40, far = moon + 300
      const lobe = (a: number, at: number, width: number) => Math.exp(-(((((a - at + 540) % 360) - 180) / width) ** 2))
      const reach = (a: number) => 46 + 170 * lobe(a, 18, 22) + 150 * lobe(a, 205, 28) + 95 * lobe(a, 100, 18) + 80 * lobe(a, 262, 22) + 45 * lobe(a, 318, 14) + 30 * lobe(a, 150, 12)
      const jitter = (i: number) => 0.85 + 0.3 * ((((Math.sin(i * 12.9898) * 43758.5453) % 1) + 1) % 1)
      const ray = (a: number, len: number, hw: number) => `M${pt(polar(moon - 6, a - hw))}L${pt(polar(moon + len, a))}L${pt(polar(moon - 6, a + hw))}Z`
      const soft = Array.from({ length: 120 }, (_, i) => ray(i * 3, reach(i * 3) * jitter(i), 8)).join('')
      const streaks = Array.from({ length: 72 }, (_, i) => ray(i * 5 + 2, reach(i * 5 + 2) * 1.25 * jitter(i + 300), 1.2)).join('')
      const stars = [[150, 160, 1.8], [860, 130, 1.4], [905, 470, 1.2], [118, 560, 1.3], [230, 880, 1.6], [820, 900, 1.6], [540, 92, 1.1]]
      return {
        defs: `${face([[0, '#0a0d10'], [0.55, '#040608'], [1, '#000000']], 0.35, 1)}
    <radialGradient id="corona" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${far}">${stops([[moon / far, '#ffffff'], [(moon + 34) / far, lighter(c, 0.85), 0.95], [(moon + 110) / far, c, 0.55], [(moon + 210) / far, c, 0.18], [1, c, 0]])}</radialGradient>
    <radialGradient id="inner" gradientUnits="userSpaceOnUse" cx="${C}" cy="${C}" r="${moon + 80}">${stops([[moon / (moon + 80), '#ffffff'], [(moon + 30) / (moon + 80), lighter(c, 0.88), 0.75], [1, c, 0]])}</radialGradient>
    <radialGradient id="earthshine" cx="0.42" cy="0.4" r="0.7">${stops([[0, mix('#000000', c, 0.05)], [1, '#000101']])}</radialGradient>
    ${blur('plume', 28)}${blur('streak', 5)}${blur('haze', 60)}${blur('limb', 7)}`,
        body: `${bg('url(#face)')}${stars.map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="#ffffff" opacity="0.55"/>`).join('')}
  <path d="${soft}" fill="${c}" opacity="0.35" filter="url(#haze)"/>
  <path d="${soft}" fill="url(#corona)" filter="url(#plume)"/>
  <path d="${streaks}" fill="url(#corona)" opacity="0.3" filter="url(#streak)"/>
  <circle cx="${C}" cy="${C}" r="${moon + 80}" fill="url(#inner)"/>
  <circle cx="${C}" cy="${C}" r="${moon + 8}" fill="none" stroke="#ffffff" stroke-width="30" opacity="0.85" filter="url(#limb)"/>
  <circle cx="${C}" cy="${C}" r="${moon}" fill="url(#earthshine)"/>
  <circle cx="${C}" cy="${C}" r="${moon}" fill="none" stroke="#ffffff" stroke-width="3" opacity="0.9"/>`,
      }
    }
    case 'pico':
      return {
        defs: '',
        body: `${bg('#050c0a')}<g shape-rendering="crispEdges">${cellsSvg(picoSprite('idle', c), 152, 152, 30)}</g>`,
      }
    case 'pico-3d': {
      const b = ringBody(colour ?? 'teal')
      const limbColour = colour === 'white' ? '#c9cfce' : darker(c, 0.2)
      const { limbs, face: pf } = picoFace(colour === 'white' ? '#ffffff' : lighter(c, 0.9), limbColour)
      return softTorus({
        faceDefs: ON_BLACK.faceDefs,
        over: `${ON_BLACK.over}${limbs}`,
        body: b.body,
        diagonal: b.diagonal,
        deep: b.deep,
        edge: b.edge,
        crest: b.crest,
        rim: { color: b.rim, opacity: 0.45 },
        shadow: { color: '#000000', opacity: 0.75 },
        contact: { color: '#000000', opacity: 0.5 },
        extra: pf,
      })
    }
    case 'pico-tile': {
      const t = tile(colour ?? 'teal')
      const { limbs, face: pf } = picoFace('#ffffff', '#eef4f2')
      const art = softTorus({ faceDefs: t.faceDefs, over: `${t.over}${limbs}`, deep: t.deep, body: WHITE_BODY(t.tint), extra: pf })
      return art
    }
  }
}

/** The icon as a 1024 square, full bleed: the iPhone's, which iOS masks. */
export function iconSvg(style: IconStyle, colour: IconColour | null): string {
  const art = draw(style, colour)
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${S} ${S}" width="${S}" height="${S}"><title>Pico: ${ICON_STYLES[style].label}${colour ? `, ${colour}` : ''}</title><defs>${art.defs}</defs>${art.body}</svg>`
}

/**
 * The icon on the Mac: the art on macOS's icon grid (824 of 1024, rounded corners), with a hairline
 * edge and a soft shadow under it, as the Dock and Finder show icons.
 */
export function macIconSvg(style: IconStyle, colour: IconColour | null): string {
  const art = draw(style, colour)
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${S} ${S}" width="${S}" height="${S}"><title>Pico: ${ICON_STYLES[style].label}${colour ? `, ${colour}` : ''}</title>
  <defs><clipPath id="mac-face"><rect x="100" y="100" width="824" height="824" rx="185"/></clipPath>${blur('mac-shadow', 14)}
    <linearGradient id="mac-edge" x1="0" y1="0" x2="0" y2="1">${stops([[0, '#ffffff', 0.3], [0.5, '#ffffff', 0.1], [1, '#ffffff', 0.05]])}</linearGradient></defs>
  <rect x="100" y="112" width="824" height="824" rx="185" fill="#000" opacity="0.32" filter="url(#mac-shadow)"/>
  <g clip-path="url(#mac-face)"><svg x="100" y="100" width="824" height="824" viewBox="0 0 ${S} ${S}"><defs>${art.defs}</defs>${art.body}</svg></g>
  <rect x="101.5" y="101.5" width="821" height="821" rx="184" fill="none" stroke="url(#mac-edge)" stroke-width="3"/>
</svg>`
}
