// What waits for an agent, and why, under the inbox: its account is out of usage (when it's back,
// or Resume), what's left is kept for critical work, or nobody is signed in to it (Sign In opens
// its own sign-in). One line for each reason, however much waits; what does shows with a click.

import { ChevronDown, Hourglass, LogIn, Play } from 'lucide-react'
import { type ReactNode, memo, useMemo, useState } from 'react'
import { holdupSays } from '../../shared/agent-words'
import { type Agent, type Holdup, SIGN_IN, type Waiting, holdups } from '../../shared/agents'
import { type Task, type View, preview } from '../../shared/protocol'
import { useApi } from '../api'
import { useNow } from '../clock'
import { useT } from '../i18n'
import { Button } from '@/components/ui/button'

interface Acts {
  onResume: (agent: Agent) => void
  onSignIn: (agent: Agent) => void
  onRunNow: (task: Task) => void
}

/** Clicks here keep the cursor in the prompt, so the keys still work after. */
const keep = { onMouseDown: (e: { preventDefault: () => void }) => e.preventDefault() }

export const Holdups = memo(function Holdups(
  props: Pick<View, 'agents' | 'settings' | 'requests' | 'tasks'> & {
    /** Why the last thing done here didn't take, by what it was done to. */
    problems: Record<string, string>
  } & Acts,
) {
  const { agents, settings, requests, tasks } = props
  const all = useMemo(() => holdups({ agents, settings, requests, tasks }), [agents, settings, requests, tasks])
  if (all.length === 0) return null
  return (
    <div className="holdups" {...keep}>
      {all.map((h) => (
        <Line key={`${h.agent.id} ${h.for}`} holdup={h} {...props} />
      ))}
    </div>
  )
})

function Line(props: { holdup: Holdup; problems: Record<string, string> } & Acts) {
  const t = useT()
  const now = useNow()
  const [listed, setListed] = useState(false)
  const { holdup, problems } = props
  const { agent, waiting } = holdup
  const problem = problems[`agent:${agent.id}`]
  const failed = holdup.for === 'sign_in' && agent.problem !== undefined && !agent.signing_in
  return (
    <div className="holdup" data-testid="holdup" data-for={holdup.for}>
      <div className="holdup-line">
        {holdup.for === 'sign_in' ? <LogIn size={13} /> : <Hourglass size={13} />}
        <span className="holdup-why" role="status">
          {holdupSays(t, holdup, now)}
          {problem && <span className="went-wrong"> {problem}</span>}
        </span>
        {waiting.length > 0 && (
          <button
            type="button"
            className="holdup-count"
            data-testid="holdup-count"
            aria-expanded={listed}
            onClick={() => setListed(!listed)}
          >
            {t.agents.waiting(waiting.length)}
            <ChevronDown size={12} />
          </button>
        )}
        <Way {...props} />
      </div>
      {failed && (
        <div className="holdup-hand">
          {t.agents.byHand} <code translate="no">{SIGN_IN[agent.id]}</code>
        </div>
      )}
      {listed && (
        <ul className="holdup-list" data-testid="holdup-list">
          {waiting.map((w) => (
            <li key={w.key}>
              <What waits={w} />
              {problems[w.key] && <span className="went-wrong">{problems[w.key]}</span>}
              {holdup.for === 'critical' && 'task' in w && (
                <Button variant="outline" size="sm" data-testid="run-now" onClick={() => props.onRunNow(w.task)}>
                  <Play data-icon="inline-start" />
                  {t.agents.runNow}
                </Button>
              )}
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}

/** Something that waits: what you said, or work and the project it's in. */
function What({ waits }: { waits: Waiting }) {
  if ('request' in waits) return <span dir="auto">{preview(waits.request.text)}</span>
  const { title, project } = waits.task
  return (
    <>
      <span dir="auto">{title}</span>
      {project && (
        <span className="task-project" dir="auto">
          {project}
        </span>
      )}
    </>
  )
}

/** The way out of it, if there's one. */
function Way({ holdup, onResume, onSignIn }: { holdup: Holdup } & Acts): ReactNode {
  const api = useApi()
  const t = useT()
  const { agent } = holdup
  const button = (id: string, label: string, onClick: () => void, main = false) => (
    <Button variant={main ? 'default' : 'outline'} size="sm" data-testid={id} onClick={onClick}>
      {label}
    </Button>
  )
  switch (holdup.for) {
    case 'usage':
      return agent.out?.back
        ? button('resume', t.agents.resume, () => onResume(agent), true)
        : button('resume', t.agents.tryNow, () => onResume(agent))
    case 'critical':
      return null
    case 'sign_in':
      return agent.signing_in ? null : button('sign-in', t.agents.signIn, () => onSignIn(agent), true)
    case 'project':
      return button('choose-agents', t.agents.chooseAgents, () => api.openSettings('agents'))
  }
}
