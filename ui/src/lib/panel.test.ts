// The panel as you use it: rendered for real, driven by keys and clicks, against a scripted daemon.

import { render, screen, waitFor, within } from '@testing-library/svelte'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, test } from 'vitest'
import { FakeApi, FakeHost, card, note, task } from '../test/fakes'
import { ApiError, Unreachable } from './api/client'
import Panel from './components/Panel.svelte'
import { Monism } from './monism.svelte'

let following: AbortController | null = null

afterEach(() => following?.abort())

/** A panel following a scripted daemon. Finished requests stay in their row for `settle` ms. */
async function open(reportDelay = 0, settle = 60_000) {
  const api = new FakeApi()
  const host = new FakeHost()
  const monism = new Monism(api, host, {
    retryDelays: [0],
    reportDelay,
    settle: { tasks: settle, card: settle, reply: settle, done: settle },
  })
  following = new AbortController()
  void monism.follow(following.signal)
  render(Panel, {
    props: {
      monism,
      desktop: true,
      openUrl: (url: string) => host.openUrl(url),
      onShown: (f: () => void) => host.onShown(f),
    },
  })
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
  kind: {
    type: 'permission',
    request_id: 'perm-1',
    tool: 'Bash',
    input: { command: 'rm -rf target', description: 'Delete build output' },
  },
  task_title: 'Clean build cache',
})
const serde = note(5, 'Bump serde', {
  tone: 'done',
  by: 'rule',
  task_id: 3,
  body: 'Bumped serde to 1.0.229',
  links: ['https://github.com/acme/app/pull/43'],
})
const staging = note(6, 'Migrate staging: blocked', { tone: 'alert', priority: 'P1', by: 'rule', body: 'Staging DB is down' })

const cardsRegion = () => screen.getByRole('region', { name: 'Cards' })
const cards = () => within(cardsRegion()).getAllByTestId('card')
const prompt = () => screen.getByRole('textbox', { name: 'Message to monism' })
const requests = () => screen.queryByRole('region', { name: 'Requests' })
const row = (text: string) => within(requests()!).getAllByTestId('request').find((r) => r.textContent?.includes(text))!

