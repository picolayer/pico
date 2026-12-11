import { describe, expect, it } from 'vitest'
import { parse, template } from '../src/shared/config'
import { set } from '../src/shared/edit'

const start = template('alt+shift+space')

describe('changing one setting in config.toml', () => {
  it('changes the line and keeps every comment and the other settings', () => {
    const after = set(set(start, { kind: 'dockIcon', value: false }), { kind: 'theme', value: 'indigo' })
    expect(after).toContain('# Pico in the Dock.\ndock_icon = false')
    expect(after).toContain('theme = "indigo"')
    expect(after.split('\n').length).toBe(start.split('\n').length)
    const c = parse(after)
    expect([c.app.dock_icon, c.appearance.theme, c.app.hotkey]).toEqual([false, 'indigo', 'alt+shift+space'])
  })

  it("adds a setting the file leaves out to its table, and a table that isn't there", () => {
    const noUpdates = start.slice(0, start.indexOf('[updates]'))
    const after = set(set(noUpdates, { kind: 'automaticUpdates', value: false }), { kind: 'fontSize', value: 15 })
    expect(after).toContain('[updates]\nautomatic = false')
    expect(parse(after).updates.automatic).toBe(false)
    expect(parse(set('[app]\n', { kind: 'font', value: 'Menlo' })).appearance.font).toBe('Menlo')
  })

  it('writes numbers, strings and pills as TOML, keeping a comment on the same line', () => {
    const text = '[appearance]\nfont_size = 13 # small\n'
    expect(set(text, { kind: 'fontSize', value: 14.5 })).toBe('[appearance]\nfont_size = 14.5 # small\n')
    expect(set('', { kind: 'hotkey', value: 'cmd+"x"' })).toBe('[app]\nhotkey = "cmd+\\"x\\""\n')
  })

  it('sets the view in a file written before it existed', () => {
    const before = start.replace(/# What the hotkey opens[^\n]*\n#[^\n]*\nview = [^\n]*\n/, '')
    expect(before).not.toContain('view =')
    const after = set(before, { kind: 'view', value: 'window' })
    expect(parse(after).app.view).toBe('window')
    expect(set(after, { kind: 'view', value: 'island' })).toContain('view = "island"')
  })

  it('writes into an empty file', () => {
    expect(parse(set('', { kind: 'automaticUpdates', value: false })).updates.automatic).toBe(false)
  })

  it("refuses a value that isn't the setting's kind, so a window can't write anything else into the file", () => {
    const sneaky = ['true\n[updates]\nautomatic = false'] as unknown as boolean
    expect(() => set(start, { kind: 'dockIcon', value: sneaky })).toThrow(/isn't a setting's value/)
  })
})

describe('how cards look, in config.toml', () => {
  it('writes the parts a card shows as a list, into [inbox.cards], added if the file has none', () => {
    const before = start.slice(0, start.indexOf('[inbox.cards]'))
    const after = set(before, { kind: 'cardParts', value: ['priority', 'title', 'age'] })
    expect(after).toContain('[inbox.cards]\nshow = ["priority", "title", "age"]\n')
    expect(parse(after).inbox.cards.show).toEqual(['priority', 'title', 'age'])
    expect(set(start, { kind: 'cardParts', value: ['title'] })).toContain('\nshow = ["title"]\n')
  })

  it("sets each type's icon, and all of how cards look at once, keeping the comments", () => {
    const icons = set(set(start, { kind: 'cardIcon', type: 'choice', value: 'scale' }), {
      kind: 'cardIcon',
      type: 'note',
      value: 'info',
    })
    expect(parse(icons).inbox.cards).toMatchObject({ decision_icon: 'scale', note_icon: 'info' })
    const back = set(icons, { kind: 'cardLook', value: parse(start).inbox.cards })
    expect(back).toBe(start)
  })

  it('refuses a list of anything but names', () => {
    const sneaky = [1, 2] as unknown as ['title']
    expect(() => set(start, { kind: 'cardParts', value: sneaky })).toThrow(/isn't a list of names/)
  })
})

describe('accessibility, in config.toml', () => {
  it('writes contrast, colour vision and motion into [accessibility], keeping its comments', () => {
    const after = [
      { kind: 'contrast', value: 'more' },
      { kind: 'colorVision', value: 'blue-yellow' },
      { kind: 'motion', value: 'reduced' },
    ].reduce((text, s) => set(text, s as Parameters<typeof set>[1]), start)
    expect(parse(after).accessibility).toEqual({ contrast: 'more', color_vision: 'blue-yellow', motion: 'reduced' })
    expect(after).toContain('# Motion: system')
    expect(after.split('\n').length).toBe(start.split('\n').length)
  })
})

describe('a setting written over several lines', () => {
  it('is changed whole, keeping the comment after it', () => {
    const text =
      '[inbox.snooze]\n# What a menu offers.\noptions = [\n  "in 15 minutes", # soon\n  "tomorrow at 09:00",\n] # mine\nother = 1\n'
    const after = set(text.replace('other = 1\n', ''), {
      kind: 'snoozeOptions',
      value: [{ kind: 'in', amount: 5, unit: 'minutes' }],
    })
    expect(after).toBe('[inbox.snooze]\n# What a menu offers.\noptions = ["in 5 minutes"] # mine\n')
    expect(parse(after).inbox.snooze.options).toEqual([{ kind: 'in', amount: 5, unit: 'minutes' }])
  })
})
