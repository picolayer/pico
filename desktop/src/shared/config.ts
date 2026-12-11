// Your settings, in config.toml beside the hub's files. A setting left out keeps its default; a
// misspelt one is an error, so a typo never silently does nothing.

import { parse as parseToml } from 'smol-toml'
import { LANGUAGES, SaidError } from './i18n'
import { CARD_ICONS, CARD_PARTS, type CardLook, type CardPart, defaultCardLook } from './cards'
import { MAX_OPTIONS, type SnoozeOption, defaultSnoozeOptions, parseSnooze, snoozeText } from './snooze'
import { VISIONS, type Vision } from './legible'

export type Mode = 'system' | 'light' | 'dark'
export const MODES: Mode[] = ['system', 'light', 'dark']

/** What the hotkey opens: the spotlight panel in the middle of the screen, a full window, or the
 * island, which opens out of the notch. One at a time. */
export type SurfaceName = 'spotlight' | 'window' | 'island'
export const SURFACES: SurfaceName[] = ['spotlight', 'window', 'island']

/** How the island opens from the notch, besides the hotkey: the pointer resting on it, or a click. */
export type IslandOpens = 'hover' | 'click'
export const ISLAND_OPENS: IslandOpens[] = ['hover', 'click']

/** What stands where the notch would be, on a screen without one: a notch, a pill, or nothing
 * until the pointer touches the top of the screen there. */
export type NoNotch = 'notch' | 'pill' | 'nothing'
export const NO_NOTCH: NoNotch[] = ['notch', 'pill', 'nothing']

/** How much contrast: as macOS's Increase Contrast says, WCAG AA (standard) or AAA (more). */
export type Contrast = 'system' | 'standard' | 'more'
export const CONTRASTS: Contrast[] = ['system', 'standard', 'more']

/** How much moves: as macOS's Reduce Motion says, all of it, or only what tells you something. */
export type Motion = 'system' | 'full' | 'reduced'
export const MOTIONS: Motion[] = ['system', 'full', 'reduced']

/** A corner radius: points (0 is square), or "full", a pill. */
export type Radius = number | 'full'

export type Element = 'window' | 'group' | 'row' | 'control' | 'badge'
export const ELEMENTS: Element[] = ['window', 'group', 'row', 'control', 'badge']

/** Each element's corner radius (not a setting: the defaults look right; per-element corners can
 * come back if they're ever needed). */
export const DEFAULT_RADII: Record<Element, Radius> = { window: 14, group: 10, row: 8, control: 8, badge: 'full' }

/** How round "full" makes an element that holds more than a line: a pill shape would bulge. */
const ROUNDEST_BOX = 24
const holdsLines = (el: Element) => el === 'window' || el === 'group'

export const SYSTEM_FONT = 'system'
export const FONT_SIZES = { min: 10, max: 24 }

export interface Config {
  app: {
    view: SurfaceName
    island_opens: IslandOpens
    without_notch: NoNotch
    hotkey: string
    dock_icon: boolean
    menu_bar_icon: boolean
    /** A language Pico speaks, by its tag (i18n's LANGUAGES), or "system": macOS's own. */
    language: string
  }
  appearance: {
    theme: string
    mode: Mode
    font: string
    font_size: number
  }
  updates: { automatic: boolean }
  inbox: { cards: CardLook; snooze: { options: SnoozeOption[] } }
  accessibility: { contrast: Contrast; color_vision: Vision; motion: Motion }
  developer: { enabled: boolean }
}

export const defaults = (): Config => ({
  app: {
    view: 'spotlight',
    island_opens: 'hover',
    without_notch: 'pill',
    hotkey: 'alt+space',
    dock_icon: true,
    menu_bar_icon: true,
    language: 'system',
  },
  appearance: { theme: 'pico', mode: 'system', font: SYSTEM_FONT, font_size: 13.5 },
  updates: { automatic: true },
  inbox: { cards: defaultCardLook(), snooze: { options: defaultSnoozeOptions() } },
  accessibility: { contrast: 'system', color_vision: 'typical', motion: 'system' },
  developer: { enabled: false },
})

/** What's wrong with config.toml, said in any language. */
export class ConfigError extends SaidError {}

/** The radius in CSS pixels: "full" is a pill for one-line things, and stops boxes at ROUNDEST_BOX. */
export function radiusPx(r: Radius, el: Element): number {
  if (r !== 'full') return r
  return holdsLines(el) ? ROUNDEST_BOX : 9999
}

/** Each table and its settings; a dotted name is a table in a table, as `[inbox.cards]`. */
const SECTIONS: Record<string, string[]> = {
  app: ['view', 'island_opens', 'without_notch', 'hotkey', 'dock_icon', 'menu_bar_icon', 'language'],
  appearance: ['theme', 'mode', 'font', 'font_size'],
  updates: ['automatic'],
  'inbox.cards': ['show', 'decision_icon', 'note_icon'],
  'inbox.snooze': ['options'],
  accessibility: ['contrast', 'color_vision', 'motion'],
  developer: ['enabled'],
}

