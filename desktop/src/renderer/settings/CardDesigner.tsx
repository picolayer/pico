// Settings → Inbox → Cards: how a card looks, as a browser lets you arrange its toolbar. A card as
// the inbox shows it on top, drawn as you change it; under it every part of its row, in order,
// each with a switch (the title always shows): drag one by its handle to move it, or move it with
// ↑ and ↓ from its handle; then each type's icon, and a way back to how cards first looked.

import { AlignLeft, Clock, GripVertical, Type as TitleIcon } from 'lucide-react'
import { type PointerEvent as ReactPointerEvent, type ReactNode, useLayoutEffect, useRef, useState } from 'react'
import { type CardLook, type CardPart, arranged, defaultCardLook } from '../../shared/cards'
import type { Setting } from '../../shared/edit'
import type { Card } from '../../shared/protocol'
import { Button } from '@/components/ui/button'
import { Switch } from '@/components/ui/switch'
import { CardRow } from '../inbox/CardRow'
import { PriorityIcon, TypeIcon } from '../inbox/icons'
import { IconPicker } from './IconPicker'

const PART_NAMES: Record<CardPart, string> = {
  unread: 'Unread dot',
  priority: 'Priority',
  type: 'Type icon',
  title: 'Title',
  summary: 'Summary',
  age: 'Age',
}

/** A decision and a note, as they'd come: one new, one read. */
function samples(now: number): Card[] {
  const card = { state: 'up' as const, blocks: [], options: [] }
  return [
    {
      ...card,
      key: 'decision',
      seq: 2,
      at: now - 4 * 60_000,
      new: true,
      kind: 'choice',
      priority: 'p1',
      title: 'The deploy stopped at a migration',
      summary: 'Retry it, or roll back?',
    },
    {
      ...card,
      key: 'note',
      seq: 1,
      at: now - 2 * 3_600_000,
      new: false,
      kind: 'note',
      priority: 'p3',
      title: 'PR #518 merged',
      summary: '12 of 12 checks passed',
    },
  ]
}

const nothing = () => {}

/** `order` with the part at `from` moved to `to`. */
function moved<T>(order: T[], from: number, to: number): T[] {
  const out = [...order]
  out.splice(to, 0, ...out.splice(from, 1))
  return out
}

interface Drag {
  from: number
  to: number
  /** Where the pointer took hold, and how far it has moved it since, in points. */
  y: number
  dy: number
  /** A row's height. */
  row: number
}

