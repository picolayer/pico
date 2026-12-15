// Settings → Inbox → Cards: how a card looks, arranged as a shell prompt is. A card as the inbox
// shows it on top, drawn as you change it; how many lines it has (one to three); under it every
// part, in order, each with a switch (the title always shows), and where each line after the first
// starts: drag a part by its handle to move it, onto another line too, or move it with ↑ and ↓
// from its handle. (How people show, each type's icon and the way back to how cards first looked
// are Settings' own rows and sections.) The card's id is among the parts in developer mode only,
// as it only shows then.

import {
  AlignLeft,
  Briefcase,
  Clock,
  FolderGit2,
  GitPullRequest,
  GripVertical,
  Hash,
  MessageSquareQuote,
  MoveHorizontal,
  Puzzle,
  Plus,
  Space,
  X,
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
  type ExtPart,
  type Filler,
  type LinePart,
  isExt,
  isFiller,
  isPart,
  linesOf,
  withLines,
} from '../../shared/cards'
import type { Setting } from '../../shared/edit'
import type { Messages } from '../../shared/i18n'
import type { Card, Entity, EntityOf } from '../../shared/protocol'
import { Segments } from '../components/segments'
import { Button } from '@/components/ui/button'
import { Switch } from '@/components/ui/switch'
import { useNow } from '../clock'
import { useT } from '../i18n'
import { CardRow } from '../inbox/CardRow'
import { PriorityIcon, TypeIcon } from '../inbox/icons'

