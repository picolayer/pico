// Settings → Inbox: dictation, taking answers back, how cards look, snoozing.

import { useMemo } from 'react'
import { extensionsOf } from '../../shared/about'
import { PEOPLE_STYLES, defaultCardLook } from '../../shared/cards'
import type { Setting } from '../../shared/edit'
import type { Change, View } from '../../shared/protocol'
import { defaultSnoozeOptions } from '../../shared/snooze'
import { useT } from '../i18n'
import { type Shown } from '../look'
import { CardDesigner } from './CardDesigner'
import { IconPicker } from './IconPicker'
import { SnoozeOptions } from './SnoozeOptions'
import { type Entry, same, useWords } from './entry'
import { useDictators } from './hooks'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'

/** How long you can have to take an answer back, in seconds. */
const HOLDS = [0, 3, 5, 10, 30]

export function useInbox(
  shown: Shown | null,
  write: (s: Setting) => void,
  view: View,
  change: (c: Change) => void,
): Entry[] {
  const t = useT()
  const words = useWords()
  const dictators = useDictators(shown?.settings.config.inbox.dictation ?? 'macos')
  const { entities, settings } = view
  const extensions = useMemo(() => extensionsOf(entities), [entities])
  return useMemo(() => {
    if (!shown) return []
    const { inbox } = shown.settings.config
    const st = t.settings
    const { hold } = settings
    const holds = [...new Set([...HOLDS, hold.answers])]
      .sort((x, y) => x - y)
      .map((s) => ({ value: s, label: s ? t.time.short.seconds(s) : st.undo.none }))
    /** How cards first look, for the restores. */
    const first = defaultCardLook()
    return [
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
        section: null,
        label: st.undo.label,
        id: 'undo',
        words: words('undo'),
        control: (
          <Select
            items={holds}
            value={hold.answers}
            onValueChange={(v) => v !== null && change({ set: 'hold', hold: { answers: v } })}
          >
            <SelectTrigger data-testid="undo" aria-labelledby="setting-undo">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {holds.map((h) => (
                <SelectItem key={h.value} value={h.value}>
                  {h.label}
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
    ]
  }, [shown, t, words, write, extensions, dictators, settings, change])
}
