import { describe, expect, it } from 'vitest'
import { costOf, gaugeSays, holdupSays, modelName, windowName } from '../src/shared/agent-words'
import {
  AGENT_SETTINGS,
  type Agent,
  type AgentSettings,
  type Amount,
  effortsOf,
  gauge,
  holdups,
  roleAgent,
  runOn,
} from '../src/shared/agents'
import { messages } from '../src/shared/i18n'
import { label } from '../src/shared/panel'
import { EMPTY_VIEW, HUB_SETTINGS, type View, apply } from '../src/shared/protocol'
import { workState } from '../src/shared/spoken'
import { lasted, until } from '../src/shared/time'
import { AttentionClock } from '../src/renderer/inbox/attention'
import type { Attended } from '../src/shared/agents'
import { task } from './fixtures'

const en = messages('en')
const HOUR = 3_600_000
const now = new Date(2026, 11, 14, 9).getTime()

const claude = (over: Partial<Agent> = {}): Agent => ({ id: 'claude', login: 'signed_in', ...over })
const codex = (over: Partial<Agent> = {}): Agent => ({ id: 'codex', login: 'signed_in', ...over })
const windows = (hours: number, week: number) => [
  { minutes: 300, used: hours, resets_at: now + 3 * HOUR },
  { minutes: 10_080, used: week, resets_at: now + 50 * HOUR },
]
const view = (agents: Agent[], settings: Partial<AgentSettings> = {}, more: Partial<View> = {}): View => ({
  ...EMPTY_VIEW,
  agents,
  settings: { ...HUB_SETTINGS, agents: { ...AGENT_SETTINGS, ...settings } },
  ...more,
})

describe("what's by the gear", () => {
  const says = (v: View, shown: 'used' | 'left' = 'used') => {
    const g = gauge(v)
    return g && gaugeSays(en, g, shown, now)
  }

  it('is how much is used, or left, of the limit nearest its end', () => {
    const v = view([claude({ windows: windows(21, 60) })])
    expect(says(v)).toEqual({ short: '60%', whole: 'Claude Code, Week: 60% used, resets Wed 11:00 AM' })
    expect(says(v, 'left')?.short).toBe('40%')
    expect(says(v, 'left')?.whole).toContain('40% left')
    // Said a while ago, it may have changed since.
    const old = view([claude({ windows: windows(21, 60), windows_at: now - 3 * HOUR })])
    expect(says(old)?.whole).toBe('Claude Code, Week: 60% used, resets Wed 11:00 AM, as of 3h ago')
  })

  it("is the account's the next work goes on: another's only where it may stand in", () => {
    const out = { until: now + 90 * 60_000, known: true }
    const both = [claude({ out, windows: windows(100, 60) }), codex({ windows: windows(12, 5) })]
    expect(says(view(both))).toEqual({ short: '2h', whole: 'Claude Code is out of usage, back 10:30 AM, within 2h' })
    expect(says(view(both, { stand_in: true }))?.whole).toContain('Codex, 5 hours: 12% used')
    expect(says(view(both, { work: { agent: 'codex' } }))?.short).toBe('12%')
    // With neither left, the first to be back.
    const sooner = codex({ out: { until: now + 60_000, known: false } })
    expect(says(view([both[0], sooner], { stand_in: true }))?.whole).toBe(
      'Codex is out of usage, trying again 9:01 AM, within 1m',
    )
  })

  it("is nothing until something is known, or for one that isn't signed in", () => {
    expect(says(view([]))).toBeNull()
    expect(says(view([claude()]))).toBeNull()
    expect(says(view([claude({ login: 'signed_out', windows: windows(10, 10) })]))).toBeNull()
  })
})

