// The coding agents Pico runs, as the hub says them (crates/protocol, agents.rs), and what the app
// makes of that: how much of a plan is left by the gear, what a role runs on now, and what waits
// for an agent and why.

import type { Priority, Problem, Request, Task, View } from './protocol'

export type AgentId = 'claude' | 'codex'
export const AGENTS: AgentId[] = ['claude', 'codex']
/** What its maker calls each: the same in every language. */
export const AGENT_NAMES: Record<AgentId, string> = { claude: 'Claude Code', codex: 'Codex' }
/** What signs in to each by hand, in a terminal. */
export const SIGN_IN: Record<AgentId, string> = { claude: 'claude auth login', codex: 'codex login' }

/** One of the agents, and the account its program is signed in to. */
export interface Agent {
  id: AgentId
  login: 'unknown' | 'missing' | 'signed_out' | 'signed_in'
  /** The account (an email address), and its plan as its maker calls it, when it says. */
  who?: string
  plan?: string
  /** What it runs on with nothing chosen, as far as it says. */
  model?: string
  effort?: string
  /** The models it can be told to use, its best first. */
  models?: Model[]
  /** What's left of its plan, the shortest window first, and when it last said so. */
  windows?: Window[]
  windows_at?: number
  /** It's out of usage: nothing runs on it. */
  out?: Out
  /** Its own sign-in is open, for you to finish. */
  signing_in?: boolean
  /** Why signing in didn't work, the last time. */
  problem?: Problem
}

export interface Model {
  /** As the agent takes it, and as people know it. */
  id: string
  name: string
  /** How hard it can be told to think, the least first. */
  efforts?: string[]
}

/** One of a plan's limits: so much, every so many `minutes`; `used` in percent. */
export interface Window {
  minutes: number
  used: number
  resets_at?: number
}

/** Nothing left for now: when Pico goes on with what waits (`known`: usage is back then, as the
 * agent said; else it's only when Pico tries again). `back`: that time has come, and going on by
 * itself is off. */
export interface Out {
  until: number
  known: boolean
  back?: boolean
}

/** Why something waits though it could start: its agent is out of usage, or what's left is kept
 * for critical work, or nobody is signed in to it; or no agent may work in its project. */
export interface Waits {
  agent: AgentId
  for: 'usage' | 'critical' | 'sign_in' | 'project'
}

/** Which agent does what, and what becomes of work when one is out of usage. */
export interface AgentSettings {
  /** Who decides what becomes of what you say, and who does the work. */
  lead: Role
  work: Role
  /** The projects each is kept to, by key. One not here takes any work. */
  only?: Partial<Record<AgentId, string[]>>
  /** Work that waited for usage goes on by itself when it's back. */
  resume: boolean
  /** Another agent, with usage left, takes work that would wait. */
  stand_in: boolean
  /** How much of each window is kept for critical work, in percent (0: none). */
  keep: number
  /** The least urgent work that's critical. */
  critical: Priority
}

/** Who does something (none: the first there is), and what each agent runs on when it does. */
export interface Role {
  agent?: AgentId
  runs_on?: Partial<Record<AgentId, RunsOn>>
}

/** With neither, the agent's own default. */
export interface RunsOn {
  model?: string
  effort?: string
}

export const AGENT_SETTINGS: AgentSettings = {
  lead: {},
  work: {},
  resume: true,
  stand_in: false,
  keep: 0,
  critical: 'p0',
}

/** Time you spent on what's at `on` (a card's key): reading it, or writing about it. */
export interface Attended {
  on: string
  how: 'read' | 'write'
  ms: number
}

/** Where usage and time went, over the last days: each list adds up to all of it (as far as it
 * goes), but `cards`, which has only what led to one. The most first. */
export interface Spending {
  since: number
  all: Amount
  projects: Spent[]
  tasks: Spent[]
  cards: Spent[]
}

/** What went to one thing (no key: to no project, or to no task). */
export type Spent = { key?: string; name?: string } & Amount

export interface Amount {
  /** Tokens read (not from the cache), written, and read from the cache. */
  input: number
  output: number
  cached: number
  /** What the agents said it cost, in millionths of a dollar; `uncosted`: some didn't say. */
  cost: number
  uncosted: boolean
  /** How long agents worked, you read and wrote, and work waited for you. */
  agents_ms: number
  read_ms: number
  wrote_ms: number
  waited_ms: number
}

