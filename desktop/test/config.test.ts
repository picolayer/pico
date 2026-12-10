import { describe, expect, it } from 'vitest'
import { ConfigError, defaults, parse, radiusOf, radiusPx, stepRadius, template } from '../src/shared/config'

describe('config.toml', () => {
  it('reads back the file Pico writes as the defaults, with the hotkey it was given', () => {
    const c = parse(template('alt+shift+space'))
    expect(c).toEqual({ ...defaults(), app: { ...defaults().app, hotkey: 'alt+shift+space' } })
  })

  it('keeps the defaults for what a file leaves out', () => {
    const c = parse('[app]\ndock_icon = false\n')
    expect(c.app.dock_icon).toBe(false)
    expect(c.app.menu_bar_icon).toBe(true)
    expect(c.appearance).toEqual(defaults().appearance)
  })

  it('says which setting is misspelt, so a typo never silently does nothing', () => {
    expect(() => parse('[app]\ndock_ikon = false\n')).toThrow(/dock_ikon/)
    expect(() => parse('[apperance]\n')).toThrow(/apperance/)
    expect(() => parse('[appearance.radii]\nbutton = 3\n')).toThrow(/button/)
  })

  it('reads corners as points, "full" or "square", for everything or one element', () => {
    const a = parse('[appearance]\nradius = 6\n[appearance.radii]\nrow = 0\nbadge = "full"\nwindow = 12.5\n').appearance
    expect(a.radius).toBe(6)
    expect(a.radii).toEqual({ row: 0, badge: 'full', window: 12.5 })
    expect(parse('[appearance]\nradius = "square"\n').appearance.radius).toBe(0)
    expect(() => parse('[appearance]\nradius = -2\n')).toThrow(ConfigError)
    expect(() => parse('[appearance]\nradius = "round"\n')).toThrow(/"full"/)
  })

  it('keeps the text size between 10 and 24 points', () => {
    expect(() => parse('[appearance]\nfont_size = 8\n')).toThrow(/10 to 24/)
    expect(parse('[appearance]\nfont_size = 15\n').appearance.font_size).toBe(15)
  })

  it("gives an element its own radius, else everyone's, else its default", () => {
    const a = parse('[appearance]\nradius = 4\n[appearance.radii]\nbadge = 2\n').appearance
    expect(radiusOf(a, 'badge')).toBe(2)
    expect(radiusOf(a, 'row')).toBe(4)
    expect(radiusOf(defaults().appearance, 'badge')).toBe('full')
  })

  it('makes one-line things pills at full, and stops the panel and boxes at 24 points', () => {
    expect(radiusPx('full', 'row')).toBeGreaterThan(1000)
    expect(radiusPx('full', 'window')).toBe(24)
    expect(radiusPx('full', 'group')).toBe(24)
    expect(radiusPx(6, 'window')).toBe(6)
  })

  it('steps corners towards square or pill from wherever they are', () => {
    expect(stepRadius(14, false)).toBe(12)
    expect(stepRadius(14, true)).toBe(16)
    expect(stepRadius(13, true)).toBe(14)
    expect(stepRadius(13, false)).toBe(12)
    expect(stepRadius(24, true)).toBe('full')
    expect(stepRadius('full', false)).toBe(24)
    expect(stepRadius('full', true)).toBe('full')
    expect(stepRadius(0, false)).toBe(0)
  })
})
