// Pico's app icons (icons/art.ts) and the menu bar's Pico (icons/tray.ts).
import { expect, test } from 'vitest'
import {
  coloursOf, DEFAULT_ICON, DEVELOPER_ICON, ICON_ACCENTS, ICON_ACCENTS_DEEP, ICON_STYLE_IDS, iconColour, iconName, iconSvg, macIconSvg, picoSprite, POSES, type IconColour, type IconStyle,
} from './icons/art'
import { DONE_FOR, trayCells, trayPose, type TrayState } from './icons/tray'
import { ACCENTS } from './pico.svelte'

const every: [IconStyle, IconColour | null][] = ICON_STYLE_IDS.flatMap((s): [IconStyle, IconColour | null][] => (coloursOf(s).length ? coloursOf(s).map((c) => [s, c]) : [[s, null]]))

test('every style draws in every colour it takes, as SVG that parses', () => {
  expect(every.length).toBe(76)
  for (const [style, colour] of every) {
    for (const svg of [iconSvg(style, colour), macIconSvg(style, colour)]) {
      const doc = new DOMParser().parseFromString(svg, 'image/svg+xml')
      expect(doc.querySelector('parsererror'), `${style} ${colour}`).toBeNull()
      expect(doc.documentElement.getAttribute('viewBox')).toBe('0 0 1024 1024')
    }
  }
})

test("the icons' accents are the app's: bright for rings, the light theme's for tiles", () => {
  for (const [name, shade] of Object.entries(ACCENTS)) {
    expect(ICON_ACCENTS[name as keyof typeof ICON_ACCENTS]).toBe(shade.dark)
    expect(ICON_ACCENTS_DEEP[name as keyof typeof ICON_ACCENTS_DEEP]).toBe(shade.light)
  }
})

test("Pico's own icon is soft 3D in the accent; a developer build's is the blueprint", () => {
  expect(DEFAULT_ICON).toEqual({ style: 'soft-3d', colour: 'accent' })
  expect(DEVELOPER_ICON).toEqual({ style: 'blueprint-3d', colour: 'accent' })
  expect(iconName('soft-3d', iconColour('soft-3d', 'accent', 'teal'))).toBe('soft-3d-teal')
  expect(iconName('blueprint-3d', iconColour('blueprint-3d', 'accent', 'teal'))).toBe('blueprint-3d')
})

test('a colour a style can’t take falls back to the accent, then its first', () => {
  expect(iconColour('neon', 'accent', 'pink')).toBe('pink')
  expect(iconColour('neon', 'aurora', 'pink')).toBe('pink') // no gradients on the neon tube
  expect(iconColour('white-3d', 'aurora', 'pink')).toBe('aurora')
  expect(iconColour('soft-3d', 'white', 'lime')).toBe('white')
  expect(iconColour('metal', 'pink', 'teal')).toBeNull()
  const all: IconColour[] = ['teal', 'white', 'sunset']
  for (const c of all) expect(coloursOf('soft-3d').includes(iconColour('soft-3d', c, 'blue')!)).toBe(true)
})

test('the Mac draws the icon on its grid; the iPhone full bleed', () => {
  expect(macIconSvg('ring', 'teal')).toContain('<rect x="100" y="100" width="824" height="824" rx="185"/>')
  expect(iconSvg('ring', 'teal')).not.toContain('mac-face')
})

test('Pico the sprite: a ring with a face, broken open when blocked', () => {
  const ring = (cells: ReturnType<typeof picoSprite>) => cells.filter(([x, y]) => Math.hypot(x - 11.5, y - 11.5) > 8.4 && Math.hypot(x - 11.5, y - 11.5) <= 10.7).length
  expect(ring(picoSprite('blocked'))).toBeLessThan(ring(picoSprite('idle')))
  for (const pose of POSES) expect(picoSprite(pose, ICON_ACCENTS.pink).length).toBeGreaterThan(200)
})

const state = (s: Partial<TrayState> = {}): TrayState => ({ status: 'live', needsYou: 0, in_progress: [], blocked: [], done: [], pending: [], ...s })

test("the menu bar's Pico goes by the brief, the most pressing first", () => {
  const now = Date.parse('2026-12-08T12:00:00Z')
  const running = [{ status: 'running' }]
  expect(trayPose(state({ status: 'offline', needsYou: 2 }), now).pose).toBe('asleep')
  expect(trayPose(state({ needsYou: 1, blocked: [{}], in_progress: running }), now).pose).toBe('needs')
  expect(trayPose(state({ blocked: [{}], in_progress: running }), now).pose).toBe('blocked')
  expect(trayPose(state({ in_progress: running }), now).pose).toBe('working')
  expect(trayPose(state({ in_progress: [{ status: 'idle' }] }), now).pose).toBe('idle') // paused between turns
  expect(trayPose(state({ pending: [1] }), now).pose).toBe('working') // the lead thinking
  const finished = new Date(now - 60_000).toISOString()
  expect(trayPose(state({ done: [{ last_activity_at: finished }] }), now)).toEqual({ pose: 'done', until: now - 60_000 + DONE_FOR })
  expect(trayPose(state({ done: [{ last_activity_at: finished }] }), now + DONE_FOR).pose).toBe('idle')
})

test("the menu bar's poses read by shape: the star for needs you, the ring open when blocked, all dim asleep", () => {
  const at = (pose: Parameters<typeof trayCells>[0]) => new Set(trayCells(pose).map(([x, y]) => `${x},${y}`))
  expect(at('needs').has('16,0')).toBe(true)
  expect(at('idle').has('16,0')).toBe(false)
  expect(at('blocked').size).toBeLessThan(at('idle').size)
  expect(trayCells('asleep').every(([, , a]) => a === 0.4)).toBe(true)
  expect(trayCells('working', 0).some(([, , a]) => a < 1)).toBe(true)
})
