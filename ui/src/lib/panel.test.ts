// The panel as you use it: rendered for real, driven by keys and clicks, against a scripted daemon.

import { render, screen, waitFor, within } from '@testing-library/svelte'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, test } from 'vitest'
import { FakeApi, FakeHost, card, task } from '../test/fakes'
import { ApiError, Unreachable } from './api/client'
import Panel from './components/Panel.svelte'
import { Monism } from './monism.svelte'

let following: AbortController | null = null

afterEach(() => following?.abort())

/** A panel following a scripted daemon. */
async function open(reportDelay = 0) {
  const api = new FakeApi()
  const host = new FakeHost()
  const monism = new Monism(api, host, { retryDelays: [0], reportDelay })
  following = new AbortController()
  void monism.follow(following.signal)
  render(Panel, { props: { monism, desktop: true, openUrl: (url: string) => host.openUrl(url), onShown: (f: () => void) => host.onShown(f) } })
  const user = userEvent.setup()
  await waitFor(() => expect(api.streams).toHaveLength(1))
  return { api, host, monism, user }
}

const squash = card(1, 'Squash or merge PR #42?', ['squash', 'merge'], {
  recommendation: 'squash',
  recommendation_reason: 'keeps history linear',
  task_title: 'Land PR #42',
})
const rmrf = card(2, 'Allow Bash: rm -rf target?', ['allow', 'deny'], {
  kind: { type: 'permission', request_id: 'perm-1', tool: 'Bash', input: { command: 'rm -rf target', description: 'Delete build output' } },
  task_title: 'Clean build cache',
})

const needsYou = () => screen.getByRole('region', { name: 'Needs you' })
const cards = () => within(needsYou()).getAllByTestId('card')

describe('the brief', () => {
  test('shows what needs you, then what is in progress, done and blocked', async () => {
    const { api } = await open()
    api.brief({
      needs_you: [squash, rmrf],
      in_progress: [task(1, 'Fix flaky ingest test', { summary: 'reading the test', repo: '/code/ingest' })],
      done: [task(2, 'Bump serde', { status: 'done', summary: 'Bumped serde', proof: 'https://github.com/acme/app/pull/43' })],
      blocked: [task(3, 'Migrate staging', { status: 'blocked', summary: "Can't reach staging", blocker: 'Staging DB is down' })],
    })

    expect(await screen.findByText('Squash or merge PR #42?')).toBeInTheDocument()
    expect(cards()).toHaveLength(2)
    const inProgress = screen.getByRole('region', { name: 'in progress' })
    expect(within(inProgress).getByText('Fix flaky ingest test')).toBeInTheDocument()
    expect(within(inProgress).getByText('reading the test')).toBeInTheDocument()
    const done = screen.getByRole('region', { name: 'done' })
    expect(within(done).getByRole('link', { name: /github.com\/acme\/app\/pull\/43/ })).toBeInTheDocument()
    expect(within(screen.getByRole('region', { name: 'blocked' })).getByText('Staging DB is down')).toBeInTheDocument()
  })

  test('the first card is selected and shows its recommendation and options', async () => {
    const { api } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    const [first] = await screen.findAllByTestId('card')
    expect(first).toHaveAttribute('aria-selected', 'true')
    expect(within(first!).getByText('keeps history linear', { exact: false })).toBeInTheDocument()
    expect(within(first!).getByRole('button', { name: /squash/ })).toBeInTheDocument()
  })

  test('a permission card shows what the tool would run', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Allow Bash: rm -rf target?')
    await user.keyboard('{ArrowDown}')
    expect(within(cards()[1]!).getByText('$ rm -rf target')).toBeInTheDocument()
    expect(within(cards()[1]!).getByText('Delete build output')).toBeInTheDocument()
  })

  test('with nothing going on it says so', async () => {
    const { api } = await open()
    api.brief({})
    expect(await screen.findByText('Nothing needs you.')).toBeInTheDocument()
  })

  test('the tray count follows the open cards', async () => {
    const { api, host, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')
    expect(host.counts.at(-1)).toBe(2)
    await user.keyboard('{Meta>}1{/Meta}')
    api.brief({ needs_you: [rmrf] })
    await waitFor(() => expect(host.counts.at(-1)).toBe(1))
  })
})