describe('what waits for an agent', () => {
  it('is one line for each reason, with everything that waits for it, the oldest first', () => {
    const waits = { agent: 'claude', for: 'usage' } as const
    const v = view(
      [claude({ out: { until: now + HOUR, known: true } })],
      {},
      {
        requests: [{ key: 'k3', seq: 3, text: 'and this', at: 0, handling: { type: 'waiting' }, waits }],
        tasks: [
          task({ seq: 5, state: 'queued', waits: { agent: 'claude', for: 'critical' } }),
          task({ seq: 4, state: 'queued', waits }),
          task({ seq: 2, state: 'queued', waits }),
          task({ seq: 1 }),
        ],
      },
    )
    const found = holdups(v)
    expect(found.map((h) => [h.for, h.waiting.map((w) => w.key)])).toEqual([
      ['usage', ['k3', 't2', 't4']],
      ['critical', ['t5']],
    ])
    expect(found.map((h) => holdupSays(en, h, now))).toEqual([
      'Claude Code is out of usage, back 10:00 AM',
      "What's left of Claude Code is kept for critical work",
    ])
    // And on each of them.
    expect(label(en, { kind: 'waiting', waits }, now)).toBe('Waiting for usage')
    expect(workState(en, { task: v.tasks[0], card: null })).toBe('Usage is kept for critical work')
  })

  it('says one you chose is signed out, before anything waits for it; not one nobody asked for', () => {
    const agents = [claude({ login: 'signed_out' }), codex()]
    expect(holdups(view(agents))).toEqual([])
    const [h] = holdups(view(agents, { lead: { agent: 'claude' } }))
    expect(holdupSays(en, h, now)).toBe('Claude Code is signed out')
    const said = (over: Partial<Agent>) => holdupSays(en, { ...h, agent: { ...h.agent, ...over } }, now)
    expect(said({ signing_in: true })).toBe('Finish signing in to Claude Code in your browser')
    expect(said({ problem: { code: 'agent_failed', message: 'no browser' } })).toBe(
      "Couldn't sign in to Claude Code: no browser",
    )
  })

  it('has usage again, and names the projects no agent may work in', () => {
    const agent = claude({ out: { until: now, known: true, back: true } })
    expect(holdupSays(en, { agent, for: 'usage', waiting: [] }, now)).toBe('Claude Code has usage again')
    const waits = { agent: 'claude', for: 'project' } as const
    const tasks = [task({ seq: 2, project: 'web', waits }), task({ seq: 1, project: 'web', waits })]
    const [h] = holdups(view([claude()], {}, { tasks }))
    expect(holdupSays(en, h, now)).toBe('No agent may work in web')
  })
})

describe('which agent does what', () => {
  it("is the one chosen, else the first signed in, else the first that's there", () => {
    expect(roleAgent({}, [])).toBe('claude')
    expect(roleAgent({}, [claude({ login: 'signed_out' }), codex()])).toBe('codex')
    expect(roleAgent({}, [claude({ login: 'missing' }), codex({ login: 'signed_out' })])).toBe('codex')
    expect(roleAgent({ agent: 'claude' }, [claude({ login: 'missing' }), codex()])).toBe('claude')
  })

  it('keeps what each runs on, and leaves nothing behind when it goes back to the default', () => {
    let role = runOn({}, 'codex', { model: 'gpt-5.5', effort: 'high' })
    role = runOn(role, 'claude', { model: 'opus' })
    expect(role.runs_on).toEqual({ codex: { model: 'gpt-5.5', effort: 'high' }, claude: { model: 'opus' } })
    role = runOn(role, 'codex', { effort: undefined })
    expect(role.runs_on?.codex).toEqual({ model: 'gpt-5.5' })
    role = runOn(role, 'codex', { model: undefined })
    expect(role.runs_on).toEqual({ claude: { model: 'opus' } })
  })

  it('offers the thinking a model can do', () => {
    const agent = claude({
      model: 'opus',
      models: [
        { id: 'opus', name: 'Opus', efforts: ['low', 'max'] },
        { id: 'haiku', name: 'Haiku' },
      ],
    })
    expect(effortsOf(agent, undefined)).toEqual(['low', 'max'])
    expect(effortsOf(agent, 'haiku')).toEqual([])
    expect(effortsOf(agent, 'one it has not described')).toEqual(['low', 'max'])
    expect(effortsOf(undefined, undefined)).toEqual([])
  })
})

