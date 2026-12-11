// Settings: categories on the left, with search above them; settings on the right, each a label
// and its control, nothing to explain (a setting that needs explaining shouldn't be one). Every
// change is written into config.toml (keeping your comments), which stays the one place settings
// live; the app then applies the file, so a change made here or in the file looks the same.

import { Accessibility, Inbox as InboxIcon, Palette, Search, Settings as Gear } from 'lucide-react'
import { Activity, Fragment, type ReactNode, useEffect, useRef, useState } from 'react'
import type { Category } from '../../shared/api'
import {
  CONTRASTS,
  type Contrast,
  FONT_SIZES,
  MOTIONS,
  type Motion,
  ISLAND_OPENS,
  type IslandOpens,
  MODES,
  type Mode,
  NO_NOTCH,
  type NoNotch,
  SURFACES,
  type SurfaceName,
  SYSTEM_FONT,
} from '../../shared/config'
import type { Setting } from '../../shared/edit'
import { VISIONS, type Vision } from '../../shared/legible'
import { type UpdateStatus, busy, updateLabel } from '../../shared/updates'
import { useApi } from '../api'
import { useFontFamilies } from '../fonts'
import { CardDesigner } from './CardDesigner'
import { FontPicker } from './FontPicker'
import { type Shown, usePainted, useSettings } from '../look'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'
import { Segments } from '@/components/segments'

const MODE_LABELS: Record<Mode, string> = { system: 'System', light: 'Light', dark: 'Dark' }
const SURFACE_LABELS: Record<SurfaceName, string> = { spotlight: 'Spotlight', window: 'Window', island: 'Island' }
const OPENS_LABELS: Record<IslandOpens, string> = { hover: 'On Hover', click: 'On Click' }
const NO_NOTCH_LABELS: Record<NoNotch, string> = { notch: 'Notch', pill: 'Pill', nothing: 'Nothing' }
const CONTRAST_LABELS: Record<Contrast, string> = { system: 'System', standard: 'Standard', more: 'More' }
const VISION_LABELS: Record<Vision, string> = {
  typical: 'None',
  'red-green': 'Red–green',
  'blue-yellow': 'Blue–yellow',
}
const MOTION_LABELS: Record<Motion, string> = { system: 'System', full: 'Full', reduced: 'Reduced' }

const CATEGORIES: { id: Category; name: string; icon: ReactNode }[] = [
  { id: 'general', name: 'General', icon: <Gear size={14} /> },
  { id: 'appearance', name: 'Appearance', icon: <Palette size={14} /> },
  { id: 'accessibility', name: 'Accessibility', icon: <Accessibility size={14} /> },
  { id: 'inbox', name: 'Inbox', icon: <InboxIcon size={14} /> },
]

/** The sizes offered for text, in points (any other in range can be set in config.toml). */
const SIZES = [10, 11, 12, 13, 13.5, 14, 15, 16, 17, 18, 20, 22, 24]

/** One setting as Settings shows it, and how search finds it. */
interface Entry {
  category: Category
  /** The section it's in, if its category has more than one. */
  section: string | null
  /** Its label's element is `setting-<id>`: what names its control to a screen reader. */
  id: string
  label: string
  /** Other words people would search for it with. */
  words: string
  /** Its control, beside the label; or, `wide`, the whole of its rows, with labels of its own. */
  control: ReactNode
  wide?: boolean
}

/** Whether `e` matches every word of `query`. */
function matches(e: Entry, query: string): boolean {
  const category = CATEGORIES.find((c) => c.id === e.category)?.name ?? ''
  const text = `${e.label} ${e.words} ${e.section ?? ''} ${category}`.toLowerCase()
  return query
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((w) => text.includes(w))
}