describe('answering', () => {
  test('⌘1 answers the selected card with its first option, and the card goes at once', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')

    await user.keyboard('{Meta>}1{/Meta}')
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 1, req: { answer: 'squash' } }])
    // Gone before the daemon's next brief arrives.
    expect(screen.queryByText('Squash or merge PR #42?')).not.toBeInTheDocument()
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
  })

  test('arrow keys move between cards, and the number picks an option of the selected one', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')

    await user.keyboard('{ArrowDown}')
    expect(cards()[1]).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{Control>}2{/Control}') // Ctrl works too (Linux, Windows)
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 2, req: { answer: 'deny' } }])
    await user.keyboard('{ArrowUp}{ArrowUp}')
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
  })

  test('clicking an option answers that card', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await user.click(await screen.findByText('Allow Bash: rm -rf target?'))
    await user.click(within(cards()[1]!).getByRole('button', { name: /allow/ }))
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 2, req: { answer: 'allow' } }])
  })

  test('an answer can be remembered for the whole task, and the next one is just this once again', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')

    await user.click(screen.getByRole('radio', { name: 'this task' }))
    await user.keyboard('{Meta>}1{/Meta}')
    await user.keyboard('{Meta>}1{/Meta}')
    expect(api.callsOf('answer').map((c) => c.req)).toEqual([{ answer: 'squash', scope: 'task' }, { answer: 'allow' }])
  })

  test('a failed answer brings the card back and says why', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash] })
    await screen.findByText('Squash or merge PR #42?')
    api.failAnswer = new Unreachable('http://monism.test')

    await user.keyboard('{Meta>}1{/Meta}')
    expect(await screen.findByRole('alert')).toHaveTextContent("can't reach monism")
    expect(screen.getByText('Squash or merge PR #42?')).toBeInTheDocument()
  })

  test('a card already answered somewhere else (the CLI, the phone) just goes', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash] })
    await screen.findByText('Squash or merge PR #42?')
    api.failAnswer = new ApiError(409, 'd1 was already answered')

    await user.keyboard('{Meta>}1{/Meta}')
    expect(screen.queryByText('Squash or merge PR #42?')).not.toBeInTheDocument()
    expect(screen.queryByRole('alert')).not.toBeInTheDocument()
  })

  test("the lead's own questions take a typed answer with ⌘↵", async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [card(5, 'Which repo is the web app in?', [], { kind: { type: 'lead_question' }, task_id: null, task_title: null })] })
    await screen.findByText('Which repo is the web app in?')

    await user.keyboard('~/code/web{Meta>}{Enter}{/Meta}')
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 5, req: { answer: '~/code/web' } }])
    expect(api.callsOf('say')).toEqual([])
  })
})

describe('talking to the lead', () => {
  test('enter sends what you typed; it shows as yours, the lead thinks, then its reply follows', async () => {
    const { api, user } = await open()
    api.brief({})
    const prompt = screen.getByRole('textbox', { name: 'Message to monism' })
    expect(prompt).toHaveFocus()

    await user.keyboard('fix the flaky test{Enter}')
    expect(api.callsOf('say')).toEqual([{ op: 'say', text: 'fix the flaky test' }])
    expect(prompt).toHaveValue('')
    const conversation = await screen.findByRole('list', { name: 'Conversation' })
    await waitFor(() => expect(conversation).toHaveTextContent('❯ fix the flaky test'))
    expect(screen.queryByText('Got it.')).not.toBeInTheDocument() // the plain acknowledgement is noise

    api.brief({ pending: [101] })
    expect(await screen.findByText('Thinking…', { exact: false })).toBeInTheDocument()
    api.says(1, 'Starting on the flaky test.', 101)
    api.brief({ pending: [], in_progress: [task(1, 'Fix flaky test')] })
    expect(await screen.findByText('Starting on the flaky test.')).toBeInTheDocument()
    await waitFor(() => expect(screen.queryByText('Thinking…', { exact: false })).not.toBeInTheDocument())
    expect(conversation).toHaveTextContent(/❯ fix the flaky test.*● Starting on the flaky test\./)
  })

  test('an acknowledgement that says something (queued behind something urgent) is shown', async () => {
    const { api, user } = await open()
    api.brief({})
    api.sayAck = 'Handling "stop the deploy" first; your message is queued.'
    await user.keyboard('fix the flaky test{Enter}')
    expect(await screen.findByText(/your message is queued/)).toBeInTheDocument()
  })

  test('a message that fails to send is given back to try again', async () => {
    const { api, user } = await open()
    api.brief({})
    api.failSay = new Unreachable('http://monism.test')
    await user.keyboard('fix the flaky test{Enter}')
    expect(await screen.findByText("can't reach monism at http://monism.test")).toBeInTheDocument()
    expect(screen.getByRole('textbox', { name: 'Message to monism' })).toHaveValue('fix the flaky test')
  })

  test('empty messages are not sent', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('   {Enter}')
    expect(api.callsOf('say')).toEqual([])
  })
})

