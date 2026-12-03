// The panel as you use it: rendered for real, driven by keys and clicks, against a scripted daemon.

import { render, screen, waitFor, within } from '@testing-library/svelte'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, test } from 'vitest'
import { FakeApi, FakeHost, NOW, brief, card, note, task } from '../test/fakes'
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

  test('cards start closed; ↓ opens the first one under the prompt, ↑ past it closes them again', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findAllByTestId('card')
    const open_ = () => cards().map((c) => c.getAttribute('aria-selected'))
    expect(open_()).toEqual(['false', 'false'])
    expect(screen.queryByRole('list', { name: 'Options' })).not.toBeInTheDocument()

    await user.keyboard('{ArrowDown}')
    expect(open_()).toEqual(['true', 'false'])
    await user.keyboard('{ArrowDown}')
    expect(open_()).toEqual(['false', 'true'])
    await user.keyboard('{ArrowDown}')
    expect(open_()).toEqual(['false', 'true']) // the last one stays open
    await user.keyboard('{ArrowUp}{ArrowUp}')
    expect(open_()).toEqual(['false', 'false'])
  })

  test('an open decision lists its options, recommended first with why, then asking about it and a free-form answer', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [{ ...squash, options: ['merge', 'squash'] }] })
    await user.click(await screen.findByText('Squash or merge PR #42?'))
    const options = within(cards()[0]!).getAllByRole('button').filter((b) => b.closest('[aria-label="Options"]'))
    expect(options.map((b) => b.textContent?.replace(/\s+/g, ' ').trim())).toEqual([
      expect.stringMatching(/^squash ?\(recommended\) keeps history linear/),
      expect.stringMatching(/^merge/),
      expect.stringMatching(/^Ask about this…/),
      expect.stringMatching(/^Something else…/),
    ])
    // Shortcuts stay out of the way: no keycaps, just a tooltip when you hover a while.
    expect(cards()[0]!.querySelector('kbd')).toBeNull()
    expect(options.map((b) => b.getAttribute('aria-keyshortcuts'))).toEqual(['Control+1', 'Control+2', null, 'Control+Enter'])
    expect(options.map((b) => b.title)).toEqual(['Ctrl+1', 'Ctrl+2', '', 'type, then Ctrl+Return'])
  })

  test('a long question shows its headline; opened, the rest is right there, one point per line', async () => {
    const { api, user } = await open()
    const long = card(
      3,
      'Which cleanup in ~/code/mono should I run? (1) Delete the 196 merged branches and 4 worktrees. ' +
        '(2) Also delete 7 branches whose commits all landed. Either way I keep the 7 with closed PRs.',
      ['Delete 196 + 4', 'Also the 7', 'Hold off'],
    )
    api.brief({ needs_you: [long] })
    await user.click(await screen.findByText('Which cleanup in ~/code/mono should I run?'))
    // What you need to decide is never behind a button.
    expect(within(cards()[0]!).queryByRole('button', { name: /Details/ })).not.toBeInTheDocument()
    expect(within(cards()[0]!).getByText(/196 merged branches/).textContent).toBe(
      '(1) Delete the 196 merged branches and 4 worktrees.\n(2) Also delete 7 branches whose commits all landed. ' +
        'Either way I keep the 7 with closed PRs.',
    )
  })

  test('a decision comes complete but quiet: why it is needed, what each option does; pros and cons one click away', async () => {
    const { api, user } = await open()
    const cla = card(4, 'Turn the CLA bot back on so #518 can merge?', ['Re-enable it', 'Stop requiring it'], {
      context: 'CLA is the bot that asks outside contributors to sign the agreement. A repo admin disabled it on Dec 2.',
      recommendation: 'Re-enable it',
      recommendation_reason: 'the outage was by hand, not a bug',
      choices: [
        { option: 'Re-enable it', does: 'Turns its workflow back on', pros: ['unblocks #518 now'], cons: [], one_way: false },
        {
          option: 'Stop requiring it',
          does: 'Makes the check optional on main',
          pros: ['nothing waits on it'],
          cons: ['outside PRs merge unsigned'],
          one_way: true,
        },
      ],
    })
    api.brief({ needs_you: [cla] })
    await user.click(await screen.findByText('Turn the CLA bot back on so #518 can merge?'))
    expect(cards()[0]).toHaveTextContent('A repo admin disabled it on Dec 2.')
    // Each option is a line: what it does. Its pros and cons wait behind a button.
    const options = within(cards()[0]!).getByRole('list', { name: 'Options' })
    expect(options).toHaveTextContent(/Re-enable it ?\(recommended\)\s*Turns its workflow back on/)
    expect(options).toHaveTextContent(/Stop requiring it\s*Makes the check optional on main/)
    expect(options).not.toHaveTextContent('outside PRs merge unsigned')

    await user.click(within(options).getByRole('button', { name: 'Pros and cons of “Stop requiring it”' }))
    const reader = await screen.findByRole('dialog')
    expect(within(reader).getByRole('heading', { level: 2 })).toHaveTextContent('Stop requiring it')
    expect(reader).toHaveTextContent('Makes the check optional on main')
    expect(within(reader).getAllByRole('listitem').map((li) => li.textContent)).toEqual([
      'nothing waits on it',
      'outside PRs merge unsigned',
    ])
    expect(reader).toHaveTextContent("Can't easily be undone.")
    await user.click(within(reader).getByRole('button', { name: 'Stop requiring it' }))
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 4, req: { answer: 'Stop requiring it' } }])
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
  })

  test("the recommended option's pros and cons say why it's the pick", async () => {
    const { api, user } = await open()
    const cla = card(4, 'Turn the CLA bot back on?', ['Re-enable it', 'Stop requiring it'], {
      recommendation: 'Re-enable it',
      recommendation_reason: 'the outage was by hand, not a bug',
      choices: [{ option: 'Re-enable it', does: 'Turns its workflow back on', pros: ['unblocks #518 now'], cons: [], one_way: false }],
    })
    api.brief({ needs_you: [cla] })
    await user.click(await screen.findByText('Turn the CLA bot back on?'))
    // Only an option that's laid out has pros and cons to show.
    expect(screen.queryByRole('button', { name: /Pros and cons of “Stop requiring it”/ })).not.toBeInTheDocument()
    await user.click(screen.getByRole('button', { name: 'Pros and cons of “Re-enable it”' }))
    const reader = await screen.findByRole('dialog')
    expect(reader).toHaveTextContent('Recommended: the outage was by hand, not a bug')
    expect(reader).toHaveTextContent('Can be undone.')
  })

  test("asking about a decision opens its chat: the answer shows there and stays on the card, and you can decide right there", async () => {
    const { api, user } = await open()
    const cla = card(4, 'Turn the CLA bot back on?', ['Re-enable it', 'Stop requiring it'], { recommendation: 'Re-enable it' })
    api.brief({ needs_you: [cla] })
    await user.click(await screen.findByText('Turn the CLA bot back on?'))
    await user.click(within(cards()[0]!).getByRole('button', { name: /Ask about this/ }))
    const chat = await screen.findByRole('dialog')
    expect(within(chat).getByRole('heading')).toHaveTextContent('Turn the CLA bot back on?')
    await waitFor(() => expect(within(chat).getByRole('textbox', { name: 'Ask about this decision' })).toHaveFocus())

    await user.keyboard('what is CLA?{Enter}')
    expect(api.callsOf('ask')).toEqual([{ op: 'ask', id: 4, question: 'what is CLA?' }])
    expect(api.callsOf('answer')).toEqual([]) // asking isn't deciding
    const thread = within(chat).getByRole('list', { name: 'Questions and answers' })
    expect(thread).toHaveTextContent('what is CLA?')

    const asked = { question: 'what is CLA?', answer: null, error: null, asked_at: NOW, answered_at: null }
    api.brief({ needs_you: [{ ...cla, asked: [asked] }] })
    expect(await within(thread).findByText(/looking into it/)).toBeInTheDocument()
    const answer = 'The bot that asks outside contributors to sign before a PR merges.'
    api.brief({ needs_you: [{ ...cla, asked: [{ ...asked, answer, answered_at: NOW }] }] })
    expect(await within(thread).findByText(answer)).toBeInTheDocument()

    // Decide from the chat: it closes, and the card goes.
    await user.click(within(chat).getByRole('button', { name: 'Re-enable it' }))
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 4, req: { answer: 'Re-enable it' } }])
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
  })

  test('what you asked about a decision stays on its card, answered or not', async () => {
    const { api, user } = await open()
    const at = { asked_at: NOW, answered_at: NOW }
    const cla = card(4, 'Turn the CLA bot back on?', ['Re-enable it', 'Stop requiring it'], {
      asked: [
        { question: 'what is CLA?', answer: 'The contributor agreement bot.', error: null, ...at },
        { question: 'who turned it off?', answer: null, error: 'Out of usage, so no answer yet.', ...at },
      ],
    })
    api.brief({ needs_you: [cla] })
    expect(await screen.findByTitle('You asked about it 2×')).toBeInTheDocument()
    await user.click(screen.getByText('Turn the CLA bot back on?'))
    const asked = within(cards()[0]!).getByLabelText('What you asked')
    expect([...asked.children].map((e) => e.textContent?.trim())).toEqual([
      'what is CLA?',
      'The contributor agreement bot.',
      'who turned it off?',
      'Out of usage, so no answer yet.',
    ])
  })

  test('a question typed as a reply to a decision is asked in its chat, not taken as the answer', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash] })
    await user.click(await screen.findByText('Squash or merge PR #42?'))
    await user.click(screen.getByRole('button', { name: /Something else/ }))
    await user.type(prompt(), 'what does squash lose?{Enter}')
    expect(api.callsOf('ask')).toEqual([{ op: 'ask', id: 1, question: 'what does squash lose?' }])
    expect(api.callsOf('answer')).toEqual([])
    expect(await screen.findByRole('dialog')).toHaveTextContent('Squash or merge PR #42?')

    // An answer is still an answer.
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
    await user.click(screen.getByText('Squash or merge PR #42?'))
    await user.click(screen.getByRole('button', { name: /Something else/ }))
    await user.type(prompt(), 'rebase it instead{Enter}')
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 1, req: { answer: 'rebase it instead' } }])
  })

  test('the whole of a proposal opens in the reader, where it can be started', async () => {
    const { api, user } = await open()
    const report = note(7, 'Lenstica status', {
      actions: [{ label: 'Pull latest main', detail: 'fast-forward main', instructions: 'Run git pull --ff-only.\nThen run the tests.' }],
    })
    api.brief({ cards: [report] })
    await user.click(await screen.findByText('Lenstica status'))
    await user.click(screen.getByRole('button', { name: 'Read all of “Pull latest main”' }))
    const reader = await screen.findByRole('dialog')
    expect(reader).toHaveTextContent('Run git pull --ff-only. Then run the tests.')
    expect(reader).toHaveTextContent('from “Lenstica status”')
    await user.click(within(reader).getByRole('button', { name: 'Pull latest main' }))
    expect(api.callsOf('act')).toEqual([{ op: 'act', id: 7, index: 0 }])
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
  })

  test('a step later work already did is greyed out and says so', async () => {
    const { api, user } = await open()
    const report = note(7, 'What am I working on', {
      actions: [
        { label: 'Back up monism', instructions: 'Push it', taken: { task_id: 7, status: 'done', at: NOW } },
        { label: 'Pull latest main', instructions: 'git pull' },
      ],
    })
    api.brief({ cards: [report] })
    await user.click(await screen.findByText('What am I working on'))
    const done = screen.getByRole('button', { name: /^Back up monism/ })
    expect(done).toBeDisabled()
    expect(done.title).toMatch(/^Already done .* ago, after this card went up$/)
    expect(screen.getByRole('button', { name: /^Pull latest main/ })).toBeEnabled()
  })

  test('a card shows its PRs and issues next to its project, and where a finding came up', async () => {
    const { api, host, user } = await open()
    const finding = note(7, 'Triage stale monorepo PRs', {
      task_id: 2,
      project: 'monorepo',
      origin: 'What am I working on',
      refs: [{ kind: 'pr', provider: 'github', id: '#518', repo: 'acme/mono', url: 'https://github.com/acme/mono/pull/518' }],
    })
    api.brief({ cards: [finding] })
    const c = (await screen.findAllByTestId('card'))[0]!
    expect(within(c).getByTestId('project')).toHaveTextContent('monorepo')
    expect(within(c).getByTestId('ref')).toHaveAccessibleName('GitHub PR #518 in acme/mono')
    expect(c).not.toHaveTextContent('t2') // the task's number means nothing to you
    await user.click(within(c).getByTestId('ref'))
    expect(host.opened).toEqual(['https://github.com/acme/mono/pull/518'])
    await user.click(screen.getByText('Triage stale monorepo PRs'))
    expect(c).toHaveTextContent('came up in “What am I working on”')
  })

  test('a PR shows once, as its chip: not again as a link or an "Open PR" step', async () => {
    const { api, host, user } = await open()
    const pr = 'https://github.com/olekslitus/lines/pull/518'
    const bump = note(7, 'Bump cookie crate', {
      links: [pr, 'https://docs.rs/cookie'],
      refs: [{ kind: 'pr', provider: 'github', id: '#518', repo: 'olekslitus/lines', url: pr }],
      actions: [
        { label: 'Open PR #518', url: pr },
        { label: "Watch PR #518's CI", instructions: 'gh pr checks 518 --watch' },
      ],
    })
    api.brief({ cards: [bump] })
    await user.click(await screen.findByText('Bump cookie crate'))
    const c = cards()[0]!
    expect(within(c).getAllByRole('link').map((a) => a.getAttribute('href'))).toEqual(['https://docs.rs/cookie'])
    expect(within(c).queryByRole('button', { name: /^Open PR #518/ })).not.toBeInTheDocument()
    await user.keyboard('{Meta>}1{/Meta}') // the first step shown
    expect(api.callsOf('act')).toEqual([{ op: 'act', id: 7, index: 1 }])
    expect(host.opened).toEqual([])
  })

  test('a permission card shows what the tool would run', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Allow Bash: rm -rf target?')
    await user.keyboard('{ArrowDown}{ArrowDown}')
    expect(within(cards()[1]!).getByText('$ rm -rf target')).toBeInTheDocument()
    expect(within(cards()[1]!).getByText('Delete build output')).toBeInTheDocument()
  })

  test('a card shows its detail and links, and ⌘⌫ dismisses it at once', async () => {
    const { api, host, user } = await open()
    api.brief({ cards: [serde] })
    const [c] = await screen.findAllByTestId('card')
    expect(c).toHaveTextContent('Bumped serde to 1.0.229')
    await user.keyboard('{ArrowDown}')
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
        { label: 'Pull latest main', detail: "fast-forward main; you're 7 commits behind", instructions: 'git pull --ff-only' },
        { label: 'Open PR #184', url: 'https://github.com/acme/lenstica/pull/184' },
      ],
    })
    api.brief({ cards: [report] })
    const [c] = await screen.findAllByTestId('card')
    await user.keyboard('{ArrowDown}')
    expect(within(c!).getByRole('button', { name: /^Pull latest main/ })).toHaveTextContent("you're 7 commits behind")
    expect(screen.queryByRole('definition')).not.toBeInTheDocument() // the details wait for a click
    await user.click(within(c!).getByRole('button', { name: /Details/ }))
    const reader = await screen.findByRole('dialog')
    const facts = within(reader).getAllByRole('definition')[0]!.closest('dl')!
    expect(facts).toHaveTextContent(/CI on main\s*passing/)
    expect(within(reader).getByLabelText('warn')).toBeInTheDocument()
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())

    await user.keyboard('{Meta>}2{/Meta}') // a link: opened, nothing started, the card stays
    expect(host.opened).toEqual(['https://github.com/acme/lenstica/pull/184'])
    expect(api.callsOf('act')).toEqual([])
    expect(screen.getByText('Lenstica status')).toBeInTheDocument()

    await user.keyboard('{Meta>}1{/Meta}')
    expect(api.callsOf('act')).toEqual([{ op: 'act', id: 7, index: 0 }])
    expect(screen.queryByText('Lenstica status')).not.toBeInTheDocument() // decided: the card goes
    await waitFor(() => expect(requests()).toHaveTextContent('Pull latest main'))

    // The task it started shows in its row, with its state; it opens the tasks view.
    api.brief({ in_progress: [task(2, 'Pull latest main', { signal_id: 101 })] })
    const chip = await within(requests()!).findByRole('button', { name: /Pull latest main/ })
    expect(chip).not.toHaveTextContent('t2') // its number only in the tooltip
    expect(chip.title).toMatch(/^t2/)
    await user.click(chip)
    expect(screen.getByRole('region', { name: 'in progress' })).toHaveTextContent('Pull latest main')
  })

  test('a card the lead keeps up stays after you act on it, the step marked done', async () => {
    const { api, user } = await open()
    const down = note(9, 'Production is down', {
      tone: 'alert',
      keep: true,
      actions: [{ label: 'Roll back', detail: "redeploy yesterday's build", instructions: 'Roll back' }],
    })
    api.brief({ cards: [down] })
    await user.click(await screen.findByText('Production is down'))
    await user.click(screen.getByRole('button', { name: /^Roll back/ }))
    expect(api.callsOf('act')).toEqual([{ op: 'act', id: 9, index: 0 }])
    expect(screen.getByText('Production is down')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: /^Roll back/ })).toBeDisabled()
  })

  test('Ask or reply… sends what you type to the lead about that card, then the card goes', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await user.click(await screen.findByText('Bump serde'))
    await user.click(screen.getByRole('button', { name: /Ask or reply/ }))
    expect(screen.getByTestId('replying')).toHaveTextContent('Bump serde')
    expect(prompt()).toHaveFocus()

    await user.keyboard('why not 1.0.230?{Enter}')
    expect(api.callsOf('say')).toEqual([{ op: 'say', text: 'Re c5 "Bump serde": why not 1.0.230?' }])
    await waitFor(() => expect(api.callsOf('dismiss')).toEqual([{ op: 'dismiss', id: 5 }]))
    expect(screen.queryByTestId('replying')).not.toBeInTheDocument()
    expect(requests()).toHaveTextContent('re: Bump serde · why not 1.0.230?')
  })

  test('clicking into the prompt closes the open card', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await user.click(await screen.findByText('Bump serde'))
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
    await user.click(prompt())
    expect(cards()[0]).toHaveAttribute('aria-selected', 'false')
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
    expect(within(second()).getByLabelText('2 checks passed')).toBeInTheDocument() // closed: a tally

    await user.keyboard('{ArrowDown}{ArrowDown}')
    expect(screen.queryByRole('list', { name: 'Checks' })).not.toBeInTheDocument() // one line until opened
    await user.click(within(second()).getByRole('button', { name: /Checks/ }))
    const checks = within(await screen.findByRole('dialog')).getByRole('list', { name: 'Checks' })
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
    await user.click(await screen.findByText('Bump serde'))
    api.failDismiss = new Unreachable('http://monism.test')
    await user.click(screen.getByRole('button', { name: /Dismiss/ }))
    expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't dismiss Bump serde")
    expect(screen.getByText('Bump serde')).toBeInTheDocument()
  })

  test('each card shows what it is about; grouped by urgency, or by project with ⌘G', async () => {
    const { api, user } = await open()
    const prod = note(10, 'Checkout is down', { project: 'production', priority: 'P0', tone: 'alert' })
    const toy = note(11, 'Toy: tests pass', { project: 'toy', priority: 'P3', tone: 'done' })
    const mono = note(12, 'Monorepo: deployed', { project: 'monorepo', priority: 'P2', tone: 'done' })
    api.brief({ needs_you: [{ ...squash, project: 'monorepo' }], cards: [prod, mono, toy] })
    await screen.findByText('Checkout is down')
    const groupOf = (name: string) => within(cardsRegion()).getByRole('group', { name })
    const groups = () =>
      within(cardsRegion())
        .getAllByRole('group')
        .map((g) => g.getAttribute('aria-label'))
        .filter((name) => name !== 'Group cards by')
    const titlesIn = (name: string) =>
      within(groupOf(name))
        .getAllByTestId('card')
        .map((c) => c.querySelector('.title')?.textContent)

    // By urgency: what's on fire, then who's waiting, then the rest; each card says its project.
    expect(groups()).toEqual(['urgent', 'important', 'normal', 'later'])
    expect(within(cards()[0]!).getByTestId('project')).toHaveTextContent('production')
    expect(within(cards()[1]!).getByTestId('project')).toHaveTextContent('monorepo')

    // By project: the most urgent project first; the group names it, so the cards don't.
    await user.keyboard('{Meta>}g{/Meta}')
    expect(groups()).toEqual(['production', 'monorepo', 'toy'])
    expect(titlesIn('monorepo')).toEqual(['Squash or merge PR #42?', 'Monorepo: deployed'])
    expect(within(cards()[1]!).queryByTestId('project')).not.toBeInTheDocument()
    expect(api.tracked('grouped')).toEqual([{ by: 'project', via: 'key' }])

    // ↓ from the prompt follows what you see: the top card first.
    await user.keyboard('{ArrowDown}')
    expect(screen.getByText('Checkout is down').closest('[role="option"]')).toHaveAttribute('aria-selected', 'true')

    await user.click(screen.getByRole('radio', { name: 'urgency' }))
    expect(groups()[0]).toBe('urgent')
  })

  test('clicking a card opens it; clicking it again closes it; an option inside it does not', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde, staging] })
    const open_ = () => cards().map((c) => c.getAttribute('aria-selected'))
    await user.click(await screen.findByText('Bump serde'))
    expect(open_()).toEqual(['false', 'true'])
    await user.click(screen.getByText('Bumped serde to 1.0.229'))
    expect(open_()).toEqual(['false', 'false'])
    await user.click(screen.getByText('Bump serde'))
    await user.click(screen.getByText('Migrate staging: blocked'))
    expect(open_()).toEqual(['true', 'false'])
  })

  test('a link anything says opens in one click, and leaves the card open', async () => {
    const { api, host, user } = await open()
    const answer =
      'GitHub now blocks it by default: see [Actions settings](https://github.com/acme/lines/settings/actions), ' +
      'or the runs at https://github.com/acme/lines/actions.'
    const cla = card(4, 'Turn the CLA bot back on?', ['Re-enable it', 'Stop requiring it'], {
      asked: [{ question: 'why did it stop?', answer, error: null, asked_at: NOW, answered_at: NOW }],
    })
    api.brief({ needs_you: [cla] })
    await user.click(await screen.findByText('Turn the CLA bot back on?'))
    await user.click(screen.getByRole('link', { name: 'Actions settings' }))
    expect(host.opened).toEqual(['https://github.com/acme/lines/settings/actions'])
    // A bare URL shows without its scheme, and the sentence's full stop isn't part of it.
    await user.click(screen.getByRole('link', { name: 'github.com/acme/lines/actions' }))
    expect(host.opened.at(-1)).toBe('https://github.com/acme/lines/actions')
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
  })

  test('after a restart the panel shows what it last saw at once, then what the daemon says now', async () => {
    const first = await open()
    first.api.brief({ needs_you: [squash], cards: [serde] })
    await screen.findByText('Squash or merge PR #42?')
    await new Promise((r) => setTimeout(r, 350)) // kept on this machine
    following?.abort()
    document.body.innerHTML = ''

    const { api } = await open()
    expect(cards().map((c) => c.textContent)).toEqual([
      expect.stringContaining('Squash or merge PR #42?'),
      expect.stringContaining('Bump serde'),
    ]) // before the daemon said anything
    api.brief({ cards: [serde] })
    await waitFor(() => expect(cards()).toHaveLength(1))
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
    api.brief({ needs_you: [rmrf], cards: [serde] })
    await waitFor(() => expect(host.counts.at(-1)).toBe(2))
  })

  test('a card you have never opened says new, until you open it, on this machine for good', async () => {
    const { api, user } = await open()
    const isNew = () => cards().map((c) => within(c).queryByText('new') !== null)
    api.brief({ cards: [serde] }) // up before the panel first ran: not new
    await screen.findByText('Bump serde')
    expect(isNew()).toEqual([false])

    api.brief({ needs_you: [squash], cards: [serde] })
    await screen.findByText('Squash or merge PR #42?')
    expect(isNew()).toEqual([true, false])
    await user.keyboard('{ArrowDown}') // opens it
    expect(isNew()).toEqual([false, false])
    await user.keyboard('{ArrowUp}')
    expect(isNew()).toEqual([false, false])

    // Next time the panel runs, it remembers; a card that's gone is forgotten.
    const again = new Monism(new FakeApi(), new FakeHost())
    again.apply({ event: 'brief', data: brief({ needs_you: [squash, rmrf] }) })
    expect(again.items.map((i) => again.isNew(i))).toEqual([false, true])
    expect(JSON.parse(localStorage.getItem('monism.opened')!)).toEqual(['d1'])
  })

  test('an urgent card carries a red warning sign; other cards carry nothing', async () => {
    const { api } = await open()
    api.brief({ cards: [note(7, 'Prod is down', { tone: 'alert', priority: 'P0' }), staging, serde] })
    await screen.findByText('Prod is down')
    expect(cards().map((c) => within(c).queryByRole('img', { name: 'urgent' }) !== null)).toEqual([true, false, false])
  })
})

