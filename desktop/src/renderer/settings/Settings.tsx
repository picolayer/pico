// Settings: categories on the left, their settings on the right. Every change is written into
// config.toml (keeping your comments), which stays the one place settings live; the app then
// applies the file, so a change made here or in the file looks the same.

import { Palette, Settings as Gear } from 'lucide-react'
import { type ReactNode, useEffect, useState } from 'react'
import type { Category } from '../../shared/api'
import {
  DEFAULT_RADII,
  type Element,
  FONT_SIZES,
  MODES,
  type Mode,
  type Radius,
  ROUNDEST_BOX,
  SYSTEM_FONT,
  radiusLabel,
  stepRadius,
} from '../../shared/config'
import type { Setting } from '../../shared/edit'
import { type UpdateStatus, busy, updateLabel } from '../../shared/updates'
import { useApi } from '../api'
import { type Shown, useSettings } from '../look'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Switch } from '@/components/ui/switch'
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group'
import { Resettable, Stepper } from '../ui/controls'

const MODE_LABELS: Record<Mode, string> = { system: 'System', light: 'Light', dark: 'Dark' }

const CATEGORIES: { id: Category; name: string; icon: ReactNode }[] = [
  { id: 'general', name: 'General', icon: <Gear size={14} /> },
  { id: 'appearance', name: 'Appearance', icon: <Palette size={14} /> },
]

const ELEMENT_ROWS: { el: Element; label: string; about: string }[] = [
  { el: 'window', label: 'Panel', about: 'The panel. (Settings is a Mac window: macOS draws its corners.)' },
  { el: 'group', label: 'Boxes', about: 'Groups of settings, and cards.' },
  { el: 'row', label: 'Rows', about: 'Lines in a list.' },
  { el: 'control', label: 'Controls', about: 'Buttons, fields, switches.' },
  { el: 'badge', label: 'Badges', about: 'Small labels and chips.' },
]

export function Settings() {
  const api = useApi()
  const shown = useSettings()
  const [category, setCategory] = useState<Category>('general')
  const [error, setError] = useState<string | null>(null)
  useEffect(() => api.onCategory(setCategory), [api])
  // Once it has drawn itself in the theme, the window can show.
  const ready = shown !== null
  useEffect(() => {
    if (ready) requestAnimationFrame(() => requestAnimationFrame(() => api.painted()))
  }, [api, ready])

  const write = (s: Setting) => {
    void api.set(s).then(setError)
  }

  if (!shown) return null
  const name = CATEGORIES.find((c) => c.id === category)?.name
  return (
    <div className="settings">
      <nav className="sidebar">
        {CATEGORIES.map((c) => (
          <button
            type="button"
            key={c.id}
            data-testid={`category-${c.id}`}
            className={c.id === category ? 'selected' : ''}
            onClick={() => setCategory(c.id)}
          >
            {c.icon}
            {c.name}
          </button>
        ))}
      </nav>
      <main className="content">
        <h1>{name}</h1>
        {(shown.notice ?? error) && <div className="notice">{shown.notice ?? error}</div>}
        {category === 'general' ? <General shown={shown} write={write} /> : <Appearance shown={shown} write={write} />}
      </main>
    </div>
  )
}

function Group(props: { title?: string; children: ReactNode }) {
  return (
    <section>
      {props.title && <h2>{props.title}</h2>}
      <div className="group">{props.children}</div>
    </section>
  )
}

function Row(props: { label: string; about: string; children: ReactNode }) {
  return (
    <div className="setting">
      <div className="words">
        <div className="label">{props.label}</div>
        <div className="about">{props.about}</div>
      </div>
      <div className="control">{props.children}</div>
    </div>
  )
}

/** A text field kept with Return or by leaving it, if it changed. */
function Field(props: { id: string; value: string; placeholder: string; onCommit: (v: string) => void }) {
  const [text, setText] = useState(props.value)
  useEffect(() => setText(props.value), [props.value])
  const commit = () => {
    if (text.trim() !== props.value) props.onCommit(text.trim())
  }
  return (
    <Input
      className="w-[200px]"
      data-testid={props.id}
      value={text}
      placeholder={props.placeholder}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === 'Enter' && commit()}
    />
  )
}

