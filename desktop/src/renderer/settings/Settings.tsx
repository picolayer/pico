// Settings: categories on the left, with search above them; settings on the right, each a label
// and its control, nothing to explain (a setting that needs explaining shouldn't be one). Every
// change is written into config.toml (keeping your comments), which stays the one place settings
// live; the app then applies the file, so a change made here or in the file looks the same.
// Search finds a setting by its words in Pico's language, or in English.

import {
  CircleAlert,
  CircleCheck,
  Inbox as InboxIcon,
  Palette,
  Search,
  Settings as Gear,
  ShieldCheck,
  Undo2,
} from 'lucide-react'
import { Activity, Fragment, type ReactNode, useEffect, useMemo, useRef, useState } from 'react'
import { type Access, type Category, type Dictator, PRIVACIES, type Privacy } from '../../shared/api'
import {
  CONTRASTS,
  FONT_SIZES,
  ISLAND_OPENS,
  MODES,
  MOTIONS,
  NO_NOTCH,
  SURFACES,
  SYSTEM_FONT,
} from '../../shared/config'
import type { Setting } from '../../shared/edit'
import { EMPTY_VIEW, type EntityOf, type View, apply } from '../../shared/protocol'
import { LANGUAGES, type Messages, messages } from '../../shared/i18n'
import { VISIONS } from '../../shared/legible'
import { type UpdateStatus, busy, updateLabel } from '../../shared/updates'
import { useApi } from '../api'
import { useFontFamilies } from '../fonts'
import { useT } from '../i18n'
import { PEOPLE_STYLES, defaultCardLook } from '../../shared/cards'
import { defaultSnoozeOptions } from '../../shared/snooze'
import { CardDesigner } from './CardDesigner'
import { IconPicker } from './IconPicker'
import { SnoozeOptions } from './SnoozeOptions'
import { DeveloperSettings } from './Developer'
import { FontPicker } from './FontPicker'
import { type Shown, usePainted, useSettings } from '../look'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'
import { Segments } from '@/components/segments'

const CATEGORIES: { id: Category; icon: ReactNode }[] = [
  { id: 'general', icon: <Gear size={14} /> },
  { id: 'appearance', icon: <Palette size={14} /> },
  { id: 'inbox', icon: <InboxIcon size={14} /> },
  { id: 'permissions', icon: <ShieldCheck size={14} /> },
]

const en = messages('en')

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
  /** Its section's way back to the defaults, as ↺ by the section's name (one entry says it). */
  restore?: Restore
}

interface Restore {
  id: string
  /** Already as they first were: nothing to restore. */
  done: boolean
  run: () => void
}

/** Whether `e` matches every word of `query`, in `t`'s language or in English. */
function matches(t: Messages, e: Entry, query: string): boolean {
  const category = `${t.settings.categories[e.category]} ${en.settings.categories[e.category]}`
  const text = `${e.label} ${e.words} ${e.section ?? ''} ${category}`.toLocaleLowerCase()
  return query
    .toLocaleLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((w) => text.includes(w))
}