describe('replies', () => {
  test('a reply to something asked elsewhere, or before the panel opened, shows what it answers', async () => {
    const { api } = await open()
    api.brief({})
    api.says(3, 'Offline mode: I only understand `in <path>: <instructions>`.', 41, 'what is the status of lenstica?')
    api.says(4, 'Started t2.', null)

    await screen.findByText('Started t2.')
    const items = within(screen.getByRole('list', { name: 'Conversation' })).getAllByRole('listitem')
    // Oldest first; within an exchange, your question then the reply.
    expect(items[0]).toHaveTextContent(/❯ what is the status of lenstica\?.*● Offline mode/)
    expect(within(items[0]!).getByRole('time')).toHaveAttribute('datetime', '2026-12-02T09:00:00Z')
    expect(items[1]).toHaveTextContent('● Started t2.')
    expect(items[1]).not.toHaveTextContent('❯')
  })

  test('history reads oldest to newest, down to the prompt at the bottom', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('first{Enter}')
    api.says(1, 'Reply to first.', 101)
    await screen.findByText('Reply to first.')
    await user.keyboard('second{Enter}')
    api.says(2, 'Reply to second.', 102)
    await screen.findByText('Reply to second.')

    const conversation = screen.getByRole('list', { name: 'Conversation' })
    const items = within(conversation).getAllByRole('listitem')
    expect(items.map((i) => i.textContent?.replace(/\s+/g, ' ').trim())).toEqual([
      expect.stringMatching(/^❯ first ● Reply to first\./),
      expect.stringMatching(/^❯ second ● Reply to second\./),
    ])
    const prompt = screen.getByRole('textbox', { name: 'Message to monism' })
    expect(conversation.compareDocumentPosition(prompt) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  test('cards wait right above the prompt, and what is in progress sits at the top', async () => {
    const { api } = await open()
    api.brief({ needs_you: [squash], in_progress: [task(1, 'Long job')] })
    await screen.findByText('Squash or merge PR #42?')
    const order = [
      screen.getByRole('region', { name: 'in progress' }),
      screen.getByRole('region', { name: 'Needs you' }),
      screen.getByRole('textbox', { name: 'Message to monism' }),
    ]
    for (let i = 1; i < order.length; i++) {
      expect(order[i - 1]!.compareDocumentPosition(order[i]!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    }
  })

  test("a reply to what you just typed here doesn't repeat your message", async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('hi{Enter}')
    await waitFor(() => expect(api.callsOf('say')).toHaveLength(1))
    api.says(1, 'Hello.', 101, 'hi')
    await screen.findByText('Hello.')
    const items = within(screen.getByRole('list', { name: 'Conversation' })).getAllByRole('listitem')
    expect(items).toHaveLength(1)
    expect(items[0]!.textContent?.match(/❯/g)).toHaveLength(1)
  })
})

describe('keys', () => {
  test('esc clears the prompt first, then closes the panel', async () => {
    const { api, host, user } = await open()
    api.brief({})
    await user.keyboard('half a thought')
    await user.keyboard('{Escape}')
    expect(screen.getByRole('textbox', { name: 'Message to monism' })).toHaveValue('')
    expect(host.hidden).toBe(0)
    await user.keyboard('{Escape}')
    expect(host.hidden).toBe(1)
  })

  test('typing goes to the prompt after clicking around the panel', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await user.click(await screen.findByText('Allow Bash: rm -rf target?'))
    await user.keyboard('hello')
    expect(screen.getByRole('textbox', { name: 'Message to monism' })).toHaveValue('hello')
  })
})

describe('stopping everything', () => {
  test('stop all asks first, and stops only when you confirm', async () => {
    const { api, user } = await open()
    api.brief({ in_progress: [task(1, 'Long job'), task(2, 'Other job')] })
    await screen.findByText('Long job')

    await user.click(screen.getByRole('button', { name: /stop all/ }))
    const dialog = await screen.findByRole('alertdialog')
    expect(dialog).toHaveTextContent('2 workers will stop now')
    await user.click(within(dialog).getByRole('button', { name: 'cancel' }))
    expect(api.callsOf('stop')).toEqual([])

    await user.keyboard('{Meta>}.{/Meta}')
    await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'stop all' }))
    expect(api.callsOf('stop')).toHaveLength(1)
  })

  test('there is nothing to stop when nothing is running', async () => {
    const { api } = await open()
    api.brief({})
    await screen.findByText('Nothing needs you.')
    expect(screen.getByRole('button', { name: /stop all/ })).toBeDisabled()
  })
})

