// Settings: connecting Slack step by step, the channels to watch, and the theme.

import type { AgentsUsage } from './api/types/AgentsUsage'
import { render, screen, waitFor, within } from '@testing-library/svelte'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { FakeApi, FakeHost } from '../test/fakes'
import Settings from './components/Settings.svelte'
import { ACCENT_KEY, ownAccent, Pico, savedAccent } from './pico.svelte'

/** Settings, on `tab` (it opens on the one you were last on); `before` sets up the API first, `withHost` the host. */
function open(tab = 'connectors', before: (api: FakeApi) => void = () => {}, withHost: (host: FakeHost) => void = () => {}) {
  localStorage.setItem('pico.settings.tab', tab)
  const api = new FakeApi()
  before(api)
  const host = new FakeHost()
  withHost(host)
  const pico = new Pico(api, host)
  render(Settings, { props: { pico, onopen: (url: string) => host.openUrl(url) } })
  return { api, host, pico, user: userEvent.setup() }
}

test('Slack connects in a few steps: the tokens are checked, and only kept on this Mac', async () => {
  const { api, user } = open()
  expect(await screen.findByTestId('slack-status')).toHaveTextContent('Not connected')
  const connect = screen.getByRole('button', { name: 'Connect' })
  expect(connect).toBeDisabled()

  await user.type(screen.getByLabelText('User OAuth Token'), 'xoxp-1')
  await user.type(screen.getByLabelText('App-Level Token'), 'xapp-2')
  await user.click(connect)
  expect(api.callsOf('slack_connect')).toEqual([{ op: 'slack_connect', user: 'xoxp-1', app: 'xapp-2' }])
  expect(screen.getByTestId('slack-status')).toHaveTextContent('Connecting…')

  api.slackState = { ...api.slackState, connected: true }
  await waitFor(() => expect(screen.getByTestId('slack-status')).toHaveTextContent('Connected as Oleks in Acme'), {
    timeout: 3000,
  })
  await user.click(screen.getByRole('button', { name: 'Disconnect' }))
  expect(api.callsOf('slack_disconnect')).toHaveLength(1)
  expect(screen.getByTestId('slack-status')).toHaveTextContent('Not connected')
})

test("tokens Slack won't take say why, and nothing is kept", async () => {
  const { api, user } = open()
  api.slackRefuses = 'The User OAuth Token starts with xoxp-'
  await user.type(await screen.findByLabelText('User OAuth Token'), 'xoxb-1')
  await user.type(screen.getByLabelText('App-Level Token'), 'xapp-2')
  await user.click(screen.getByRole('button', { name: 'Connect' }))
  expect(await screen.findByRole('alert')).toHaveTextContent('The User OAuth Token starts with xoxp-')
  expect(screen.getByTestId('slack-status')).toHaveTextContent('Not connected')
})