const isTable = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v)

/** The tables in `raw` by their dotted names, each a table of settings; a table holding only
 * tables (as `[inbox]` does) stands for those. */
function tables(raw: Record<string, unknown>): [string, Record<string, unknown>][] {
  const out: [string, Record<string, unknown>][] = []
  for (const [name, value] of Object.entries(raw)) {
    const inner = Object.keys(SECTIONS).filter((s) => s.startsWith(`${name}.`))
    if (!SECTIONS[name] && inner.length === 0) {
      throw new ConfigError((t) =>
        t.problems.noTable(
          name,
          Object.keys(SECTIONS).map((s) => `[${s}]`),
        ),
      )
    }
    if (!isTable(value)) throw new ConfigError((t) => t.problems.notTable(name))
    if (SECTIONS[name]) {
      out.push([name, value])
      continue
    }
    for (const [key, v] of Object.entries(value)) {
      const full = `${name}.${key}`
      if (!SECTIONS[full])
        throw new ConfigError((t) =>
          t.problems.noKey(
            name,
            key,
            inner.map((s) => `[${s}]`),
          ),
        )
      if (!isTable(v)) throw new ConfigError((t) => t.problems.notTable(full))
      out.push([full, v])
    }
  }
  return out
}

/** What a card shows, in order: known parts, each once, the title among them. */
function parts(v: unknown, where: string): CardPart[] {
  if (!Array.isArray(v)) throw new ConfigError((t) => t.problems.notList(where))
  const out = v.map((p, i) => oneOf(p, CARD_PARTS, `${where}[${i}]`))
  const twice = out.find((p, i) => out.indexOf(p) !== i)
  if (twice) throw new ConfigError((t) => t.problems.twice(where, twice))
  if (!out.includes('title')) throw new ConfigError((t) => t.problems.needsTitle(where))
  return out
}

/** The times a snooze menu offers, each as `snoozeText` writes it, at most MAX_OPTIONS. */
function snoozeOptions(v: unknown, where: string): SnoozeOption[] {
  if (!Array.isArray(v)) throw new ConfigError((t) => t.problems.notList(where))
  if (v.length > MAX_OPTIONS) throw new ConfigError((t) => t.problems.tooMany(where, MAX_OPTIONS))
  return v.map((s, i) => {
    const text = check(s, 'string', `${where}[${i}]`)
    const option = parseSnooze(text)
    if (!option) throw new ConfigError((t) => t.problems.notSnooze(`${where}[${i}]`, text))
    return option
  })
}

interface Kinds {
  string: string
  boolean: boolean
  number: number
}

function check<K extends keyof Kinds>(v: unknown, kind: K, where: string): Kinds[K] {
  if (typeof v !== kind) throw new ConfigError((t) => t.problems.notKind(where, kind, JSON.stringify(v)))
  return v as Kinds[K]
}

/** `v`, if it's one of `values`. */
function oneOf<T extends string>(v: unknown, values: readonly T[], where: string): T {
  const s = check(v, 'string', where)
  const found = values.find((x) => x === s)
  if (found === undefined) {
    throw new ConfigError((t) => t.problems.notOneOf(where, s, [...values]))
  }
  return found
}

/** The settings in `text`, or why they can't be used. */
export function parse(text: string): Config {
  let raw: Record<string, unknown>
  try {
    raw = parseToml(text) as Record<string, unknown>
  } catch (e) {
    const detail = e instanceof Error ? e.message.split('\n')[0] : String(e)
    throw new ConfigError((t) => t.problems.notToml(detail))
  }
  const c = defaults()
  for (const [section, table] of tables(raw)) {
    const keys = SECTIONS[section]
    for (const [key, v] of Object.entries(table)) {
      if (!keys.includes(key)) throw new ConfigError((t) => t.problems.noKey(section, key, keys))
      const where = `${section}.${key}`
      switch (where) {
        case 'app.hotkey':
          c.app.hotkey = check(v, 'string', where)
          break
        case 'app.dock_icon':
          c.app.dock_icon = check(v, 'boolean', where)
          break
        case 'app.menu_bar_icon':
          c.app.menu_bar_icon = check(v, 'boolean', where)
          break
        case 'app.language':
          c.app.language = check(v, 'string', where)
          break
        case 'appearance.theme':
          c.appearance.theme = check(v, 'string', where)
          break
        case 'appearance.font':
          c.appearance.font = check(v, 'string', where)
          break
        case 'appearance.font_size':
          c.appearance.font_size = check(v, 'number', where)
          break
        case 'updates.automatic':
          c.updates.automatic = check(v, 'boolean', where)
          break
        case 'developer.enabled':
          c.developer.enabled = check(v, 'boolean', where)
          break
        case 'app.view':
          c.app.view = oneOf(v, SURFACES, where)
          break
        case 'app.island_opens':
          c.app.island_opens = oneOf(v, ISLAND_OPENS, where)
          break
        case 'app.without_notch':
          c.app.without_notch = oneOf(v, NO_NOTCH, where)
          break
        case 'appearance.mode':
          c.appearance.mode = oneOf(v, MODES, where)
          break
        case 'accessibility.contrast':
          c.accessibility.contrast = oneOf(v, CONTRASTS, where)
          break
        case 'accessibility.color_vision':
          c.accessibility.color_vision = oneOf(v, VISIONS, where)
          break
        case 'accessibility.motion':
          c.accessibility.motion = oneOf(v, MOTIONS, where)
          break
        case 'inbox.cards.show':
          c.inbox.cards.show = parts(v, where)
          break
        case 'inbox.cards.decision_icon':
          c.inbox.cards.decision_icon = oneOf(v, CARD_ICONS, where)
          break
        case 'inbox.cards.note_icon':
          c.inbox.cards.note_icon = oneOf(v, CARD_ICONS, where)
          break
        case 'inbox.snooze.options':
          c.inbox.snooze.options = snoozeOptions(v, where)
          break
      }
    }
  }
  const size = c.appearance.font_size
  if (size < FONT_SIZES.min || size > FONT_SIZES.max) {
    throw new ConfigError((t) => t.problems.fontSize(size, FONT_SIZES.min, FONT_SIZES.max))
  }
  return c
}