export function Settings() {
  const api = useApi()
  const t = useT()
  const shown = useSettings()
  const [category, setCategory] = useState<Category>('general')
  const [query, setQuery] = useState('')
  const [error, setError] = useState<string | null>(null)
  const search = useRef<HTMLInputElement>(null)
  // Opened at a category (and a section in it: Edit snooze options).
  // A new one each time, so it's brought into sight each time it's asked for.
  const [sought, setSought] = useState<{ section: string } | null>(null)
  useEffect(
    () =>
      api.onCategory((c, section) => {
        setQuery('')
        setCategory(c)
        setSought(section ? { section } : null)
      }),
    [api],
  )
  useEffect(() => {
    if (sought) document.getElementById(`setting-${sought.section}`)?.scrollIntoView({ block: 'start' })
  }, [sought])
  // The window is called what it shows, as a Mac app's settings are: a screen reader says it.
  const shownName = query.trim() ? t.settings.search : t.settings.categories[category]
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
  const found = searching ? entries.filter((e) => matches(t, e, query)) : entries
  return (
    <div className="frame">
      <nav className="sidebar">
        <div className="search">
          <Search size={13} />
          <Input
            ref={search}
            data-testid="settings-search"
            aria-label={t.settings.searchSettings}
            placeholder={t.settings.search}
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
            {t.settings.categories[c.id]}
          </button>
        ))}
      </nav>
      <main className="content">
        {!searching && <h1>{t.settings.categories[category]}</h1>}
        {(shown.notice ?? error) && <div className="notice">{shown.notice ?? error}</div>}
        {searching && found.length === 0 && <div className="nothing">{t.settings.noResults(query.trim())}</div>}
        {CATEGORIES.map((c) => {
          const rows = found.filter((e) => e.category === c.id)
          const visible = searching ? rows.length > 0 : c.id === category
          return (
            // Every category is made from the start (the hidden ones when there's nothing else to
            // do) and only shown or hidden: moving to one is at once, the first time too.
            <Activity key={c.id} mode={visible ? 'visible' : 'hidden'}>
              <div className="category" data-testid={`settings-${c.id}`}>
                {searching && <h1>{t.settings.categories[c.id]}</h1>}
                {sections(rows).map(([section, sectionRows]) => (
                  <section key={section ?? ''}>
                    {section && <SectionHead name={section} restore={sectionRows.find((e) => e.restore)?.restore} />}
                    <div className="group">
                      {sectionRows.map((e) =>
                        e.wide ? (
                          <Fragment key={e.id}>{e.control}</Fragment>
                        ) : (
                          <div key={e.id} className="setting">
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

/** A section's name, and its ↺ back to the defaults if it has one. */
function SectionHead(props: { name: string; restore?: Restore }) {
  const t = useT()
  const { restore } = props
  return (
    <div className="section-head">
      <h2>{props.name}</h2>
      {restore && (
        <button
          type="button"
          className="icon restore"
          data-testid={`${restore.id}-defaults`}
          aria-label={t.settings.restore(props.name)}
          title={t.settings.restore(props.name)}
          disabled={restore.done}
          onClick={restore.run}
        >
          <Undo2 size={13} />
        </button>
      )}
    </div>
  )
}

/** The extensions the hub knows, as they change: their fields are parts cards can show. */
function useExtensions(): EntityOf<'extension'>[] {
  const api = useApi()
  const [view, setView] = useState<View>(EMPTY_VIEW)
  useEffect(
    () =>
      api.follow((m) => {
        if (m.kind === 'loaded') setView(m.view)
        else if (m.kind === 'patch') setView((v) => apply(v, m.patch))
      }),
    [api],
  )
  return useMemo(() => view.entities.filter((e): e is EntityOf<'extension'> => e.type === 'extension'), [view.entities])
}

/** Every way to dictate (macOS's, then those installed), asked again whenever Settings comes to
 * the front (one may have been installed meanwhile); the one set, even if it's gone, so it shows. */
function useDictators(current: string): Dictator[] {
  const api = useApi()
  const [all, setAll] = useState<Dictator[]>([{ id: 'macos', name: 'macOS' }])
  useEffect(() => {
    const ask = () => void api.dictators().then(setAll)
    ask()
    window.addEventListener('focus', ask)
    return () => window.removeEventListener('focus', ask)
  }, [api])
  return all.some((d) => d.id === current) ? all : [...all, { id: current, name: current }]
}

/** What macOS says of each permission Pico needs, asked again whenever Settings comes to the front
 * (it's changed in System Settings); null until it's said. */
function usePermissions(): [Record<Privacy, Access> | null, (what: Privacy) => void] {
  const api = useApi()
  const [said, setSaid] = useState<Record<Privacy, Access> | null>(null)
  useEffect(() => {
    const look = () => void api.permissions().then(setSaid)
    look()
    window.addEventListener('focus', look)
    return () => window.removeEventListener('focus', look)
  }, [api])
  const ask = (what: Privacy) =>
    void api.askPermission(what).then((access) => setSaid((s) => (s ? { ...s, [what]: access } : s)))
  return [said, ask]
}

/** A permission as macOS says it is, and the way to change it: macOS asked, the first time; then
 * System Settings. */
function Permission(props: { what: Privacy; access: Access | undefined; onAsk: () => void }) {
  const api = useApi()
  const t = useT()
  const st = t.settings
  if (!props.access) return null
  return (
    <>
      <span className="status permission" data-testid={`permission-${props.what}`} data-access={props.access}>
        {props.access === 'granted' ? <CircleCheck size={14} /> : <CircleAlert size={14} />}
        {st.access[props.access]}
      </span>
      {props.access === 'not-determined' ? (
        <Button
          variant="outline"
          id={`allow-${props.what}`}
          data-testid={`allow-${props.what}`}
          aria-labelledby={`allow-${props.what} setting-permission-${props.what}`}
          onClick={props.onAsk}
        >
          {st.allow}
        </Button>
      ) : (
        <Button
          variant="outline"
          id={`privacy-${props.what}`}
          data-testid={`privacy-${props.what}`}
          aria-labelledby={`privacy-${props.what} setting-permission-${props.what}`}
          onClick={() => api.openPrivacy(props.what)}
        >
          {st.openSystemSettings}
        </Button>
      )}
    </>
  )
}

/** The same values, as JSON says. */
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

/** A language by its own name, which isn't translated (System, which is, aside). */
function Language(props: { value: string; label: string | undefined }) {
  return <span translate={props.value === 'system' ? undefined : 'no'}>{props.label ?? props.value}</span>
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
    <span className="grid text-start">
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

/** A theme in a list: its name (a name, the same in every language), and its colours as they look
 * now (light or dark), just after it. */
function ThemeName(props: { name: string; names: string[]; colors: string[] }) {
  return (
    <span className="flex items-center gap-2.5" translate="no">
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
    const typed = text.trim()
    // Left empty: the hotkey stays as it was, and so does the field.
    if (!typed) setText(props.value)
    else if (typed !== props.value) props.onCommit(typed)
  }
  return (
    <Input
      className="w-50"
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

/** The settings that have a label and words to be found by. */
type Worded = {
  [K in keyof Messages['settings']]: Messages['settings'][K] extends { label: string; words: string } ? K : never
}[keyof Messages['settings']]

/** Every setting, in the order Settings shows them. */
function useEntries(shown: Shown | null, write: (s: Setting) => void): Entry[] {
  const api = useApi()
  const t = useT()
  // What finds a setting: its words in Pico's language, and its name and words in English.
  const words = (k: Worded) => `${t.settings[k].words} ${en.settings[k].label} ${en.settings[k].words}`
  const installed = useFontFamilies()
  const extensions = useExtensions()
  const dictators = useDictators(shown?.settings.config.inbox.dictation ?? 'macos')
  const [permissions, askPermission] = usePermissions()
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
    const timer = setInterval(() => setNow(Date.now()), 60_000)
    return () => clearInterval(timer)
  }, [ticking])
  if (!shown) return []

  const { app, appearance: a, updates, inbox, accessibility } = shown.settings.config
  const ready = status.kind === 'ready'
  // The font set stays in the list even when it isn't installed (Pico says so above).
  const families = a.font === SYSTEM_FONT || installed.includes(a.font) ? installed : [a.font, ...installed]
  const fonts = [SYSTEM_FONT, ...families]
  const themes = shown.settings.themes.map((theme) => ({ value: theme.name, label: titled(theme.name) }))
  const names = themes.map((theme) => theme.value)
  const palette = (name: string): string[] => {
    const theme = shown.settings.themes.find((x) => x.name === name)
    const c = theme && (shown.look.dark ? theme.dark : theme.light)
    return c ? [c.bg, c.panel, c.raised, c.text, c.accent] : []
  }
  const sizes = (SIZES.includes(a.font_size) ? SIZES : [...SIZES, a.font_size].sort((x, y) => x - y)).map((n) => ({
    value: n,
    label: String(n),
  }))

  const st = t.settings
  /** How cards first look, for the restores. */
  const first = defaultCardLook()
  // Each language by its own name; one set in the file that isn't offered, by its tag.
  const languages = [
    { value: 'system', label: st.system },
    ...LANGUAGES.map((tag) => ({ value: tag, label: messages(tag).name })),
  ]
  if (!languages.some((l) => l.value === app.language)) languages.push({ value: app.language, label: app.language })

  return [
    {
      category: 'general',
      section: null,
      label: st.hotkey.label,
      id: 'hotkey',
      words: words('hotkey'),
      control: (
        <Field
          id="hotkey"
          labelledBy="setting-hotkey"
          value={app.hotkey}
          placeholder="alt+space"
          onCommit={(v) => write({ kind: 'hotkey', value: v })}
        />
      ),
    },
    {
      category: 'general',
      section: null,
      label: st.dockIcon.label,
      id: 'dock-icon',
      words: words('dockIcon'),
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
      label: st.menuBarIcon.label,
      id: 'menu-bar-icon',
      words: words('menuBarIcon'),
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
      section: null,
      label: st.language.label,
      id: 'language',
      words: words('language'),
      control: (
        <Select
          items={languages}
          value={app.language}
          onValueChange={(v) => v && write({ kind: 'language', value: v })}
        >
          <SelectTrigger data-testid="language" aria-labelledby="setting-language">
            <SelectValue>
              {(v: string) => <Language value={v} label={languages.find((l) => l.value === v)?.label} />}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            {languages.map((l) => (
              <SelectItem key={l.value} value={l.value}>
                <Language value={l.value} label={l.label} />
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ),
    },
    {
      category: 'general',
      section: st.updates,
      label: st.version(shown.settings.version),
      id: 'version',
      words: `${st.versionWords} ${en.settings.versionWords}`,
      control: (
        <>
          <span className="status">{updateLabel(t, status, now)}</span>
          <Button
            variant="outline"
            data-testid="update"
            disabled={busy(status)}
            onClick={() => (ready ? api.restartToUpdate() : api.checkForUpdates())}
          >
            {ready ? st.restartToUpdate : st.checkNow}
          </Button>
        </>
      ),
    },
    {
      category: 'general',
      section: st.updates,
      label: st.automaticUpdates.label,
      id: 'automatic-updates',
      words: words('automaticUpdates'),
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
      category: 'general',
      section: st.developer.section,
      label: st.developer.label,
      id: 'developer-mode',
      words: words('developer'),
      wide: true,
      control: <DeveloperSettings enabled={shown.settings.config.developer.enabled} write={write} />,
    },
    {
      category: 'appearance',
      section: null,
      label: st.view.label,
      id: 'view',
      words: words('view'),
      control: (
        <Segments
          id="view"
          labelledBy="setting-view"
          values={SURFACES}
          labels={st.views}
          value={app.view}
          onChange={(v) => write({ kind: 'view', value: v })}
        />
      ),
    },
    {
      category: 'appearance',
      section: null,
      label: st.mode.label,
      id: 'mode',
      words: words('mode'),
      control: (
        <Segments
          id="mode"
          labelledBy="setting-mode"
          values={MODES}
          labels={st.modes}
          value={a.mode}
          onChange={(m) => write({ kind: 'mode', value: m })}
        />
      ),
    },
    {
      category: 'appearance',
      section: null,
      label: st.theme.label,
      id: 'theme',
      words: words('theme'),
      control: (
        <Select items={themes} value={a.theme} onValueChange={(v) => v && write({ kind: 'theme', value: v })}>
          <SelectTrigger data-testid="theme" aria-labelledby="setting-theme">
            <SelectValue>
              {(name: string) => <ThemeName name={name} names={names} colors={palette(name)} />}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            {themes.map((theme) => (
              <SelectItem key={theme.value} value={theme.value}>
                <ThemeName name={theme.value} names={names} colors={palette(theme.value)} />
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ),
    },
    {
      category: 'appearance',
      section: null,
      label: st.font.label,
      id: 'font',
      words: words('font'),
      control: (
        <div className="flex gap-2">
          <FontPicker
            labelledBy="setting-font"
            value={a.font}
            fonts={fonts}
            onChange={(f) => write({ kind: 'font', value: f })}
            className="w-55"
          />
          <Select
            items={sizes}
            value={a.font_size}
            onValueChange={(v) =>
              v !== null && write({ kind: 'fontSize', value: Math.min(Math.max(v, FONT_SIZES.min), FONT_SIZES.max) })
            }
          >
            <SelectTrigger data-testid="font-size" aria-label={st.fontSize}>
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
            section: st.island,
            label: st.islandOpens.label,
            id: 'island-opens',
            words: words('islandOpens'),
            control: (
              <Segments
                id="island-opens"
                labelledBy="setting-island-opens"
                values={ISLAND_OPENS}
                labels={st.opens}
                value={app.island_opens}
                onChange={(v) => write({ kind: 'islandOpens', value: v })}
              />
            ),
          },
          {
            category: 'appearance' as const,
            section: st.island,
            label: st.withoutNotch.label,
            id: 'without-notch',
            words: words('withoutNotch'),
            control: (
              <Segments
                id="without-notch"
                labelledBy="setting-without-notch"
                values={NO_NOTCH}
                labels={st.noNotch}
                value={app.without_notch}
                onChange={(v) => write({ kind: 'withoutNotch', value: v })}
              />
            ),
          },
        ]
      : []),
    {
      category: 'appearance',
      section: t.settings.scrollbar,
      label: st.scrollbars.label,
      id: 'scrollbars',
      words: words('scrollbars'),
      control: (
        <Switch
          data-testid="scrollbars"
          aria-labelledby="setting-scrollbars"
          checked={a.scrollbars}
          onCheckedChange={(value) => write({ kind: 'scrollbars', value })}
        />
      ),
    },
    {
      category: 'appearance',
      section: t.settings.accessibility,
      id: 'contrast',
      label: st.contrast.label,
      words: words('contrast'),
      control: (
        <Segments
          id="contrast"
          labelledBy="setting-contrast"
          values={CONTRASTS}
          labels={st.contrasts}
          value={accessibility.contrast}
          onChange={(v) => write({ kind: 'contrast', value: v })}
        />
      ),
    },
    {
      category: 'appearance',
      section: t.settings.accessibility,
      id: 'color-vision',
      label: st.colorVision.label,
      words: words('colorVision'),
      control: (
        <Segments
          id="color-vision"
          labelledBy="setting-color-vision"
          values={VISIONS}
          labels={st.visions}
          value={accessibility.color_vision}
          onChange={(v) => write({ kind: 'colorVision', value: v })}
        />
      ),
    },
    {
      category: 'appearance',
      section: t.settings.accessibility,
      id: 'motion',
      label: st.motion.label,
      words: words('motion'),
      control: (
        <Segments
          id="motion"
          labelledBy="setting-motion"
          values={MOTIONS}
          labels={st.motions}
          value={accessibility.motion}
          onChange={(v) => write({ kind: 'motion', value: v })}
        />
      ),
    },
    {
      category: 'inbox',
      section: null,
      label: st.dictation.label,
      id: 'dictation',
      words: words('dictation'),
      control: (
        <Select
          items={dictators.map((d) => ({ value: d.id, label: d.id === 'macos' ? st.dictation.macos : d.name }))}
          value={inbox.dictation}
          onValueChange={(v) => v && write({ kind: 'dictation', value: v })}
        >
          <SelectTrigger data-testid="dictation" aria-labelledby="setting-dictation">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {dictators.map((d) => (
              <SelectItem key={d.id} value={d.id} data-testid={`dictation-${d.id}`}>
                {/* One installed is named by its own file, in no language of Pico's. */}
                {d.id === 'macos' ? st.dictation.macos : <span translate="no">{d.name}</span>}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ),
    },
    {
      category: 'inbox',
      section: st.cards.label,
      label: st.cards.label,
      id: 'cards',
      words: words('cards'),
      wide: true,
      control: (
        <CardDesigner
          look={inbox.cards}
          developer={shown.settings.config.developer.enabled}
          extensions={extensions}
          write={write}
        />
      ),
      restore: {
        id: 'cards',
        done: same(inbox.cards.show, first.show) && inbox.cards.people === first.people,
        run: () => write({ kind: 'cardLook', value: { show: first.show, people: first.people } }),
      },
    },
    {
      category: 'inbox',
      section: st.cards.label,
      label: st.people.label,
      id: 'people',
      words: words('people'),
      control: (
        <Select
          items={PEOPLE_STYLES.map((v) => ({ value: v, label: st.peopleStyles[v] }))}
          value={inbox.cards.people}
          onValueChange={(v) => v && write({ kind: 'cardPeople', value: v })}
        >
          <SelectTrigger data-testid="people" aria-labelledby="setting-people">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {PEOPLE_STYLES.map((v) => (
              <SelectItem key={v} value={v} data-testid={`people-${v}`}>
                {st.peopleStyles[v]}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ),
    },
    {
      category: 'inbox',
      section: st.icons.label,
      label: t.designer.decisionIcon,
      id: 'decision-icon',
      words: words('icons'),
      control: (
        <IconPicker
          id="decision-icon"
          labelledBy="setting-decision-icon"
          value={inbox.cards.decision_icon}
          onChange={(icon) => write({ kind: 'decisionIcon', value: icon })}
        />
      ),
      restore: {
        id: 'icons',
        done: inbox.cards.decision_icon === first.decision_icon && inbox.cards.note_icon === first.note_icon,
        run: () =>
          write({ kind: 'cardLook', value: { decision_icon: first.decision_icon, note_icon: first.note_icon } }),
      },
    },
    {
      category: 'inbox',
      section: st.icons.label,
      label: t.designer.noteIcon,
      id: 'note-icon',
      words: words('icons'),
      control: (
        <IconPicker
          id="note-icon"
          labelledBy="setting-note-icon"
          value={inbox.cards.note_icon}
          onChange={(icon) => write({ kind: 'noteIcon', value: icon })}
        />
      ),
    },
    {
      category: 'inbox',
      section: st.snooze.section,
      label: st.snooze.label,
      id: 'snooze',
      words: words('snooze'),
      wide: true,
      control: <SnoozeOptions options={inbox.snooze.options} write={write} />,
      restore: {
        id: 'snooze',
        done: same(inbox.snooze.options, defaultSnoozeOptions()),
        run: () => write({ kind: 'snoozeOptions', value: defaultSnoozeOptions() }),
      },
    },
    ...PRIVACIES.map((what): Entry => ({
      category: 'permissions',
      section: null,
      label: what === 'screen' ? st.screenRecording.label : st.microphone.label,
      id: `permission-${what}`,
      words: words(what === 'screen' ? 'screenRecording' : 'microphone'),
      control: <Permission what={what} access={permissions?.[what]} onAsk={() => askPermission(what)} />,
    })),
  ]
}