test('the app to create opens in Slack, and the channels to watch are kept', async () => {
  const { api, host, user } = open()
  await user.click(await screen.findByRole('link', { name: /Open Slack's apps page/ }))
  expect(host.opened).toEqual(['https://api.slack.com/apps?new_app=1'])
  const channels = screen.getByLabelText('Also bring every message from these channels')
  await user.type(channels, '#incidents, #alerts')
  await user.click(screen.getByRole('button', { name: 'Save' }))
  expect(api.callsOf('slack_channels')).toEqual([{ op: 'slack_channels', channels: ['#incidents', '#alerts'] }])
})

test('mentions of Slack groups you are in come to you once you tick them', async () => {
  const { api, user } = open('connectors', (api) => {
    api.slackState = { ...api.slackState, configured: true, connected: true, user: 'Oleks', team: 'Acme' }
    api.groups = [
      { id: 'S0INFRA', handle: 'infrastructure-team', name: 'Infrastructure', mine: true, followed: false },
      { id: 'S0DESIGN', handle: 'design', name: 'Design', mine: false, followed: false },
    ]
  })
  const infra = await screen.findByRole('switch', { name: /@infrastructure-team/ })
  expect(screen.queryByRole('switch', { name: /@design/ }), 'only groups you are in').not.toBeInTheDocument()
  await user.click(infra)
  expect(api.callsOf('follow_slack_groups')).toEqual([{ op: 'follow_slack_groups', ids: ['S0INFRA'] }])
  await waitFor(() => expect(infra).toBeChecked())
  await user.click(infra)
  expect(api.callsOf('follow_slack_groups').at(-1)).toEqual({ op: 'follow_slack_groups', ids: [] })
})

test("without Slack's permission to see groups, it says how to give it", async () => {
  open('connectors', (api) => {
    api.slackState = { ...api.slackState, configured: true, connected: true, user: 'Oleks', team: 'Acme' }
    api.groups = 'Slack needs the app updated to see your groups: paste the manifest again and reinstall'
  })
  expect(await screen.findByText(/Slack needs the app updated to see your groups/)).toBeInTheDocument()
})

test('what Pico learned is listed, yours and your team’s, to change, delete or add to', async () => {
  const { api, user } = open('learned', (api) => {
    api.rules = [
      { id: 1, rule: 'A card per thing', team: false, learned_at: '2026-12-04T10:00:00Z', from: 'you said: a card per thing' },
      { id: 2, rule: 'GH-n is a GitHub issue in the monorepo', team: true, learned_at: '2026-12-04T10:00:00Z' },
    ]
  })
  const mine = await screen.findByLabelText('A rule of yours')
  expect(mine).toHaveValue('A card per thing')
  expect(screen.getByText('you said: a card per thing')).toBeInTheDocument()
  expect(screen.getByLabelText('A rule of your team')).toHaveValue('GH-n is a GitHub issue in the monorepo')

  await user.clear(mine)
  await user.type(mine, 'A card per thing, in its project')
  await user.click(screen.getByRole('button', { name: 'Delete “GH-n is a GitHub issue in the monorepo”' }))
  expect(screen.getAllByText('Nothing yet.')).toHaveLength(1)
  await user.click(screen.getByRole('button', { name: 'Add a team rule' }))
  await user.type(screen.getByLabelText('A rule of your team'), 'Reviews are asked in #pull-request-platform')
  await user.click(screen.getByRole('button', { name: 'Save rules' }))
  const saved = api.callsOf('set_learned')[0]
  expect(saved?.op === 'set_learned' && saved.rules.map((r) => [r.id, r.rule, r.team])).toEqual([
    [1, 'A card per thing, in its project', false],
    [0, 'Reviews are asked in #pull-request-platform', true],
  ])
  expect(await screen.findByRole('button', { name: 'Saved' })).toBeInTheDocument()
})

test('developer mode shows ids on everything, and is kept by the daemon', async () => {
  const { api, pico, user } = open('developer')
  const toggle = await screen.findByRole('switch', { name: /Developer mode/ })
  await waitFor(() => expect(pico.developer).toBe(false))
  expect(toggle).not.toBeChecked()
  await user.click(toggle)
  expect(api.callsOf('set_settings')).toEqual([{ op: 'set_settings', settings: { developer: true, access: 'ask' } }])
  await waitFor(() => expect(toggle).toBeChecked())
  const { dev } = await import('./dev.svelte')
  expect(dev.on).toBe(true)
  await user.click(toggle)
  await waitFor(() => expect(dev.on).toBe(false))
})

test('files open in the editor you choose, from the ones installed', async () => {
  const { pico, user } = open('appearance')
  const files = await screen.findByRole('combobox', { name: 'Open files in' })
  expect(within(files).getAllByRole('option').map((o) => o.textContent)).toEqual(['Zed', 'VS Code'])
  expect(files).toHaveDisplayValue('Zed')
  await user.selectOptions(files, 'VS Code')
  expect(pico.editor).toBe('Visual Studio Code')
})

test('who is treated as adversarial is listed, and can stop being', async () => {
  const { api, user } = open('connectors', (api) => {
    api.slackState = { ...api.slackState, configured: true, connected: true, user: 'Oleks', team: 'Acme' }
    api.adversaryList = [{ kind: 'slack_user', id: 'U0HASSAN', name: 'Hassan', since: '2026-12-04T22:00:00Z' }]
  })
  await user.click(await screen.findByRole('button', { name: 'Stop treating Hassan as adversarial' }))
  expect(api.callsOf('set_adversaries')).toEqual([{ op: 'set_adversaries', list: [] }])
  await waitFor(() => expect(screen.queryByText('Treated as adversarial')).not.toBeInTheDocument())
})

test("the app icon is picked here, in a colour; the Dock's icon follows it, and the accent", async () => {
  const { host, user } = open('appearance')
  const icons = await screen.findByRole('radiogroup', { name: 'App icon' })
  expect(within(icons).getAllByRole('radio').map((r) => r.getAttribute('aria-label'))).toEqual([
    'Soft 3D', 'Classic', '3D', 'Bevel', 'Pixel', 'White 3D', 'Neon tube', 'Metal', 'Halftone', 'CRT', 'Eclipse', 'Blueprint', 'Blueprint 3D', 'Pico',
  ])
  // Pico's own: the ring in soft 3D, in the accent.
  expect(within(icons).getByRole('radio', { name: 'Soft 3D' })).toHaveAttribute('aria-checked', 'true')
  await user.click(within(icons).getByRole('radio', { name: 'Neon tube' }))
  expect(host.dockIcons.at(-1)).toContain('<title>Pico: Neon tube, teal</title>')
  expect(JSON.parse(localStorage.getItem('pico.icon')!)).toEqual({ style: 'neon', colour: 'accent' })
  // Its colour: the accent (followed), or one of its own.
  const colours = screen.getByRole('radiogroup', { name: 'Icon colour' })
  expect(within(colours).getAllByRole('radio').map((r) => r.getAttribute('aria-label'))).toEqual(['The accent', 'teal', 'blue', 'violet', 'pink', 'orange', 'lime'])
  await user.click(within(screen.getByRole('radiogroup', { name: 'Accent' })).getByRole('radio', { name: 'pink' }))
  expect(host.dockIcons.at(-1)).toContain('Neon tube, pink')
  await user.click(within(colours).getByRole('radio', { name: 'lime' }))
  expect(host.dockIcons.at(-1)).toContain('Neon tube, lime')
  const drawn = host.dockIcons.length
  await user.click(within(screen.getByRole('radiogroup', { name: 'Accent' })).getByRole('radio', { name: 'blue' }))
  expect(host.dockIcons).toHaveLength(drawn) // a colour of its own: the accent doesn't change it
  // White 3D takes gradients too; the metal and the blueprints have their own colours.
  await user.click(within(icons).getByRole('radio', { name: 'White 3D' }))
  expect(within(screen.getByRole('radiogroup', { name: 'Icon colour' })).getByRole('radio', { name: 'aurora' })).toBeInTheDocument()
  await user.click(within(icons).getByRole('radio', { name: 'Metal' }))
  expect(screen.queryByRole('radiogroup', { name: 'Icon colour' })).not.toBeInTheDocument()
  expect(host.dockIcons.at(-1)).toContain('<title>Pico: Metal</title>')
})

test("a developer build's own icon is the blueprint, until another is picked", async () => {
  const { user } = open('appearance', () => {}, (host) => (host.isRelease = false))
  const icons = await screen.findByRole('radiogroup', { name: 'App icon' })
  await waitFor(() => expect(within(icons).getByRole('radio', { name: 'Blueprint 3D' })).toHaveAttribute('aria-checked', 'true'))
  await user.click(within(icons).getByRole('radio', { name: 'Soft 3D' }))
  expect(within(icons).getByRole('radio', { name: 'Soft 3D' })).toHaveAttribute('aria-checked', 'true')
})

test('Pico in the menu bar shows what is going on, or a plain ring', async () => {
  const { host, user } = open('appearance')
  const pico = await screen.findByRole('switch', { name: 'Pico in the menu bar' })
  expect(pico).toBeChecked()
  expect(host.trayPoses.at(-1)).toBe('idle')
  await user.click(pico)
  expect(host.trayPoses.at(-1)).toBeNull()
  expect(localStorage.getItem('pico.tray')).toBe('ring')
  await user.click(pico)
  expect(host.trayPoses.at(-1)).toBe('idle')
})

test('Slack is under Connectors, where Settings opens if it was last on Slack', async () => {
  open('slack')
  expect(await screen.findByRole('tab', { name: 'Connectors', selected: true })).toBeInTheDocument()
  expect(screen.getByRole('heading', { name: 'Slack', level: 3 })).toBeInTheDocument()
  expect(screen.getByTestId('slack-status')).toBeInTheDocument()
})

test("Settings says which Pico this is, and checking for updates says they're not set up yet", async () => {
  const { user } = open('appearance')
  expect(await screen.findByText('Pico 0.1.0-alpha.11')).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: 'Check for Updates…' }))
  expect(screen.getByRole('status')).toHaveTextContent("Updates aren't set up yet")
})

