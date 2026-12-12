// Settings → Inbox → Cards: how a card looks, arranged as a shell prompt is. A card as the inbox
// shows it on top, drawn as you change it; how many lines it has (one to three); under it every
// part, in order, each with a switch (the title always shows), and where each line after the first
// starts: drag a part by its handle to move it, onto another line too, or move it with ↑ and ↓
// from its handle; then each type's icon, and a way back to how cards first looked. The card's id
// is among the parts in developer mode only, as it only shows then.

import {
  AlignLeft,
  Briefcase,
  Clock,
  FolderGit2,
  GitPullRequest,
  GripVertical,
  Hash,
  MessageSquareQuote,
  Type as TitleIcon,
  Users,
} from 'lucide-react'
import {
  type PointerEvent as ReactPointerEvent,
  type ReactNode,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import {
  type CardLook,
  type CardPart,
  MAX_LINES,
  type Slot,
  arranged,
  defaultCardLook,
  isPart,
  linesOf,
  withLines,
} from '../../shared/cards'
import type { Setting } from '../../shared/edit'
import type { Messages } from '../../shared/i18n'
import type { Card, Entity } from '../../shared/protocol'
import { Segments } from '../components/segments'
import { Button } from '@/components/ui/button'
import { Switch } from '@/components/ui/switch'
import { useT } from '../i18n'
import { CardRow } from '../inbox/CardRow'
import { PriorityIcon, TypeIcon } from '../inbox/icons'
import { IconPicker } from './IconPicker'

/** What the sample cards are about, by key. */
function sampleEntities(t: Messages): Map<string, Entity> {
  const s = t.designer.sample
  const all: Entity[] = [
    { key: 'context:work', type: 'context', name: s.context },
    { key: 'project:platform', type: 'project', name: s.project },
    { key: 'project:platform/ingest', type: 'project', name: s.subproject, part_of: 'project:platform' },
    { key: 'ref:512', type: 'ref', kind: 'issue', title: s.issue, state: 'open', number: 512 },
    { key: 'ref:518', type: 'ref', kind: 'pull', title: s.pull, state: 'merged', number: 518 },
    { key: 'person:jo', type: 'person', name: s.jo },
    { key: 'person:ana', type: 'person', name: s.ana },
  ]
  return new Map(all.map((e) => [e.key, e]))
}

/** A decision and a note, as they'd come: one new, one read. */
function samples(t: Messages, now: number): Card[] {
  const card = { state: 'up' as const, blocks: [], options: [] }
  return [
    {
      ...card,
      key: 'c12',
      seq: 2,
      at: now - 4 * 60_000,
      new: true,
      kind: 'choice',
      priority: 'p1',
      about: ['context:work', 'project:platform/ingest', 'ref:512', 'person:jo'],
      sources: [
        {
          key: 'm1',
          source: 'slack',
          conversation: t.designer.sample.channel,
          name: t.designer.sample.bot,
          text: '',
        },
      ],
      ...t.designer.sample.decision,
    },
    {
      ...card,
      key: 'c9',
      seq: 1,
      at: now - 2 * 3_600_000,
      new: false,
      kind: 'note',
      priority: 'p3',
      about: ['context:work', 'project:platform', 'ref:518', 'person:ana'],
      ...t.designer.sample.note,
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

export function CardDesigner(props: { look: CardLook; developer: boolean; write: (s: Setting) => void }) {
  const { look, write } = props
  const t = useT()
  // The parts as you've arranged them, the hidden ones too: ahead of the file while a change is on
  // its way, and kept where you put them. A change made in the file itself starts again from it.
  const isOn = (p: CardPart) => look.show.some((line) => line.includes(p))
  const [order, setOrder] = useState(() => arranged(look.show))
  const [was, setWas] = useState(look.show)
  if (look.show !== was) {
    setWas(look.show)
    if (JSON.stringify(linesOf(order, isOn)) !== JSON.stringify(look.show)) setOrder(arranged(look.show))
  }
  const [drag, setDrag] = useState<Drag | null>(null)
  const [now] = useState(() => Date.now())
  const entities = useMemo(() => sampleEntities(t), [t])
  const lineCount = order.filter((s) => !isPart(s)).length + 1

  // The rows listed: every part but the id, outside developer mode. A move among them keeps the id
  // where it was.
  const listed = props.developer ? order : order.filter((s) => s !== 'id')
  const whole = (next: Slot[]): Slot[] => {
    if (props.developer) return next
    const out = [...next]
    out.splice(order.indexOf('id'), 0, 'id')
    return out
  }
  const arrangedNow = whole(drag ? moved(listed, drag.from, drag.to) : listed)
  const preview: CardLook = { ...look, show: linesOf(arrangedNow, isOn) }

  const commit = (next: Slot[]) => {
    const all = whole(next)
    setOrder(all)
    write({ kind: 'cardParts', value: linesOf(all, isOn) })
  }
  const toggle = (p: CardPart, on: boolean) =>
    write({ kind: 'cardParts', value: linesOf(order, (x) => (x === p ? on : isOn(x))) })
  const setLines = (n: number) => {
    const next = withLines(order, n)
    setOrder(next)
    write({ kind: 'cardParts', value: linesOf(next, isOn) })
  }

  // Moved with the keys, the handle keeps the keyboard where its row has gone.
  const handles = useRef(new Map<CardPart, HTMLButtonElement>())
  const refocus = useRef<CardPart | null>(null)
  const LINE_COUNTS = Array.from({ length: MAX_LINES }, (_, i) => String(i + 1))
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
    const to = Math.min(Math.max(drag.from + Math.round(dy / drag.row), 0), listed.length - 1)
    setDrag({ ...drag, dy, to })
  }
  const drop = () => {
    if (!drag) return
    setDrag(null)
    if (drag.to !== drag.from) commit(moved(listed, drag.from, drag.to))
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
    id: <Hash size={14} />,
    unread: <span className="new-mark" />,
    priority: <PriorityIcon level="p1" />,
    type: <TypeIcon icon={look.decision_icon} size={14} />,
    title: <TitleIcon size={14} />,
    summary: <AlignLeft size={14} />,
    age: <Clock size={14} />,
    context: <Briefcase size={14} />,
    project: <FolderGit2 size={14} />,
    refs: <GitPullRequest size={14} />,
    source: <MessageSquareQuote size={14} />,
    people: <Users size={14} />,
  }

  return (
    <div className="card-designer" data-testid="card-designer">
      <div className="card-preview" data-testid="card-preview" inert>
        <div className="sample-inbox">
          {samples(t, now).map((card) => (
            <CardRow
              key={card.key}
              id={`sample-${card.key}`}
              card={card}
              look={preview}
              entities={entities}
              hidden={false}
              selected={false}
              open={false}
              now={now}
              developer={props.developer}
              problem={null}
              onToggle={nothing}
              onAnswer={nothing}
              onUndo={nothing}
            />
          ))}
        </div>
      </div>
      <div className="setting">
        <div className="label" id="setting-card-lines">
          {t.designer.lines}
        </div>
        <Segments
          id="card-lines"
          labelledBy="setting-card-lines"
          values={LINE_COUNTS}
          labels={Object.fromEntries(LINE_COUNTS.map((n) => [n, n]))}
          value={String(lineCount)}
          onChange={(n) => setLines(Number(n))}
        />
      </div>
      <div className="part-list" data-dragging={drag !== null || undefined}>
        {listed.map((p, i) =>
          isPart(p) ? (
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
                aria-label={t.designer.move(t.designer.parts[p])}
                title={t.designer.moveHint}
                data-testid={`move-${p}`}
                ref={(el) => {
                  if (el) handles.current.set(p, el)
                  else handles.current.delete(p)
                }}
                onPointerDown={(e) => grab(e, i)}
                onPointerMove={follow}
                onPointerUp={drop}
                onPointerCancel={() => setDrag(null)}
                onLostPointerCapture={() => setDrag(null)}
                onKeyDown={(e) => {
                  const to = e.key === 'ArrowUp' ? i - 1 : e.key === 'ArrowDown' ? i + 1 : -1
                  if (to < 0 || to >= listed.length) return
                  e.preventDefault()
                  refocus.current = p
                  commit(moved(listed, i, to))
                }}
              >
                <GripVertical size={14} />
              </button>
              <span className="mark">{marks[p]}</span>
              <span className="name">{t.designer.parts[p]}</span>
              <Switch
                data-testid={`show-${p}`}
                aria-label={t.designer.show(t.designer.parts[p])}
                checked={isOn(p)}
                disabled={p === 'title'}
                onCheckedChange={(on) => toggle(p, on)}
              />
            </div>
          ) : (
            // Where a line starts: parts move past it, onto that line or off it.
            <div
              key={p}
              className="line-start"
              data-testid={`line-start-${p.slice(4)}`}
              style={{ transform: offset(i) ? `translateY(${offset(i)}px)` : undefined }}
            >
              {t.designer.line(Number(p.slice(4)))}
            </div>
          ),
        )}
      </div>
      <div className="setting">
        <div className="label" id="setting-decision-icon">
          {t.designer.decisionIcon}
        </div>
        <IconPicker
          id="decision-icon"
          labelledBy="setting-decision-icon"
          value={look.decision_icon}
          onChange={(icon) => write({ kind: 'decisionIcon', value: icon })}
        />
      </div>
      <div className="setting">
        <div className="label" id="setting-note-icon">
          {t.designer.noteIcon}
        </div>
        <IconPicker
          id="note-icon"
          labelledBy="setting-note-icon"
          value={look.note_icon}
          onChange={(icon) => write({ kind: 'noteIcon', value: icon })}
        />
      </div>
      <div className="setting">
        <div className="label">{t.designer.defaultLook}</div>
        <Button
          variant="outline"
          data-testid="cards-defaults"
          onClick={() => {
            const first = defaultCardLook()
            setOrder(arranged(first.show))
            write({ kind: 'cardLook', value: first })
          }}
        >
          {t.designer.restoreDefaults}
        </Button>
      </div>
    </div>
  )
}
