// What Pico says of the agents, in the language it speaks: how much of a plan is left, when more
// comes, and why something waits.

import { AGENT_NAMES, type Agent, type Amount, type Gauge, type Holdup, type Out, type Window } from './agents'
import type { Config } from './config'
import type { Messages } from './i18n'
import { whyOf } from './panel'
import { whenText } from './snooze'
import { ago, lasted, until } from './time'

type Shown = Config['inbox']['usage']

const DAY = 24 * 60
/** What an agent said of its plan longer ago than this may have changed since. */
const OLD_MS = 3_600_000

/** A limit by how long it is: "5 hours", "Week". */
export function windowName(t: Messages, minutes: number): string {
  const { window } = t.agents
  if (minutes === 7 * DAY) return window.week
  if (minutes % DAY === 0) return window.days(minutes / DAY)
  return minutes % 60 === 0 ? window.hours(minutes / 60) : window.minutes(minutes)
}

/** How much of `w` is used, or left. */
export const amountOf = (t: Messages, w: Window, shown: Shown): string =>
  shown === 'used' ? t.agents.used(t.agents.percent(w.used)) : t.agents.left(t.agents.percent(100 - w.used))

/** When `w` starts over, if it said: "resets 3:00 PM". */
export const resetOf = (t: Messages, w: Window, now: number): string | null =>
  w.resets_at === undefined ? null : t.agents.resets(whenText(t, w.resets_at, new Date(now)))

/** When an account that's out goes on, or tries to. */
function backAt(t: Messages, out: Out, now: number): string {
  const when = whenText(t, out.until, new Date(now))
  return out.known ? t.agents.back(when) : t.agents.again(when)
}

function outSays(t: Messages, agent: Agent, out: Out, now: number): string {
  const name = AGENT_NAMES[agent.id]
  return out.back ? t.agents.ready(name) : `${t.agents.out(name)}, ${backAt(t, out, now)}`
}

/** What's by the gear: in a few characters ("42%", or how long until there's more), and whole. */
export function gaugeSays(
  t: Messages,
  gauge: NonNullable<Gauge>,
  shown: Shown,
  now: number,
): { short: string; whole: string } {
  const { agent } = gauge
  if ('out' in gauge) {
    const { out } = gauge
    const whole = outSays(t, agent, out, now)
    if (out.back) return { short: '', whole }
    // Its name has in it what it shows, so it can be told to by voice.
    const short = until(t, out.until, now)
    return { short, whole: t.agents.within(whole, short) }
  }
  const { window } = gauge
  const said = agent.windows_at ?? now
  const old = now - said > OLD_MS ? t.agents.asOf(ago(t, said, now)) : null
  const amount = [amountOf(t, window, shown), resetOf(t, window, now), old].filter(Boolean).join(', ')
  return {
    short: t.agents.percent(shown === 'used' ? window.used : 100 - window.used),
    whole: t.agents.gauge(AGENT_NAMES[agent.id], windowName(t, window.minutes), amount),
  }
}

/** Why what's in `h` waits. */
export function holdupSays(t: Messages, h: Holdup, now: number): string {
  const { agent } = h
  const name = AGENT_NAMES[agent.id]
  switch (h.for) {
    case 'usage':
      return agent.out ? outSays(t, agent, agent.out, now) : t.agents.out(name)
    case 'critical':
      return t.agents.kept(name)
    case 'sign_in':
      if (agent.signing_in) return t.agents.signingIn(name)
      return agent.problem ? t.agents.notSignedIn(name, whyOf(t, agent.problem)) : t.agents.signedOut(name)
    case 'project': {
      const projects = h.waiting.flatMap((w) => ('task' in w && w.task.project ? [w.task.project] : []))
      return t.agents.noAgentFor([...new Set(projects)].join(', '))
    }
  }
}

/** A model as people know it: as its agent names it, or, for a Claude in full, its family and version
 * ("claude-opus-5-20261101" is Opus 5). */
export function modelName(agent: Agent | undefined, id: string): string {
  const named = agent?.models?.find((m) => m.id === id)?.name
  if (named) return named
  const claude = /^claude-([a-z]+)-(\d+)(?:-(\d{1,2}))?(?:-\d{8})?$/.exec(id)
  if (!claude) return id
  const [, family, major, minor] = claude
  return `${family.charAt(0).toUpperCase()}${family.slice(1)} ${major}${minor ? `.${minor}` : ''}`
}

/** What an agent's thinking `effort` is called. */
export const effortName = (t: Messages, effort: string): string =>
  Object.hasOwn(t.agents.efforts, effort) ? t.agents.efforts[effort] : effort

/** What something cost, as far as the agents said. */
export function costOf(t: Messages, a: Amount): string {
  const { went } = t.agents
  if (a.cost === 0 && a.uncosted) return went.unknown
  const cost = went.dollars(a.cost / 1e6)
  return a.uncosted ? went.atLeast(cost) : cost
}

/** How long something took, or nothing for no time at all. */
export const timeOf = (t: Messages, ms: number): string => (ms > 0 ? lasted(t, ms) : '')
