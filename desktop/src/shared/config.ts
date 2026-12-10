// Your settings, in config.toml beside the hub's files: the same file and rules as the GPUI app
// (crates/app/src/config.rs). A setting left out keeps its default; a misspelt one is an error,
// so a typo never silently does nothing.

import { parse as parseToml } from 'smol-toml'

export type Mode = 'system' | 'light' | 'dark'
export const MODES: Mode[] = ['system', 'light', 'dark']

/** A corner radius: points (0 is square), or "full", a pill. */
export type Radius = number | 'full'

export type Element = 'window' | 'group' | 'row' | 'control' | 'badge'
export const ELEMENTS: Element[] = ['window', 'group', 'row', 'control', 'badge']

/** Its radius when nothing sets one. */
export const DEFAULT_RADII: Record<Element, Radius> = { window: 14, group: 10, row: 8, control: 8, badge: 'full' }

/** How round "full" makes an element that holds more than a line: a pill shape would bulge. */
export const ROUNDEST_BOX = 24
export const holdsLines = (el: Element) => el === 'window' || el === 'group'

export const SYSTEM_FONT = 'system'
export const FONT_SIZES = { min: 10, max: 24 }

export interface Config {
  app: { hotkey: string; dock_icon: boolean; menu_bar_icon: boolean }
  appearance: {
    theme: string
    mode: Mode
    font: string
    font_size: number
    /** Every element's radius, unless `radii` says otherwise for it. */
    radius: Radius | null
    radii: Partial<Record<Element, Radius>>
  }
  updates: { automatic: boolean }
}

export const defaults = (): Config => ({
  app: { hotkey: 'alt+space', dock_icon: true, menu_bar_icon: true },
  appearance: { theme: 'pico', mode: 'system', font: SYSTEM_FONT, font_size: 13.5, radius: null, radii: {} },
  updates: { automatic: true },
})

export class ConfigError extends Error {}

/** `el`'s radius: its own, else everyone's, else its default. */
export function radiusOf(a: Config['appearance'], el: Element): Radius {
  return a.radii[el] ?? a.radius ?? DEFAULT_RADII[el]
}

/** The radius in CSS pixels: "full" is a pill for one-line things, and stops boxes at ROUNDEST_BOX. */
export function radiusPx(r: Radius, el: Element): number {
  if (r !== 'full') return r
  return holdsLines(el) ? ROUNDEST_BOX : 9999
}

export const RADIUS_STEPS: Radius[] = [0, 2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 'full']

/** The next radius towards a pill (`up`) or towards square, from wherever `r` is. */
export function stepRadius(r: Radius, up: boolean): Radius {
  const at = RADIUS_STEPS.findIndex((s) => s === 'full' || (r !== 'full' && s >= r))
  const i = at === -1 ? RADIUS_STEPS.length - 1 : at
  const exact = RADIUS_STEPS[i] === r
  const next = up ? (exact ? i + 1 : i) : Math.max(0, i - 1)
  return RADIUS_STEPS[Math.min(next, RADIUS_STEPS.length - 1)]
}

/** As Settings shows it: "square", "8", "full". */
export const radiusLabel = (r: Radius) => (r === 0 ? 'square' : String(r))

const SECTIONS: Record<string, string[]> = {
  app: ['hotkey', 'dock_icon', 'menu_bar_icon'],
  appearance: ['theme', 'mode', 'font', 'font_size', 'radius', 'radii'],
  updates: ['automatic'],
}

function radius(v: unknown, where: string): Radius {
  if (typeof v === 'number') {
    if (v >= 0 && v <= 1000) return v
    throw new ConfigError(`${where}: a radius is 0 to 1000 points`)
  }
  if (v === 'full' || v === 'pill') return 'full'
  if (v === 'none' || v === 'square') return 0
  throw new ConfigError(`${where}: "${String(v)}" isn't a radius: use a number of points or "full"`)
}

function check<T>(v: unknown, kind: 'string' | 'boolean' | 'number', where: string): T {
  if (typeof v !== kind) throw new ConfigError(`${where} should be a ${kind}, not ${JSON.stringify(v)}`)
  return v as T
}

