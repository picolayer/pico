// Settings → Usage → Where it went: tokens, cost, the agents' time, yours, and how long work waited
// for you, by project, task or card, over the last day, week or month. Asked of the hub each time
// it comes on screen (Settings makes every category once, long before you turn to this one), and
// whenever Settings comes to the front with it there.

import { useEffect, useRef, useState } from 'react'
import { costOf, timeOf } from '../../shared/agent-words'
import { type Amount, type Spending, type Spent, tokens } from '../../shared/agents'
import { whyOf } from '../../shared/panel'
import type { Problem } from '../../shared/protocol'
import { useApi } from '../api'
import { Segments } from '../components/segments'
import { useT } from '../i18n'

type Days = '1' | '7' | '30'
type By = 'projects' | 'tasks' | 'cards'
const DAYS: Days[] = ['1', '7', '30']
const BY: By[] = ['projects', 'tasks', 'cards']

export function Went() {
  const api = useApi()
  const t = useT()
  const { went } = t.agents
  const [days, setDays] = useState<Days>('7')
  const [by, setBy] = useState<By>('projects')
  const [said, setSaid] = useState<{ spending: Spending } | { error: Problem } | null>(null)
  const el = useRef<HTMLDivElement>(null)
  useEffect(() => {
    let live = true
    let onScreen = false
    const ask = () => {
      if (onScreen) void api.spending(Number(days)).then((s) => live && setSaid(s))
    }
    const seen = new IntersectionObserver((changes) => {
      onScreen = changes.at(-1)!.isIntersecting
      ask()
    })
    seen.observe(el.current!)
    window.addEventListener('focus', ask)
    return () => {
      live = false
      seen.disconnect()
      window.removeEventListener('focus', ask)
    }
  }, [api, days])
  const spending = said && 'spending' in said ? said.spending : null
  const nameless = { projects: went.noProject, tasks: went.noTask, cards: '' }[by]
  const nameOf = (s: Spent) => s.name ?? s.key ?? nameless
  return (
    <div className="went" data-testid="went" ref={el}>
      <div className="went-head">
        <span className="sr-only" id="went-by">
          {went.group}
        </span>
        <Segments id="went" labelledBy="went-by" values={BY} labels={went.by} value={by} onChange={setBy} />
        <span className="sr-only" id="went-days">
          {went.period}
        </span>
        <Segments id="went" labelledBy="went-days" values={DAYS} labels={went.days} value={days} onChange={setDays} />
      </div>
      {said && 'error' in said && <div className="went-none">{went.couldnt(whyOf(t, said.error))}</div>}
      {spending &&
        (isNothing(spending.all) ? (
          <div className="went-none">{went.nothing}</div>
        ) : (
          <table>
            <thead>
              <tr>
                <th scope="col">
                  <span className="sr-only">{went.by[by]}</span>
                </th>
                {[went.cost, went.tokens, went.agents, went.you, went.waited].map((h) => (
                  <th key={h} scope="col">
                    {h}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {/* Cards have only what led to one: they don't add up to it all. */}
              {by !== 'cards' && <Row name={went.all} amount={spending.all} all />}
              {spending[by].map((s, i) => (
                <Row key={s.key ?? `none ${i}`} name={nameOf(s)} amount={s} quiet={!s.key} />
              ))}
            </tbody>
          </table>
        ))}
    </div>
  )
}

const isNothing = (a: Amount) => tokens(a) + a.agents_ms + a.read_ms + a.wrote_ms + a.waited_ms === 0

function Row(props: { name: string; amount: Amount; all?: boolean; quiet?: boolean }) {
  const t = useT()
  const { went } = t.agents
  const { name, amount: a } = props
  const count = tokens(a)
  const yours = a.read_ms + a.wrote_ms
  return (
    <tr data-all={props.all ? '' : undefined} data-testid="went-row">
      <th scope="row" className={props.quiet ? 'quiet' : undefined} dir="auto" title={name}>
        {name}
      </th>
      <td title={a.uncosted ? went.uncosted : undefined}>{count > 0 ? costOf(t, a) : ''}</td>
      <td title={went.tokenParts(went.count(a.input), went.count(a.output), went.count(a.cached))}>
        {count > 0 ? went.count(count) : ''}
      </td>
      <td>{timeOf(t, a.agents_ms)}</td>
      <td title={yours > 0 ? went.yourParts(timeOf(t, a.read_ms), timeOf(t, a.wrote_ms)) : undefined}>
        {timeOf(t, yours)}
      </td>
      <td>{timeOf(t, a.waited_ms)}</td>
    </tr>
  )
}
