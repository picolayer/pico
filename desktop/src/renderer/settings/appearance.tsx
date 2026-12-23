// Settings → Appearance: how Pico looks on this Mac.

import { useMemo } from 'react'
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
import { VISIONS } from '../../shared/legible'
import { useFontFamilies } from '../fonts'
import { useT } from '../i18n'
import { type Shown } from '../look'
import { FontPicker } from './FontPicker'
import { type Entry, useWords } from './entry'
import { Segments } from '@/components/segments'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'

/** The sizes offered for text, in points (any other in range can be set in config.toml). */
const SIZES = [10, 11, 12, 13, 13.5, 14, 15, 16, 17, 18, 20, 22, 24]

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

/** The font picker, over the fonts on this Mac. */
function InstalledFonts(props: { value: string; onChange: (font: string) => void }) {
  const installed = useFontFamilies()
  const fonts = useMemo(() => {
    // The font set stays in the list even when it isn't installed (Pico says so above).
    const known = props.value === SYSTEM_FONT || installed.includes(props.value)
    return [SYSTEM_FONT, ...(known ? installed : [props.value, ...installed])]
  }, [installed, props.value])
  return (
    <FontPicker
      labelledBy="setting-font"
      value={props.value}
      fonts={fonts}
      onChange={props.onChange}
      className="w-55"
    />
  )
}

export function useAppearance(shown: Shown | null, write: (s: Setting) => void): Entry[] {
  const t = useT()
  const words = useWords()
  return useMemo(() => {
    if (!shown) return []
    const { app, appearance: a, accessibility } = shown.settings.config
    const st = t.settings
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
    return [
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
            <InstalledFonts value={a.font} onChange={(f) => write({ kind: 'font', value: f })} />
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
    ]
  }, [shown, t, words, write])
}