describe('the cards view (what you see by default)', () => {
  test('shows decisions, then the cards the lead and rules put up; not the history or the task lists', async () => {
    const { api } = await open()
    api.brief({ needs_you: [squash, rmrf], cards: [staging, serde], in_progress: [task(1, 'Fix flaky ingest test')] })
    api.says(9, 'Started t1.', 40, 'fix the flaky test') // something said before the panel opened

    expect(await screen.findByText('Squash or merge PR #42?')).toBeInTheDocument()
    expect(cards().map((c) => c.textContent)).toEqual([
      expect.stringContaining('Squash or merge PR #42?'),
      expect.stringContaining('Allow Bash: rm -rf target?'),
      expect.stringContaining('Migrate staging: blocked'),
      expect.stringContaining('Bump serde'),
    ])
    expect(screen.queryByRole('region', { name: 'in progress' })).not.toBeInTheDocument()
    expect(screen.queryByRole('list', { name: 'Conversation' })).not.toBeInTheDocument()
    expect(screen.queryByText('Started t1.')).not.toBeInTheDocument()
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

  test('a card shows its detail and links, and ⌘⌫ dismisses it at once', async () => {
    const { api, host, user } = await open()
    api.brief({ cards: [serde] })
    const [c] = await screen.findAllByTestId('card')
    expect(c).toHaveTextContent('Bumped serde to 1.0.229')
    await user.click(within(c!).getByRole('link', { name: /pull\/43/ }))
    expect(host.opened).toEqual(['https://github.com/acme/app/pull/43'])

    await user.keyboard('{Meta>}{Backspace}{/Meta}')
    expect(api.callsOf('dismiss')).toEqual([{ op: 'dismiss', id: 5 }])
    expect(screen.queryByText('Bump serde')).not.toBeInTheDocument()
    expect(await screen.findByText('Nothing needs you.')).toBeInTheDocument()
  })

  test('a card shows facts to scan and next steps to tap', async () => {
    const { api, host, user } = await open()
    const report = note(7, 'Lenstica status', {
      tone: 'done',
      by: 'rule',
      task_id: 1,
      body: 'Healthy; local main is behind',
      facts: [
        { label: 'CI on main', value: 'passing', tone: 'ok' },
        { label: 'behind origin', value: '7 commits', tone: 'warn' },
      ],
      actions: [
        { label: 'Pull latest main', instructions: 'git pull --ff-only' },
        { label: 'Open PR #184', url: 'https://github.com/acme/lenstica/pull/184' },
      ],
    })
    api.brief({ cards: [report] })
    const [c] = await screen.findAllByTestId('card')
    const facts = within(c!).getAllByRole('definition')[0]!.closest('dl')!
    expect(facts).toHaveTextContent(/CI on main\s*passing/)
    expect(within(c!).getByLabelText('warn')).toBeInTheDocument()

    await user.keyboard('{Meta>}2{/Meta}') // a link: opened, nothing started
    expect(host.opened).toEqual(['https://github.com/acme/lenstica/pull/184'])
    expect(api.callsOf('act')).toEqual([])

    await user.keyboard('{Meta>}1{/Meta}')
    expect(api.callsOf('act')).toEqual([{ op: 'act', id: 7, index: 0 }])
    expect(within(c!).getByRole('button', { name: /Pull latest main/ })).toBeDisabled() // started
    await waitFor(() => expect(requests()).toHaveTextContent('Pull latest main'))

    // The task it started shows in its row, with its state; it opens the tasks view.
    api.brief({ cards: [report], in_progress: [task(2, 'Pull latest main', { signal_id: 101 })] })
    const chip = await within(requests()!).findByRole('button', { name: /Pull latest main/ })
    expect(chip).toHaveTextContent('t2')
    await user.click(chip)
    expect(screen.getByRole('region', { name: 'in progress' })).toHaveTextContent('Pull latest main')
  })

  test('proof shows what was checked at a glance, and the evidence when you open a check', async () => {
    const { api, host, user } = await open()
    const proven = note(8, 'Lenstica status', {
      tone: 'done',
      checks: [
        {
          name: 'cargo test --workspace',
          status: 'pass',
          summary: '228 passed, 0 failed',
          detail: '$ cargo test --workspace\ntest result: ok. 228 passed; 0 failed',
        },
        { name: 'CI on main', status: 'pass', summary: 'success', url: 'https://github.com/acme/lenstica/actions/runs/1' },
      ],
    })
    api.brief({ cards: [note(9, 'Something else'), proven] })
    const second = () => screen.getAllByTestId('card')[1]!
    await screen.findByText('Lenstica status')
    expect(second()).toHaveTextContent('2 checks passed') // not selected: the one-line summary

    await user.keyboard('{ArrowDown}')
    const checks = within(second()).getByRole('list', { name: 'Checks' })
    expect(within(checks).getAllByRole('listitem').map((li) => li.textContent?.replace(/\s+/g, ' ').trim())).toEqual([
      'cargo test --workspace 228 passed, 0 failed',
      'CI on main success',
    ])
    expect(screen.queryByText(/test result: ok/)).not.toBeInTheDocument()
    await user.click(within(checks).getByRole('button', { name: /cargo test/ }))
    expect(within(checks).getByText(/test result: ok\. 228 passed/)).toBeInTheDocument()
    await user.click(within(checks).getByRole('link', { name: 'Open the run' }))
    expect(host.opened).toEqual(['https://github.com/acme/lenstica/actions/runs/1'])
  })

  test('⌘⌫ edits the prompt, not the card, while you are typing', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    await user.keyboard('draft{Meta>}{Backspace}{/Meta}')
    expect(api.callsOf('dismiss')).toEqual([])
  })

  test("a card that can't be dismissed comes back and says why", async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    api.failDismiss = new Unreachable('http://monism.test')
    await user.click(screen.getByRole('button', { name: /dismiss/ }))
    expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't dismiss Bump serde")
    expect(screen.getByText('Bump serde')).toBeInTheDocument()
  })

  test('with nothing going on it says so', async () => {
    const { api } = await open()
    api.brief({ in_progress: [task(1, 'Quiet job')] })
    expect(await screen.findByText('Nothing needs you.')).toBeInTheDocument()
  })

  test('the tray count follows every card', async () => {
    const { api, host, user } = await open()
    api.brief({ needs_you: [squash, rmrf], cards: [serde] })
    await screen.findByText('Squash or merge PR #42?')
    expect(host.counts.at(-1)).toBe(3)
    await user.keyboard('{Meta>}1{/Meta}')
    api.brief({ needs_you: [rmrf], cards: [serde] })
    await waitFor(() => expect(host.counts.at(-1)).toBe(2))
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
    api.brief({ needs_you: [squash, rmrf], cards: [serde] })
    await screen.findByText('Squash or merge PR #42?')

    await user.keyboard('{ArrowDown}')
    expect(cards()[1]).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{Control>}2{/Control}') // Ctrl works too (Linux, Windows)
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 2, req: { answer: 'deny' } }])
    await user.keyboard('{ArrowUp}{ArrowUp}')
    expect(cards()[1]).toHaveAttribute('aria-selected', 'true') // wrapped around to the last card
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
    api.brief({
      needs_you: [card(5, 'Which repo is the web app in?', [], { kind: { type: 'lead_question' }, task_id: null, task_title: null })],
    })
    await screen.findByText('Which repo is the web app in?')

    await user.keyboard('~/code/web{Meta>}{Enter}{/Meta}')
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 5, req: { answer: '~/code/web' } }])
    expect(api.callsOf('say')).toEqual([])
  })
})