export function CardDesigner(props: { look: CardLook; write: (s: Setting) => void }) {
  const { look, write } = props
  // The parts as you've arranged them, the hidden ones too: ahead of the file while a change is on
  // its way, and kept where you put them. A change made in the file itself starts again from it.
  const isOn = (p: CardPart) => look.show.includes(p)
  const [order, setOrder] = useState(() => arranged(look.show))
  const [was, setWas] = useState(look.show)
  if (look.show !== was) {
    setWas(look.show)
    if (order.filter(isOn).join() !== look.show.join()) setOrder(arranged(look.show))
  }
  const [drag, setDrag] = useState<Drag | null>(null)
  const [now] = useState(() => Date.now())

  const arrangedNow = drag ? moved(order, drag.from, drag.to) : order
  const preview: CardLook = { ...look, show: arrangedNow.filter(isOn) }

  const commit = (next: CardPart[]) => {
    setOrder(next)
    write({ kind: 'cardParts', value: next.filter(isOn) })
  }
  const toggle = (p: CardPart, on: boolean) =>
    write({ kind: 'cardParts', value: order.filter((x) => (x === p ? on : isOn(x))) })

  // Moved with the keys, the handle keeps the keyboard where its row has gone.
  const handles = useRef(new Map<CardPart, HTMLButtonElement>())
  const refocus = useRef<CardPart | null>(null)
  useLayoutEffect(() => {
    if (refocus.current) handles.current.get(refocus.current)?.focus()
    refocus.current = null
  }, [order])

  const grab = (e: ReactPointerEvent<HTMLButtonElement>, from: number) => {
    if (e.button !== 0) return
    e.preventDefault()
    e.currentTarget.setPointerCapture(e.pointerId)
    const row = e.currentTarget.closest('.part')?.getBoundingClientRect().height ?? 40
    setDrag({ from, to: from, y: e.clientY, dy: 0, row })
  }
  const follow = (e: ReactPointerEvent) => {
    if (!drag) return
    const dy = e.clientY - drag.y
    const to = Math.min(Math.max(drag.from + Math.round(dy / drag.row), 0), order.length - 1)
    setDrag({ ...drag, dy, to })
  }
  const drop = () => {
    if (!drag) return
    setDrag(null)
    if (drag.to !== drag.from) commit(moved(order, drag.from, drag.to))
  }

  /** Where row `i` sits while one is dragged: the one dragged under the pointer, those it passed
   * moved up or down a row to make room. */
  const offset = (i: number): number => {
    if (!drag) return 0
    if (i === drag.from) return drag.dy
    if (drag.from < drag.to && i > drag.from && i <= drag.to) return -drag.row
    if (drag.from > drag.to && i >= drag.to && i < drag.from) return drag.row
    return 0
  }

  const marks: Record<CardPart, ReactNode> = {
    unread: <span className="new-mark" />,
    priority: <PriorityIcon level="p1" />,
    type: <TypeIcon icon={look.decision_icon} size={14} />,
    title: <TitleIcon size={14} />,
    summary: <AlignLeft size={14} />,
    age: <Clock size={14} />,
  }

  return (
    <div className="card-designer" data-testid="card-designer">
      <div className="card-preview" data-testid="card-preview" inert>
        <div className="sample-inbox">
          {samples(now).map((card) => (
            <CardRow
              key={card.key}
              id={`sample-${card.key}`}
              card={card}
              look={preview}
              hidden={false}
              selected={false}
              open={false}
              now={now}
              problem={null}
              onToggle={nothing}
              onAnswer={nothing}
              onUndo={nothing}
            />
          ))}
        </div>
      </div>
      <div className="part-list" data-dragging={drag !== null || undefined}>
        {order.map((p, i) => (
          <div
            key={p}
            className="part"
            data-testid={`part-${p}`}
            data-off={!isOn(p) || undefined}
            data-dragged={drag?.from === i || undefined}
            style={{ transform: offset(i) ? `translateY(${offset(i)}px)` : undefined }}
          >
            <button
              type="button"
              className="grip"
              aria-label={`Move ${PART_NAMES[p]}`}
              title="Drag to move, or ↑ ↓"
              data-testid={`move-${p}`}
              ref={(el) => {
                if (el) handles.current.set(p, el)
                else handles.current.delete(p)
              }}
              onPointerDown={(e) => grab(e, i)}
              onPointerMove={follow}
              onPointerUp={drop}
              onPointerCancel={() => setDrag(null)}
              onKeyDown={(e) => {
                const to = e.key === 'ArrowUp' ? i - 1 : e.key === 'ArrowDown' ? i + 1 : -1
                if (to < 0 || to >= order.length) return
                e.preventDefault()
                refocus.current = p
                commit(moved(order, i, to))
              }}
            >
              <GripVertical size={14} />
            </button>
            <span className="mark">{marks[p]}</span>
            <span className="name">{PART_NAMES[p]}</span>
            <Switch
              data-testid={`show-${p}`}
              aria-label={`Show ${PART_NAMES[p]}`}
              checked={isOn(p)}
              disabled={p === 'title'}
              onCheckedChange={(on) => toggle(p, on)}
            />
          </div>
        ))}
      </div>
      <div className="setting">
        <div className="label" id="setting-decision-icon">
          Decision icon
        </div>
        <IconPicker
          id="decision-icon"
          labelledBy="setting-decision-icon"
          value={look.decision_icon}
          onChange={(icon) => write({ kind: 'cardIcon', type: 'choice', value: icon })}
        />
      </div>
      <div className="setting">
        <div className="label" id="setting-note-icon">
          Note icon
        </div>
        <IconPicker
          id="note-icon"
          labelledBy="setting-note-icon"
          value={look.note_icon}
          onChange={(icon) => write({ kind: 'cardIcon', type: 'note', value: icon })}
        />
      </div>
      <div className="setting">
        <div className="label">Default look</div>
        <Button
          variant="outline"
          data-testid="cards-defaults"
          onClick={() => {
            const first = defaultCardLook()
            setOrder(first.show)
            write({ kind: 'cardLook', value: first })
          }}
        >
          Restore Defaults
        </Button>
      </div>
    </div>
  )
}
