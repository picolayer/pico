// Your settings, in config.toml beside the hub's files. A setting left out keeps its default; a
// misspelt one is an error, so a typo never silently does nothing.

import { parse as parseToml } from 'smol-toml'
import { LANGUAGES, SaidError } from './i18n'
import {
  CARD_ICONS,
  CARD_PARTS,
  EXT_PART,
  type ExtPart,
  FILLERS,
  type CardLines,
  type CardLook,
  MAX_LINES,
  PEOPLE_STYLES,
  defaultCardLook,
  isFiller,
} from './cards'
import { MAX_OPTIONS, type SnoozeOption, defaultSnoozeOptions, parseSnooze, snoozeText } from './snooze'
import { VISIONS, type Vision } from './legible'

export type Mode = 'system' | 'light' | 'dark'
export const MODES: Mode[] = ['system', 'light', 'dark']

/** What the hotkey opens: the spotlight panel in the middle of the screen, a full window, or the
 * island, which opens out of the notch. One at a time. */
export type SurfaceName = 'spotlight' | 'window' | 'island'
export const SURFACES: SurfaceName[] = ['spotlight', 'window', 'island']

/** How the island opens from the notch, besides the hotkey: the pointer resting on it, or a click. */
type IslandOpens = 'hover' | 'click'
export const ISLAND_OPENS: IslandOpens[] = ['hover', 'click']

/** What stands where the notch would be, on a screen without one: a notch, a pill, or nothing
 * until the pointer touches the top of the screen there. */
type NoNotch = 'notch' | 'pill' | 'nothing'
export const NO_NOTCH: NoNotch[] = ['notch', 'pill', 'nothing']

/** How much contrast: as macOS's Increase Contrast says, WCAG AA (standard) or AAA (more). */
export type Contrast = 'system' | 'standard' | 'more'
export const CONTRASTS: Contrast[] = ['system', 'standard', 'more']

/** How much moves: as macOS's Reduce Motion says, all of it, or only what tells you something. */
export type Motion = 'system' | 'full' | 'reduced'
export const MOTIONS: Motion[] = ['system', 'full', 'reduced']

/** A corner radius: points (0 is square), or "full", a pill. */
type Radius = number | 'full'

export type Element = 'window' | 'group' | 'row' | 'control' | 'badge'
export const ELEMENTS: Element[] = ['window', 'group', 'row', 'control', 'badge']

/** Each element's corner radius (not a setting: the defaults look right; per-element corners can
 * come back if they're ever needed). */
export const DEFAULT_RADII: Record<Element, Radius> = { window: 14, group: 10, row: 8, control: 8, badge: 'full' }

/** How round "full" makes an element that holds more than a line: a pill shape would bulge. */
const ROUNDEST_BOX = 24
const holdsLines = (el: Element) => el === 'window' || el === 'group'

/** What's said of your agents' usage by the gear: how much is used, or how much is left. */
type UsageShown = 'used' | 'left'
export const USAGE_SHOWN: UsageShown[] = ['used', 'left']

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
    /** Scrollbars beside what scrolls (the inbox, Settings); it scrolls either way. */
    scrollbars: boolean
  }
  updates: { automatic: boolean }
  inbox: { dictation: string; usage: UsageShown; cards: CardLook; snooze: { options: SnoozeOption[] } }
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
  appearance: { theme: 'pico', mode: 'system', font: SYSTEM_FONT, font_size: 13.5, scrollbars: false },
  updates: { automatic: true },
  inbox: { dictation: 'macos', usage: 'used', cards: defaultCardLook(), snooze: { options: defaultSnoozeOptions() } },
  accessibility: { contrast: 'system', color_vision: 'typical', motion: 'system' },
  developer: { enabled: false },
})

/** What's wrong with config.toml, said in any language. */
class ConfigError extends SaidError {}

