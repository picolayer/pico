// What every window draws with now: the theme's colours for light or dark, made legible for the
// contrast and colour vision asked for (shared/legible.ts), the font and its sizes, each element's
// corners, and whether things move. Windows apply it as CSS variables and attributes.

import { type Config, DEFAULT_RADII, ELEMENTS, type Element, SYSTEM_FONT, radiusPx } from './config'
import type { Said } from './i18n'
import { type ContrastLevel, legible } from './legible'
import type { Colors, Theme } from './themes'

/** What macOS says it's set to: dark, Increase Contrast, Reduce Motion. */
export interface System {
  dark: boolean
  moreContrast: boolean
  reducedMotion: boolean
}

type Asked = Pick<Config, 'appearance' | 'accessibility'>

/** The system's own font, as CSS names it. */
const SYSTEM_FONT_FAMILY = 'system-ui, -apple-system, BlinkMacSystemFont, sans-serif'

export interface Look {
  dark: boolean
  contrast: ContrastLevel
  /** Nothing moves just to move. */
  reducedMotion: boolean
  colors: Colors
  font: string
  body: number
  prompt: number
  small: number
  radii: Record<Element, number>
}

/** The colours drawn with: the theme's (Pico's own if it isn't there), for light or dark, made
 * legible as asked. */
export function colorsOf(asked: Asked, themes: Theme[], system: System): Colors {
  const a = asked.appearance
  const theme = themes.find((t) => t.name === a.theme) ?? themes[0]
  const dark = a.mode === 'system' ? system.dark : a.mode === 'dark'
  return legible(dark ? theme.dark : theme.light, contrastOf(asked, system), asked.accessibility.color_vision)
}

function contrastOf(asked: Asked, system: System): ContrastLevel {
  const c = asked.accessibility.contrast
  return c === 'system' ? (system.moreContrast ? 'more' : 'standard') : c
}

/** The look asked for, with what couldn't be honoured (a theme or font that isn't there). */
export function look(
  asked: Asked,
  themes: Theme[],
  system: System,
  installed: (font: string) => boolean,
): { look: Look; problems: Said[] } {
  const a = asked.appearance
  const problems: Said[] = []
  if (!themes.some((t) => t.name === a.theme)) problems.push((t) => t.problems.noTheme(a.theme))
  const dark = a.mode === 'system' ? system.dark : a.mode === 'dark'
  const motion = asked.accessibility.motion
  let font = SYSTEM_FONT_FAMILY
  if (a.font !== SYSTEM_FONT) {
    if (installed(a.font)) font = `"${a.font.replace(/"/g, '')}", ${SYSTEM_FONT_FAMILY}`
    else problems.push((t) => t.problems.noFont(a.font))
  }
  const radii = Object.fromEntries(ELEMENTS.map((el) => [el, radiusPx(DEFAULT_RADII[el], el)])) as Record<
    Element,
    number
  >
  const body = a.font_size
  return {
    look: {
      dark,
      contrast: contrastOf(asked, system),
      reducedMotion: motion === 'system' ? system.reducedMotion : motion === 'reduced',
      colors: colorsOf(asked, themes, system),
      font,
      body,
      prompt: Math.round(body * 1.2),
      small: body * 0.88,
      radii,
    },
    problems,
  }
}

/** The look as CSS variables, for a window's root element: Pico's own (`--pico-*`, `--r-*`) and
 * shadcn's tokens made from them, so its components follow the theme, font and corners. */
export function cssVariables(l: Look): Record<string, string> {
  const c = l.colors
  const vars: Record<string, string> = {
    '--font': l.font,
    '--body': `${l.body}px`,
    // How much bigger than the default text size (13.5) it is: what icons, sized in points, grow by.
    '--scale': String(l.body / 13.5),
    '--prompt': `${l.prompt}px`,
    '--small': `${l.small}px`,
    'color-scheme': l.dark ? 'dark' : 'light',
    '--background': c.panel,
    '--foreground': c.text,
    '--card': c.panel,
    '--card-foreground': c.text,
    '--popover': c.panel,
    '--popover-foreground': c.text,
    '--primary': c.accent,
    '--primary-foreground': c.panel,
    '--secondary': c.raised,
    '--secondary-foreground': c.text,
    '--muted': c.selected,
    '--muted-foreground': c.muted,
    '--accent': c.selected,
    '--accent-foreground': c.text,
    '--destructive': c.red,
    '--border': c.border,
    '--input': c.border_strong,
    '--ring': c.accent,
  }
  for (const [k, v] of Object.entries(c)) vars[`--pico-${k.replaceAll('_', '-')}`] = v
  // What shadows are made of, each at its own strength: in light, the theme's ink (tinted as the
  // theme is); in dark, black, the only colour darker than its grounds.
  vars['--pico-shadow'] = l.dark ? '#000000' : c.text
  for (const [el, r] of Object.entries(l.radii)) vars[`--r-${el}`] = `${r}px`
  return vars
}
