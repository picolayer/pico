import { describe, expect, it } from 'vitest'
import { defaults } from '../src/shared/config'
import { cssVariables, look } from '../src/shared/look'
import { builtIn, withFiles } from '../src/shared/themes'

describe('themes', () => {
  it('come as pico, graphite, indigo, ink, paper and nord, each light and dark', () => {
    expect(builtIn().map((t) => t.name)).toEqual(['pico', 'graphite', 'indigo', 'ink', 'paper', 'nord'])
    expect(builtIn()[0].light.panel).toBe('#ffffff')
  })

  it('include Nord in its official colours', () => {
    const nord = builtIn().find((t) => t.name === 'nord')
    expect([nord?.dark.bg, nord?.dark.text, nord?.dark.accent, nord?.dark.red]).toEqual([
      '#2e3440',
      '#eceff4',
      '#88c0d0',
      '#bf616a',
    ])
    expect([nord?.light.panel, nord?.light.text, nord?.light.accent]).toEqual(['#eceff4', '#2e3440', '#5e81ac'])
  })

  it('of yours start from a base and change only the colours named', () => {
    const { themes, problems } = withFiles([{ name: 'mine', text: 'base = "indigo"\n[dark]\naccent = "#ff00ff"\n' }])
    const mine = themes.find((t) => t.name === 'mine')
    expect(problems).toEqual([])
    expect(mine?.dark.accent).toBe('#ff00ff')
    expect(mine?.dark.panel).toBe(builtIn()[2].dark.panel)
    expect(mine?.light).toEqual(builtIn()[2].light)
  })

  it("that can't be read are left out, and say why", () => {
    const { themes, problems } = withFiles([
      { name: 'bad', text: '[dark]\naccent = "pink"\n' },
      { name: 'orphan', text: 'base = "nope"\n' },
    ])
    expect(themes.map((t) => t.name)).toEqual(['pico', 'graphite', 'indigo', 'ink', 'paper', 'nord'])
    expect(problems).toEqual([
      'themes/bad.toml: accent = "pink" isn\'t a colour: use #rrggbb or #rrggbbaa',
      'themes/orphan.toml: no theme "nope" to start from',
    ])
  })
})

describe('the look', () => {
  const themes = builtIn()

  it('follows the theme and mode, and the system when the mode is system', () => {
    const indigoLight = { ...defaults().appearance, theme: 'indigo', mode: 'light' as const }
    expect(look(indigoLight, themes, true, () => true).look.colors).toEqual(themes[2].light)
    expect(look(defaults().appearance, themes, true, () => true).look.dark).toBe(true)
  })

  it('falls back to pico and the system font, and says so', () => {
    const a = { ...defaults().appearance, theme: 'nope', font: 'Nope Sans' }
    const { look: l, problems } = look(a, themes, false, () => false)
    expect(l.colors).toEqual(themes[0].light)
    expect(l.font).toContain('system-ui')
    expect(problems).toEqual([
      'no theme "nope": using pico',
      'the font "Nope Sans" isn\'t installed: using the system font',
    ])
  })

  it('sizes the prompt and small text from the text size, and gives CSS variables', () => {
    const { look: l } = look({ ...defaults().appearance, font_size: 15 }, themes, false, () => true)
    expect([l.body, l.prompt, l.small]).toEqual([15, 18, 13.2])
    const v = cssVariables(l)
    expect(v['--pico-border-strong']).toBe(themes[0].light.border_strong)
    expect(v['--primary']).toBe(themes[0].light.accent)
    expect(v['--r-window']).toBe('14px')
  })
})
