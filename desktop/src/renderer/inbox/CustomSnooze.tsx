// Custom snooze: a card snoozed until any time. On a date at a time (the date from a calendar, the
// time typed), or for a while from now (an amount of minutes, hours, days or weeks). It says when
// that is, or that it has passed; Return snoozes. Edit snooze options opens Settings where the
// menu's own are (Settings → Inbox → Snooze).

import { type RefObject, useState } from 'react'
import { CalendarDays, Clock, Settings2 } from 'lucide-react'
import type { Card } from '../../shared/protocol'
import {
  MAX_AMOUNT,
  SNOOZE_UNITS,
  type SnoozeUnit,
  after,
  at as dayAt,
  dateOf,
  dayOf,
  whenText,
} from '../../shared/snooze'
import { Segments } from '@/components/segments'
import { Calendar } from '@/components/calendar'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogTitle,
} from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { NumberField } from '@/components/ui/number-field'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  selectTriggerClass,
} from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { useT } from '../i18n'

type Way = 'date' | 'duration'

const pad = (n: number) => String(n).padStart(2, '0')

/** Made anew each time it opens (its key is when): `at` is then, what it starts from. */
export function CustomSnooze(props: {
  open: boolean
  card: Card | null
  at: number
  onOpenChange: (open: boolean) => void
  onSnooze: (card: Card, until: number) => void
  onEditOptions: () => void
  /** Where the keyboard goes back to as it closes. */
  prompt: RefObject<HTMLInputElement | null>
}) {
  const t = useT()
  const d = t.snooze.dialog
  const opened = new Date(props.at)
  const inAnHour = new Date(props.at + 3_600_000)
  const [way, setWay] = useState<Way>('date')
  const [date, setDate] = useState(() => dayOf(inAnHour))
  const [time, setTime] = useState(() => `${pad(inAnHour.getHours())}:${pad(inAnHour.getMinutes())}`)
  const [picking, setPicking] = useState(false)
  const [amount, setAmount] = useState(1)
  const [unit, setUnit] = useState<SnoozeUnit>('hours')
  const until = way === 'date' ? dayAt(date, time) : after(opened, amount, unit)
  const passed = until !== null && until <= props.at
  const ok = until !== null && !passed && props.card !== null
  const snooze = () => {
    // A time that passed while the dialog was open isn't one to snooze until.
    if (!ok || !props.card || (way === 'date' && until <= new Date().getTime())) return
    // A while from now is from when it's snoozed, not from when the dialog opened.
    props.onSnooze(props.card, way === 'date' ? until : after(new Date(), amount, unit))
  }
  return (
    <Dialog open={props.open} onOpenChange={props.onOpenChange}>
      <DialogContent close={d.cancel} data-testid="custom-snooze" className="custom-snooze" finalFocus={props.prompt}>
        <DialogTitle id="snooze-title">{d.title}</DialogTitle>
        <DialogDescription>{d.description}</DialogDescription>
        <form
          className="custom-snooze-form"
          onSubmit={(e) => {
            e.preventDefault()
            snooze()
          }}
        >
          <Segments<Way>
            id="snooze-way"
            labelledBy="snooze-title"
            values={['date', 'duration']}
            labels={d.ways}
            value={way}
            onChange={setWay}
          />
          {way === 'date' ? (
            <div className="fields">
              <div className="field">
                <span>{d.date}</span>
                <Popover open={picking} onOpenChange={setPicking}>
                  <PopoverTrigger
                    render={
                      <button
                        type="button"
                        className={cn(selectTriggerClass, 'h-7 w-full [&>svg]:text-muted-foreground')}
                        data-testid="snooze-date"
                        aria-label={d.dateIs(t.snooze.calendar.date(dateOf(date).getTime()))}
                      />
                    }
                  >
                    <span>{t.snooze.calendar.date(dateOf(date).getTime())}</span>
                    <CalendarDays size={14} />
                  </PopoverTrigger>
                  <PopoverContent className="w-auto p-2" aria-label={t.snooze.calendar.choose}>
                    <Calendar
                      value={date}
                      min={dayOf(opened)}
                      today={dayOf(opened)}
                      onChange={(day) => {
                        setDate(day)
                        setPicking(false)
                      }}
                    />
                  </PopoverContent>
                </Popover>
              </div>
              <label>
                <span>{d.time}</span>
                <span className="time-field">
                  <Input
                    type="time"
                    data-testid="snooze-time"
                    required
                    value={time}
                    onChange={(e) => setTime(e.target.value)}
                  />
                  <Clock size={14} aria-hidden />
                </span>
              </label>
            </div>
          ) : (
            <div className="fields">
              <div className="field">
                <span>{d.amount}</span>
                <NumberField
                  data-testid="snooze-amount"
                  label={d.amount}
                  less={t.snooze.fewer}
                  more={t.snooze.more}
                  min={1}
                  max={MAX_AMOUNT}
                  value={amount}
                  onValueChange={(v) => v !== null && setAmount(Math.round(v))}
                />
              </div>
              <div className="field">
                <span id="snooze-unit">{d.unit}</span>
                <Select<SnoozeUnit>
                  items={SNOOZE_UNITS.map((u) => ({ value: u, label: t.snooze.units[u](amount) }))}
                  value={unit}
                  onValueChange={(v) => v && setUnit(v)}
                >
                  <SelectTrigger data-testid="snooze-unit" aria-labelledby="snooze-unit" className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {SNOOZE_UNITS.map((u) => (
                      <SelectItem key={u} value={u}>
                        {t.snooze.units[u](amount)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
            </div>
          )}
          <p className={passed ? 'snooze-when passed' : 'snooze-when'} data-testid="snooze-when" aria-live="polite">
            {until === null ? '' : passed ? d.passed : d.back(whenText(t, until, opened))}
          </p>
          <DialogFooter>
            <Button type="button" variant="ghost" data-testid="edit-snooze-options" onClick={props.onEditOptions}>
              <Settings2 />
              {d.editOptions}
            </Button>
            <span className="fill" />
            <DialogClose render={<Button type="button" variant="outline" />}>{d.cancel}</DialogClose>
            <Button type="submit" data-testid="snooze-submit" disabled={!ok}>
              {t.snooze.snooze}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  )
}