test('the theme is chosen here too, and remembered', async () => {
  const { user } = open('appearance')
  await user.click(within(screen.getByRole('radiogroup', { name: 'Theme' })).getByRole('radio', { name: 'Light' }))
  expect(document.documentElement.dataset.theme).toBe('light')
  expect(localStorage.getItem('pico.theme')).toBe('light')
})

test('an accent colour is chosen here too, and remembered', async () => {
  const { user } = open('appearance')
  const accents = screen.getByRole('radiogroup', { name: 'Accent' })
  expect(within(accents).getByRole('radio', { name: 'teal' })).toHaveAttribute('aria-checked', 'true')
  await user.click(within(accents).getByRole('radio', { name: 'violet' }))
  expect(document.documentElement.dataset.accent).toBe('violet')
  expect(localStorage.getItem(ACCENT_KEY)).toBe('violet')
  // Teal is the theme's own: no override.
  await user.click(within(accents).getByRole('radio', { name: 'teal' }))
  expect(document.documentElement.dataset.accent).toBeUndefined()
})

test('how you write: learned from your messages, shown, and learned again on request', async () => {
  const { api, user } = open()
  api.slackState = { ...api.slackState, configured: true, connected: true }
  expect(await screen.findByRole('button', { name: 'Learn now' }, { timeout: 3000 })).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: 'Learn now' }))
  expect(api.callsOf('learn_style')).toHaveLength(1)
  expect(await screen.findByTestId('writing-style')).toHaveTextContent('short and lowercase')
  expect(screen.getByText('Learned from 120 of your messages')).toBeInTheDocument()
  // Learning again is up top, by when it was learned.
  expect(screen.getByRole('button', { name: 'Learn again' })).toBeInTheDocument()
})

test('contexts: what belongs to work and to personal, kept apart', async () => {
  const { api, user } = open('contexts')
  const about = await screen.findByLabelText('What belongs to personal')
  await user.type(about, 'Notion through the ntn CLI')
  await user.click(screen.getByRole('button', { name: 'Remove work' }))
  await user.click(screen.getByRole('button', { name: 'Save contexts' }))
  expect(api.callsOf('set_contexts')).toEqual([
    { op: 'set_contexts', contexts: [{ name: 'personal', about: 'Notion through the ntn CLI' }] },
  ])
})

test('related settings are together, a tab each, and it opens on the one you were last on', async () => {
  const { user } = open('appearance')
  const tabs = screen.getByRole('tablist', { name: 'Settings' })
  expect(within(tabs).getAllByRole('tab').map((t) => t.textContent)).toEqual(['Appearance', 'Connectors', 'Contexts', 'Agents', 'Projects', 'Learned', 'Usage', 'Phone', 'Developer'])
  expect(screen.getByRole('radiogroup', { name: 'Theme' })).toBeInTheDocument()
  expect(screen.queryByLabelText('User OAuth Token')).toBeNull()
  await user.click(within(tabs).getByRole('tab', { name: 'Connectors' }))
  expect(await screen.findByLabelText('User OAuth Token')).toBeInTheDocument()
  expect(screen.queryByRole('radiogroup', { name: 'Theme' })).toBeNull()
  expect(localStorage.getItem('pico.settings.tab')).toBe('connectors')
})