describe('your requests', () => {
  test('a request shows what the lead is doing for it, live', async () => {
    const { api, user } = await open()
    api.brief({})
    expect(prompt()).toHaveFocus()
    await user.keyboard('status of lenstica?{Enter}')
    expect(api.callsOf('say')).toEqual([{ op: 'say', text: 'status of lenstica?' }])
    expect(prompt()).toHaveValue('')
    const status = () => within(row('status of lenstica?')).getByTestId('status')
    expect(screen.queryByText('Got it.')).not.toBeInTheDocument() // the plain acknowledgement is noise
    expect(requests()!.compareDocumentPosition(prompt()) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()

    api.brief({ pending: [101] })
    await waitFor(() => expect(status()).toHaveAttribute('data-kind', 'thinking'))
    const now = '2026-12-02T09:00:00Z'
    api.stream.push({ event: 'activity', data: { signal_id: 101, kind: 'reading', detail: '~/Developer/lenstica/README.md', since: now } })
    await waitFor(() => expect(status()).toHaveTextContent('reading ~/Developer/lenstica/README.md'))
    api.stream.push({ event: 'activity', data: { signal_id: 101, kind: 'handing_off', detail: 'Lenstica status', since: now } })
    await waitFor(() => expect(status()).toHaveTextContent('handing off Lenstica status'))
  })

  test('it waits, queued, while the lead handles something else', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('and the docs{Enter}')
    api.brief({ pending: [101, 99] })
    api.stream.push({ event: 'activity', data: { signal_id: 99, kind: 'thinking', detail: null, since: '2026-12-02T09:00:00Z' } })
    await waitFor(() => expect(within(row('and the docs')).getByTestId('status')).toHaveAttribute('data-kind', 'queued'))
  })

  test('when it hands off, the task shows in its row, then the row goes to the tasks tab', async () => {
    const { api, user } = await open(0, 30)
    api.brief({})
    await user.keyboard('fix the flaky test{Enter}')
    api.brief({ pending: [101] })
    await waitFor(() => expect(row('fix the flaky test')).toHaveAttribute('data-phase', 'working'))
    api.says(1, 'On it.', 101)
    api.brief({ pending: [], in_progress: [task(1, 'Fix flaky test', { signal_id: 101 })] })
    await waitFor(() => expect(row('fix the flaky test')).toHaveAttribute('data-phase', 'tasks'))
    expect(within(requests()!).getByRole('button', { name: /Fix flaky test/ })).toHaveTextContent('t1')
    await waitFor(() => expect(requests()).not.toBeInTheDocument()) // settled into tasks
    expect(screen.queryByText('On it.')).not.toBeInTheDocument() // no chat: the move says it
  })

  test('a short reply shows in its row and fades; esc clears it at once', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('are you there?{Enter}')
    api.says(1, "Yes, I'm here.", 101)
    api.brief({})
    await waitFor(() => expect(row('are you there?')).toHaveTextContent("Yes, I'm here."))
    await user.keyboard('{Escape}')
    await waitFor(() => expect(requests()).not.toBeInTheDocument())
  })

  test('a message that fails to send says why and is given back to try again', async () => {
    const { api, user } = await open()
    api.brief({})
    api.failSay = new Unreachable('http://monism.test')
    await user.keyboard('fix the flaky test{Enter}')
    expect(await screen.findByText("can't reach monism at http://monism.test")).toBeInTheDocument()
    expect(prompt()).toHaveValue('fix the flaky test')
  })

  test('empty messages are not sent', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('   {Enter}')
    expect(api.callsOf('say')).toEqual([])
  })
})

