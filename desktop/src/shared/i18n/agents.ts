// English for the agents: what's left of their plans, what waits for them, and Settings → Agents
// and Usage.

import type { Waits } from '../agents'
import type { Priority } from '../protocol'
import { compact, count, dollars, percent, plural } from './format'

export const agents = {
  percent: (n: number) => percent('en', n),
  /** One of a plan's limits, by how long it is: "5 hours", "Week". */
  window: {
    minutes: (n: number) => plural('en', n, { one: `${n} minute`, other: `${n} minutes` }),
    hours: (n: number) => plural('en', n, { one: `${n} hour`, other: `${n} hours` }),
    days: (n: number) => plural('en', n, { one: `${n} day`, other: `${n} days` }),
    week: 'Week',
  },
  used: (percent: string) => `${percent} used`,
  left: (percent: string) => `${percent} left`,
  /** When a window starts over: "resets 3:00 PM". */
  resets: (when: string) => `resets ${when}`,
  /** How long ago the agent said so. */
  asOf: (ago: string) => `as of ${ago} ago`,

  /** By the gear, whole: "Claude Code, 5 hours: 42% used, resets 3:00 PM". */
  gauge: (agent: string, window: string, amount: string) => `${agent}, ${window}: ${amount}`,
  out: (agent: string) => `${agent} is out of usage`,
  /** It said when it has some again; or it didn't, and Pico tries then. */
  back: (when: string) => `back ${when}`,
  again: (when: string) => `trying again ${when}`,
  /** The same, with how long that is, rounded up: "… back 6:10 PM, within 3h". */
  within: (out: string, wait: string) => `${out}, within ${wait}`,
  ready: (agent: string) => `${agent} has usage again`,

  /** Over the inbox, why something waits. */
  kept: (agent: string) => `What's left of ${agent} is kept for critical work`,
  signedOut: (agent: string) => `${agent} is signed out`,
  signingIn: (agent: string) => `Finish signing in to ${agent} in your browser`,
  notSignedIn: (agent: string, why: string) => `Couldn't sign in to ${agent}: ${why}`,
  /** The way to do it by hand; `command` is shown as code. */
  byHand: 'Or in a terminal:',
  noAgentFor: (projects: string) => `No agent may work in ${projects}`,
  waiting: (n: number) => `${count('en', n)} waiting`,
  resume: 'Resume',
  tryNow: 'Try Now',
  signIn: 'Sign In',
  chooseAgents: 'Choose Agents',
  runNow: 'Run Now',

  /** On what waits, in a word or two. */
  waits: {
    usage: 'Waiting for usage',
    critical: 'Usage is kept for critical work',
    sign_in: 'Waiting for you to sign in',
    project: 'No agent for its project',
  } satisfies Record<Waits['for'], string>,

  spoken: {
    resumed: 'Going on with it',
    couldntResume: (why: string) => `Couldn't go on: ${why}`,
    couldntSignIn: (why: string) => `Couldn't sign in: ${why}`,
    running: (title: string) => `Starting ${title}`,
    couldntRun: (why: string) => `Couldn't start it: ${why}`,
  },

  /** An account, in Settings. */
  notInstalled: 'Not installed',
  notKnown: 'Not known yet',
  isSignedIn: 'Signed in',
  isSignedOut: 'Signed out',
  /** Whose account it is, and its plan: "ana@example.com · Max". */
  account: (who: string, plan: string) => `${who} · ${plan}`,

  /** Which agent, model and effort, with nothing chosen: "Default (Opus 4.5)". */
  default: (now: string) => `Default (${now})`,
  plainDefault: 'Default',
  /** One of a role's settings, named with the role: "Lead: Model". */
  of: (role: string, setting: string) => `${role}: ${setting}`,
  /** One that can't be picked. */
  without: (agent: string) => `${agent} (not installed)`,
  anyProject: 'Any project',
  /** How hard it thinks; one not here is shown as the agent calls it. */
  efforts: {
    none: 'None',
    minimal: 'Minimal',
    low: 'Low',
    medium: 'Medium',
    high: 'High',
    xhigh: 'Extra high',
    max: 'Max',
  } as Record<string, string>,
  /** The least urgent work that's critical. */
  critical: { p0: 'Urgent', p1: 'Urgent and high', p2: 'All but low', p3: 'All' } satisfies Record<Priority, string>,

  /** Where usage went. */
  went: {
    days: { 1: '24 hours', 7: '7 days', 30: '30 days' },
    by: { projects: 'Projects', tasks: 'Tasks', cards: 'Cards' },
    period: 'Period',
    group: 'Show',
    cost: 'Cost',
    tokens: 'Tokens',
    agents: 'Agents',
    you: 'You',
    waited: 'Waited',
    all: 'All',
    noProject: 'No project',
    noTask: 'Talking with Pico',
    nothing: 'Nothing yet.',
    dollars: (n: number) => dollars('en', n),
    /** Some of it was on an agent that doesn't say its cost: at least so much; or none is known. */
    atLeast: (cost: string) => `${cost}+`,
    unknown: '—',
    uncosted: "Codex doesn't say what it costs",
    count: (n: number) => compact('en', n),
    /** What a cell is made of, under the pointer. */
    tokenParts: (input: string, output: string, cached: string) =>
      `${input} read, ${output} written, ${cached} from the cache`,
    yourParts: (read: string, wrote: string) => `${read} reading, ${wrote} writing`,
    couldnt: (why: string) => `Couldn't say: ${why}`,
  },
}

/** Settings' entries: each label, and other words someone would search for it by. */
export const agentSettings = {
  accounts: { label: 'Accounts', words: 'agent claude codex sign in login account plan subscription installed' },
  lead: { label: 'Lead', words: 'agent claude codex lead decide model effort thinking reasoning default' },
  work: { label: 'Work', words: 'agent claude codex worker work model effort thinking reasoning default' },
  agent: 'Agent',
  model: 'Model',
  effort: 'Effort',
  only: { label: 'Projects', words: 'agent claude codex kept only project repo allowed' },
  outOfUsage: 'Out of usage',
  resume: { label: 'Resume when usage is back', words: 'auto resume continue wait limit reset again' },
  standIn: { label: 'Hand over to another agent', words: 'stand in fallback switch other limit codex claude' },
  keep: { label: 'Keep for critical work', words: 'reserve reserved urgent percent usage limit', none: 'None' },
  critical: { label: 'Critical work', words: 'reserve urgent high priority p0 p1' },
  usage: { label: 'Shown as', words: 'usage percent used left gear inbox limit window' },
  usageShown: { used: 'Used', left: 'Left' },
  plan: { label: 'Plan', words: 'usage limit window reset plan 5 hours week percent' },
  went: { label: 'Where it went', words: 'usage spend cost tokens time money project task card report' },
}