test('a phone links by scanning a code, and unlinking it is one click', async () => {
  const { api, user } = open('phone')
  expect(await screen.findByTestId('tailnet-status')).toHaveTextContent('phones reach this Mac at mac.example.ts.net')
  await user.click(screen.getByRole('button', { name: 'Link an iPhone' }))
  expect(api.callsOf('link_phone')).toHaveLength(1)
  const offer = await screen.findByTestId('link-offer')
  expect(within(offer).getByRole('img', { name: 'Code to scan with your iPhone' })).toBeInTheDocument()

  api.phoneLinks('Test iPhone')
  expect(await screen.findByRole('status', {}, { timeout: 4000 })).toHaveTextContent('Test iPhone is linked.')
  expect(screen.queryByTestId('link-offer')).not.toBeInTheDocument()

  await user.click(screen.getByRole('button', { name: 'Unlink Test iPhone' }))
  expect(api.callsOf('unlink_phone')).toEqual([{ op: 'unlink_phone', id: 'p1' }])
  expect(screen.queryByRole('button', { name: 'Unlink Test iPhone' })).not.toBeInTheDocument()
})

test("each phone says whether its notifications are on, a test says why one didn't go, and a missing key is named", async () => {
  const { user } = open('phone', (api) => {
    api.phoneLinks('Test iPhone')
    api.phoneLinks('Old iPhone')
    api.devicesState.devices[0]!.push = 'production'
    api.pushTest = { sent: false, problem: 'this Mac has no production push key yet' }
  })
  expect(await screen.findByTestId('notifications-p1')).toHaveTextContent('Notifications on')
  expect(screen.getByTestId('notifications-p2')).toHaveTextContent('Notifications off')
  expect(screen.queryByRole('button', { name: 'Send Old iPhone a test notification' })).toBeNull()
  expect(screen.getByTestId('push-key')).toHaveTextContent('pico push key AuthKey_….p8 --team …')

  await user.click(screen.getByRole('button', { name: 'Send Test iPhone a test notification' }))
  expect(await screen.findByRole('status')).toHaveTextContent('Not sent: this Mac has no production push key yet')
})

test('a test notification that went says so', async () => {
  const { api, user } = open('phone', (api) => {
    api.phoneLinks('Test iPhone')
    api.devicesState.devices[0]!.push = 'production'
    api.devicesState.push_keys = ['production']
  })
  await user.click(await screen.findByRole('button', { name: 'Send Test iPhone a test notification' }))
  expect(api.callsOf('test_push')).toEqual([{ op: 'test_push', id: 'p1' }])
  expect(await screen.findByRole('status')).toHaveTextContent('Sent: it should be on Test iPhone now.')
  expect(screen.queryByTestId('push-key')).toBeNull()
})

test('how you write shows its first lines, the rest when asked; learning again is up top', async () => {
  const long = Array.from({ length: 8 }, (_, i) => `- habit ${i + 1}: short sentences, no greetings, lowercase most of the time`).join('\n')
  const { user } = open('connectors', (api) => {
    api.slackState = { ...api.slackState, configured: true, connected: true, user: 'Oleks', team: 'Acme' }
    api.writingStyle = { text: long, messages: 300, learned_at: '2026-12-04T10:00:00Z' }
  })
  const text = await screen.findByTestId('writing-style', {}, { timeout: 3000 })
  expect(text).toHaveClass('clamped')
  const more = screen.getByRole('button', { name: 'Show all' })
  expect(more).toHaveAttribute('aria-expanded', 'false')
  await user.click(more)
  expect(text).not.toHaveClass('clamped')
  expect(screen.getByRole('button', { name: 'Show less' })).toHaveAttribute('aria-expanded', 'true')
  expect(screen.getByText('Learned from 300 of your messages')).toBeInTheDocument()
})

test('without Tailscale on the Mac, it says what to do and offers no code', async () => {
  localStorage.setItem('pico.settings.tab', 'phone')
  const api = new FakeApi()
  api.devicesState = { tailnet: { address: null, name: null, problem: 'Tailscale is off on this Mac: turn it on' }, devices: [], push_keys: [] }
  const host = new FakeHost()
  render(Settings, { props: { pico: new Pico(api, host), onopen: () => {} } })
  await waitFor(() => expect(screen.getByTestId('tailnet-status')).toHaveTextContent('Tailscale is off on this Mac: turn it on'))
  expect(screen.getByRole('button', { name: 'Link an iPhone' })).toBeDisabled()
})

