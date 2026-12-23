// Settings → General: the hotkey, the icons, the language, updates, developer mode.

import { useEffect, useMemo, useState } from 'react'
import type { Setting } from '../../shared/edit'
import { LANGUAGES, messages } from '../../shared/i18n'
import { type UpdateStatus, busy, updateLabel } from '../../shared/updates'
import { useApi } from '../api'
import { useT } from '../i18n'
import { type Shown } from '../look'
import { DeveloperSettings } from './Developer'
import { type Entry, useWords } from './entry'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'

const en = messages('en')

/** A language by its own name, which isn't translated (System, which is, aside). */
function Language(props: { value: string; label: string | undefined }) {
  return <span translate={props.value === 'system' ? undefined : 'no'}>{props.label ?? props.value}</span>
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

export function useGeneral(shown: Shown | null, write: (s: Setting) => void): Entry[] {
  const api = useApi()
  const t = useT()
  const words = useWords()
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
  return useMemo(() => {
    if (!shown) return []
    const { app, updates } = shown.settings.config
    const st = t.settings
    const ready = status.kind === 'ready'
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
    ]
  }, [api, shown, t, words, write, status, now])
}
