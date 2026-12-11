// Settings → Inbox → Snooze: what every snooze menu offers. Each option is a row: In an amount of
// minutes, hours, days or weeks; or Today, Tomorrow or a weekday at a time of day. At its end, what
// the menu would call it and when that would be now. They're listed as the menu lists them,
// soonest first, and nothing moves while you work: Add option puts a new row at the end, kept (and
// offered) once it's confirmed with ✓ or Return, its × throwing it away; a row changed is kept as
// it changes, and its ✓ puts the list in order again. Options can be removed, and the first ones
// restored.

import { type KeyboardEvent, useEffect, useState } from 'react'
import { Check, Clock, Plus, RotateCcw, X } from 'lucide-react'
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

/** An option as a row: its id keeps the row (and what's focused in it) as the list is put in
 * order. */
interface Row {
  id: string
  option: SnoozeOption
}

/** `options` as rows, their ids unlike any before (`made` says which making this is). */
const rowsOf = (options: SnoozeOption[], made: string): Row[] =>
  options.map((option, i) => ({ id: `${made}-${i}`, option }))

const inOrder = (rows: Row[]) => sortedOptions(rows, (r) => r.option, new Date())

export function SnoozeOptions(props: { options: SnoozeOption[]; write: (s: Setting) => void }) {
  const t = useT()
  const st = t.settings.snooze
  // Kept as they change: config.toml comes back with them a moment later (the same, so the rows
  // stay; changed elsewhere, they're made anew).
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
  /** The row added, not kept until it's confirmed. */
  const [draft, setDraft] = useState<Row | null>(null)
  /** Rows changed since the list was last put in order. */
  const [changed, setChanged] = useState<string[]>([])
  const [added, setAdded] = useState(0)
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 30_000)
    return () => clearInterval(timer)
  }, [])

  const keep = (list: Row[]) => {
    setRows(list)
    props.write({ kind: 'snoozeOptions', value: list.map((r) => r.option) })
  }
  /** Row `id` is now `o`: the draft's only here; one kept, kept at once, where it is. */
  const set = (id: string, o: SnoozeOption) => {
    if (draft?.id === id) {
      setDraft({ id, option: o })
      return
    }
    keep(rows.map((r) => (r.id === id ? { id, option: o } : r)))
    if (!changed.includes(id)) setChanged([...changed, id])
  }
  /** ✓: the draft kept, and the list in order. */
  const confirm = () => {
    keep(inOrder(draft ? [...rows, draft] : rows))
    setDraft(null)
    setChanged([])
  }
  const remove = (id: string) => {
    if (draft?.id === id) setDraft(null)
    else keep(rows.filter((r) => r.id !== id))
    setChanged(changed.filter((c) => c !== id))
  }
  const add = () => {
    setDraft({ id: `added-${added}`, option: { kind: 'in', amount: 30, unit: 'minutes' } })
    setAdded(added + 1)
  }
  const restore = () => {
    keep(inOrder(rowsOf(defaultSnoozeOptions(), `restored-${added}`)))
    setAdded(added + 1)
    setDraft(null)
    setChanged([])
  }

  const kinds: { value: Kind; label: string }[] = [
    { value: 'in', label: st.in },
    { value: 'today', label: st.today },
    { value: 'tomorrow', label: st.tomorrow },
    ...WEEKDAYS.map((d, i) => ({ value: d, label: t.snooze.weekday(i + 1) })),
  ]
  const shown = draft ? [...rows, draft] : rows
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
          disabled={
            !draft &&
            same(
              rows.map((r) => r.option),
              defaultSnoozeOptions(),
            )
          }
          onClick={restore}
        >
          <RotateCcw size={14} />
        </button>
      </div>
      <ul className="snooze-rows" aria-labelledby="setting-snooze">
        {shown.map(({ id, option: o }) => {
          const isDraft = draft?.id === id
          const pending = isDraft || changed.includes(id)
          const name = snoozeName(t, o)
          // As the menu would offer it now: nothing, if it's passed (today, at a time gone).
          const offered = snoozeMenu(t, [o], new Date(now))[0]
          const kind: Kind = o.kind === 'in' ? 'in' : o.day
          // Return in a field confirms it, as ✓ does.
          const onKey = (e: KeyboardEvent) => {
            if (pending && e.key === 'Enter' && e.target instanceof HTMLInputElement) {
              e.preventDefault()
              confirm()
            }
          }
          return (
            <li
              key={id}
              className="snooze-row"
              data-testid="snooze-row"
              data-draft={isDraft || undefined}
              data-pending={pending || undefined}
              onKeyDown={onKey}
            >
              <Select<Kind>
                items={kinds}
                value={kind}
                onValueChange={(k) => {
                  if (!k || k === kind) return
                  if (k === 'in') set(id, { kind: 'in', amount: 1, unit: 'hours' })
                  else set(id, { kind: 'at', day: k, time: o.kind === 'at' ? o.time : '09:00' })
                }}
              >
                <SelectTrigger
                  className="kind"
                  data-testid="snooze-kind"
                  aria-label={`${st.kind}: ${name}`}
                  autoFocus={isDraft}
                >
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
                    onValueChange={(v) => v !== null && v >= 1 && set(id, { ...o, amount: Math.round(v) })}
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
                      onChange={(e) => e.target.value && set(id, { ...o, time: e.target.value })}
                    />
                    <Clock size={14} aria-hidden />
                  </span>
                </>
              )}
              <span className="fill" />
              <span className="snooze-end">
                <span className="snooze-preview" data-testid="snooze-preview" title={name}>
                  <span>{name}</span>
                  <span className="when">{offered?.when ?? ''}</span>
                </span>
                {pending && (
                  <button
                    type="button"
                    className="icon confirm"
                    data-testid="snooze-confirm"
                    aria-label={st.confirm(name)}
                    title={st.confirm(name)}
                    onClick={confirm}
                  >
                    <Check size={14} />
                  </button>
                )}
              </span>
              <button
                type="button"
                className="icon"
                data-testid="snooze-remove"
                aria-label={isDraft ? st.discard : st.remove(name)}
                title={isDraft ? st.discard : st.remove(name)}
                onClick={() => remove(id)}
              >
                <X size={14} />
              </button>
            </li>
          )
        })}
      </ul>
      {shown.length < MAX_OPTIONS && !draft && (
        <div className="snooze-foot">
          <Button variant="ghost" data-testid="snooze-add" onClick={add}>
            <Plus />
            {st.add}
          </Button>
        </div>
      )}
    </div>
  )
}