test("Usage: each agent's plan, how full it is and when it resets, and what Pico used of it", async () => {
  const soon = new Date(Date.now() + 3 * 3_600_000).toISOString()
  const none = { steps: 0, tokens: 0, cached_tokens: 0, cost_usd: 0 }
  open('usage', (api) => {
    api.usage = {
      agents: [
        {
          name: 'claude',
          kind: 'claude',
          account: 'oleks',
          five_hour: { used: 0.42, resets_at: soon },
          seven_day: { used: 0.93, resets_at: null },
          seven_day_overage: { used: 1, resets_at: soon },
          seen_at: new Date().toISOString(),
          day: { steps: 85, tokens: 1_234_000, cached_tokens: 1_110_600, cost_usd: 4.12 },
          week: none,
          limit: null,
        },
        {
          name: 'codex',
          kind: 'codex',
          account: null,
          five_hour: null,
          seven_day: null,
          seven_day_overage: null,
          seen_at: null,
          day: none,
          week: none,
          limit: { agent: 'codex', resets_at: soon, since: new Date().toISOString(), message: '', queued: [], tried_at: null },
        },
      ],
    }
  })
  const claude = await screen.findByRole('region', { name: 'claude' })
  const five = within(claude).getByRole('meter', { name: 'claude: 5-hour' })
  expect(five).toHaveAttribute('aria-valuenow', '42')
  expect(five).toHaveClass('low')
  expect(within(claude).getAllByText(/^resets /)).toHaveLength(2)
  // All used: how long until it's back, not "100%".
  const over = within(claude).getByRole('meter', { name: 'claude: Weekly, past the plan' })
  expect(over).toHaveAttribute('aria-valuetext', 'all used, back in 3h 00m')
  expect(within(claude).getByText('3h 00m')).toHaveClass('back')
  expect(claude).not.toHaveTextContent('100%')
  // Nearly out shows as such.
  expect(within(claude).getByRole('meter', { name: 'claude: Weekly' })).toHaveClass('high')
  expect(claude).toHaveTextContent('as of now')
  expect(claude).toHaveTextContent(/24 hours\s*\$4\.12 · 1\.2M tokens \(90% cached\) · 85 steps/)
  // Which account the folder is signed in to now: what Pico used is kept by folder.
  expect(within(claude).getByText('as oleks')).toBeInTheDocument()
  expect(claude).toHaveTextContent(/7 days\s*nothing/)

  const codex = screen.getByRole('region', { name: 'codex' })
  expect(within(codex).getByRole('status')).toHaveTextContent(/^Out of usage until /)
  expect(within(codex).queryByRole('meter')).toBeNull()
  expect(codex).toHaveTextContent("Its plan isn't read yet.")
})