describe('visuals', () => {
  test('a reply with a tree shows the tree in history', async () => {
    const { api, user } = await open()
    api.brief({})
    api.says(1, '13 git repos in ~/Developer', 40, 'how many projects?', {
      type: 'tree',
      rows: [
        { depth: 0, label: '~/Developer' },
        { depth: 1, label: 'lenstica', note: 'git repo' },
        { depth: 1, label: 'polythings' },
        { depth: 2, label: 'frost' },
      ],
    })
    await user.keyboard('{Tab}{Tab}')
    const tree = await screen.findByRole('list', { name: 'Tree' })
    const drawn = within(tree)
      .getAllByRole('listitem')
      .map((li) => [li.querySelector('.guides')?.textContent, li.querySelector('.label')?.textContent, li.querySelector('.note')?.textContent])
    expect(drawn).toEqual([
      ['', '~/Developer', undefined],
      ['├─ ', 'lenstica', 'git repo'],
      ['└─ ', 'polythings', undefined],
      ['   └─ ', 'frost', undefined],
    ])
  })

  test('an answer comes as a card: selected, with its tree, then the row goes to it', async () => {
    const { api, user } = await open(0, 30)
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    await user.keyboard('what is in polythings?{Enter}')
    await waitFor(() => expect(api.callsOf('say')).toHaveLength(1))
    const answer = note(12, 'Polythings: IoT platform, design stage', {
      signal_id: 101,
      visual: { type: 'tree', rows: [{ depth: 0, label: 'polythings' }, { depth: 1, label: 'web/', note: 'Next.js site' }] },
    })
    api.brief({ cards: [serde, answer] })

    const card = (await within(cardsRegion()).findByText('Polythings: IoT platform, design stage')).closest('[data-testid="card"]')!
    await waitFor(() => expect(card).toHaveAttribute('aria-selected', 'true'))
    expect(within(card as HTMLElement).getByRole('list', { name: 'Tree' })).toHaveTextContent('Next.js site')
    await waitFor(() => expect(requests()).not.toBeInTheDocument())
  })

  test('history shows the tasks a message started, as chips with their state', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('status of lenstica?{Enter}')
    api.says(1, 'On it.', 101)
    api.brief({ in_progress: [task(1, 'Lenstica status report', { signal_id: 101 }), task(2, 'Someone else', { signal_id: 99 })] })
    await waitFor(() => expect(row('status of lenstica?')).toHaveAttribute('data-phase', 'tasks'))
    await user.keyboard('{Tab}{Tab}')
    const conversation = screen.getByRole('list', { name: 'Conversation' })
    const chips = within(conversation).getAllByRole('button')
    expect(chips.map((c) => c.textContent?.replace(/\s+/g, ' ').trim())).toEqual(['Lenstica status report t1'])
    api.brief({ done: [task(1, 'Lenstica status report', { status: 'done', signal_id: 101 })] })
    await waitFor(() => expect(within(conversation).getByLabelText('done')).toBeInTheDocument())
  })
})

