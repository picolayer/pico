// What every window draws with now: the theme's colours for light or dark, the font and its
// sizes, and each element's corners. Windows apply it as CSS variables.

import { type Config, DEFAULT_RADII, ELEMENTS, type Element, SYSTEM_FONT, radiusPx } from './config'
import type { Colors, Theme } from './themes'

/** The system's own font, as CSS names it. */
export const SYSTEM_FONT_FAMILY = 'system-ui, -apple-system, BlinkMacSystemFont, sans-serif'

export interface Look {
  dark: boolean
  colors: Colors
  font: string
  body: number
  prompt: number
  small: number
  radii: Record<Element, number>
}

/** The look `a` asks for, with what couldn't be honoured (a theme or font that isn't there). */
export function look(
  a: Config['appearance'],
  themes: Theme[],
  systemDark: boolean,
  installed: (font: string) => boolean,
): { look: Look; problems: string[] } {
  const problems: string[] = []
  let theme = themes.find((t) => t.name === a.theme)
  if (!theme) {
    problems.push(`no theme "${a.theme}": using pico`)
    theme = themes[0]
  }
  const dark = a.mode === 'system' ? systemDark : a.mode === 'dark'
  let font = SYSTEM_FONT_FAMILY
  if (a.font !== SYSTEM_FONT) {
    if (installed(a.font)) font = `"${a.font.replace(/"/g, '')}", ${SYSTEM_FONT_FAMILY}`
    else problems.push(`the font "${a.font}" isn't installed: using the system font`)
  }
  const radii = Object.fromEntries(ELEMENTS.map((el) => [el, radiusPx(DEFAULT_RADII[el], el)])) as Record<
    Element,
    number
  >
  const body = a.font_size
  return {
    look: {
      dark,
      colors: dark ? theme.dark : theme.light,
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
  for (const [k, v] of Object.entries(c)) vars[`--pico-${k.replace('_', '-')}`] = v
  for (const [el, r] of Object.entries(l.radii)) vars[`--r-${el}`] = `${r}px`
  return vars
}