/** The settings in `text`, or why they can't be used. */
export function parse(text: string): Config {
  let raw: Record<string, unknown>
  try {
    raw = parseToml(text) as Record<string, unknown>
  } catch (e) {
    throw new ConfigError(e instanceof Error ? e.message.split('\n')[0] : String(e))
  }
  const c = defaults()
  for (const [section, value] of Object.entries(raw)) {
    const keys = SECTIONS[section]
    if (!keys) throw new ConfigError(`there's no [${section}] (there's ${Object.keys(SECTIONS).map((s) => `[${s}]`).join(', ')})`)
    const table = value as Record<string, unknown>
    for (const [key, v] of Object.entries(table)) {
      if (!keys.includes(key)) throw new ConfigError(`[${section}] has no "${key}" (it has ${keys.join(', ')})`)
      const where = `${section}.${key}`
      switch (where) {
        case 'app.hotkey': c.app.hotkey = check(v, 'string', where); break
        case 'app.dock_icon': c.app.dock_icon = check(v, 'boolean', where); break
        case 'app.menu_bar_icon': c.app.menu_bar_icon = check(v, 'boolean', where); break
        case 'appearance.theme': c.appearance.theme = check(v, 'string', where); break
        case 'appearance.font': c.appearance.font = check(v, 'string', where); break
        case 'appearance.font_size': c.appearance.font_size = check(v, 'number', where); break
        case 'updates.automatic': c.updates.automatic = check(v, 'boolean', where); break
        case 'appearance.mode': {
          const m = check<string>(v, 'string', where)
          if (!MODES.includes(m as Mode)) throw new ConfigError(`${where} is "${m}": use system, light or dark`)
          c.appearance.mode = m as Mode
          break
        }
        case 'appearance.radius': c.appearance.radius = radius(v, where); break
        case 'appearance.radii': {
          for (const [el, r] of Object.entries(v as Record<string, unknown>)) {
            if (!ELEMENTS.includes(el as Element)) {
              throw new ConfigError(`[appearance.radii] has no "${el}" (it has ${ELEMENTS.join(', ')})`)
            }
            c.appearance.radii[el as Element] = radius(r, `appearance.radii.${el}`)
          }
          break
        }
      }
    }
  }
  const size = c.appearance.font_size
  if (size < FONT_SIZES.min || size > FONT_SIZES.max) {
    throw new ConfigError(`font_size is ${size}: it goes from ${FONT_SIZES.min} to ${FONT_SIZES.max}`)
  }
  return c
}

/** The file written the first time, every setting with what it does: as the GPUI app writes it. */
export function template(hotkey: string): string {
  const d = defaults()
  return `# Pico's settings. Edit and save, or use Settings (⌘,): changes apply at once.

[app]
# The key that opens the panel: modifiers (cmd, ctrl, alt, shift) and a key, joined with +.
hotkey = "${hotkey}"
# Pico in the Dock.
dock_icon = ${d.app.dock_icon}
# Pico in the menu bar.
menu_bar_icon = ${d.app.menu_bar_icon}

[appearance]
# pico, graphite, indigo or paper; or a theme of yours in themes/<name>.toml.
theme = "${d.appearance.theme}"
# system, light or dark.
mode = "${d.appearance.mode}"
# A font family installed on this Mac, or "system".
font = "${d.appearance.font}"
# Ordinary text, in points (${FONT_SIZES.min} to ${FONT_SIZES.max}); the prompt and small text follow from it.
font_size = ${d.appearance.font_size}
# Corners, in points: 0 is square, "full" is a pill (the panel and boxes stop at ${ROUNDEST_BOX}).
# One radius for everything:
# radius = 8
# Or set elements apart (window, group, row, control, badge):
# [appearance.radii]
# window = 14
# badge = "full"

[updates]
# Look for a new version every few hours and download it in the background; it's installed
# when you restart Pico.
automatic = ${d.updates.automatic}
`
}