test('Usage: where the tokens and the time went, by project, PR, task or card, and what System-1 could do', async () => {
  const spend = (tokens: number, cost: number, s1 = 0) => ({
    tokens,
    cost_usd: cost,
    steps: 3,
    agent_ms: 25 * 60_000,
    user_ms: 4 * 60_000,
    waited_ms: 0,
    system1_tokens: s1,
    system1_cost_usd: s1 ? 0.5 : 0,
  })
  const { user, api } = open('usage', (api) => {
    api.spent = {
      since: '2026-12-01T09:00:00Z',
      total: { ...spend(2_000_000, 12.4, 500_000), waited_ms: 3_900_000 },
      projects: [{ kind: 'project', id: 'pico', title: 'pico', spend: spend(1_500_000, 9.1, 100_000) }],
      refs: [
        {
          kind: 'pr',
          id: 'picolayer/pico#518',
          title: '#518',
          url: 'https://github.com/picolayer/pico/pull/518',
          spend: spend(800_000, 4.2),
        },
      ],
      tasks: [
        {
          kind: 'task',
          id: 't151',
          title: 'AES benchmark',
          task_id: 151,
          spend: spend(900_000, 5),
          why: { turns: 7, tool_calls: 80, subagents: 3, searches: 4, web: 0, reads: 30, rereads: 12, reruns: 0, edits: 5, errors: 0, signs: ['started 3 subagents', 'sent back 6 times'] },
        },
      ],
      cards: [],
      unowned: [{ kind: 'source', id: 'slack:#eng', title: 'Slack #eng', spend: { ...spend(400_000, 2, 200_000), steps: 4 } }],
    }
  })
  const went = await screen.findByRole('region', { name: 'Where it went' })
  await waitFor(() => expect(went).toHaveTextContent(/All of it\s*agents 25m · you 4m · waited on you 1h 05m\s*\$12\.40 · 2\.0M tokens/))
  expect(within(went).getByTestId('system1')).toHaveTextContent('25% · $0.50 · 500.0k tokens')
  const by = screen.getByRole('region', { name: 'By' })
  expect(by).toHaveTextContent(/pico\s*agents 25m · you 4m\s*\$9\.10 · 1\.5M tokens · 7% System-1/)
  const none = screen.getByRole('region', { name: 'With no project' })
  expect(none).toHaveTextContent(/Slack #eng\s*4 steps, 100\.0k tokens each · agents 25m · you 4m\s*\$2\.00 · 400\.0k tokens · 50% System-1/)
  await user.click(within(by).getByRole('radio', { name: 'PRs & issues' }))
  expect(screen.queryByRole('region', { name: 'With no project' })).toBeNull()
  expect(by).toHaveTextContent(/#518\s*picolayer\/pico#518 · agents 25m/)
  await user.click(within(by).getByRole('radio', { name: 'Tasks' }))
  expect(by).toHaveTextContent(/AES benchmark\s*t151 · agents 25m · you 4m\s*started 3 subagents · sent back 6 times/)
  await user.click(within(by).getByRole('radio', { name: 'Cards' }))
  expect(by).toHaveTextContent('Nothing yet in this time.')
  await user.click(within(went).getByRole('radio', { name: '30 days' }))
  await waitFor(() => expect(api.spendDays.at(-1)).toBe(30))
  expect(api.spendDays[0]).toBe(7)
})

test("a developer build's own accent is blue, a release's teal, until one is chosen", () => {
  localStorage.removeItem(ACCENT_KEY)
  expect(ownAccent(true)).toBe('teal')
  expect(ownAccent(false)).toBe('blue')
  expect(savedAccent(false)).toBe('blue')
  localStorage.setItem(ACCENT_KEY, 'violet')
  expect(savedAccent(false)).toBe('violet')
  localStorage.removeItem(ACCENT_KEY)
  // Kept before a developer build's own was blue: teal was only the default, others were chosen.
  localStorage.setItem('pico.accent', 'teal')
  expect(savedAccent(false)).toBe('blue')
  expect(localStorage.getItem('pico.accent')).toBeNull()
  localStorage.setItem('pico.accent', 'pink')
  expect(savedAccent(false)).toBe('pink')
  localStorage.removeItem(ACCENT_KEY)
})

test("picking the build's own accent keeps no choice, so it stays the build's own", () => {
  const { pico } = open('appearance')
  pico.release = false
  pico.setAccent('violet', 'mouse')
  expect(localStorage.getItem(ACCENT_KEY)).toBe('violet')
  pico.setAccent('blue', 'mouse')
  expect(localStorage.getItem(ACCENT_KEY)).toBeNull()
  expect(pico.accent).toBe('blue')
  pico.release = true
  expect(pico.accent).toBe('teal') // a release build: its own
})

test("the time zone Pico tells times in is the Mac's until another is chosen, and is kept by the daemon", async () => {
  const { api, pico, user } = open('contexts')
  const zone = await screen.findByRole('combobox', { name: 'Time zone' })
  expect(zone).toHaveValue('')
  expect(within(zone).getByRole('option', { name: "This Mac's (Europe/Kyiv)" })).toBeInTheDocument()

  await user.selectOptions(zone, 'America/Los Angeles')
  expect(api.callsOf('set_settings')).toEqual([
    { op: 'set_settings', settings: { developer: false, access: 'ask', time_zone: 'America/Los_Angeles' } },
  ])
  await waitFor(() => expect(pico.timeZone).toBe('America/Los_Angeles'))
  expect(zone).toHaveValue('America/Los_Angeles')

  // Other settings leave it be.
  await pico.setAccess('edits', 'mouse')
  expect(api.settingsState.time_zone).toBe('America/Los_Angeles')

  await user.selectOptions(zone, "This Mac's (Europe/Kyiv)")
  await waitFor(() => expect(api.settingsState.time_zone).toBe(''))
})

test('what waits to be taken back, and how long, is kept by the daemon', async () => {
  const { api, pico, user } = open('contexts')
  const take = await screen.findByRole('region', { name: 'Take back' })
  expect(within(take).getByRole('radio', { name: '5 s' })).toBeChecked()
  const permission = within(take).getByRole('switch', { name: 'Wait to take back: Letting work use a tool' })
  expect(permission).toBeChecked()

  await user.click(permission)
  await waitFor(() => expect(pico.hold?.kinds).not.toContain('permission'))
  expect(api.callsOf('set_settings').at(-1)).toEqual({
    op: 'set_settings',
    settings: {
      developer: false,
      access: 'ask',
      hold: { secs: 5, kinds: ['slack_reply', 'worker_question', 'lead_question', 'silent_worker'] },
    },
  })
  await user.click(within(take).getByRole('radio', { name: 'Off' }))
  await waitFor(() => expect(api.settingsState.hold?.secs).toBe(0))
  expect(within(take).getByRole('switch', { name: 'Wait to take back: Slack replies' })).toBeDisabled()
})

test('whether work that waited for usage resumes on its own, under Agents, is kept by the daemon', async () => {
  const { api, pico, user } = open('agents')
  const out = await screen.findByRole('region', { name: 'When usage runs out' })
  const resume = within(out).getByRole('switch', { name: 'Resume on its own' })
  expect(resume).toBeChecked()

  await user.click(resume)
  await waitFor(() => expect(api.settingsState.auto_resume).toBe(false))
  expect(pico.autoResume).toBe(false)
  expect(api.callsOf('set_settings').at(-1)).toEqual({ op: 'set_settings', settings: { developer: false, access: 'ask', auto_resume: false } })
  expect(resume).not.toBeChecked()
  // Other settings leave it be.
  await pico.setAccess('edits', 'mouse')
  expect(api.settingsState.auto_resume).toBe(false)
})

test('usage kept back for critical work, under Agents, is kept by the daemon', async () => {
  const { api, pico, user } = open('agents')
  const reserved = await screen.findByRole('region', { name: 'Reserved usage' })
  expect(within(reserved).getByRole('radio', { name: 'None' })).toBeChecked()
  expect(within(reserved).queryByRole('group', { name: 'Critical projects' })).toBeNull()

  await user.click(within(reserved).getByRole('radio', { name: '20%' }))
  await waitFor(() => expect(api.settingsState.reserve?.percent).toBe(20))
  await user.click(within(reserved).getByRole('radio', { name: 'P0 and P1' }))
  await waitFor(() => expect(api.settingsState.reserve?.priority).toBe('P1'))
  // A project: typed, and taken with Return.
  await user.type(within(reserved).getByRole('textbox', { name: 'Add to Critical projects' }), 'monorepo{Enter}')
  await waitFor(() => expect(api.settingsState.reserve?.projects).toEqual(['monorepo']))
  expect(api.callsOf('set_settings').at(-1)).toEqual({
    op: 'set_settings',
    settings: { developer: false, access: 'ask', reserve: { percent: 20, priority: 'P1', projects: ['monorepo'], contexts: [] } },
  })
  // A context: the first that starts so shows ahead, and Tab takes it.
  await user.type(within(reserved).getByRole('textbox', { name: 'Add to Critical contexts' }), 'pers')
  await user.tab()
  await waitFor(() => expect(api.settingsState.reserve?.contexts).toEqual(['personal']))
  await user.click(within(reserved).getByRole('button', { name: 'Remove monorepo' }))
  await waitFor(() => expect(pico.reserve?.projects).toEqual([]))
})

test('an agent kept to some projects, under Agents, is kept by the daemon', async () => {
  const none = { steps: 0, tokens: 0, cached_tokens: 0, cost_usd: 0 }
  const agent = (name: string) => ({ name, kind: name, account: null, five_hour: null, seven_day: null, seven_day_overage: null, seen_at: null, limit: null, day: none, week: none })
  const { api, user } = open('agents', (api) => {
    api.usage = { agents: [agent('claude'), agent('codex')] } satisfies AgentsUsage
  })
  const projects = await screen.findByRole('region', { name: 'Projects' })
  const codex = within(projects).getByRole('textbox', { name: 'Add to Projects for codex' })
  expect(codex).toHaveAttribute('placeholder', 'Any project')

  await user.type(codex, 'monorepo{Enter}')
  await waitFor(() => expect(api.settingsState.agent_projects).toEqual([{ agent: 'codex', projects: ['monorepo'] }]))
  await user.click(within(projects).getByRole('button', { name: 'Remove monorepo' }))
  await waitFor(() => expect(api.settingsState.agent_projects).toEqual([]))
})

test('what the lead and workers run on, under Agents, is kept by the daemon', async () => {
  const none = { steps: 0, tokens: 0, cached_tokens: 0, cost_usd: 0 }
  const agent = (name: string) => ({ name, kind: name, account: null, five_hour: null, seven_day: null, seven_day_overage: null, seen_at: null, limit: null, day: none, week: none })
  const { api, pico, user } = open('agents', (api) => {
    api.usage = { agents: [agent('claude'), agent('codex')] } satisfies AgentsUsage
  })
  const models = await screen.findByRole('region', { name: 'Models' })
  // The defaults say what they are now.
  const option = (name: string) => within(within(models).getByRole('combobox', { name })).getAllByRole('option')[0]
  expect(option("The lead's harness")).toHaveTextContent('Automatic (Claude Code)')
  expect(option("The lead's effort")).toHaveTextContent("Default (Claude Code's own)")
  expect(option("The workers' agent")).toHaveTextContent('Default agent (claude)')
  expect(option("The workers' effort")).toHaveTextContent("Default (the agent's own)")
  expect(within(models).getByRole('combobox', { name: "The lead's model" })).toHaveAttribute('placeholder', 'Default model (opus)')
  expect(within(models).getByRole('combobox', { name: "The workers' model" })).toHaveAttribute('placeholder', "Default model (the agent's own)")

  // The lead: on the API, at max effort, with a model typed in.
  await user.selectOptions(within(models).getByRole('combobox', { name: "The lead's harness" }), 'Claude API')
  await waitFor(() => expect(api.settingsState.models?.lead.harness).toBe('api'))
  await user.selectOptions(within(models).getByRole('combobox', { name: "The lead's effort" }), 'Max')
  await waitFor(() => expect(api.settingsState.models?.lead.effort).toBe('max'))
  const leadModel = within(models).getByRole('combobox', { name: "The lead's model" })
  expect(leadModel).toHaveAttribute('list', 'lead-models')
  expect([...document.querySelectorAll('#lead-models option')].map((o) => o.getAttribute('value'))).toContain('claude-opus-5-5')
  await user.type(leadModel, 'claude-sonnet-5-5{Enter}')
  await user.tab()
  await waitFor(() => expect(api.settingsState.models?.lead).toEqual({ harness: 'api', effort: 'max', model: 'claude-sonnet-5-5' }))

  // Workers: new work goes to Codex, low effort; the workers' choice leaves the lead's be.
  await user.selectOptions(within(models).getByRole('combobox', { name: "The workers' agent" }), 'codex')
  await user.selectOptions(within(models).getByRole('combobox', { name: "The workers' effort" }), 'Low')
  await waitFor(() => expect(api.settingsState.models?.workers).toEqual({ harness: 'codex', effort: 'low' }))
  expect(api.settingsState.models?.lead.harness).toBe('api')
  expect([...document.querySelectorAll('#worker-models option')].map((o) => o.getAttribute('value'))).toEqual(['gpt-5-codex'])

  // Back to the default.
  await user.selectOptions(within(models).getByRole('combobox', { name: "The lead's harness" }), 'Automatic')
  await waitFor(() => expect(pico.models?.lead.harness).toBeUndefined())
})

test('the daemon the app runs: whether it answers, restarting it, its logs and the pico command', async () => {
  const { host, user } = open('developer')
  expect(await screen.findByTestId('daemon-status')).toHaveTextContent('Running')
  expect(screen.getByText('Running from this app')).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: 'Restart' }))
  expect(await screen.findByRole('status')).toHaveTextContent('Restarted')
  await user.click(screen.getByRole('button', { name: 'Show Logs' }))
  await user.click(screen.getByRole('button', { name: 'Install pico Command' }))
  expect(await screen.findByRole('status')).toHaveTextContent('Linked /Users/me/.local/bin/pico')
  expect(host.daemonAsked).toEqual(['restart', 'logs', 'cli'])

  // When the app had to leave it (a daemon started by hand): it says so, and there's nothing to restart.
  host.daemons.call({ managed: false, needs_approval: false, status: 'A daemon you started is running', program: null, logs: '/l' })
  expect(await screen.findByText('A daemon you started is running')).toBeInTheDocument()
  expect(screen.queryByRole('button', { name: 'Restart' })).not.toBeInTheDocument()

  // macOS wants it allowed first: a button to where that's done.
  host.daemons.call({ managed: false, needs_approval: true, status: 'Allow Pico in Login Items', program: null, logs: '/l' })
  await user.click(await screen.findByRole('button', { name: 'Open Login Items' }))
  expect(host.daemonAsked.at(-1)).toBe('login-items')
})

