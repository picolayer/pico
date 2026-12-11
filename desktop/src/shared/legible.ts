// Every theme drawn legibly, whoever is reading: its text at least as clear as WCAG asks, more so
// with more contrast, and its two meaningful colours (red for trouble, the accent for what's new
// or kept) far apart for each kind of colour blindness. A colour is changed only as far as it must
// be, in lightness alone, so a theme keeps its character; one that's already clear enough stays.

import type { Colors } from './themes'
import { contrast, fromOklch, luminance, oklch } from './color'

/** Standard: WCAG AA (text 4.5:1). More: WCAG AAA (text 7:1), and lines and edges 3:1. */
export type ContrastLevel = 'standard' | 'more'
export const CONTRAST_LEVELS: ContrastLevel[] = ['standard', 'more']

/** The colours drawn for: typical colour vision, red–green colour blindness (protanopia,
 * deuteranopia) or blue–yellow (tritanopia). */
export type Vision = 'typical' | 'red-green' | 'blue-yellow'
export const VISIONS: Vision[] = ['typical', 'red-green', 'blue-yellow']

/** What text and marks are drawn on. */
const SURFACES = ['bg', 'panel', 'raised', 'selected'] as const

/** How clear text must be against each surface, and (with more contrast) lines and edges. */
export const TARGETS = { standard: { text: 4.5 }, more: { text: 7, line: 3 } } as const

/** The hues red and the accent take for each kind of colour blindness: pairs told apart by it
 * (orange and blue for red–green; red and cyan for blue–yellow). */
const HUES = { 'red-green': { red: 45, accent: 250 }, 'blue-yellow': { red: 20, accent: 200 } } as const

/** The least chroma a meaningful colour has, drawn for colour blindness: its hue must show (a
 * theme's grey accent too). */
const VIVID = 0.12

/** `fg`, lighter or darker (its hue kept) as little as it must be to reach `target` against each of
 * `on`. */
export function lift(fg: string, on: string[], target: number): string {
  const enough = (c: string) => on.every((s) => contrast(c, s) >= target)
  if (enough(fg)) return fg
  const start = oklch(fg)
  const lighter = luminance(fg) >= on.reduce((sum, s) => sum + luminance(s), 0) / on.length
  for (const up of [lighter, !lighter]) {
    const at = (l: number) => fromOklch({ ...start, l })
    const end = up ? 1 : 0
    if (!enough(at(end))) continue
    let [near, far] = [start.l, end]
    for (let i = 0; i < 24; i++) {
      const mid = (near + far) / 2
      if (enough(at(mid))) far = mid
      else near = mid
    }
    return at(far)
  }
  return lighter ? '#ffffff' : '#000000'
}

/** `hex` in hue `h`, as vivid as it was (at least VIVID), its lightness kept. */
function rehue(hex: string, h: number): string {
  const c = oklch(hex)
  return fromOklch({ l: c.l, c: Math.max(c.c, VIVID), h })
}

/** A surface with more contrast: a dark one darker, a light one lighter, so what's on it can be
 * clearer without washing out to white or black (and red stays red). */
function deepen(hex: string, dark: boolean): string {
  const c = oklch(hex)
  return fromOklch({ ...c, l: dark ? c.l * 0.7 : 1 - (1 - c.l) * 0.5 })
}

/** `colors` drawn for `vision`, at `level` of contrast. */
export function legible(colors: Colors, level: ContrastLevel, vision: Vision): Colors {
  const c = { ...colors }
  if (vision !== 'typical') {
    c.red = rehue(c.red, HUES[vision].red)
    c.accent = rehue(c.accent, HUES[vision].accent)
  }
  if (level === 'more') {
    const dark = luminance(c.panel) < 0.2
    for (const s of SURFACES) c[s] = deepen(c[s], dark)
  }
  const on = SURFACES.map((s) => c[s])
  const text = TARGETS[level].text
  // Faint text first, then each stronger kind at least as clear on the panel as the one below it.
  const above = (fg: string, below: string) => lift(lift(fg, on, text), [c.panel], contrast(below, c.panel))
  c.dim = lift(c.dim, on, text)
  c.muted = above(c.muted, c.dim)
  c.text = above(c.text, c.muted)
  c.red = lift(c.red, on, text)
  // The accent is also a button's ground, its label in the panel's colour: the same pair.
  c.accent = lift(c.accent, on, text)
  if (level === 'more') {
    c.border = lift(c.border, [c.panel, c.bg], TARGETS.more.line)
    c.border_strong = lift(c.border_strong, [c.panel, c.bg], TARGETS.more.line)
  }
  return c
}
