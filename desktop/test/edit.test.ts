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

  it('adds a setting the file leaves out to its table, and a table that isn\'t there', () => {
    const after = set(set(start, { kind: 'radius', value: 6 }), { kind: 'elementRadius', element: 'badge', value: 'full' })
    const a = parse(after).appearance
    expect([a.radius, a.radii.badge]).toEqual([6, 'full'])
    expect(after).toContain('[appearance.radii]\nbadge = "full"')
  })

  it('removes a setting set back to its default', () => {
    const set6 = set(start, { kind: 'radius', value: 6 })
    expect(parse(set(set6, { kind: 'radius', value: null })).appearance.radius).toBeNull()
  })

  it('writes numbers, strings and pills as TOML, keeping a comment on the same line', () => {
    const text = '[appearance]\nfont_size = 13 # small\n'
    expect(set(text, { kind: 'fontSize', value: 14.5 })).toBe('[appearance]\nfont_size = 14.5 # small\n')
    expect(set('', { kind: 'hotkey', value: 'cmd+"x"' })).toBe('[app]\nhotkey = "cmd+\\"x\\""\n')
  })

  it('writes into an empty file', () => {
    expect(parse(set('', { kind: 'automaticUpdates', value: false })).updates.automatic).toBe(false)
  })
})