test("a project's setup, under Projects, readies each new worktree", async () => {
  const { api, user } = open('projects')
  const worktrees = await screen.findByRole('region', { name: 'Worktrees' })
  await user.type(within(worktrees).getByRole('combobox', { name: 'Project to set up' }), 'app')
  await user.click(within(worktrees).getByRole('button', { name: 'Set up a project' }))
  await user.type(within(worktrees).getByRole('textbox', { name: 'Add to Files to copy for app' }), '.env{Enter}')
  await user.type(within(worktrees).getByRole('textbox', { name: 'Setup script for app' }), 'bun install')
  await user.selectOptions(within(worktrees).getByRole('combobox', { name: 'When work is done in app' }), 'Merge and push')
  expect(within(worktrees).getByText('Merge into main, then push it')).toBeInTheDocument()
  await user.click(within(worktrees).getByRole('button', { name: 'Save' }))
  await waitFor(() =>
    expect(api.settingsState.project_setups).toEqual([
      { project: 'app', worktrees: true, copy: ['.env'], script: 'bun install', landing: 'merge_push' },
    ]),
  )
  expect(within(worktrees).getByRole('button', { name: 'Saved' })).toBeInTheDocument()

  // Off: its work runs in your checkout, and there's nothing to ready.
  await user.click(within(worktrees).getByRole('switch', { name: 'Worktrees for app' }))
  expect(within(worktrees).queryByRole('textbox', { name: 'Setup script for app' })).toBeNull()
  await user.click(within(worktrees).getByRole('button', { name: 'Saved' }))
  await waitFor(() => expect(api.settingsState.project_setups?.[0]?.worktrees).toBe(false))
  await user.click(within(worktrees).getByRole('button', { name: 'Remove' }))
  await waitFor(() => expect(api.settingsState.project_setups).toEqual([]))
})

