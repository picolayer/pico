import { describe, expect, it } from 'vitest'
import { defaults } from '../src/shared/config'
import { messages } from '../src/shared/i18n'
import { legible } from '../src/shared/legible'
import { type System, cssVariables, look } from '../src/shared/look'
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
      { name: 'string', text: 'dark = "x"\n' },
    ])
    expect(themes.map((t) => t.name)).toEqual(['pico', 'graphite', 'indigo', 'ink', 'paper', 'nord'])
    expect(problems.map((said) => said(messages('en')))).toEqual([
      'themes/bad.toml: accent = "pink" isn\'t a colour: use #rrggbb or #rrggbbaa',
      'themes/orphan.toml: no theme "nope" to start from',
      'themes/string.toml: dark should be a table, [dark]',
    ])
  })
})

describe('the look', () => {
  const themes = builtIn()
  type Asked = Parameters<typeof look>[0]
  const asked = (
    appearance: Partial<Asked['appearance']> = {},
    accessibility: Partial<Asked['accessibility']> = {},
  ) => ({
    appearance: { ...defaults().appearance, ...appearance },
    accessibility: { ...defaults().accessibility, ...accessibility },
  })
  const system = (said: Partial<System> = {}): System => ({
    dark: false,
    moreContrast: false,
    reducedMotion: false,
    ...said,
  })

  it('follows the theme and mode, and the system when the mode is system, drawn legibly', () => {
    const indigoLight = asked({ theme: 'indigo', mode: 'light' })
    expect(look(indigoLight, themes, system({ dark: true }), () => true).look.colors).toEqual(
      legible(themes[2].light, 'standard', 'typical'),
    )
    expect(look(asked(), themes, system({ dark: true }), () => true).look.dark).toBe(true)
  })

  it("follows macOS's Increase Contrast and Reduce Motion unless told otherwise", () => {
    const said = system({ moreContrast: true, reducedMotion: true })
    expect(look(asked(), themes, said, () => true).look).toMatchObject({ contrast: 'more', reducedMotion: true })
    const own = asked({}, { contrast: 'standard', motion: 'full' })
    expect(look(own, themes, said, () => true).look).toMatchObject({ contrast: 'standard', reducedMotion: false })
    const more = asked({}, { contrast: 'more', motion: 'reduced', color_vision: 'red-green' })
    expect(look(more, themes, system(), () => true).look).toMatchObject({ contrast: 'more', reducedMotion: true })
    expect(look(more, themes, system(), () => true).look.colors).toEqual(legible(themes[0].light, 'more', 'red-green'))
  })

  it('falls back to pico and the system font, and says so', () => {
    const { look: l, problems } = look(asked({ theme: 'nope', font: 'Nope Sans' }), themes, system(), () => false)
    expect(l.colors).toEqual(legible(themes[0].light, 'standard', 'typical'))
    expect(l.font).toContain('system-ui')
    expect(problems.map((said) => said(messages('en')))).toEqual([
      'no theme "nope": using pico',
      'the font "Nope Sans" isn\'t installed: using the system font',
    ])
  })

  it('sizes the prompt and small text from the text size, and gives CSS variables', () => {
    const { look: l } = look(asked({ font_size: 15 }), themes, system(), () => true)
    expect([l.body, l.prompt, l.small]).toEqual([15, 18, 13.2])
    const v = cssVariables(l)
    expect(v['--pico-border-strong']).toBe(l.colors.border_strong)
    expect(v['--primary']).toBe(l.colors.accent)
    expect(v['--r-window']).toBe('14px')
  })

  it("makes shadows of the theme's ink in light, and of black in dark", () => {
    const light = look(asked({ mode: 'light' }), themes, system(), () => true).look
    const dark = look(asked({ mode: 'dark' }), themes, system(), () => true).look
    expect(cssVariables(light)['--pico-shadow']).toBe(light.colors.text)
    expect(cssVariables(dark)['--pico-shadow']).toBe('#000000')
  })
})
