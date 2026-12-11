// Settings → Inbox → Snooze: what every snooze menu offers. Each option is a row: In an amount of
// minutes, hours, days or weeks; or Today, Tomorrow or a weekday at a time of day. At its end, what
// the menu would call it and when that would be now. They're listed as the menu lists them,
// soonest first: in order again once one is added or changed (what's typed, once it's done, so a
// row doesn't move from under the keys). Options can be removed, and the first ones restored.

import { useEffect, useRef, useState } from 'react'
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
  sortedOptions,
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

/** An option as a row: its id keeps the row (and what's focused in it) as the list is sorted. */
interface Row {
  id: string
  option: SnoozeOption
}

/** `options` as rows, their ids unlike any before (`made` says which making this is). */
const rowsOf = (options: SnoozeOption[], made: string): Row[] =>
  options.map((option, i) => ({ id: `${made}-${i}`, option }))

export function SnoozeOptions(props: { options: SnoozeOption[]; write: (s: Setting) => void }) {
  const t = useT()
  const st = t.settings.snooze
  // Changed here at once, and written: config.toml comes back with them a moment later (the same,
  // so the rows stay; changed elsewhere, they're made anew).
  const [made, setMade] = useState(0)
  const [rows, setRows] = useState(() => rowsOf(props.options, 'given-0'))
  const [given, setGiven] = useState(props.options)
  if (!same(given, props.options)) {
    setGiven(props.options)
    if (
      !same(
        rows.map((r) => r.option),
        props.options,
      )
    ) {
      setMade(made + 1)
      setRows(rowsOf(props.options, `given-${made + 1}`))
    }
  }
  // The rows as last changed, for a change made at once after another (a key both changes and
  // commits an amount).
  const latest = useRef(rows)
  useEffect(() => {
    latest.current = rows
  }, [rows])
  const added = useRef(0)
  const options = rows.map((r) => r.option)
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 30_000)
    return () => clearInterval(timer)
  }, [])
  /** Change the rows, in order again (`sort`) or as they are, and write them. */
  const change = (f: (rows: Row[]) => Row[], sort: boolean) => {
    const next = f(latest.current)
    const list = sort ? sortedOptions(next, (r) => r.option, new Date()) : next
    latest.current = list
    setRows(list)
    props.write({ kind: 'snoozeOptions', value: list.map((r) => r.option) })
  }
  const set = (id: string, o: SnoozeOption, sort = true) =>
    change((rs) => rs.map((r) => (r.id === id ? { id, option: o } : r)), sort)
  const resort = () => change((rs) => rs, true)
  const kinds: { value: Kind; label: string }[] = [
    { value: 'in', label: st.in },
    { value: 'today', label: st.today },
    { value: 'tomorrow', label: st.tomorrow },
    ...WEEKDAYS.map((d, i) => ({ value: d, label: t.snooze.weekday(i + 1) })),
  ]
  const first = defaultSnoozeOptions()
  return (
    <div className="snooze-options" data-testid="snooze-options">
      <div className="setting snooze-head">
        <div className="label" id="setting-snooze">
          {st.label}
        </div>
        <button
          type="button"
          className="icon"
          data-testid="snooze-defaults"
          aria-label={st.restore}
          title={st.restore}
          disabled={same(options, first)}
          onClick={() => change(() => rowsOf(first, `restored-${added.current++}`), true)}
        >
          <RotateCcw size={14} />
        </button>
      </div>
      <ul className="snooze-rows" aria-labelledby="setting-snooze">
        {rows.map(({ id, option: o }) => {
          const name = snoozeName(t, o)
          // As the menu would offer it now: nothing, if it's passed (today, at a time gone).
          const offered = snoozeMenu(t, [o], new Date(now))[0]
          const kind: Kind = o.kind === 'in' ? 'in' : o.day
          return (
            <li key={id} className="snooze-row" data-testid="snooze-row">
              <Select<Kind>
                items={kinds}
                value={kind}
                onValueChange={(k) => {
                  if (!k || k === kind) return
                  if (k === 'in') set(id, { kind: 'in', amount: 1, unit: 'hours' })
                  else set(id, { kind: 'at', day: k, time: o.kind === 'at' ? o.time : '09:00' })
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
                    onValueChange={(v) => v !== null && v >= 1 && set(id, { ...o, amount: Math.round(v) }, false)}
                    onValueCommitted={resort}
                  />
                  <Select<SnoozeUnit>
                    items={SNOOZE_UNITS.map((u) => ({ value: u, label: t.snooze.units[u](o.amount) }))}
                    value={o.unit}
                    onValueChange={(u) => u && set(id, { ...o, unit: u })}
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
                      onChange={(e) => e.target.value && set(id, { ...o, time: e.target.value }, false)}
                      onBlur={resort}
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
                onClick={() => change((rs) => rs.filter((r) => r.id !== id), false)}
              >
                <X size={14} />
              </button>
            </li>
          )
        })}
      </ul>
      {options.length < MAX_OPTIONS && (
        <div className="snooze-foot">
          <Button
            variant="ghost"
            data-testid="snooze-add"
            onClick={() =>
              change(
                (rs) => [
                  ...rs,
                  { id: `added-${added.current++}`, option: { kind: 'in', amount: 30, unit: 'minutes' } },
                ],
                true,
              )
            }
          >
            <Plus />
            {st.add}
          </Button>
        </div>
      )}
    </div>
  )
}