test("each project's colour and icon, under Projects, kept as soon as picked", async () => {
  const { api, user } = open('projects', (api) => {
    api.settingsState = { ...api.settingsState, reserve: { percent: 0, priority: 'P0', projects: ['prod'], contexts: [] } }
  })
  const looks = await screen.findByRole('region', { name: 'Colour and icon' })
  await user.click(within(looks).getByRole('button', { name: 'Colour and icon for prod' }))
  const picker = await waitFor(() => document.querySelector<HTMLElement>('.look-picker')!)
  const radio = (name: string) => picker.querySelector<HTMLElement>(`[role=radio][aria-label="${name}"]`)!
  await user.click(radio('Blue'))
  await waitFor(() => expect(api.settingsState.project_looks).toEqual([{ project: 'prod', color: 'blue' }]))
  await user.click(radio('Code'))
  await waitFor(() => expect(api.settingsState.project_looks).toEqual([{ project: 'prod', color: 'blue', icon: 'code' }]))
  expect(radio('Blue')).toHaveAttribute('aria-checked', 'true')
  await user.click(within(picker).getByText('Back to its own'))
  await waitFor(() => expect(api.settingsState.project_looks).toEqual([]))
})

test('worktrees on disk show how far they came, and go only when their work is over', async () => {
  const wt = (task_id: number, status: 'running' | 'done', uncommitted: number) => ({
    task_id,
    title: `Fix ${task_id}`,
    status,
    project: 'app',
    worktree: { repo: '/code/app', path: `/w/app/t${task_id}`, dir: `/w/app/t${task_id}`, branch: `pico/t${task_id}-fix`, base: 'main' },
    exists: true,
    uncommitted,
    ahead: 2,
  })
  const { api, user } = open('projects', (api) => {
    api.worktreeList = [wt(5, 'running', 0), wt(4, 'done', 1)]
  })
  const disk = await screen.findByRole('region', { name: 'On disk' })
  expect(await within(disk).findByText('app · pico/t4-fix · 2 commits ahead of main · 1 file not committed')).toBeInTheDocument()
  const [going, done] = within(disk).getAllByRole('button', { name: /^Remove/ })
  expect(going).toBeDisabled()
  // Work not committed: a second click, which says what's lost.
  await user.click(done!)
  expect(api.calls.some((c) => c.op === 'remove_worktree')).toBe(false)
  await user.click(within(disk).getByRole('button', { name: 'Remove, losing 1 file' }))
  await waitFor(() => expect(api.calls).toContainEqual({ op: 'remove_worktree', id: 4, force: true }))
  await waitFor(() => expect(within(disk).queryByText('t4 Fix 4')).toBeNull())
})
