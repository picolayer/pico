import { describe, expect, it } from 'vitest'
import { defaults, parse, radiusPx, template } from '../src/shared/config'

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
    expect(() => parse('[appearance]\nfont_sise = 3\n')).toThrow(/font_sise/)
  })

  it('opens the spotlight panel unless the view says window or island', () => {
    expect(parse('').app.view).toBe('spotlight')
    expect(parse('[app]\nview = "island"\n').app.view).toBe('island')
    expect(() => parse('[app]\nview = "notch"\n')).toThrow(/spotlight, window or island/)
  })

  it('opens the island on hover unless it says click', () => {
    expect(parse('').app.island_opens).toBe('hover')
    expect(parse('[app]\nisland_opens = "click"\n').app.island_opens).toBe('click')
    expect(() => parse('[app]\nisland_opens = "tap"\n')).toThrow(/hover or click/)
  })

  it('stands a pill where the notch would be, unless it says notch or nothing', () => {
    expect(parse('').app.without_notch).toBe('pill')
    expect(parse('[app]\nwithout_notch = "nothing"\n').app.without_notch).toBe('nothing')
    expect(() => parse('[app]\nwithout_notch = "dot"\n')).toThrow(/notch, pill or nothing/)
  })

  it('keeps the text size between 10 and 24 points', () => {
    expect(() => parse('[appearance]\nfont_size = 8\n')).toThrow(/10 to 24/)
    expect(parse('[appearance]\nfont_size = 15\n').appearance.font_size).toBe(15)
  })

  it('has no corner settings: the defaults look right', () => {
    expect(() => parse('[appearance]\nradius = 6\n')).toThrow(/radius/)
    expect(() => parse('[appearance.radii]\nrow = 0\n')).toThrow(/radii/)
  })

  it('makes one-line things pills at full, and stops the panel and boxes at 24 points', () => {
    expect(radiusPx('full', 'row')).toBeGreaterThan(1000)
    expect(radiusPx('full', 'window')).toBe(24)
    expect(radiusPx('full', 'group')).toBe(24)
    expect(radiusPx(6, 'window')).toBe(6)
  })
})
