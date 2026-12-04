import { expect, test } from 'vitest'
import { FakeApi, FakeHost } from '../test/fakes'
import { Monism } from './monism.svelte'
import { slackAppLink, slackPlaces } from './slacklink'

test("a Slack link becomes the Slack app's: the message, and the thread it's in", () => {
  expect(slackAppLink('https://acme.slack.com/archives/C0RANDOM/p1764666000000100', 'T0ACME')).toBe(
    'slack://channel?team=T0ACME&id=C0RANDOM&message=1764666000.000100',
  )
  expect(
    slackAppLink('https://acme.slack.com/archives/C0RANDOM/p1764666001000200?thread_ts=1764666000.000100&cid=C0RANDOM', 'T0ACME'),
  ).toBe('slack://channel?team=T0ACME&id=C0RANDOM&message=1764666001.000200&thread_ts=1764666000.000100')
  expect(slackAppLink('https://acme.slack.com/archives/C0RANDOM', 'T0ACME')).toBe('slack://channel?team=T0ACME&id=C0RANDOM')
  expect(slackAppLink('https://github.com/acme/app/pull/1', 'T0ACME')).toBeNull()
})

test('Slack links open in the Slack app when it is there, else in the browser', async () => {
  const api = new FakeApi()
  api.slackState = { ...api.slackState, configured: true, connected: true, team_id: 'T0ACME' }
  const host = new FakeHost()
  const monism = new Monism(api, host)
  const link = 'https://acme.slack.com/archives/C0RANDOM/p1764666000000100'
  await monism.openLink(link)
  expect(host.appOpened).toEqual(['slack://channel?team=T0ACME&id=C0RANDOM&message=1764666000.000100'])
  expect(host.opened).toEqual([])
  // No Slack app: the browser.
  host.apps = false
  await monism.openLink(link)
  expect(host.opened).toEqual([link])
  // Anything else: the browser, always.
  await monism.openLink('https://github.com/acme/app/pull/1')
  expect(host.opened).toEqual([link, 'https://github.com/acme/app/pull/1'])
})

test("who said it and where open in Slack: a DM with them, and the conversation", () => {
  expect(slackAppLink('https://acme.slack.com/team/U0HASSAN', 'T0ACME')).toBe('slack://user?team=T0ACME&id=U0HASSAN')
  const message = 'https://acme.slack.com/archives/C0PRS/p1764666000000100'
  expect(slackPlaces({ url: message, from_id: 'U0HASSAN', channel: 'C0PRS' })).toEqual({
    person: 'https://acme.slack.com/team/U0HASSAN',
    place: 'https://acme.slack.com/archives/C0PRS',
  })
  expect(slackPlaces({ url: null, from_id: 'U0HASSAN', channel: 'C0PRS' })).toEqual({ person: null, place: null })
})