describe('views', () => {
  test('tab goes cards → tasks → history → cards; shift-tab goes back; esc returns to the cards', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde], in_progress: [task(1, 'Fix flaky ingest test')] })
    await screen.findByText('Bump serde')
    const pressed = () => screen.getByRole('navigation', { name: 'Views' }).querySelector('[aria-pressed="true"]')?.textContent

    await user.keyboard('{Tab}')
    expect(pressed()).toMatch(/^tasks/)
    expect(screen.getByRole('region', { name: 'in progress' })).toHaveTextContent('Fix flaky ingest test')
    await user.keyboard('{Tab}')
    expect(pressed()).toMatch(/^history/)
    await user.keyboard('{Tab}')
    expect(pressed()).toMatch(/^cards/)
    await user.keyboard('{Shift>}{Tab}{/Shift}')
    expect(pressed()).toMatch(/^history/)
    await user.keyboard('{Escape}')
    expect(pressed()).toMatch(/^cards/)
    expect(prompt()).toHaveFocus()
  })

  test('the tasks view lists what is in progress, done (with proof) and blocked', async () => {
    const { api, user } = await open()
    api.brief({
      in_progress: [task(1, 'Fix flaky ingest test', { summary: 'reading the test', repo: '/code/ingest' })],
      done: [task(2, 'Bump serde', { status: 'done', summary: 'Bumped serde', proof: 'https://github.com/acme/app/pull/43' })],
      blocked: [task(3, 'Migrate staging', { status: 'blocked', summary: "Can't reach staging", blocker: 'Staging DB is down' })],
    })
    await screen.findByText('Nothing needs you.')
    await user.click(screen.getByRole('button', { name: /^tasks/ }))

    const inProgress = screen.getByRole('region', { name: 'in progress' })
    expect(within(inProgress).getByText('reading the test')).toBeInTheDocument()
    const done = screen.getByRole('region', { name: 'done' })
    expect(within(done).getByRole('link', { name: /github.com\/acme\/app\/pull\/43/ })).toBeInTheDocument()
    expect(within(screen.getByRole('region', { name: 'blocked' })).getByText('Staging DB is down')).toBeInTheDocument()
  })

  test('history reads oldest to newest, with what each reply answers, down to the prompt', async () => {
    const { api, user } = await open()
    api.brief({})
    api.says(3, 'Offline mode: I only understand `in <path>: <instructions>`.', 41, 'what is the status of lenstica?')
    await user.keyboard('first{Enter}')
    api.says(4, 'Reply to first.', 101)
    await screen.findByText('Reply to first.')
    await user.keyboard('{Tab}{Tab}')

    const conversation = screen.getByRole('list', { name: 'Conversation' })
    const items = within(conversation).getAllByRole('listitem')
    expect(items.map((i) => i.textContent?.replace(/\s+/g, ' ').trim())).toEqual([
      expect.stringMatching(/^❯ what is the status of lenstica\? ● Offline mode/),
      expect.stringMatching(/^❯ first ● Reply to first\./),
    ])
    expect(within(items[0]!).getByRole('time')).toHaveAttribute('datetime', '2026-12-02T09:00:00Z')
    expect(conversation.compareDocumentPosition(prompt()) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  test('card keys only act in the cards view', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash] })
    await screen.findByText('Squash or merge PR #42?')
    await user.keyboard('{Tab}{Meta>}1{/Meta}')
    expect(api.callsOf('answer')).toEqual([])
  })
})

describe('keys', () => {
  test('esc clears the prompt first, then closes the panel', async () => {
    const { api, host, user } = await open()
    api.brief({})
    await user.keyboard('half a thought')
    await user.keyboard('{Escape}')
    expect(prompt()).toHaveValue('')
    expect(host.hidden).toBe(0)
    await user.keyboard('{Escape}')
    expect(host.hidden).toBe(1)
  })

  test('typing goes to the prompt after clicking around the panel', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await user.click(await screen.findByText('Allow Bash: rm -rf target?'))
    await user.keyboard('hello')
    expect(prompt()).toHaveValue('hello')
  })
})

describe('stopping everything', () => {
  test('stop all asks first, and stops only when you confirm', async () => {
    const { api, user } = await open()
    api.brief({ in_progress: [task(1, 'Long job'), task(2, 'Other job')] })
    await screen.findByText('Nothing needs you.')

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
    await waitFor(() => expect(monism.feed).toHaveLength(1))
    expect(monism.status).toBe('live')

    api.stream.fail(new Unreachable('http://monism.test'))
    expect(await screen.findByRole('status')).toHaveTextContent("can't reach monism")
    await waitFor(() => expect(api.streams).toHaveLength(2))
    expect(api.callsOf('events').map((c) => c.after)).toEqual([null, 7])

    api.brief({ needs_you: [squash] })
    await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument())
    expect(monism.feed).toHaveLength(1)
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
    prompt().blur()
    host.show()
    expect(prompt()).toHaveFocus()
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

  test('dismissing cards and switching views are recorded', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    await user.keyboard('{Meta>}{Backspace}{/Meta}{Tab}')
    await waitFor(() => expect(api.tracked('view')).toEqual([{ view: 'tasks', via: 'key' }]))
    expect(api.tracked('dismissed')).toEqual([{ card: 5, task_id: 3, tone: 'done', by: 'rule', via: 'key' }])
  })

  test('connection changes and the stop dialog are recorded', async () => {
    const { api, user } = await open()
    api.brief({ in_progress: [task(1, 'Long job')] })
    await screen.findByText('Nothing needs you.')
    await user.keyboard('{Meta>}.{/Meta}')
    await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'cancel' }))
    api.stream.fail(new Unreachable('http://monism.test'))
    await waitFor(() => expect(api.streams).toHaveLength(2))
    api.brief({})

    await waitFor(() => expect(api.tracked('connection').map((d) => d.status)).toEqual(['live', 'offline', 'live']))
    expect(api.tracked('stop_dialog')).toEqual([{ action: 'opened', via: 'key' }, { action: 'cancelled' }])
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