describe('an agent in the view', () => {
  it('replaces what was known of it, in order, the rest untouched', () => {
    let v = apply(EMPTY_VIEW, { cursor: 1, key: 'agent:codex', value: { item: 'agent', ...codex() } })
    v = apply(v, { cursor: 2, key: 'agent:claude', value: { item: 'agent', ...claude() } })
    const { cards, requests, tasks, entities } = v
    v = apply(v, { cursor: 3, key: 'agent:codex', value: { item: 'agent', ...codex({ windows: windows(1, 2) }) } })
    expect(v.agents.map((a) => a.id)).toEqual(['claude', 'codex'])
    expect(v.agents[1].windows?.[0].used).toBe(1)
    expect(
      [v.cards, v.requests, v.tasks, v.entities].every((l, i) => l === [cards, requests, tasks, entities][i]),
    ).toBe(true)
  })
})

describe('in words', () => {
  it('names a limit by how long it is', () => {
    expect([300, 60, 10_080, 1440, 43_200, 90].map((m) => windowName(en, m))).toEqual([
      '5 hours',
      '1 hour',
      'Week',
      '1 day',
      '30 days',
      '90 minutes',
    ])
  })

  it('names a model as people know it', () => {
    const agent = codex({ models: [{ id: 'gpt-5.5-codex', name: 'GPT-5.5 Codex' }] })
    const ids = ['gpt-5.5-codex', 'claude-opus-5', 'claude-opus-4-5-20251101', 'claude-haiku-5-20261001', 'o9']
    expect(ids.map((id) => modelName(agent, id))).toEqual(['GPT-5.5 Codex', 'Opus 5', 'Opus 4.5', 'Haiku 5', 'o9'])
  })

  it('says how long until, rounded up, and how long something took, to two units', () => {
    const m = 60_000
    expect([0, m, 59 * m, 61 * m, 47 * HOUR, 49 * HOUR].map((ms) => until(en, now + ms, now))).toEqual([
      '1m',
      '1m',
      '59m',
      '2h',
      '47h',
      '3d',
    ])
    const took = [90, 4000, 12 * m, HOUR, 3 * HOUR + 5 * m, 52 * HOUR]
    expect(took.map((ms) => lasted(en, ms))).toEqual(['<1s', '4s', '12m', '1h', '3h 5m', '2d 4h'])
  })

  it("never makes up a cost an agent didn't say", () => {
    const amount = (cost: number, uncosted: boolean) => ({ cost, uncosted }) as Amount
    expect(costOf(en, amount(1_234_000, false))).toBe('$1.23')
    expect(costOf(en, amount(1_234_000, true))).toBe('$1.23+')
    expect(costOf(en, amount(0, true))).toBe('—')
    expect(costOf(en, amount(1_204_000_000, false))).toBe('$1,204')
  })
})

describe('your time', () => {
  const clock = () => {
    const said: Attended[] = []
    let at = 0
    return {
      said,
      pass: (ms: number) => (at += ms),
      clock: new AttentionClock(
        (a) => said.push(a),
        () => at,
      ),
    }
  }

  it('counts a card open in front of you, at most ten minutes a look, not a glance', () => {
    const c = clock()
    c.clock.look('c1')
    c.pass(40_000)
    c.clock.look('c1')
    c.clock.look('c2')
    c.pass(400)
    c.clock.look(null)
    c.pass(HOUR)
    c.clock.look('c1')
    c.pass(HOUR)
    c.clock.look(null)
    expect(c.said).toEqual([
      { on: 'c1', how: 'read', ms: 40_000 },
      { on: 'c1', how: 'read', ms: 600_000 },
    ])
  })

  it('counts the time between keystrokes, but for long pauses, once for what you send', () => {
    const c = clock()
    c.clock.typed()
    for (const ms of [2000, 3000, 45_000, 1000]) {
      c.pass(ms)
      c.clock.typed()
    }
    expect(c.clock.wrote()).toBe(6000)
    expect(c.clock.wrote()).toBe(0)
    c.clock.typed()
    c.pass(300)
    c.clock.typed()
    expect(c.clock.wrote()).toBe(0)
  })
})
