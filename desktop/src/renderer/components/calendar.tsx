// A month to pick a day from, as a date picker's: the weeks from the day the language's weeks
// start on, days before `min` not to be had. A grid of days to the keyboard (←/→ a day, ↑/↓ a week,
// Page Up/Down a month, Home/End the week's ends, Return or Space picks), each said in full.

import { type KeyboardEvent, useEffect, useRef, useState } from 'react'
import { ChevronLeft, ChevronRight } from 'lucide-react'
import { firstDay } from '../../shared/i18n/format'
import { type Day, dateOf, dayOf, monthWeeks, sameDay } from '../../shared/snooze'
import { useT } from '../i18n'

const before = (a: Day, b: Day) => dateOf(a).getTime() < dateOf(b).getTime()

export function Calendar(props: { value: Day; onChange: (day: Day) => void; min?: Day; today?: Day }) {
  const t = useT()
  const [focused, setFocused] = useState(props.value)
  const [moved, setMoved] = useState(false)
  const grid = useRef<HTMLTableElement>(null)
  const { year, month } = focused
  const weeks = monthWeeks(year, month, firstDay(t.tag))
  const heading = t.snooze.calendar.month(new Date(year, month, 1).getTime())
  // The keyboard's day is focused as it moves (not as the calendar opens: the popup does that).
  useEffect(() => {
    if (moved) grid.current?.querySelector<HTMLButtonElement>('button[tabindex="0"]')?.focus()
  }, [focused, moved])
  const move = (day: Day) => {
    setFocused(props.min && before(day, props.min) ? props.min : day)
    setMoved(true)
  }
  const by = (days: number) => move(dayOf(new Date(year, month, focused.day + days)))
  const monthBy = (n: number) => {
    const last = new Date(year, month + n + 1, 0).getDate()
    move({
      year: new Date(year, month + n, 1).getFullYear(),
      month: (month + n + 12) % 12,
      day: Math.min(focused.day, last),
    })
  }
  const onKey = (e: KeyboardEvent) => {
    const rtl = getComputedStyle(e.currentTarget).direction === 'rtl'
    const steps: Record<string, () => void> = {
      ArrowLeft: () => by(rtl ? 1 : -1),
      ArrowRight: () => by(rtl ? -1 : 1),
      ArrowUp: () => by(-7),
      ArrowDown: () => by(7),
      PageUp: () => monthBy(-1),
      PageDown: () => monthBy(1),
      Home: () => by(-weeks.flat().findIndex((d) => sameDay(d, focused)) % 7),
      End: () => by(6 - (weeks.flat().findIndex((d) => sameDay(d, focused)) % 7)),
    }
    const step = steps[e.key]
    if (step) {
      e.preventDefault()
      e.stopPropagation()
      step()
    }
  }
  return (
    <div className="calendar" data-testid="calendar">
      <div className="calendar-head">
        <button
          type="button"
          className="icon"
          aria-label={t.snooze.calendar.previous}
          disabled={props.min !== undefined && !before(props.min, { year, month, day: 1 })}
          onClick={() => monthBy(-1)}
        >
          <ChevronLeft size={14} className="rtl:rotate-180" />
        </button>
        <span aria-live="polite">{heading}</span>
        <button type="button" className="icon" aria-label={t.snooze.calendar.next} onClick={() => monthBy(1)}>
          <ChevronRight size={14} className="rtl:rotate-180" />
        </button>
      </div>
      <table ref={grid} role="grid" aria-label={heading} onKeyDown={onKey}>
        <thead>
          <tr>
            {weeks[0].map((d) => (
              <th key={d.day} scope="col" abbr={t.snooze.weekday(dateOf(d).getDay() || 7)}>
                {t.snooze.calendar.weekday(dateOf(d).getDay() || 7)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {weeks.map((week) => (
            <tr key={`${week[0].month}-${week[0].day}`}>
              {week.map((d) => {
                const picked = sameDay(d, props.value)
                const out = props.min !== undefined && before(d, props.min)
                return (
                  <td key={d.day} role="gridcell" aria-selected={picked}>
                    <button
                      type="button"
                      tabIndex={sameDay(d, focused) ? 0 : -1}
                      data-outside={d.month !== month || undefined}
                      data-picked={picked || undefined}
                      data-today={(props.today && sameDay(d, props.today)) || undefined}
                      aria-label={t.snooze.calendar.day(dateOf(d).getTime())}
                      disabled={out}
                      onClick={() => {
                        setFocused(d)
                        props.onChange(d)
                      }}
                    >
                      {d.day}
                    </button>
                  </td>
                )
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
