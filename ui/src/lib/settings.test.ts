// Settings: connecting Slack step by step, the channels to watch, and the theme.

import { render, screen, waitFor } from '@testing-library/svelte'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { FakeApi, FakeHost } from '../test/fakes'
import Settings from './components/Settings.svelte'
import { Monism } from './monism.svelte'

function open() {
  const api = new FakeApi()
  const host = new FakeHost()
  const monism = new Monism(api, host)
  render(Settings, { props: { monism, onopen: (url: string) => host.openUrl(url) } })
  return { api, host, monism, user: userEvent.setup() }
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

test('the theme is chosen here too, and remembered', async () => {
  const { user } = open()
  await user.click(screen.getByRole('radio', { name: /light/ }))
  expect(document.documentElement.dataset.theme).toBe('light')
  expect(localStorage.getItem('monism.theme')).toBe('light')
})

test('how you write: learned from your messages, shown, and learned again on request', async () => {
  const { api, user } = open()
  api.slackState = { ...api.slackState, configured: true, connected: true }
  expect(await screen.findByRole('button', { name: 'Learn now' }, { timeout: 3000 })).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: 'Learn now' }))
  expect(api.callsOf('learn_style')).toHaveLength(1)
  expect(await screen.findByTestId('writing-style')).toHaveTextContent('short and lowercase')
  expect(screen.getByText(/learned from 120 of your messages/)).toBeInTheDocument()
})

test('contexts: what belongs to work and to personal, kept apart', async () => {
  const { api, user } = open()
  const about = await screen.findByLabelText('What belongs to personal')
  await user.type(about, 'Notion through the ntn CLI')
  await user.click(screen.getByRole('button', { name: 'Remove work' }))
  await user.click(screen.getByRole('button', { name: 'Save contexts' }))
  expect(api.callsOf('set_contexts')).toEqual([
    { op: 'set_contexts', contexts: [{ name: 'personal', about: 'Notion through the ntn CLI' }] },
  ])
})