const LINE_COUNTS = Array.from({ length: MAX_LINES }, (_, i) => String(i + 1))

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
function samples(t: Messages, now: number, offered: ExtPart[], extensions: EntityOf<'extension'>[]): Card[] {
  // Each extension's field, on the sample cards, says what it is.
  const fields = Object.fromEntries(
    offered.map((p) => {
      const [id, field] = p.slice(4).split('/')
      const spec = extensions.find((e) => e.key === `extension:${id}`)?.fields.find((f) => f.id === field)
      return [p.slice(4), { text: spec?.label ?? field, progress: 60 }]
    }),
  )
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
      fields,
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

export function CardDesigner(props: {
  look: CardLook
  developer: boolean
  /** The extensions the hub knows: each of their fields is a part. */
  extensions: EntityOf<'extension'>[]
  write: (s: Setting) => void
}) {
  const { look, write } = props
  const t = useT()
  const offered = props.extensions.flatMap((e) =>
    e.fields.map((f) => `ext:${e.key.slice('extension:'.length)}/${f.id}` as ExtPart),
  )
  // The parts as you've arranged them, the hidden ones too: ahead of the file while a change is on
  // its way, and kept where you put them. A change made in the file itself starts again from it.
  const isOn = (p: CardPart | ExtPart) => look.show.some((line) => line.includes(p))
  const [order, setOrder] = useState(() => arranged(look.show, offered))
  const [was, setWas] = useState(look.show)
  if (look.show !== was) {
    setWas(look.show)
    if (JSON.stringify(linesOf(order, isOn)) !== JSON.stringify(look.show)) setOrder(arranged(look.show, offered))
  }
  // An extension that's come since: its parts at the end, off.
  const missing = offered.filter((p) => !order.includes(p))
  if (missing.length > 0) setOrder([...order, ...missing])
  const [drag, setDrag] = useState<Drag | null>(null)
  // The samples' ages, from the clock their rows read.
  const now = useNow()
  const entities = useMemo(() => {
    const all = sampleEntities(t)
    for (const e of props.extensions) all.set(e.key, e)
    return all
  }, [t, props.extensions])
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
  const toggle = (p: CardPart | ExtPart, on: boolean) =>
    write({ kind: 'cardParts', value: linesOf(order, (x) => (x === p ? on : isOn(x))) })
  const setLines = (n: number) => {
    const next = withLines(order, n)
    setOrder(next)
    write({ kind: 'cardParts', value: linesOf(next, isOn) })
  }

  // Moved with the keys, the handle keeps the keyboard where its row has gone.
  const handles = useRef(new Map<string, HTMLButtonElement>())
  const refocus = useRef<string | null>(null)
  useLayoutEffect(() => {
    if (refocus.current) handles.current.get(refocus.current)?.focus()
    refocus.current = null
  }, [order])

  const grab = (e: ReactPointerEvent<HTMLButtonElement>, from: number) => {
    // Rows move by a part's height as drawn (--part-height: it follows the text size).
    const part = e.currentTarget.closest('.part')
    if (e.button !== 0 || !part) return
    e.preventDefault()
    e.currentTarget.setPointerCapture(e.pointerId)
    setDrag({ from, to: from, y: e.clientY, dy: 0, row: part.getBoundingClientRect().height })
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

  const nameOf = (p: LinePart) => {
    if (isFiller(p)) return t.designer.fillers[p]
    if (!isExt(p)) return t.designer.parts[p]
    const [id, field] = p.slice(4).split('/')
    const e = props.extensions.find((x) => x.key === `extension:${id}`)
    return t.designer.extPart(e?.name ?? id, e?.fields.find((f) => f.id === field)?.label ?? field)
  }
  const fillerMarks: Record<Filler, ReactNode> = {
    spacer: <MoveHorizontal size={14} />,
    space: <Space size={14} />,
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
          {samples(t, now, offered, props.extensions).map((card, i, all) => (
            <CardRow
              key={card.key}
              id={`sample-${card.key}`}
              card={card}
              look={preview}
              entities={entities}
              size={all.length}
              at={i + 1}
              selected={false}
              open={false}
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
              key={keyOf(listed, i)}
              className="part"
              data-testid={`part-${keyOf(listed, i)}`}
              data-off={(!isFiller(p) && !isOn(p)) || undefined}
              data-dragged={drag?.from === i || undefined}
              style={{ transform: offset(i) ? `translateY(${offset(i)}px)` : undefined }}
            >
              <button
                type="button"
                className="grip"
                aria-label={t.designer.move(nameOf(p))}
                title={t.designer.moveHint}
                data-testid={`move-${keyOf(listed, i)}`}
                ref={(el) => {
                  if (el) handles.current.set(keyOf(listed, i), el)
                  else handles.current.delete(keyOf(listed, i))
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
                  const next = moved(listed, i, to)
                  refocus.current = keyOf(next, to)
                  commit(next)
                }}
              >
                <GripVertical size={14} />
              </button>
              <span className="mark">{isFiller(p) ? fillerMarks[p] : isExt(p) ? <Puzzle size={14} /> : marks[p]}</span>
              <span className="name">{nameOf(p)}</span>
              {isFiller(p) ? (
                // A filler is there or not: taken out, not hidden.
                <button
                  type="button"
                  className="icon remove"
                  data-testid={`remove-${keyOf(listed, i)}`}
                  aria-label={t.designer.remove(nameOf(p))}
                  title={t.designer.remove(nameOf(p))}
                  onClick={() => commit(listed.filter((_, j) => j !== i))}
                >
                  <X size={14} />
                </button>
              ) : (
                <Switch
                  data-testid={`show-${p}`}
                  aria-label={t.designer.show(nameOf(p))}
                  checked={isOn(p)}
                  disabled={p === 'title'}
                  onCheckedChange={(on) => toggle(p, on)}
                />
              )}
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
      {/* Added at the end of the last line, to be moved where they're wanted. */}
      <div className="part-add">
        <Button variant="ghost" data-testid="add-spacer" onClick={() => commit([...listed, 'spacer'])}>
          <Plus />
          {t.designer.addSpacer}
        </Button>
        <Button variant="ghost" data-testid="add-space" onClick={() => commit([...listed, 'space'])}>
          <Plus />
          {t.designer.addSpace}
        </Button>
      </div>
    </div>
  )
}

/** A row's own name among `slots`: a part's, or a filler's with how many like it come before
 * (`spacer-1`), there being any number of them. */
function keyOf(slots: Slot[], i: number): string {
  const s = slots[i]
  return isFiller(s) ? `${s}-${slots.slice(0, i).filter((x) => x === s).length}` : s
}
