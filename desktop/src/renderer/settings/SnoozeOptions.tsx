// Settings → Inbox → Snooze: what every snooze menu offers. Each option is a row: In an amount of
// minutes, hours, days or weeks; or Today, Tomorrow or a weekday at a time of day. Beside it, what
// the menu would call it and when that would be now; under them, the menu as it would show now.
// Options can be added (up to a dozen) and removed, and the first ones restored.

import { useEffect, useState } from 'react'
import { Clock, Plus, RotateCcw, X } from 'lucide-react'
import type { Setting } from '../../shared/edit'
import {
  MAX_AMOUNT,
  MAX_OPTIONS,
  SNOOZE_UNITS,
  type SnoozeDay,
  type SnoozeOption,
  type SnoozeUnit,
  WEEKDAYS,
  defaultSnoozeOptions,
  snoozeMenu,
  snoozeName,
  snoozeText,
} from '../../shared/snooze'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { NumberField } from '@/components/ui/number-field'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { useT } from '../i18n'

/** What a row's first menu picks: In (an amount of time), or a day. */
type Kind = 'in' | SnoozeDay

const same = (a: SnoozeOption[], b: SnoozeOption[]) =>
  a.length === b.length && a.every((o, i) => snoozeText(o) === snoozeText(b[i]))

export function SnoozeOptions(props: { options: SnoozeOption[]; write: (s: Setting) => void }) {
  const t = useT()
  const st = t.settings.snooze
  // Changed here at once, and written: config.toml comes back with them a moment later.
  const [options, setOptions] = useState(props.options)
  const [given, setGiven] = useState(props.options)
  if (!same(given, props.options)) {
    setGiven(props.options)
    setOptions(props.options)
  }
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 30_000)
    return () => clearInterval(timer)
  }, [])
  const change = (next: SnoozeOption[]) => {
    setOptions(next)
    props.write({ kind: 'snoozeOptions', value: next })
  }
  const set = (i: number, o: SnoozeOption) => change(options.map((x, j) => (j === i ? o : x)))
  const kinds: { value: Kind; label: string }[] = [
    { value: 'in', label: st.in },
    { value: 'today', label: st.today },
    { value: 'tomorrow', label: st.tomorrow },
    ...WEEKDAYS.map((d, i) => ({ value: d, label: t.snooze.weekday(i + 1) })),
  ]
  const menu = snoozeMenu(t, options, new Date(now))
    .map((c) => c.name)
    .concat(t.snooze.indefinitely)
  const first = defaultSnoozeOptions()
  return (
    <div className="snooze-options" data-testid="snooze-options">
      <div className="setting snooze-head">
        <div>
          <div className="label" id="setting-snooze">
            {st.label}
          </div>
          <p className="setting-hint">{st.description}</p>
        </div>
        <button
          type="button"
          className="icon"
          data-testid="snooze-defaults"
          aria-label={st.restore}
          title={st.restore}
          disabled={same(options, first)}
          onClick={() => change(first)}
        >
          <RotateCcw size={14} />
        </button>
      </div>
      <ul className="snooze-rows" aria-labelledby="setting-snooze">
        {options.map((o, i) => {
          const name = snoozeName(t, o)
          // As the menu would offer it now: nothing, if it's passed (today, at a time gone).
          const offered = snoozeMenu(t, [o], new Date(now))[0]
          const kind: Kind = o.kind === 'in' ? 'in' : o.day
          return (
            // Rows are their place in the list: one removed, the rest move up.
            <li key={i} className="snooze-row" data-testid="snooze-row">
              <Select<Kind>
                items={kinds}
                value={kind}
                onValueChange={(k) => {
                  if (!k || k === kind) return
                  if (k === 'in') set(i, { kind: 'in', amount: 1, unit: 'hours' })
                  else set(i, { kind: 'at', day: k, time: o.kind === 'at' ? o.time : '09:00' })
                }}
              >
                <SelectTrigger className="kind" data-testid="snooze-kind" aria-label={`${st.kind}: ${name}`}>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {kinds.map((k) => (
                    <SelectItem key={k.value} value={k.value}>
                      {k.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              {o.kind === 'in' ? (
                <>
                  <NumberField
                    className="amount"
                    data-testid="snooze-amount"
                    label={`${st.amount}: ${name}`}
                    less={t.snooze.fewer}
                    more={t.snooze.more}
                    min={1}
                    max={MAX_AMOUNT}
                    value={o.amount}
                    onValueChange={(v) => v !== null && v >= 1 && set(i, { ...o, amount: Math.round(v) })}
                  />
                  <Select<SnoozeUnit>
                    items={SNOOZE_UNITS.map((u) => ({ value: u, label: t.snooze.units[u](o.amount) }))}
                    value={o.unit}
                    onValueChange={(u) => u && set(i, { ...o, unit: u })}
                  >
                    <SelectTrigger className="unit" data-testid="snooze-unit" aria-label={`${st.unit}: ${name}`}>
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      {SNOOZE_UNITS.map((u) => (
                        <SelectItem key={u} value={u}>
                          {t.snooze.units[u](o.amount)}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </>
              ) : (
                <>
                  <span className="at">{st.at}</span>
                  <span className="time-field">
                    <Input
                      type="time"
                      data-testid="snooze-time"
                      aria-label={`${st.time}: ${name}`}
                      required
                      value={o.time}
                      onChange={(e) => e.target.value && set(i, { ...o, time: e.target.value })}
                    />
                    <Clock size={14} aria-hidden />
                  </span>
                </>
              )}
              <span className="fill" />
              <span className="snooze-preview" data-testid="snooze-preview" title={name}>
                <span>{name}</span>
                <span className="when">{offered?.when ?? ''}</span>
              </span>
              <button
                type="button"
                className="icon"
                data-testid="snooze-remove"
                aria-label={st.remove(name)}
                title={st.remove(name)}
                onClick={() => change(options.filter((_, j) => j !== i))}
              >
                <X size={14} />
              </button>
            </li>
          )
        })}
      </ul>
      <div className="snooze-foot">
        <p className="setting-hint" data-testid="snooze-menu-now">
          {st.menuNow(menu.join(' · '))}
        </p>
        {options.length < MAX_OPTIONS && (
          <Button
            variant="ghost"
            data-testid="snooze-add"
            onClick={() => change([...options, { kind: 'in', amount: 30, unit: 'minutes' }])}
          >
            <Plus />
            {st.add}
          </Button>
        )}
      </div>
    </div>
  )
}