/** The file written the first time, every setting with what it does. */
export function template(hotkey: string): string {
  const d = defaults()
  return `# Pico's settings. Edit and save, or use Settings (⌘,): changes apply at once.

[app]
# What the hotkey opens: spotlight (a panel in the middle of the screen), window (a full window)
# or island (out of the notch, at the top of the screen).
view = "${d.app.view}"
# How the island opens from the notch, besides the hotkey: hover (the pointer resting on it) or click.
island_opens = "${d.app.island_opens}"
# On a screen without a notch, what stands where it would be: notch, pill, or nothing (until the
# pointer touches the top of the screen there).
without_notch = "${d.app.without_notch}"
# The key that opens Pico: modifiers (cmd, ctrl, alt, shift) and a key, joined with +.
hotkey = "${hotkey}"
# Pico in the Dock.
dock_icon = ${d.app.dock_icon}
# Pico in the menu bar.
menu_bar_icon = ${d.app.menu_bar_icon}
# The language Pico speaks: system (the first of macOS's preferred languages Pico has), or one
# of ${LANGUAGES.join(', ')}.
language = "${d.app.language}"

[appearance]
# pico, graphite, indigo, ink, paper or nord; or a theme of yours in themes/<name>.toml.
theme = "${d.appearance.theme}"
# system, light or dark.
mode = "${d.appearance.mode}"
# A font family installed on this Mac, or "system".
font = "${d.appearance.font}"
# Ordinary text, in points (${FONT_SIZES.min} to ${FONT_SIZES.max}); the prompt and small text follow from it.
font_size = ${d.appearance.font_size}

[updates]
# Look for a new version every few hours and download it in the background; it's installed
# when you restart Pico.
automatic = ${d.updates.automatic}

[accessibility]
# Contrast: system (as macOS's Increase Contrast says), standard (text as clear as WCAG AA asks)
# or more (as WCAG AAA asks, with clearer lines and edges). Every theme follows it.
contrast = "${d.accessibility.contrast}"
# Colours drawn for colour vision: typical, red-green (protanopia, deuteranopia) or blue-yellow
# (tritanopia). Red and the accent then stay far apart for it, in every theme.
color_vision = "${d.accessibility.color_vision}"
# Motion: system (as macOS's Reduce Motion says), full or reduced (nothing moves just to move).
motion = "${d.accessibility.motion}"

[inbox.cards]
# What a card shows, left to right: ${CARD_PARTS.join(', ')}. Leave one out and it
# doesn't show; the title always does.
show = [${d.inbox.cards.show.map((p) => `"${p}"`).join(', ')}]
# Each type's icon, by its name in Lucide (lucide.dev/icons): one of those Settings offers.
decision_icon = "${d.inbox.cards.decision_icon}"
note_icon = "${d.inbox.cards.note_icon}"

[inbox.snooze]
# What a snooze menu offers, listed soonest first: "in" an amount of minutes, hours, days or weeks,
# or today, tomorrow or a weekday (the next one after today) "at" a time of day, 24-hour. At most
# ${MAX_OPTIONS}; Indefinitely and Custom… are always there.
options = [${d.inbox.snooze.options.map((o) => `"${snoozeText(o)}"`).join(', ')}]

[developer]
# Developer mode: each card and row shows its id (c34: the card hub.db's event 34 put up), Pico
# keeps a log of what it does (developer/telemetry.jsonl), and cards take feedback for going over
# later (developer/feedback.jsonl), never read by Pico's lead. All of it stays on this Mac.
enabled = ${d.developer.enabled}
`
}
