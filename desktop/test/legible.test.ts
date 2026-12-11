import { describe, expect, it } from 'vitest'
import { contrast, distance, oklch, simulate } from '../src/shared/color'
import { CONTRAST_LEVELS, TARGETS, VISIONS, legible, lift } from '../src/shared/legible'
import { builtIn } from '../src/shared/themes'

const SURFACES = ['bg', 'panel', 'raised', 'selected'] as const
const TEXT = ['text', 'muted', 'dim', 'red', 'accent'] as const
const every = builtIn().flatMap((t) =>
  (['dark', 'light'] as const).flatMap((mode) =>
    CONTRAST_LEVELS.flatMap((level) =>
      VISIONS.map((vision) => ({ name: `${t.name} ${mode}`, colors: t[mode], level, vision })),
    ),
  ),
)

describe('every theme, drawn legibly', () => {
  it('has text as clear as WCAG asks on everything it sits on: AA, or AAA with more contrast', () => {
    const short = every.flatMap(({ name, colors, level, vision }) => {
      const c = legible(colors, level, vision)
      return TEXT.flatMap((fg) =>
        SURFACES.filter((s) => contrast(c[fg], c[s]) < TARGETS[level].text).map(
          (s) => `${name} ${level} ${vision}: ${fg} on ${s} is ${contrast(c[fg], c[s]).toFixed(2)}`,
        ),
      )
    })
    expect(short).toEqual([])
  })

  it('has lines and edges 3:1 against the panel with more contrast', () => {
    const short = every
      .filter((x) => x.level === 'more')
      .flatMap(({ name, colors, level, vision }) => {
        const c = legible(colors, level, vision)
        return (['border', 'border_strong'] as const)
          .filter((b) => contrast(c[b], c.panel) < TARGETS.more.line)
          .map((b) => `${name} ${vision}: ${b} is ${contrast(c[b], c.panel).toFixed(2)}`)
      })
    expect(short).toEqual([])
  })

  it('keeps faint text fainter than muted, and muted fainter than text, on the panel', () => {
    for (const { colors, level, vision } of every) {
      const c = legible(colors, level, vision)
      expect(contrast(c.muted, c.panel)).toBeGreaterThanOrEqual(contrast(c.dim, c.panel) - 0.01)
      expect(contrast(c.text, c.panel)).toBeGreaterThanOrEqual(contrast(c.muted, c.panel) - 0.01)
    }
  })

  it('keeps red and the accent far apart for the colour blindness it is drawn for', () => {
    const seen = { 'red-green': ['protanopia', 'deuteranopia'], 'blue-yellow': ['tritanopia'] } as const
    const close = every
      .filter((x) => x.vision !== 'typical')
      .flatMap(({ name, colors, level, vision }) => {
        const c = legible(colors, level, vision)
        return seen[vision as keyof typeof seen]
          .filter((k) => distance(simulate(c.red, k), simulate(c.accent, k)) < 0.15)
          .map(
            (k) =>
              `${name} ${level} ${vision}: red and accent ${distance(simulate(c.red, k), simulate(c.accent, k)).toFixed(2)} apart for ${k}`,
          )
      })
    expect(close).toEqual([])
  })

  it('changes a colour only in lightness, and only if it must; a clear theme stays as it is', () => {
    const pico = builtIn()[0]
    const c = legible(pico.dark, 'standard', 'typical')
    const { text, muted, red, accent, panel } = pico.dark
    expect([c.text, c.muted, c.red, c.accent, c.panel]).toEqual([text, muted, red, accent, panel])
    // Pico's light red is a little dark for AA on its grey: darker still, as red as it was.
    const light = legible(pico.light, 'standard', 'typical')
    expect(light.red).not.toBe(pico.light.red)
    expect(Math.abs(oklch(light.red).h - oklch(pico.light.red).h)).toBeLessThan(2)
    expect(lift('#ffffff', ['#000000'], 7)).toBe('#ffffff')
    expect(contrast(lift('#777777', ['#ffffff'], 7), '#ffffff')).toBeGreaterThanOrEqual(7)
  })
})
