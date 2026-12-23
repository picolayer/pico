import { describe, expect, it } from 'vitest'
import { defaultCardLook } from '../src/shared/cards'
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
    expect(() => parse('[constructor]\n')).toThrow(/constructor.*\[app\]/)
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

  it("reads how cards look from [inbox.cards]: their parts in order, each type's icon", () => {
    expect(parse('').inbox.cards).toEqual(defaultCardLook())
    const c = parse('[inbox.cards]\nshow = ["age", "title"]\ndecision_icon = "scale"\n').inbox.cards
    expect(c).toEqual({ show: [['age', 'title']], decision_icon: 'scale', note_icon: 'scroll-text', people: 'avatar' })
    const lines = parse('[inbox.cards]\nshow = [["title"], ["project", "people"]]\n').inbox.cards.show
    expect(lines).toEqual([['title'], ['project', 'people']])
    // Spacers and spaces as often as you like; parts once.
    const spaced = parse('[inbox.cards]\nshow = ["spacer", "title", "space", "space", "spacer", "age"]\n').inbox.cards
    expect(spaced.show).toEqual([['spacer', 'title', 'space', 'space', 'spacer', 'age']])
    expect(parse('[inbox]\ncards = { note_icon = "info" }\n').inbox.cards.note_icon).toBe('info')
  })

  it('reads [inbox] with the tables in it', () => {
    const c = parse('[inbox]\ndictation = "whisper"\n[inbox.cards]\nshow = ["title"]\n').inbox
    expect(c.dictation).toBe('whisper')
    expect(c.cards.show).toEqual([['title']])
  })

  it("reads what's said of the agents' usage by the gear: used, unless left", () => {
    expect(parse('').inbox.usage).toBe('used')
    expect(parse('[inbox]\nusage = "left"\n').inbox.usage).toBe('left')
    expect(() => parse('[inbox]\nusage = "both"\n')).toThrow(/used or left/)
  })

  it('reads the scrollbars, in [appearance]: off unless said', () => {
    expect(parse('').appearance.scrollbars).toBe(false)
    expect(parse('[appearance]\nscrollbars = true\n').appearance.scrollbars).toBe(true)
    expect(() => parse('[appearance]\nscrollbars = "yes"\n')).toThrow(/appearance.scrollbars should be a boolean/)
    // Written by the template before it moved: ignored, so the file still reads.
    expect(parse('[inbox]\nscrollbar = true\n').appearance.scrollbars).toBe(false)
  })

  it('says what is wrong with how cards look', () => {
    expect(() => parse('[inbox.cards]\nshow = ["title", "colour"]\n')).toThrow(/show\[1\] is "colour"/)
    expect(() => parse('[inbox.cards]\nshow = ["title", "age", "age"]\n')).toThrow(/"age" twice/)
    expect(() => parse('[inbox.cards]\nshow = ["age"]\n')).toThrow(/needs "title"/)
    expect(() => parse('[inbox.cards]\nshow = [["title"], ["age"], ["refs"], ["people"]]\n')).toThrow(
      /show has more than 3/,
    )
    expect(() => parse('[inbox.cards]\nshow = [["title", "age"], ["age"]]\n')).toThrow(/"age" twice/)
    expect(() => parse('[inbox.cards]\nshow = "title"\n')).toThrow(/should be a list/)
    expect(() => parse('[inbox.cards]\nnote_icon = "unicorn"\n')).toThrow(/note_icon is "unicorn"/)
    expect(() => parse('[inbox.card]\nshow = ["title"]\n')).toThrow(
      /\[inbox\] has no "card" \(it has dictation, usage, \[inbox.cards\], \[inbox.snooze\]\)/,
    )
    expect(() => parse('[inbox]\nsort = "new"\n')).toThrow(/\[inbox\] has no "sort"/)
  })

  it('reads contrast, colour vision and motion from [accessibility], following macOS unless told', () => {
    expect(parse('').accessibility).toEqual({ contrast: 'system', color_vision: 'typical', motion: 'system' })
    const a = parse(
      '[accessibility]\ncontrast = "more"\ncolor_vision = "red-green"\nmotion = "reduced"\n',
    ).accessibility
    expect(a).toEqual({ contrast: 'more', color_vision: 'red-green', motion: 'reduced' })
    expect(() => parse('[accessibility]\ncontrast = "high"\n')).toThrow(/system, standard or more/)
    expect(() => parse('[accessibility]\ncolor_vision = "protanopia"\n')).toThrow(/typical, red-green or blue-yellow/)
    expect(() => parse('[accessibility]\nmotion = "none"\n')).toThrow(/system, full or reduced/)
  })
})