function General({ shown, write }: { shown: Shown; write: (s: Setting) => void }) {
  const api = useApi()
  const app = shown.settings.config.app
  const automatic = shown.settings.config.updates.automatic
  const [status, setStatus] = useState<UpdateStatus>({ kind: 'notChecked' })
  useEffect(() => {
    void api.updates().then(setStatus)
    return api.onUpdates(setStatus)
  }, [api])
  const ready = status.kind === 'ready'
  return (
    <>
      <Group>
        <Row label="Hotkey" about="Opens the panel from anywhere: modifiers (cmd, ctrl, alt, shift) and a key, joined with +.">
          <Field
            id="hotkey"
            value={app.hotkey}
            placeholder="alt+space"
            onCommit={(v) => v && write({ kind: 'hotkey', value: v })}
          />
        </Row>
        <Row label="Dock icon" about="Pico in the Dock; a click opens the panel.">
          <Switch data-testid="dock-icon" checked={app.dock_icon} onCheckedChange={(on) => write({ kind: 'dockIcon', value: on })} />
        </Row>
        <Row label="Menu bar icon" about="Pico in the menu bar: open it, check for updates, Settings, quit.">
          <Switch
            data-testid="menu-bar-icon"
            checked={app.menu_bar_icon}
            onCheckedChange={(on) => write({ kind: 'menuBarIcon', value: on })}
          />
        </Row>
      </Group>
      <Group title="Updates">
        <Row label={`Pico ${shown.settings.version}`} about={updateLabel(status, Date.now())}>
          <Button
            variant="outline"
            data-testid="update"
            disabled={busy(status)}
            onClick={() => (ready ? api.restartToUpdate() : api.checkForUpdates())}
          >
            {ready ? 'Restart to Update' : 'Check Now'}
          </Button>
        </Row>
        <Row label="Check automatically" about="Every few hours, downloading in the background; it's installed when you restart.">
          <Switch
            data-testid="automatic-updates"
            checked={automatic}
            onCheckedChange={(on) => write({ kind: 'automaticUpdates', value: on })}
          />
        </Row>
      </Group>
    </>
  )
}

function Appearance({ shown, write }: { shown: Shown; write: (s: Setting) => void }) {
  const a = shown.settings.config.appearance
  const dark = shown.look.dark
  const all = a.radius
  const radius = (id: string, own: Radius | null, otherwise: Radius, unset: string, setting: (r: Radius | null) => Setting) => (
    <Resettable id={id} set={own !== null} onReset={() => write(setting(null))}>
      <Stepper
        id={`${id}-step`}
        value={own !== null ? radiusLabel(own) : unset}
        dim={own === null}
        onStep={(up) => write(setting(stepRadius(own ?? otherwise, up)))}
      />
    </Resettable>
  )
  return (
    <>
      <Group title="Theme">
        <div className="themes">
          {shown.settings.themes.map((t) => {
            const c = dark ? t.dark : t.light
            return (
              <button
                type="button"
                key={t.name}
                data-testid={`theme-${t.name}`}
                className={`theme${t.name === a.theme ? ' selected' : ''}`}
                onClick={() => write({ kind: 'theme', value: t.name })}
              >
                <span className="strip">
                  {[c.bg, c.panel, c.raised, c.text, c.accent].map((col, i) => (
                    <span key={i} style={{ background: col }} />
                  ))}
                </span>
                <span className="name">{t.name}</span>
              </button>
            )
          })}
        </div>
        <Row label="Mode" about="Light, dark, or as the system is.">
          {/* One of three: a pressed segment can't be unpressed, only another chosen. */}
          <ToggleGroup
            className="rounded-md border bg-secondary p-0.5"
            spacing={0.5}
            value={[a.mode]}
            onValueChange={(v: string[]) => v[0] && write({ kind: 'mode', value: v[0] as Mode })}
          >
            {MODES.map((m, i) => (
              <ToggleGroupItem
                key={m}
                value={m}
                data-testid={`mode-${i}`}
                className="h-6 rounded-sm px-3 text-xs text-muted-foreground hover:bg-transparent aria-pressed:bg-background aria-pressed:text-foreground aria-pressed:shadow-xs"
              >
                {MODE_LABELS[m]}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </Row>
      </Group>
      <Group title="Text">
        <Row label="Font" about="A font installed on this Mac; empty for the system font.">
          <Field
            id="font"
            value={a.font === SYSTEM_FONT ? '' : a.font}
            placeholder="System"
            onCommit={(v) => write({ kind: 'font', value: v || SYSTEM_FONT })}
          />
        </Row>
        <Row label="Size" about="Ordinary text, in points; the prompt and small text follow.">
          <Stepper
            id="font-size"
            value={String(a.font_size)}
            onStep={(up) => write({ kind: 'fontSize', value: Math.min(Math.max(a.font_size + (up ? 0.5 : -0.5), FONT_SIZES.min), FONT_SIZES.max) })}
          />
        </Row>
      </Group>
      <Group title="Corners">
        <Row label="Corners" about={`Every element: 0 is square, full is a pill (the panel and boxes stop at ${ROUNDEST_BOX}).`}>
          {/* Unset, each element has its own default; a first step starts from the panel's. */}
          {radius('radius-all', all, DEFAULT_RADII.window, 'default', (r) => ({ kind: 'radius', value: r }))}
        </Row>
        {ELEMENT_ROWS.map(({ el, label, about }) => {
          const otherwise = all ?? DEFAULT_RADII[el]
          const unset = `${radiusLabel(otherwise)} · ${all !== null ? 'all' : 'default'}`
          return (
            <Row key={el} label={label} about={about}>
              {radius(`radius-${el}`, a.radii[el] ?? null, otherwise, unset, (r) => ({ kind: 'elementRadius', element: el, value: r }))}
            </Row>
          )
        })}
      </Group>
    </>
  )
}