/** The radius in CSS pixels: "full" is a pill for one-line things, and stops boxes at ROUNDEST_BOX. */
export function radiusPx(r: Radius, el: Element): number {
  if (r !== 'full') return r
  return holdsLines(el) ? ROUNDEST_BOX : 9999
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
    // A table's own settings, and the tables in it (`[inbox]`'s dictation, and `[inbox.cards]`).
    const own: Record<string, unknown> = {}
    const nested: [string, Record<string, unknown>][] = []
    for (const [key, v] of Object.entries(value)) {
      const full = `${name}.${key}`
      if (SECTIONS[full]) {
        if (!isTable(v)) throw new ConfigError((t) => t.problems.notTable(full))
        nested.push([full, v])
      } else if (SECTIONS[name]) {
        own[key] = v
      } else {
        throw new ConfigError((t) =>
          t.problems.noKey(
            name,
            key,
            inner.map((s) => `[${s}]`),
          ),
        )
      }
    }
    if (SECTIONS[name]) out.push([name, own])
    out.push(...nested)
  }
  return out
}

/** What a card shows: one line of parts (a list of them), or up to MAX_LINES (a list of lists).
 * Known parts, each once, the title among them. */
function parts(v: unknown, where: string): CardLines {
  if (!Array.isArray(v)) throw new ConfigError((t) => t.problems.notList(where))
  const nested = v.length > 0 && v.every(Array.isArray)
  if (nested && v.length > MAX_LINES) throw new ConfigError((t) => t.problems.tooMany(where, MAX_LINES))
  const lines = (nested ? (v as unknown[][]) : [v]).map((line, l) => {
    const at = nested ? `${where}[${l}]` : where
    if (!Array.isArray(line)) throw new ConfigError((t) => t.problems.notList(at))
    // An extension's part by its name (it shows once the extension sets it), or one of Pico's.
    return line.map((p, i) =>
      typeof p === 'string' && EXT_PART.test(p) ? (p as ExtPart) : oneOf(p, [...CARD_PARTS, ...FILLERS], `${at}[${i}]`),
    )
  })
  // Fillers as often as you like; each part once.
  const all = lines.flat().filter((p) => !isFiller(p))
  const twice = all.find((p, i) => all.indexOf(p) !== i)
  if (twice) throw new ConfigError((t) => t.problems.twice(where, twice))
  if (!all.includes('title')) throw new ConfigError((t) => t.problems.needsTitle(where))
  return lines
}

/** Lines as config.toml writes them: one line as a plain list. */
const writtenLines = (lines: CardLines): string[] | string[][] => (lines.length === 1 ? lines[0] : lines)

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

/** A setting: where config.toml keeps it (its table and key) and how a value there is read,
 * checked and turned into the setting's (an error, said in any language, if it can't be). */
interface Field<T> {
  table: string
  key: string
  read: (v: unknown, where: string) => T
  /** The value as config.toml writes it, when that isn't the value itself. */
  written?: (value: T) => unknown
}

const field = <T>(
  table: string,
  key: string,
  read: (v: unknown, where: string) => T,
  written?: (value: T) => unknown,
): Field<T> => ({ table, key, read, written })

const string = (v: unknown, where: string) => check(v, 'string', where)
const boolean = (v: unknown, where: string) => check(v, 'boolean', where)
const among =
  <T extends string>(values: readonly T[]) =>
  (v: unknown, where: string) =>
    oneOf(v, values, where)

