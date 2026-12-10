// Your settings, in config.toml beside the hub's files. A setting left out keeps its default; a
// misspelt one is an error, so a typo never silently does nothing.

import { parse as parseToml } from 'smol-toml'

export type Mode = 'system' | 'light' | 'dark'
export const MODES: Mode[] = ['system', 'light', 'dark']

/** What the hotkey opens: the spotlight panel in the middle of the screen, a full window, or the
 * island, which opens out of the notch. One at a time. */
export type SurfaceName = 'spotlight' | 'window' | 'island'
export const SURFACES: SurfaceName[] = ['spotlight', 'window', 'island']

/** How the island opens from the notch, besides the hotkey: the pointer resting on it, or a click. */
export type IslandOpens = 'hover' | 'click'
export const ISLAND_OPENS: IslandOpens[] = ['hover', 'click']

/** What stands where the notch would be, on a screen without one: a notch, a pill, or nothing
 * until the pointer touches the top of the screen there. */
export type NoNotch = 'notch' | 'pill' | 'nothing'
export const NO_NOTCH: NoNotch[] = ['notch', 'pill', 'nothing']

/** A corner radius: points (0 is square), or "full", a pill. */
export type Radius = number | 'full'

export type Element = 'window' | 'group' | 'row' | 'control' | 'badge'
export const ELEMENTS: Element[] = ['window', 'group', 'row', 'control', 'badge']

/** Each element's corner radius (not a setting: the defaults look right; per-element corners can
 * come back if they're ever needed). */
export const DEFAULT_RADII: Record<Element, Radius> = { window: 14, group: 10, row: 8, control: 8, badge: 'full' }

/** How round "full" makes an element that holds more than a line: a pill shape would bulge. */
export const ROUNDEST_BOX = 24
export const holdsLines = (el: Element) => el === 'window' || el === 'group'

export const SYSTEM_FONT = 'system'
export const FONT_SIZES = { min: 10, max: 24 }

export interface Config {
  app: {
    view: SurfaceName
    island_opens: IslandOpens
    without_notch: NoNotch
    hotkey: string
    dock_icon: boolean
    menu_bar_icon: boolean
  }
  appearance: {
    theme: string
    mode: Mode
    font: string
    font_size: number
  }
  updates: { automatic: boolean }
}

export const defaults = (): Config => ({
  app: {
    view: 'spotlight',
    island_opens: 'hover',
    without_notch: 'pill',
    hotkey: 'alt+space',
    dock_icon: true,
    menu_bar_icon: true,
  },
  appearance: { theme: 'pico', mode: 'system', font: SYSTEM_FONT, font_size: 13.5 },
  updates: { automatic: true },
})

export class ConfigError extends Error {}

/** The radius in CSS pixels: "full" is a pill for one-line things, and stops boxes at ROUNDEST_BOX. */
export function radiusPx(r: Radius, el: Element): number {
  if (r !== 'full') return r
  return holdsLines(el) ? ROUNDEST_BOX : 9999
}

const SECTIONS: Record<string, string[]> = {
  app: ['view', 'island_opens', 'without_notch', 'hotkey', 'dock_icon', 'menu_bar_icon'],
  appearance: ['theme', 'mode', 'font', 'font_size'],
  updates: ['automatic'],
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
    if (!keys)
      throw new ConfigError(
        `there's no [${section}] (there's ${Object.keys(SECTIONS)
          .map((s) => `[${s}]`)
          .join(', ')})`,
      )
    const table = value as Record<string, unknown>
    for (const [key, v] of Object.entries(table)) {
      if (!keys.includes(key)) throw new ConfigError(`[${section}] has no "${key}" (it has ${keys.join(', ')})`)
      const where = `${section}.${key}`
      switch (where) {
        case 'app.hotkey':
          c.app.hotkey = check(v, 'string', where)
          break
        case 'app.dock_icon':
          c.app.dock_icon = check(v, 'boolean', where)
          break
        case 'app.menu_bar_icon':
          c.app.menu_bar_icon = check(v, 'boolean', where)
          break
        case 'appearance.theme':
          c.appearance.theme = check(v, 'string', where)
          break
        case 'appearance.font':
          c.appearance.font = check(v, 'string', where)
          break
        case 'appearance.font_size':
          c.appearance.font_size = check(v, 'number', where)
          break
        case 'updates.automatic':
          c.updates.automatic = check(v, 'boolean', where)
          break
        case 'app.view': {
          const name = check<string>(v, 'string', where)
          if (!SURFACES.includes(name as SurfaceName))
            throw new ConfigError(`${where} is "${name}": use spotlight, window or island`)
          c.app.view = name as SurfaceName
          break
        }
        case 'app.island_opens': {
          const how = check<string>(v, 'string', where)
          if (!ISLAND_OPENS.includes(how as IslandOpens))
            throw new ConfigError(`${where} is "${how}": use hover or click`)
          c.app.island_opens = how as IslandOpens
          break
        }
        case 'app.without_notch': {
          const what = check<string>(v, 'string', where)
          if (!NO_NOTCH.includes(what as NoNotch))
            throw new ConfigError(`${where} is "${what}": use notch, pill or nothing`)
          c.app.without_notch = what as NoNotch
          break
        }
        case 'appearance.mode': {
          const m = check<string>(v, 'string', where)
          if (!MODES.includes(m as Mode)) throw new ConfigError(`${where} is "${m}": use system, light or dark`)
          c.appearance.mode = m as Mode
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

/** The file written the first time, every setting with what it does. */
export function template(hotkey: string): string {
  const d = defaults()
  return `# Pico's settings. Edit and save, or use Settings (⌘,): changes apply at once.

[app]
# What the hotkey opens: spotlight (a panel in the middle of the screen), window (a full window)
# or island (out of the notch, at the top of the screen).
view = "${d.app.view}"
# How the island opens from the notch, besides the hotkey: hover (the pointer resting on it) or click.
island_opens = "${d.app.island_opens}"
# On a screen without a notch, what stands where it would be: notch, pill, or nothing (until the
# pointer touches the top of the screen there).
without_notch = "${d.app.without_notch}"
# The key that opens Pico: modifiers (cmd, ctrl, alt, shift) and a key, joined with +.
hotkey = "${hotkey}"
# Pico in the Dock.
dock_icon = ${d.app.dock_icon}
# Pico in the menu bar.
menu_bar_icon = ${d.app.menu_bar_icon}

[appearance]
# pico, graphite, indigo, ink, paper or nord; or a theme of yours in themes/<name>.toml.
theme = "${d.appearance.theme}"
# system, light or dark.
mode = "${d.appearance.mode}"
# A font family installed on this Mac, or "system".
font = "${d.appearance.font}"
# Ordinary text, in points (${FONT_SIZES.min} to ${FONT_SIZES.max}); the prompt and small text follow from it.
font_size = ${d.appearance.font_size}

[updates]
# Look for a new version every few hours and download it in the background; it's installed
# when you restart Pico.
automatic = ${d.updates.automatic}
`
}
