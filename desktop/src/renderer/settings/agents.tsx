// Settings → Agents: whose account each is signed in to (and signing in again), which of them does
// what and how, the projects each is kept to, and what becomes of work when one is out of usage.
// All of it but the accounts is the hub's settings, changed as a whole.

import { ChevronDown, CircleAlert, CircleCheck } from 'lucide-react'
import { useMemo, useState } from 'react'
import { effortName, modelName } from '../../shared/agent-words'
import {
  AGENTS,
  AGENT_NAMES,
  type Agent,
  type AgentId,
  type AgentSettings,
  type Role,
  SIGN_IN,
  effortsOf,
  roleAgent,
  runOn,
} from '../../shared/agents'
import type { Messages } from '../../shared/i18n'
import { whyOf } from '../../shared/panel'
import type { Change, EntityOf, Priority, Problem, View } from '../../shared/protocol'
import { useApi } from '../api'
import { useT } from '../i18n'
import { Choice, type Item } from './Choice'
import { type Entry, useWords } from './entry'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { selectTriggerClass } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'

/** How much of each window can be kept, in percent. */
const KEEPS = [0, 10, 20, 30, 40, 50]
/** How urgent the least of critical work can be. */
const CRITICAL: Priority[] = ['p0', 'p1']

/** Whose account an agent is signed in to; or that it isn't, with the way to; or that it isn't
 * there. */
function Account({ id, agent }: { id: AgentId; agent: Agent | undefined }) {
  const api = useApi()
  const t = useT()
  const [refused, setRefused] = useState<Problem | null>(null)
  const problem = refused ?? agent?.problem
  if (agent?.signing_in) return <span className="status">{t.agents.signingIn(AGENT_NAMES[id])}</span>
  if (agent?.login === 'signed_out')
    return (
      <>
        <span className="status account" data-testid={`account-${id}`} data-login="signed_out">
          <CircleAlert size={14} />
          <span>
            {problem ? whyOf(t, problem) : t.agents.isSignedOut}
            {problem && (
              <>
                {'. '}
                {t.agents.byHand} <code translate="no">{SIGN_IN[id]}</code>
              </>
            )}
          </span>
        </span>
        <Button
          id={`sign-in-${id}`}
          data-testid={`sign-in-${id}`}
          aria-labelledby={`sign-in-${id} setting-account-${id}`}
          onClick={() => void api.signIn(id).then(setRefused)}
        >
          {t.agents.signIn}
        </Button>
      </>
    )
  const plan = agent?.plan && agent.plan.charAt(0).toUpperCase() + agent.plan.slice(1)
  const signedIn = agent?.login === 'signed_in'
  const account = agent?.who && plan ? t.agents.account(agent.who, plan) : (agent?.who ?? plan)
  return (
    <span className="status account" data-testid={`account-${id}`} data-login={agent?.login ?? 'unknown'}>
      {signedIn && <CircleCheck size={14} />}
      {agent?.login === 'missing'
        ? t.agents.notInstalled
        : signedIn
          ? (account ?? t.agents.isSignedIn)
          : t.agents.notKnown}
    </span>
  )
}

/** "Default", with what that is now, if it's known. */
const defaultOf = (t: Messages, now: string | undefined) => (now ? t.agents.default(now) : t.agents.plainDefault)

/** Which agent, model and effort `role` runs on, each its own default until chosen. */
function roleEntries(o: {
  t: Messages
  role: Role
  /** `lead` or `work`: the start of each control's id. */
  id: string
  section: string
  words: string
  agents: Agent[]
  set: (role: Role) => void
}): Entry[] {
  const { t, role, agents } = o
  const st = t.settings
  const on = roleAgent(role, agents)
  const agent = agents.find((a) => a.id === on)
  const runs = role.runs_on?.[on] ?? {}
  const models = (agent?.models ?? []).map((m) => ({ value: m.id, label: m.name }))
  if (runs.model && !models.some((m) => m.value === runs.model))
    models.push({ value: runs.model, label: modelName(agent, runs.model) })
  const efforts = effortsOf(agent, runs.model)
  const entry = (
    what: 'agent' | 'model' | 'effort',
    value: string,
    items: Item<string>[],
    set: (v: string) => void,
  ) => ({
    category: 'agents' as const,
    section: o.section,
    id: `${o.id}-${what}`,
    label: st[what],
    words: o.words,
    control: (
      <Choice
        id={`${o.id}-${what}`}
        label={t.agents.of(o.section, st[what])}
        items={items}
        value={value}
        onChange={set}
      />
    ),
  })
  const usual = roleAgent({}, agents)
  return [
    entry(
      'agent',
      role.agent ?? '',
      [
        { value: '', label: defaultOf(t, AGENT_NAMES[usual]) },
        ...AGENTS.map((a) => {
          const missing = agents.find((x) => x.id === a)?.login === 'missing'
          const label = missing ? t.agents.without(AGENT_NAMES[a]) : AGENT_NAMES[a]
          return { value: a, label, off: missing }
        }),
      ],
      (v) => o.set({ ...role, agent: AGENTS.find((a) => a === v) }),
    ),
    entry(
      'model',
      runs.model ?? '',
      [{ value: '', label: defaultOf(t, agent?.model && modelName(agent, agent.model)) }, ...models],
      (v) => {
        const model = v || undefined
        // How hard it thinks stays as chosen, where the model can.
        const effort = effortsOf(agent, model).find((e) => e === runs.effort)
        o.set(runOn(role, on, { model, effort }))
      },
    ),
    entry(
      'effort',
      runs.effort ?? '',
      [
        // On a model you chose, its own default isn't said.
        { value: '', label: defaultOf(t, !runs.model && agent?.effort ? effortName(t, agent.effort) : undefined) },
        ...[...new Set([...efforts, ...(runs.effort ? [runs.effort] : [])])].map((e) => ({
          value: e,
          label: effortName(t, e),
        })),
      ],
      (v) => o.set(runOn(role, on, { effort: v || undefined })),
    ),
  ]
}