describe('answering', () => {
  test('⌘1 answers the open card with its first option; it goes at once and nothing opens in its place', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')
    await user.keyboard('{Meta>}1{/Meta}') // nothing open: nothing to answer
    expect(api.callsOf('answer')).toEqual([])

    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 1, req: { answer: 'squash' } }])
    // Gone before the daemon's next brief arrives.
    expect(screen.queryByText('Squash or merge PR #42?')).not.toBeInTheDocument()
    expect(cards()[0]).toHaveAttribute('aria-selected', 'false')
  })

  test('arrow keys move between cards, and the number picks an option of the selected one', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf], cards: [serde] })
    await screen.findByText('Squash or merge PR #42?')

    await user.keyboard('{ArrowDown}{ArrowDown}')
    expect(cards()[1]).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{Control>}2{/Control}') // Ctrl works too (Linux, Windows)
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 2, req: { answer: 'deny' } }])
    expect(cards().every((c) => c.getAttribute('aria-selected') === 'false')).toBe(true)
    await user.keyboard('{ArrowDown}')
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true') // the one right under the prompt
  })

  test('clicking an option answers that card', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await user.click(await screen.findByText('Allow Bash: rm -rf target?'))
    await user.click(within(cards()[1]!).getByRole('button', { name: /allow/ }))
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 2, req: { answer: 'allow' } }])
  })

  test('a failed answer brings the card back and says why', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash] })
    await screen.findByText('Squash or merge PR #42?')
    api.failAnswer = new Unreachable('http://monism.test')

    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    expect(await screen.findByRole('alert')).toHaveTextContent("can't reach monism")
    expect(screen.getByText('Squash or merge PR #42?')).toBeInTheDocument()
  })

  test('a card already answered somewhere else (the CLI, the phone) just goes', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash] })
    await screen.findByText('Squash or merge PR #42?')
    api.failAnswer = new ApiError(409, 'd1 was already answered')

    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    expect(screen.queryByText('Squash or merge PR #42?')).not.toBeInTheDocument()
    expect(screen.queryByRole('alert')).not.toBeInTheDocument()
  })

  test("the lead's own questions take a typed answer with ⌘↵", async () => {
    const { api, user } = await open()
    api.brief({
      needs_you: [card(5, 'Which repo is the web app in?', [], { kind: { type: 'lead_question' }, task_id: null, task_title: null })],
    })
    await screen.findByText('Which repo is the web app in?')

    await user.keyboard('{ArrowDown}~/code/web{Meta>}{Enter}{/Meta}')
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
    // Under the prompt, which stays at the top.
    expect(prompt().compareDocumentPosition(requests()!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()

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

  test('when it hands off, the row stays, working, while its task is at it; it goes once the task is done', async () => {
    const { api, user } = await open(0, 30)
    api.brief({})
    await user.keyboard('fix the flaky test{Enter}')
    api.brief({ pending: [101] })
    await waitFor(() => expect(row('fix the flaky test')).toHaveAttribute('data-phase', 'working'))
    api.says(1, 'On it.', 101)
    const fixing = task(1, 'Fix flaky test', { signal_id: 101, summary: 'reading the test' })
    api.brief({ pending: [], in_progress: [fixing] })
    await waitFor(() => expect(row('fix the flaky test')).toHaveAttribute('data-phase', 'tasks'))
    expect(within(requests()!).getByRole('button', { name: /Fix flaky test/ }).title).toMatch(/^t1/)
    expect(within(row('fix the flaky test')).getByTestId('status')).toHaveTextContent('working reading the test')
    await new Promise((r) => setTimeout(r, 80))
    expect(requests()).toBeInTheDocument() // not dropped: still working

    // Waiting on you, it says so; done, it goes.
    api.brief({ in_progress: [{ ...fixing, status: 'awaiting_decision' }] })
    await waitFor(() => expect(within(row('fix the flaky test')).getByTestId('status')).toHaveTextContent('waiting on you'))
    api.brief({ done: [{ ...fixing, status: 'done' }] })
    await waitFor(() => expect(requests()).not.toBeInTheDocument())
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
    expect(chips.map((c) => c.textContent?.replace(/\s+/g, ' ').trim())).toEqual(['Lenstica status report'])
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

  test('history reads newest first, right under the prompt, with what each reply answers', async () => {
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
      expect.stringMatching(/^❯ first ● Reply to first\./),
      expect.stringMatching(/^❯ what is the status of lenstica\? ● Offline mode/),
    ])
    expect(within(items[1]!).getByRole('time')).toHaveAttribute('datetime', '2026-12-02T09:00:00Z')
    expect(prompt().compareDocumentPosition(conversation) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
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

describe('the theme', () => {
  test('dark by default; the footer button goes light, then system, then dark, and is remembered', async () => {
    localStorage.removeItem('monism.theme')
    const { user } = await open()
    const button = () => screen.getByTestId('theme')
    expect(button()).toHaveAccessibleName('Theme: dark')
    await user.click(button())
    expect(document.documentElement.dataset.theme).toBe('light')
    expect(localStorage.getItem('monism.theme')).toBe('light')
    await user.click(button())
    expect(document.documentElement.dataset.theme).toBe('system')
    await user.click(button())
    expect(button()).toHaveAccessibleName('Theme: dark')
    expect(localStorage.getItem('monism.theme')).toBe('dark')
    localStorage.removeItem('monism.theme')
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

  test('the desktop app posts the notifications itself, as monism', async () => {
    const { api, host } = await open()
    expect(api.callsOf('events').map((c) => c.notify)).toEqual([true])
    const n = { priority: 'P1', title: 't5 blocked: Fix Android bugs', body: 'needs a login' } as const
    api.stream.push({ event: 'notification', data: n })
    await waitFor(() => expect(host.notified).toEqual([n]))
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

    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    await user.click(screen.getByText('Allow Bash: rm -rf target?'))
    await user.click(within(cards()[0]!).getByRole('button', { name: /deny/ }))

    await waitFor(() => expect(api.tracked('answered')).toHaveLength(2))
    const [byKey, byMouse] = api.tracked('answered')
    expect(byKey).toMatchObject({ decision: 1, task_id: 1, kind: 'worker_question', via: 'key', option: 1 })
    expect(byKey!.waited_ms).toEqual(expect.any(Number))
    expect(byMouse).toMatchObject({ decision: 2, kind: 'permission', via: 'mouse', option: 2 })
    expect(api.uiClients).toContain('desktop')
  })

  test('dismissing cards and switching views are recorded', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    await user.keyboard('{ArrowDown}{Meta>}{Backspace}{/Meta}{Tab}')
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
    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    await new Promise((r) => setTimeout(r, 20))
    expect(api.callsOf('answer')).toHaveLength(1)
    expect(screen.queryByRole('alert')).not.toBeInTheDocument()
  })
})