export function Settings() {
  const api = useApi()
  const shown = useSettings()
  const [category, setCategory] = useState<Category>('general')
  const [query, setQuery] = useState('')
  const [error, setError] = useState<string | null>(null)
  const search = useRef<HTMLInputElement>(null)
  useEffect(() => api.onCategory(setCategory), [api])
  // The window is called what it shows, as a Mac app's settings are: a screen reader says it.
  const shownName = query.trim() ? 'Search' : (CATEGORIES.find((c) => c.id === category)?.name ?? 'Settings')
  useEffect(() => {
    document.title = shownName
  }, [shownName])
  // Once it has drawn itself in the theme, the window can show.
  usePainted(shown !== null)
  // ⌘F searches, as in Mac apps.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.metaKey && e.key.toLowerCase() === 'f') {
        e.preventDefault()
        search.current?.focus()
        search.current?.select()
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])

  const write = (s: Setting) => {
    void api.set(s).then(setError)
  }
  const entries = useEntries(shown, write)

  if (!shown) return null
  const searching = query.trim() !== ''
  const found = searching ? entries.filter((e) => matches(e, query)) : entries
  return (
    <div className="frame">
      <nav className="sidebar">
        <div className="search">
          <Search size={13} />
          <Input
            ref={search}
            data-testid="settings-search"
            aria-label="Search settings"
            placeholder="Search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                e.preventDefault()
                if (query) setQuery('')
                else search.current?.blur()
              }
            }}
          />
        </div>
        {CATEGORIES.map((c) => (
          <button
            type="button"
            key={c.id}
            data-testid={`category-${c.id}`}
            className={!searching && c.id === category ? 'selected' : ''}
            aria-current={!searching && c.id === category ? 'page' : undefined}
            onClick={() => {
              setQuery('')
              setCategory(c.id)
            }}
          >
            {c.icon}
            {c.name}
          </button>
        ))}
      </nav>
      <main className="content">
        {!searching && <h1>{CATEGORIES.find((c) => c.id === category)?.name}</h1>}
        {(shown.notice ?? error) && <div className="notice">{shown.notice ?? error}</div>}
        {searching && found.length === 0 && <div className="nothing">No settings for “{query.trim()}”.</div>}
        {CATEGORIES.map((c) => {
          const rows = found.filter((e) => e.category === c.id)
          const visible = searching ? rows.length > 0 : c.id === category
          return (
            // Every category is made from the start (the hidden ones when there's nothing else to
            // do) and only shown or hidden: moving to one is at once, the first time too.
            <Activity key={c.id} mode={visible ? 'visible' : 'hidden'}>
              <div className="category" data-testid={`settings-${c.id}`}>
                {searching && <h1>{c.name}</h1>}
                {sections(rows).map(([section, sectionRows]) => (
                  <section key={section ?? ''}>
                    {section && <h2>{section}</h2>}
                    <div className="group">
                      {sectionRows.map((e) =>
                        e.wide ? (
                          <Fragment key={e.label}>{e.control}</Fragment>
                        ) : (
                          <div key={e.label} className="setting">
                            <div className="label" id={`setting-${e.id}`}>
                              {e.label}
                            </div>
                            <div className="control">{e.control}</div>
                          </div>
                        ),
                      )}
                    </div>
                  </section>
                ))}
              </div>
            </Activity>
          )
        })}
      </main>
    </div>
  )
}

/** `entries` by section, in the order they come. */
function sections(entries: Entry[]): [string | null, Entry[]][] {
  const out: [string | null, Entry[]][] = []
  for (const e of entries) {
    const last = out[out.length - 1]
    if (last && last[0] === e.section) last[1].push(e)
    else out.push([e.section, [e]])
  }
  return out
}

/** A theme's name as Settings shows it: "pico" is Pico. */
function titled(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1)
}

/** `shown`, taking the room of the widest of `all`: every one sits in the same cell with only
 * `shown` visible, so a picker keeps its size whichever is picked, and what follows lines up. */
function Widest(props: { all: string[]; shown: string }) {
  return (
    <span className="grid text-left">
      {props.all.map((t) => (
        <span
          key={t}
          className={`[grid-area:1/1] ${t === props.shown ? '' : 'invisible'}`}
          aria-hidden={t !== props.shown}
        >
          {t}
        </span>
      ))}
    </span>
  )
}

/** A theme in a list: its name, and its colours as they look now (light or dark), just after it. */
function ThemeName(props: { name: string; names: string[]; colors: string[] }) {
  return (
    <span className="flex items-center gap-2.5">
      <Widest all={props.names.map(titled)} shown={titled(props.name)} />
      <span className="swatches" aria-hidden>
        {props.colors.map((c, i) => (
          <span key={i} style={{ background: c }} />
        ))}
      </span>
    </span>
  )
}

/** A text field kept with Return or by leaving it, if it changed. */
function Field(props: {
  id: string
  labelledBy: string
  value: string
  placeholder: string
  onCommit: (v: string) => void
}) {
  const [text, setText] = useState(props.value)
  // The setting changed (here, or in the file): the field shows it, as it's drawn.
  const [was, setWas] = useState(props.value)
  if (props.value !== was) {
    setWas(props.value)
    setText(props.value)
  }
  const commit = () => {
    if (text.trim() !== props.value) props.onCommit(text.trim())
  }
  return (
    <Input
      className="w-[200px]"
      data-testid={props.id}
      aria-labelledby={props.labelledBy}
      value={text}
      placeholder={props.placeholder}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === 'Enter' && commit()}
    />
  )
}