/** Whether `a` can work as far as Pico knows: what's left of its plan is only then worth saying. */
export const isIn = (a: Agent) => a.login === 'signed_in' || a.login === 'unknown'

/** Who `role` is for: the one chosen, else the first that's signed in, else the first installed
 * (as the hub picks). */
export function roleAgent(role: Role, agents: Agent[]): AgentId {
  const first = agents.find(isIn) ?? agents.find((a) => a.login !== 'missing')
  return role.agent ?? first?.id ?? 'claude'
}

/** The window with the least left: the one that will stop the agent first. */
export const tightest = (a: Agent): Window | null =>
  (a.windows ?? []).reduce<Window | null>((least, w) => (least === null || w.used > least.used ? w : least), null)

/** What's by the gear: how much is used of the tightest window of the account that takes the next
 * work; or, when none can, the first to have usage again. Null: nothing is known. */
export type Gauge = { agent: Agent; window: Window } | { agent: Agent; out: Out } | null

export function gauge(view: Pick<View, 'agents' | 'settings'>): Gauge {
  const { work, stand_in } = view.settings.agents
  const wanted = roleAgent(work, view.agents)
  const may = view.agents
    .filter((a) => isIn(a) && (a.id === wanted || stand_in))
    .sort((a, b) => Number(b.id === wanted) - Number(a.id === wanted))
  const next = may.find((a) => !a.out)
  if (next) {
    const window = tightest(next)
    return window && { agent: next, window }
  }
  const out = may.flatMap((agent) => (agent.out ? [{ agent, out: agent.out }] : []))
  return out.sort((a, b) => a.out.until - b.out.until)[0] ?? null
}

/** Something that waits for an agent: work, or what you said. */
export type Waiting = { key: string; task: Task } | { key: string; request: Request }

/** What keeps `agent` from going on, and what waits for that, the oldest first. */
export interface Holdup {
  agent: Agent
  for: Waits['for']
  waiting: Waiting[]
}

/** Every reason something waits. An agent you chose that isn't signed in is one even with nothing
 * waiting: what you say next would. */
export function holdups(view: Pick<View, 'agents' | 'settings' | 'requests' | 'tasks'>): Holdup[] {
  const found = new Map<string, Holdup>()
  const by = (w: Waits): Holdup => {
    const id = `${w.agent} ${w.for}`
    const agent = view.agents.find((a) => a.id === w.agent) ?? { id: w.agent, login: 'unknown' }
    const made = found.get(id) ?? { agent, for: w.for, waiting: [] }
    found.set(id, made)
    return made
  }
  const { lead, work } = view.settings.agents
  for (const a of view.agents)
    if (a.login === 'signed_out' && (lead.agent === a.id || work.agent === a.id)) by({ agent: a.id, for: 'sign_in' })
  for (const request of view.requests.toReversed())
    if (request.waits) by(request.waits).waiting.push({ key: request.key, request })
  for (const task of view.tasks.toReversed()) if (task.waits) by(task.waits).waiting.push({ key: task.key, task })
  return [...found.values()]
}

/** `role` with `change` to what `agent` runs on in it; what's undefined goes back to its default. */
export function runOn(role: Role, agent: AgentId, change: RunsOn): Role {
  const { model, effort } = { ...role.runs_on?.[agent], ...change }
  const on = { ...(model ? { model } : {}), ...(effort ? { effort } : {}) }
  const { [agent]: _, ...others } = role.runs_on ?? {}
  return { ...role, runs_on: model || effort ? { ...others, [agent]: on } : others }
}

/** How hard `agent` can be told to think on `model` (none: on its own default): what the model
 * takes, or, for one it hasn't described, what any of its models does. */
export function effortsOf(agent: Agent | undefined, model: string | undefined): string[] {
  const models = agent?.models ?? []
  const on = models.find((m) => m.id === (model ?? agent?.model))
  return on ? (on.efforts ?? []) : [...new Set(models.flatMap((m) => m.efforts ?? []))]
}

/** Tokens in all: read, written, and read again from the cache. */
export const tokens = (a: Amount) => a.input + a.output + a.cached