describe('the connection', () => {
  test('when it drops the panel says so, and picks up after the last message it saw', async () => {
    const { api, monism } = await open()
    api.brief({ needs_you: [squash] })
    api.says(7, 'Started t1.')
    await screen.findByText('Started t1.')
    expect(monism.status).toBe('live')

    api.stream.fail(new Unreachable('http://monism.test'))
    expect(await screen.findByRole('status')).toHaveTextContent("can't reach monism")
    await waitFor(() => expect(api.streams).toHaveLength(2))
    expect(api.callsOf('events').map((c) => c.after)).toEqual([null, 7])

    api.brief({ needs_you: [squash] })
    await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument())
    expect(screen.getAllByText('Started t1.')).toHaveLength(1)
  })

  test('a wrong token signs you out', async () => {
    const { api, monism } = await open()
    api.stream.fail(new ApiError(401, 'missing or wrong token'))
    await waitFor(() => expect(monism.status).toBe('unauthorized'))
    expect(api.streams).toHaveLength(1)
  })

  test('each opening is recorded once, even after the panel was mounted again', async () => {
    const { api, host, monism } = await open()
    api.brief({})
    await screen.findByText('Nothing needs you.')
    // Mount a second panel and remove it, as a hot reload does.
    const again = render(Panel, { props: { monism, openUrl: () => {}, onShown: (f: () => void) => host.onShown(f) } })
    again.unmount()
    host.show()
    await waitFor(() => expect(api.tracked('shown')).toHaveLength(1))
  })

  test('opening the panel again refocuses the prompt', async () => {
    const { api, host, user } = await open()
    api.brief({ needs_you: [squash] })
    await user.click(await screen.findByText('Squash or merge PR #42?'))
    screen.getByRole('textbox', { name: 'Message to monism' }).blur()
    host.show()
    expect(screen.getByRole('textbox', { name: 'Message to monism' })).toHaveFocus()
  })
})

describe('what gets recorded for debugging', () => {
  test('answers say whether they came from a key or the mouse, and how long the card waited', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')

    await user.keyboard('{Meta>}1{/Meta}')
    await user.click(screen.getByText('Allow Bash: rm -rf target?'))
    await user.click(within(cards()[0]!).getByRole('button', { name: /deny/ }))

    await waitFor(() => expect(api.tracked('answered')).toHaveLength(2))
    const [byKey, byMouse] = api.tracked('answered')
    expect(byKey).toMatchObject({ decision: 1, task_id: 1, kind: 'worker_question', via: 'key', option: 1, scope: 'once' })
    expect(byKey!.waited_ms).toEqual(expect.any(Number))
    expect(byMouse).toMatchObject({ decision: 2, kind: 'permission', via: 'mouse', option: 2 })
    expect(api.uiClients).toContain('desktop')
  })

  test('connection changes and the stop dialog are recorded', async () => {
    const { api, user } = await open()
    api.brief({ in_progress: [task(1, 'Long job')] })
    await screen.findByText('Long job')
    await user.keyboard('{Meta>}.{/Meta}')
    await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'cancel' }))
    api.stream.fail(new Unreachable('http://monism.test'))
    await waitFor(() => expect(api.streams).toHaveLength(2))
    api.brief({})

    await waitFor(() => expect(api.tracked('connection').map((d) => d.status)).toEqual(['live', 'offline', 'live']))
    expect(api.tracked('stop_dialog')).toEqual([
      { action: 'opened', via: 'key' },
      { action: 'cancelled' },
    ])
  })

  test('closing the panel sends what was recorded right away', async () => {
    const { api, host, user } = await open(60_000)
    api.brief({})
    await screen.findByText('Nothing needs you.')
    await user.keyboard('{Escape}')
    expect(host.hidden).toBe(1)
    await waitFor(() => expect(api.tracked('hidden')).toEqual([{ via: 'esc' }]))
  })

  test('if recording fails, you never hear about it', async () => {
    const { api, user } = await open()
    api.failUiEvents = true
    api.brief({ needs_you: [squash] })
    await screen.findByText('Squash or merge PR #42?')
    await user.keyboard('{Meta>}1{/Meta}')
    await new Promise((r) => setTimeout(r, 20))
    expect(api.callsOf('answer')).toHaveLength(1)
    expect(screen.queryByRole('alert')).not.toBeInTheDocument()
  })
})
