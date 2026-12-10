// Themes: the four that come with Pico, each light and dark, and yours in themes/<name>.toml
// (a base theme and only the colours you change). The same as crates/app/src/theme.rs.

import { parse as parseToml } from 'smol-toml'

export const COLOR_KEYS = [
  'bg', 'panel', 'raised', 'selected', 'border', 'border_strong',
  'text', 'muted', 'dim', 'accent', 'red', 'selection',
] as const
export type ColorKey = (typeof COLOR_KEYS)[number]
/** CSS colours, by what they're for. */
export type Colors = Record<ColorKey, string>

export interface Theme {
  name: string
  dark: Colors
  light: Colors
}

const colors = (hex: number[]): Colors =>
  Object.fromEntries(COLOR_KEYS.map((k, i) => [k, `#${hex[i].toString(16).padStart(6, '0')}`])) as Colors

const theme = (name: string, dark: number[], light: number[]): Theme => ({ name, dark: colors(dark), light: colors(light) })

/** The themes that come with Pico, the first the default. */
export function builtIn(): Theme[] {
  return [
    theme(
      'pico',
      [0x000000, 0x000000, 0x070709, 0x0e0e11, 0x141519, 0x1f2126, 0xf4f4f6, 0x9b9ca6, 0x5e5f69, 0x00f0c8, 0xff4466, 0x0b4f46],
      [0xf4f5f7, 0xffffff, 0xf3f4f7, 0xe6e9ef, 0xe4e6eb, 0xd0d4dc, 0x1b1e23, 0x5a616d, 0x8a909b, 0x0e9682, 0xcc3b3b, 0xcfe0ff],
    ),
    theme(
      'graphite',
      [0x111214, 0x16171a, 0x1c1d21, 0x24262b, 0x26282d, 0x33363c, 0xe8e9ec, 0xa1a4ab, 0x6b6f78, 0x7aa2ff, 0xff6b6b, 0x2a3b66],
      [0xf5f5f7, 0xffffff, 0xf2f3f5, 0xe8eaee, 0xe3e5ea, 0xd3d6dc, 0x1c1d21, 0x5f636b, 0x8d9199, 0x3a6ff0, 0xd93d3d, 0xcddcff],
    ),
    theme(
      'indigo',
      [0x0f1011, 0x151619, 0x1b1c20, 0x23252a, 0x23252a, 0x2e3036, 0xf7f8f8, 0x8a8f98, 0x62666d, 0x5e6ad2, 0xeb5757, 0x2f3360],
      [0xf7f8f9, 0xffffff, 0xf4f5f8, 0xeceef3, 0xe6e8ee, 0xd8dbe3, 0x1b1c20, 0x6b6f7a, 0x9a9ea8, 0x5e6ad2, 0xd64545, 0xdfe2fb],
    ),
    theme(
      'paper',
      [0x1a1814, 0x201d18, 0x262219, 0x2e2a21, 0x322d24, 0x3e382d, 0xefe9dc, 0xb3a98f, 0x7d745f, 0xe0a43a, 0xe06a4f, 0x4a3d22],
      [0xf6f1e6, 0xfffcf5, 0xf3ecdd, 0xebe2cf, 0xe6dcc8, 0xd6c9ae, 0x2b2620, 0x6b6252, 0x998e78, 0xb5791b, 0xc2452d, 0xf3dcae],
    ),
  ]
}

const HEX = /^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/

function changed(base: Colors, changes: unknown, where: string): Colors {
  const out = { ...base }
  if (changes === undefined) return out
  for (const [key, v] of Object.entries(changes as Record<string, unknown>)) {
    if (!COLOR_KEYS.includes(key as ColorKey)) throw new Error(`[${where}] has no colour "${key}"`)
    if (typeof v !== 'string' || !HEX.test(v)) {
      throw new Error(`${key} = ${JSON.stringify(v)} isn't a colour: use #rrggbb or #rrggbbaa`)
    }
    out[key as ColorKey] = v
  }
  return out
}

/** The theme `name` in `text`: its base (Pico's own unless it says), with its colours changed. */
export function parseTheme(name: string, text: string, known: Theme[]): Theme {
  const file = parseToml(text) as Record<string, unknown>
  for (const key of Object.keys(file)) {
    if (!['base', 'dark', 'light'].includes(key)) throw new Error(`a theme has base, [dark] and [light], not "${key}"`)
  }
  const baseName = typeof file.base === 'string' ? file.base : 'pico'
  const base = known.find((t) => t.name === baseName)
  if (!base) throw new Error(`no theme "${baseName}" to start from`)
  return { name, dark: changed(base.dark, file.dark, 'dark'), light: changed(base.light, file.light, 'light') }
}

/** The built-in themes with `files` (name and text, in name order) added or replacing them, and
 * what was wrong with any that couldn't be read. */
export function withFiles(files: { name: string; text: string }[]): { themes: Theme[]; problems: string[] } {
  const themes = builtIn()
  const problems: string[] = []
  for (const f of [...files].sort((a, b) => a.name.localeCompare(b.name))) {
    try {
      const t = parseTheme(f.name, f.text, themes)
      const i = themes.findIndex((x) => x.name === t.name)
      if (i === -1) themes.push(t)
      else themes[i] = t
    } catch (e) {
      problems.push(`themes/${f.name}.toml: ${e instanceof Error ? e.message.split('\n')[0] : String(e)}`)
    }
  }
  return { themes, problems }
}
