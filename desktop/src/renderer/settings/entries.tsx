// Every setting Settings shows: its category, section, words to find it by, and its control.

import { CircleAlert, CircleCheck } from 'lucide-react'
import { type ReactNode, useEffect, useMemo, useState } from 'react'
import { type Access, type Category, PRIVACIES, type Privacy } from '../../shared/api'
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
import { type Shown } from '../look'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'
import { Segments } from '@/components/segments'
import { useDictators, useExtensions, usePermissions } from './hooks'

/** The sizes offered for text, in points (any other in range can be set in config.toml). */
const en = messages('en')

const SIZES = [10, 11, 12, 13, 13.5, 14, 15, 16, 17, 18, 20, 22, 24]

/** One setting as Settings shows it, and how search finds it. */
export interface Entry {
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

export interface Restore {
  id: string
  /** Already as they first were: nothing to restore. */
  done: boolean
  run: () => void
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
export function useEntries(shown: Shown | null, write: (s: Setting) => void): Entry[] {
  const api = useApi()
  const t = useT()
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
  // Made again only when something they show changes: not as Settings moves between categories
  // or searches, which would draw every control in every category again.
  return useMemo(() => {
    if (!shown) return []
    // What finds a setting: its words in Pico's language, and its name and words in English.
    const words = (k: Worded) => `${t.settings[k].words} ${en.settings[k].label} ${en.settings[k].words}`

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
  }, [api, shown, t, write, installed, extensions, dictators, permissions, askPermission, status, now])
}
