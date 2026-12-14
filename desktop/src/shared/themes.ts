// Themes: the six that come with Pico, each light and dark, and yours in themes/<name>.toml
// (a base theme and only the colours you change).

import { parse as parseToml } from 'smol-toml'
import { type Said, SaidError, sayError } from './i18n'

const COLOR_KEYS = [
  'bg',
  'panel',
  'raised',
  'selected',
  'border',
  'border_strong',
  'text',
  'muted',
  'dim',
  'accent',
  'red',
  'selection',
] as const
type ColorKey = (typeof COLOR_KEYS)[number]
/** CSS colours, by what they're for. */
export type Colors = Record<ColorKey, string>

export interface Theme {
  name: string
  dark: Colors
  light: Colors
}

const colors = (hex: number[]): Colors =>
  Object.fromEntries(COLOR_KEYS.map((k, i) => [k, `#${hex[i].toString(16).padStart(6, '0')}`])) as Colors

const theme = (name: string, dark: number[], light: number[]): Theme => ({
  name,
  dark: colors(dark),
  light: colors(light),
})

/** The themes that come with Pico, the first the default. */
export function builtIn(): Theme[] {
  return [
    theme(
      'pico',
      [
        0x000000, 0x000000, 0x070709, 0x0e0e11, 0x141519, 0x1f2126, 0xf4f4f6, 0x9b9ca6, 0x5e5f69, 0x00f0c8, 0xff4466,
        0x0b4f46,
      ],
      [
        0xf4f5f7, 0xffffff, 0xf3f4f7, 0xe6e9ef, 0xe4e6eb, 0xd0d4dc, 0x1b1e23, 0x5a616d, 0x8a909b, 0x0e9682, 0xcc3b3b,
        0xcfe0ff,
      ],
    ),
    theme(
      'graphite',
      [
        0x111214, 0x16171a, 0x1c1d21, 0x24262b, 0x26282d, 0x33363c, 0xe8e9ec, 0xa1a4ab, 0x6b6f78, 0x7aa2ff, 0xff6b6b,
        0x2a3b66,
      ],
      [
        0xf5f5f7, 0xffffff, 0xf2f3f5, 0xe8eaee, 0xe3e5ea, 0xd3d6dc, 0x1c1d21, 0x5f636b, 0x8d9199, 0x3a6ff0, 0xd93d3d,
        0xcddcff,
      ],
    ),
    theme(
      'indigo',
      [
        0x0f1011, 0x151619, 0x1b1c20, 0x23252a, 0x23252a, 0x2e3036, 0xf7f8f8, 0x8a8f98, 0x62666d, 0x5e6ad2, 0xeb5757,
        0x2f3360,
      ],
      [
        0xf7f8f9, 0xffffff, 0xf4f5f8, 0xeceef3, 0xe6e8ee, 0xd8dbe3, 0x1b1c20, 0x6b6f7a, 0x9a9ea8, 0x5e6ad2, 0xd64545,
        0xdfe2fb,
      ],
    ),
    // Ink and paper: a dark slate and a warm paper, after the two sides of sanrok.com. Each has the
    // other's character in the opposite mode: ink's light is cool, paper's dark is warm.
    theme(
      'ink',
      [
        0x1b2425, 0x1e2829, 0x263232, 0x2c3838, 0x313c3d, 0x3d4748, 0xe6eceb, 0x98a2a3, 0x6d7879, 0xb9c9c6, 0xe0675a,
        0x34504c,
      ],
      [
        0xe4e8e7, 0xeef1f0, 0xe6eae9, 0xdde3e2, 0xd3dad9, 0xbcc6c5, 0x1e2829, 0x4d5a5b, 0x7d898a, 0x1e2829, 0xb3453a,
        0xc9d6d4,
      ],
    ),
    theme(
      'paper',
      [
        0x1d1b18, 0x22201c, 0x2a2723, 0x322e29, 0x35312b, 0x45403a, 0xece8e1, 0xaaa59c, 0x7d786f, 0xcfc8bb, 0xe06a4f,
        0x4a4238,
      ],
      [
        0xe9e5df, 0xedeae5, 0xe6e2dc, 0xe3e0db, 0xdad6d0, 0xc6c3be, 0x242621, 0x5f615c, 0x8a8a85, 0x2f4040, 0xb3453a,
        0xcfd8d6,
      ],
    ),
    // Nord (nordtheme.com): its sixteen colours in the roles Nord gives them. Polar Night
    // (nord0–3) for backgrounds and Snow Storm (nord4–6) for text when dark, the other way round
    // when light; Frost for the accent (nord8 dark, nord10 light), Aurora's nord11 for red. Faint
    // text, which Nord has no colour for, is the comment shade Nord's own editor themes use.
    theme(
      'nord',
      [
        0x2e3440, 0x2e3440, 0x3b4252, 0x434c5e, 0x3b4252, 0x4c566a, 0xeceff4, 0xd8dee9, 0x616e88, 0x88c0d0, 0xbf616a,
        0x434c5e,
      ],
      [
        0xe5e9f0, 0xeceff4, 0xe5e9f0, 0xd8dee9, 0xe5e9f0, 0xd8dee9, 0x2e3440, 0x4c566a, 0x7b88a1, 0x5e81ac, 0xbf616a,
        0xd8dee9,
      ],
    ),
  ]
}

const HEX = /^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/

function changed(base: Colors, changes: unknown, where: string): Colors {
  const out = { ...base }
  if (changes === undefined) return out
  if (typeof changes !== 'object' || changes === null || Array.isArray(changes)) {
    throw new SaidError((t) => t.problems.notTable(where))
  }
  for (const [key, v] of Object.entries(changes as Record<string, unknown>)) {
    if (!COLOR_KEYS.includes(key as ColorKey)) throw new SaidError((t) => t.problems.noColour(where, key))
    if (typeof v !== 'string' || !HEX.test(v)) {
      throw new SaidError((t) => t.problems.notColour(key, JSON.stringify(v)))
    }
    out[key as ColorKey] = v
  }
  return out
}

/** The theme `name` in `text`: its base (Pico's own unless it says), with its colours changed. */
function parseTheme(name: string, text: string, known: Theme[]): Theme {
  const file = parseToml(text) as Record<string, unknown>
  for (const key of Object.keys(file)) {
    if (!['base', 'dark', 'light'].includes(key)) throw new SaidError((t) => t.problems.themeKeys(key))
  }
  const baseName = typeof file.base === 'string' ? file.base : 'pico'
  const base = known.find((t) => t.name === baseName)
  if (!base) throw new SaidError((t) => t.problems.noBase(baseName))
  return { name, dark: changed(base.dark, file.dark, 'dark'), light: changed(base.light, file.light, 'light') }
}

/** The built-in themes with `files` (name and text, in name order) added or replacing them, and
 * what was wrong with any that couldn't be read. */
export function withFiles(files: { name: string; text: string }[]): { themes: Theme[]; problems: Said[] } {
  const themes = builtIn()
  const problems: Said[] = []
  for (const f of [...files].sort((a, b) => a.name.localeCompare(b.name))) {
    try {
      const t = parseTheme(f.name, f.text, themes)
      const i = themes.findIndex((x) => x.name === t.name)
      if (i === -1) themes.push(t)
      else themes[i] = t
    } catch (e) {
      const why = sayError(e)
      problems.push((t) => t.problems.inFile(`themes/${f.name}.toml`, why(t).split('\n')[0]))
    }
  }
  return { themes, problems }
}