/** Every setting, in the order Settings shows them. */
function useEntries(shown: Shown | null, write: (s: Setting) => void): Entry[] {
  const api = useApi()
  const installed = useFontFamilies()
  const [status, setStatus] = useState<UpdateStatus>({ kind: 'notChecked' })
  useEffect(() => {
    void api.updates().then(setStatus)
    return api.onUpdates(setStatus)
  }, [api])
  // "Up to date, as of 2h ago" moves on by itself: the time, every minute it shows.
  const [now, setNow] = useState(() => Date.now())
  const ticking = status.kind === 'upToDate'
  useEffect(() => {
    if (!ticking) return
    const t = setInterval(() => setNow(Date.now()), 60_000)
    return () => clearInterval(t)
  }, [ticking])
  if (!shown) return []

  const { app, appearance: a, updates, inbox, accessibility } = shown.settings.config
  const ready = status.kind === 'ready'
  // The font set stays in the list even when it isn't installed (Pico says so above).
  const families = a.font === SYSTEM_FONT || installed.includes(a.font) ? installed : [a.font, ...installed]
  const fonts = [SYSTEM_FONT, ...families]
  const themes = shown.settings.themes.map((t) => ({ value: t.name, label: titled(t.name) }))
  const names = themes.map((t) => t.value)
  const palette = (name: string): string[] => {
    const t = shown.settings.themes.find((x) => x.name === name)
    const c = t && (shown.look.dark ? t.dark : t.light)
    return c ? [c.bg, c.panel, c.raised, c.text, c.accent] : []
  }
  const sizes = (SIZES.includes(a.font_size) ? SIZES : [...SIZES, a.font_size].sort((x, y) => x - y)).map((n) => ({
    value: n,
    label: String(n),
  }))

  return [
    {
      category: 'general',
      section: null,
      label: 'Hotkey',
      id: 'hotkey',
      words: 'shortcut keyboard open panel',
      control: (
        <Field
          id="hotkey"
          labelledBy="setting-hotkey"
          value={app.hotkey}
          placeholder="alt+space"
          onCommit={(v) => v && write({ kind: 'hotkey', value: v })}
        />
      ),
    },
    {
      category: 'general',
      section: null,
      label: 'Dock icon',
      id: 'dock-icon',
      words: 'show hide',
      control: (
        <Switch
          aria-labelledby="setting-dock-icon"
          data-testid="dock-icon"
          checked={app.dock_icon}
          onCheckedChange={(on) => write({ kind: 'dockIcon', value: on })}
        />
      ),
    },
    {
      category: 'general',
      section: null,
      label: 'Menu bar icon',
      id: 'menu-bar-icon',
      words: 'status tray show hide',
      control: (
        <Switch
          aria-labelledby="setting-menu-bar-icon"
          data-testid="menu-bar-icon"
          checked={app.menu_bar_icon}
          onCheckedChange={(on) => write({ kind: 'menuBarIcon', value: on })}
        />
      ),
    },
    {
      category: 'general',
      section: 'Updates',
      label: `Pico ${shown.settings.version}`,
      id: 'version',
      words: 'version check update upgrade',
      control: (
        <div className="flex items-center gap-3">
          <span className="status">{updateLabel(status, now)}</span>
          <Button
            variant="outline"
            data-testid="update"
            disabled={busy(status)}
            onClick={() => (ready ? api.restartToUpdate() : api.checkForUpdates())}
          >
            {ready ? 'Restart to Update' : 'Check Now'}
          </Button>
        </div>
      ),
    },
    {
      category: 'general',
      section: 'Updates',
      label: 'Check automatically',
      id: 'automatic-updates',
      words: 'update download background',
      control: (
        <Switch
          aria-labelledby="setting-automatic-updates"
          data-testid="automatic-updates"
          checked={updates.automatic}
          onCheckedChange={(on) => write({ kind: 'automaticUpdates', value: on })}
        />
      ),
    },
    {
      category: 'appearance',
      section: null,
      label: 'View',
      id: 'view',
      words: 'spotlight panel window island notch open',
      control: (
        <Segments
          id="view"
          labelledBy="setting-view"
          values={SURFACES}
          labels={SURFACE_LABELS}
          value={app.view}
          onChange={(v) => write({ kind: 'view', value: v })}
        />
      ),
    },
    {
      category: 'appearance',
      section: null,
      label: 'Mode',
      id: 'mode',
      words: 'dark light system',
      control: (
        <Segments
          id="mode"
          labelledBy="setting-mode"
          values={MODES}
          labels={MODE_LABELS}
          value={a.mode}
          onChange={(m) => write({ kind: 'mode', value: m })}
        />
      ),
    },
    {
      category: 'appearance',
      section: null,
      label: 'Theme',
      id: 'theme',
      words: 'colour color palette',
      control: (
        <Select items={themes} value={a.theme} onValueChange={(v) => v && write({ kind: 'theme', value: v })}>
          <SelectTrigger data-testid="theme" aria-labelledby="setting-theme">
            <SelectValue>
              {(name: string) => <ThemeName name={name} names={names} colors={palette(name)} />}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            {themes.map((t) => (
              <SelectItem key={t.value} value={t.value}>
                <ThemeName name={t.value} names={names} colors={palette(t.value)} />
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ),
    },
    {
      category: 'appearance',
      section: null,
      label: 'Font',
      id: 'font',
      words: 'text size typeface family',
      control: (
        <div className="flex gap-2">
          <FontPicker
            labelledBy="setting-font"
            value={a.font}
            fonts={fonts}
            onChange={(f) => write({ kind: 'font', value: f })}
            className="w-[220px]"
          />
          <Select
            items={sizes}
            value={a.font_size}
            onValueChange={(v) =>
              v !== null && write({ kind: 'fontSize', value: Math.min(Math.max(v, FONT_SIZES.min), FONT_SIZES.max) })
            }
          >
            <SelectTrigger data-testid="font-size" aria-label="Font size">
              <SelectValue>{(n: number) => <Widest all={sizes.map((s) => s.label)} shown={String(n)} />}</SelectValue>
            </SelectTrigger>
            <SelectContent>
              {sizes.map((n) => (
                <SelectItem key={n.value} value={n.value}>
                  {n.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      ),
    },
    // The island's own, in a section of their own, only while Pico opens as the island.
    ...(app.view === 'island'
      ? [
          {
            category: 'appearance' as const,
            section: 'Island',
            label: 'Opens',
            id: 'island-opens',
            words: 'notch hover click pointer',
            control: (
              <Segments
                id="island-opens"
                labelledBy="setting-island-opens"
                values={ISLAND_OPENS}
                labels={OPENS_LABELS}
                value={app.island_opens}
                onChange={(v) => write({ kind: 'islandOpens', value: v })}
              />
            ),
          },
          {
            category: 'appearance' as const,
            section: 'Island',
            label: 'Without a notch',
            id: 'without-notch',
            words: 'island pill screen display external hidden',
            control: (
              <Segments
                id="without-notch"
                labelledBy="setting-without-notch"
                values={NO_NOTCH}
                labels={NO_NOTCH_LABELS}
                value={app.without_notch}
                onChange={(v) => write({ kind: 'withoutNotch', value: v })}
              />
            ),
          },
        ]
      : []),
    {
      category: 'accessibility',
      section: null,
      id: 'contrast',
      label: 'Contrast',
      words: 'increase high legible readable wcag text',
      control: (
        <Segments
          id="contrast"
          labelledBy="setting-contrast"
          values={CONTRASTS}
          labels={CONTRAST_LABELS}
          value={accessibility.contrast}
          onChange={(v) => write({ kind: 'contrast', value: v })}
        />
      ),
    },
    {
      category: 'accessibility',
      section: null,
      id: 'color-vision',
      label: 'Color blindness',
      words: 'colour color vision blind protanopia deuteranopia tritanopia daltonism red green blue yellow',
      control: (
        <Segments
          id="color-vision"
          labelledBy="setting-color-vision"
          values={VISIONS}
          labels={VISION_LABELS}
          value={accessibility.color_vision}
          onChange={(v) => write({ kind: 'colorVision', value: v })}
        />
      ),
    },
    {
      category: 'accessibility',
      section: null,
      id: 'motion',
      label: 'Motion',
      words: 'reduce animation movement still',
      control: (
        <Segments
          id="motion"
          labelledBy="setting-motion"
          values={MOTIONS}
          labels={MOTION_LABELS}
          value={accessibility.motion}
          onChange={(v) => write({ kind: 'motion', value: v })}
        />
      ),
    },
    {
      category: 'inbox',
      section: 'Cards',
      label: 'Cards',
      id: 'cards',
      words:
        'card look design customize arrange order move unread dot priority type icon title summary age decision note restore default',
      wide: true,
      control: <CardDesigner look={inbox.cards} write={write} />,
    },
  ]
}