/** Every setting, by the name Settings changes it by: the one place each is described. */
export const FIELDS = {
  view: field('app', 'view', among(SURFACES)),
  islandOpens: field('app', 'island_opens', among(ISLAND_OPENS)),
  withoutNotch: field('app', 'without_notch', among(NO_NOTCH)),
  hotkey: field('app', 'hotkey', string),
  dockIcon: field('app', 'dock_icon', boolean),
  menuBarIcon: field('app', 'menu_bar_icon', boolean),
  language: field('app', 'language', string),
  theme: field('appearance', 'theme', string),
  mode: field('appearance', 'mode', among(MODES)),
  font: field('appearance', 'font', string),
  fontSize: field('appearance', 'font_size', (v, where) => {
    const size = check(v, 'number', where)
    if (size < FONT_SIZES.min || size > FONT_SIZES.max) {
      throw new ConfigError((t) => t.problems.fontSize(size, FONT_SIZES.min, FONT_SIZES.max))
    }
    return size
  }),
  scrollbars: field('appearance', 'scrollbars', boolean),
  automaticUpdates: field('updates', 'automatic', boolean),
  dictation: field('inbox', 'dictation', string),
  usage: field('inbox', 'usage', among(USAGE_SHOWN)),
  cardParts: field('inbox.cards', 'show', parts, writtenLines),
  decisionIcon: field('inbox.cards', 'decision_icon', among(CARD_ICONS)),
  noteIcon: field('inbox.cards', 'note_icon', among(CARD_ICONS)),
  cardPeople: field('inbox.cards', 'people', among(PEOPLE_STYLES)),
  snoozeOptions: field('inbox.snooze', 'options', snoozeOptions, (options) => options.map(snoozeText)),
  contrast: field('accessibility', 'contrast', among(CONTRASTS)),
  colorVision: field('accessibility', 'color_vision', among(VISIONS)),
  motion: field('accessibility', 'motion', among(MOTIONS)),
  developerMode: field('developer', 'enabled', boolean),
} as const

export type FieldName = keyof typeof FIELDS
export type FieldValue<K extends FieldName> = ReturnType<(typeof FIELDS)[K]['read']>

/** Each table and its settings' keys; a dotted name is a table in a table, as `[inbox.cards]`. */
// No prototype: a table named `constructor` in config.toml is no table of Pico's.
const SECTIONS: Record<string, string[]> = Object.create(null)
for (const f of Object.values(FIELDS)) (SECTIONS[f.table] ??= []).push(f.key)

/** The settings in `text`, or why they can't be used. */
/** Settings Pico no longer has that an earlier template wrote into every config.toml: read and
 * ignored, so such a file still reads. */
const RETIRED = new Set(['inbox.scrollbar'])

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
    // What it has: its settings, and the tables in it.
    const keys = [
      ...SECTIONS[section],
      ...Object.keys(SECTIONS)
        .filter((s) => s.startsWith(`${section}.`))
        .map((s) => `[${s}]`),
    ]
    for (const [key, v] of Object.entries(table)) {
      if (RETIRED.has(`${section}.${key}`)) continue
      const f = Object.values(FIELDS).find((x) => x.table === section && x.key === key)
      if (!f) throw new ConfigError((t) => t.problems.noKey(section, key, keys))
      // Where it goes in Config: its table's path, then its key.
      let at = c as unknown as Record<string, Record<string, unknown>>
      for (const part of section.split('.')) at = at[part] as unknown as Record<string, Record<string, unknown>>
      ;(at as Record<string, unknown>)[key] = f.read(v, `${section}.${key}`)
    }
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
# Scrollbars beside what scrolls (the inbox, Settings): true or false (it scrolls either way).
scrollbars = ${d.appearance.scrollbars}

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

[inbox]
# How the prompt's microphone dictates: "macos", or one installed in the data folder's dictation/
# (its file's name, as "whisper" for dictation/whisper.toml).
dictation = "${d.inbox.dictation}"
# What's said by the gear of the usage your agents' plans have: used or left.
usage = "${d.inbox.usage}"

[inbox.cards]
# What a card shows, left to right: ${CARD_PARTS.join(', ')}. Leave one out and it
# doesn't show; the title always does. The id shows in developer mode only. "spacer" takes the
# room left (what follows goes to the end of the line), "space" is one cell; each as often as you
# like. One line is a list of parts; up to ${MAX_LINES} lines are a list of them, as here.
show = [${d.inbox.cards.show.map((line) => `[${line.map((p) => `"${p}"`).join(', ')}]`).join(', ')}]
# Each type's icon, by its name in Lucide (lucide.dev/icons): one of those Settings offers.
decision_icon = "${d.inbox.cards.decision_icon}"
note_icon = "${d.inbox.cards.note_icon}"
# How a card shows its people: ${PEOPLE_STYLES.join(', ')} (their avatar, a picture or
# initials, or a tag with their username or full name).
people = "${d.inbox.cards.people}"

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