/** The projects an agent is kept to: any, until one is picked. */
function Projects(props: {
  id: AgentId
  projects: EntityOf<'project'>[]
  only: string[]
  onChange: (only: string[]) => void
}) {
  const t = useT()
  const { id, projects, only } = props
  const name = (key: string) => projects.find((p) => p.key === key)?.name ?? key
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        className={selectTriggerClass}
        data-testid={`only-${id}`}
        aria-labelledby={`setting-only-${id} only-${id}-said`}
        disabled={projects.length === 0 && only.length === 0}
      >
        <span id={`only-${id}-said`} className="projects-said" dir="auto">
          {only.length > 0 ? only.map(name).join(', ') : t.agents.anyProject}
        </span>
        <ChevronDown className="size-3.5 text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-auto" alignOffset={-3}>
        {[...new Set([...projects.map((p) => p.key), ...only])].map((key) => (
          <DropdownMenuCheckboxItem
            key={key}
            checked={only.includes(key)}
            closeOnClick={false}
            onCheckedChange={(on) => props.onChange(on ? [...only, key] : only.filter((k) => k !== key))}
          >
            <span dir="auto">{name(key)}</span>
          </DropdownMenuCheckboxItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

export function useAgents(view: View, change: (c: Change) => void): Entry[] {
  const t = useT()
  const words = useWords()
  const { agents, entities } = view
  const settings = view.settings.agents
  const projects = useMemo(
    () => entities.filter((e) => e.type === 'project').sort((a, b) => a.name.localeCompare(b.name)),
    [entities],
  )
  return useMemo(() => {
    const st = t.settings
    const set = (part: Partial<AgentSettings>) => change({ set: 'agents', agents: { ...settings, ...part } })
    const toggle = (id: string, key: 'resume' | 'stand_in', label: string, found: string): Entry => ({
      category: 'agents',
      section: st.outOfUsage,
      label,
      id,
      words: found,
      control: (
        <Switch
          aria-labelledby={`setting-${id}`}
          data-testid={id}
          checked={settings[key]}
          onCheckedChange={(on) => set({ [key]: on })}
        />
      ),
    })
    const keeps = [...new Set([...KEEPS, settings.keep])].sort((a, b) => a - b)
    const critical = CRITICAL.includes(settings.critical) ? CRITICAL : [...CRITICAL, settings.critical]
    return [
      ...AGENTS.map((id): Entry => ({
        category: 'agents',
        section: st.accounts.label,
        label: AGENT_NAMES[id],
        id: `account-${id}`,
        words: words('accounts'),
        control: <Account id={id} agent={agents.find((a) => a.id === id)} />,
      })),
      ...(['lead', 'work'] as const).flatMap((role) =>
        roleEntries({
          t,
          role: settings[role],
          id: role,
          section: st[role].label,
          words: words(role),
          agents,
          set: (r) => set({ [role]: r }),
        }),
      ),
      ...AGENTS.map((id): Entry => ({
        category: 'agents',
        section: st.only.label,
        label: AGENT_NAMES[id],
        id: `only-${id}`,
        words: words('only'),
        control: (
          <Projects
            id={id}
            projects={projects}
            only={settings.only?.[id] ?? []}
            onChange={(keys) => {
              const { [id]: _, ...others } = settings.only ?? {}
              set({ only: keys.length > 0 ? { ...others, [id]: keys } : others })
            }}
          />
        ),
      })),
      toggle('resume', 'resume', st.resume.label, words('resume')),
      toggle('stand-in', 'stand_in', st.standIn.label, words('standIn')),
      {
        category: 'agents',
        section: st.outOfUsage,
        label: st.keep.label,
        id: 'keep',
        words: words('keep'),
        control: (
          <Choice
            id="keep"
            label={st.keep.label}
            items={keeps.map((n) => ({ value: String(n), label: n ? t.agents.percent(n) : st.keep.none }))}
            value={String(settings.keep)}
            onChange={(v) => set({ keep: Number(v) })}
          />
        ),
      },
      // What's critical means nothing until some is kept for it.
      ...(settings.keep > 0
        ? [
            {
              category: 'agents' as const,
              section: st.outOfUsage,
              label: st.critical.label,
              id: 'critical',
              words: words('critical'),
              control: (
                <Choice
                  id="critical"
                  label={st.critical.label}
                  items={critical.map((p) => ({ value: p, label: t.agents.critical[p] }))}
                  value={settings.critical}
                  onChange={(p) => set({ critical: p })}
                />
              ),
            },
          ]
        : []),
    ]
  }, [t, words, agents, projects, settings, change])
}
