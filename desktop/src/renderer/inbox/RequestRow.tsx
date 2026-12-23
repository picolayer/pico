// Something you told Pico, and under it what came of it: Pico's words back, each piece of work it
// started with where that is now (Stop at its end; a click opens the card it has up), or why it
// couldn't be done, with Try again.
//
// To a screen reader its first line is an option in the inbox's list, said whole with what's under
// it and the keys for it (shared/spoken.ts); what's drawn under it is for the eyes and the pointer.

import { type MouseEvent, memo } from 'react'
import {
  Check,
  CircleAlert,
  CircleDashed,
  CircleDot,
  CircleQuestionMark,
  CircleStop,
  Hourglass,
  Play,
  Square,
} from 'lucide-react'
import { type Outcome, type RowState, type Work, whyOf } from '../../shared/panel'
import { type Card, type Task, isOver } from '../../shared/protocol'
import { workState } from '../../shared/spoken'
import { ago } from '../../shared/time'
import { useT } from '../i18n'
import { KindIcon } from './composer/nodes'

const MARKS = {
  queued: CircleDashed,
  working: CircleDot,
  asking: CircleQuestionMark,
  blocked: CircleAlert,
  done: Check,
  failed: CircleAlert,
  stopped: CircleStop,
} as const

/** Drawn again only when what it shows changes. */
export const RequestRow = memo(function RequestRow(props: {
  id: string
  requestKey: string
  text: string
  /** The names of files that went with it. */
  files: string[]
  /** How many rows there are, and which this is (from 1), for a screen reader: only those in
   * sight are made. */
  size: number
  at: number
  kind: RowState['kind']
  status: string
  /** What a screen reader says for it. */
  spoken: string
  outcome: Outcome | null
  /** The time, for how long its work has been as it is (0 without any). */
  now: number
  /** Why the last thing you did with it didn't take. */
  problem: string | null
  selected: boolean
  /** Developer mode: its id, shown. */
  devId: string | null
  onOpen: (card: Card) => void
  onRetry: (key: string) => void
  onStop: (key: string, task: Task) => void
  onRunNow: (task: Task) => void
}) {
  const kept = props.kind === 'kept' || props.kind === 'waiting'
  return (
    <div className={`said${props.selected ? ' selected' : ''}`} role="none">
      <div
        className={`row${props.selected ? ' selected' : ''}`}
        data-testid="row"
        id={props.id}
        role="option"
        aria-selected={props.selected}
        aria-setsize={props.size}
        aria-posinset={props.at}
      >
        <span className="sr-only">{props.spoken}</span>
        {props.devId && (
          <code className="dev-id" data-testid="dev-id" translate="no" aria-hidden>
            {props.devId}
          </code>
        )}
        {/* Where a card's priority is: what you said has none. */}
        <span className="no-priority" />
        <span className={`dot${kept ? ' kept' : ''}`} />
        <span className={`text${kept ? '' : ' unconfirmed'}`} dir="auto" aria-hidden>
          {props.text}
          {props.files.map((name, i) => (
            <span key={i} className="token upload sent" data-testid="sent-file">
              <KindIcon type="" name={name} size={12} />
              <span className="chip-name">{name}</span>
            </span>
          ))}
        </span>
        <span className={`status${props.kind === 'failed' ? ' failed' : ''}`} aria-hidden>
          {props.status}
        </span>
      </div>
      {(props.outcome || props.problem) && (
        <Under
          outcome={props.outcome}
          now={props.now}
          problem={props.problem}
          onOpen={props.onOpen}
          onRetry={() => props.onRetry(props.requestKey)}
          onStop={(task) => props.onStop(props.requestKey, task)}
          onRunNow={props.onRunNow}
        />
      )}
    </div>
  )
})

/** What came of it. Clicks here keep the cursor in the prompt, so the keys still work after. */
function Under(props: {
  outcome: Outcome | null
  now: number
  problem: string | null
  onOpen: (card: Card) => void
  onRetry: () => void
  onStop: (task: Task) => void
  onRunNow: (task: Task) => void
}) {
  const t = useT()
  const { reply = null, failed = null, work = [] } = props.outcome ?? {}
  return (
    <div className="under" data-testid="under" aria-hidden onMouseDown={(e) => e.preventDefault()}>
      {reply && (
        <p className="reply" data-testid="reply" dir="auto">
          {reply}
        </p>
      )}
      {failed && (
        <p className="went-wrong" data-testid="not-done">
          <span dir="auto">{t.work.failed(whyOf(t, failed))}</span>
          <button type="button" className="link" data-testid="retry" tabIndex={-1} onClick={props.onRetry}>
            {t.work.tryAgain}
          </button>
        </p>
      )}
      {work.map((w) => (
        <TaskLine
          key={w.task.key}
          work={w}
          now={props.now}
          onOpen={props.onOpen}
          onStop={props.onStop}
          onRunNow={props.onRunNow}
        />
      ))}
      {props.problem && <p className="went-wrong">{props.problem}</p>}
    </div>
  )
}

/** A piece of work: a mark and a word for where it is, its title and project, how long it's been so. */
function TaskLine(props: {
  work: Work
  now: number
  onOpen: (card: Card) => void
  onStop: (task: Task) => void
  onRunNow: (task: Task) => void
}) {
  const t = useT()
  const { task, card } = props.work
  const Mark = task.waits ? Hourglass : MARKS[task.state]
  const up = card?.state === 'up' ? card : null
  const act = (f: (task: Task) => void) => (e: MouseEvent) => {
    e.stopPropagation()
    f(task)
  }
  return (
    <div
      className="task"
      data-testid="task"
      data-state={task.state}
      data-opens={up ? '' : undefined}
      title={up ? t.work.openCard : undefined}
      onClick={up ? () => props.onOpen(up) : undefined}
    >
      <Mark className="mark" size={12} />
      <span className="task-title" dir="auto">
        {task.title}
      </span>
      {task.project && (
        <span className="task-project" dir="auto">
          {task.project}
        </span>
      )}
      <span className="task-state">
        {workState(t, props.work)} · {ago(t, task.since, props.now)}
      </span>
      {task.waits?.for === 'critical' && (
        <button
          type="button"
          className="task-act"
          data-testid="task-now"
          tabIndex={-1}
          title={t.agents.runNow}
          onClick={act(props.onRunNow)}
        >
          <Play size={9} fill="currentColor" />
        </button>
      )}
      {!isOver(task) && (
        <button
          type="button"
          className="task-act"
          data-testid="stop"
          tabIndex={-1}
          title={t.withKeys(t.work.stop, '⌘.')}
          onClick={act(props.onStop)}
        >
          <Square size={9} fill="currentColor" />
        </button>
      )}
    </div>
  )
}
