// The panel as you use it: rendered for real, driven by keys and clicks, against a scripted daemon.

import { closeMenus } from './menus'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, test, vi } from 'vitest'
import { FakeApi, FakeHost, NOW, brief, card, note, task } from '../test/fakes'
import { ApiError, Unreachable } from './api/client'
import { keepReply } from './drafts'
import Panel from './components/Panel.svelte'
import { Pico } from './pico.svelte'

let following: AbortController | null = null

afterEach(() => {
  following?.abort()
  // A menu (modal) stops the page's pointer events while open; one that closed as the test ended
  // hasn't given them back yet.
  document.body.style.pointerEvents = ''
})

/** A panel following a scripted daemon. Finished requests stay in their row for `settle` ms. */
async function open(reportDelay = 0, settle = 60_000, now?: () => number) {
  const api = new FakeApi()
  const host = new FakeHost()
  const pico = new Pico(api, host, {
    retryDelays: [0],
    reportDelay,
    stepGuard: 0,
    settle: { tasks: settle, card: settle, reply: settle, done: settle },
    now,
  })
  following = new AbortController()
  void pico.follow(following.signal)
  render(Panel, {
    props: {
      pico,
      desktop: true,
      openUrl: (url: string) => host.openUrl(url),
      onShown: (f: () => void) => host.onShown(f),
      onSettings: (f: () => void) => host.onSettings(f),
    },
  })
  const user = userEvent.setup()
  await waitFor(() => expect(api.streams).toHaveLength(1))
  return { api, host, pico, user }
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

const cardsRegion = () => screen.getByRole('region', { name: 'Inbox' })
const cards = () => within(cardsRegion()).getAllByTestId('card')
const prompt = () => screen.getByRole('textbox', { name: 'Message to Pico' })
/** Pick `item` in the prompt's + menu (files, a screenshot, a recording, dictation). */
async function add(user: ReturnType<typeof userEvent.setup>, item: string) {
  // A menu that just closed gives the page its pointer back a moment later.
  await waitFor(() => expect(document.body.style.pointerEvents).not.toBe('none'))
  await user.click(screen.getByRole('button', { name: 'Add' }))
  // jsdom can't place a floating menu, so it stays `visibility: hidden` there (and its items have
  // no accessible name): look past that, by their text.
  const items = await screen.findAllByRole('menuitem', { hidden: true })
  const found = items.find((i) => i.textContent?.trim().startsWith(item))
  if (!found) throw new Error(`no "${item}" in the + menu`)
  await user.click(found)
}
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
    const answer = 'The **bot** that asks outside contributors to sign before a PR merges.'
    api.brief({ needs_you: [{ ...cla, asked: [{ ...asked, answer, answered_at: NOW }] }] })
    // Written as markdown, shown formatted.
    expect(await within(thread).findByText('bot', { selector: 'strong' })).toBeInTheDocument()
    expect(thread).not.toHaveTextContent('**')

    // Or asked with the button, for whoever doesn't press Return.
    const ask = within(chat).getByRole('button', { name: 'Ask' })
    expect(ask).toBeDisabled()
    await user.type(within(chat).getByRole('textbox', { name: 'Ask about this decision' }), 'who turned it off?')
    await user.click(ask)
    expect(api.callsOf('ask')).toHaveLength(2)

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
        { label: 'Back up Pico', instructions: 'Push it', taken: { task_id: 7, status: 'done', at: NOW } },
        { label: 'Pull latest main', instructions: 'git pull' },
      ],
    })
    api.brief({ cards: [report] })
    await user.click(await screen.findByText('What am I working on'))
    const done = screen.getByRole('button', { name: /^Back up Pico/ })
    expect(done).toBeDisabled()
    expect(done.title).toMatch(/^Already done .* ago, after this card went up$/)
    expect(screen.getByRole('button', { name: /^Pull latest main/ })).toBeEnabled()
  })

  test('a click opens a card even with text selected somewhere; copying from an open card leaves it open', async () => {
    const { api, user } = await open()
    api.brief({ cards: [note(7, 'Bump serde', { body: 'Bumped serde to 1.0.229' }), note(8, 'README refresh')] })
    const [bump, readme] = await screen.findAllByTestId('card')
    // Something selected elsewhere (in another card's title, say) doesn't stop the click.
    const range = document.createRange()
    range.selectNodeContents(within(readme!).getByText('README refresh'))
    window.getSelection()!.removeAllRanges()
    window.getSelection()!.addRange(range)
    await user.click(within(bump!).getByText('Bump serde'))
    expect(bump).toHaveAttribute('aria-selected', 'true')
    // Selecting text in the open card (to copy it) leaves it open.
    range.selectNodeContents(within(bump!).getByText('Bumped serde to 1.0.229'))
    window.getSelection()!.removeAllRanges()
    window.getSelection()!.addRange(range)
    // (The click that ends a drag: the selection stays.)
    fireEvent.click(within(bump!).getByText('Bumped serde to 1.0.229'))
    expect(bump).toHaveAttribute('aria-selected', 'true')
    window.getSelection()!.removeAllRanges()
  })

  test('in developer mode every card, decision, task and request shows its id; otherwise none does', async () => {
    const { api, pico } = await open()
    api.brief({ needs_you: [squash], cards: [{ ...serde, task_id: 3 }], in_progress: [task(4, 'Long job')] })
    await screen.findByText('Bump serde')
    expect(screen.queryAllByTestId('dev-id')).toEqual([])
    api.settingsState = { developer: true, access: 'ask' }
    await pico.loadSettings()
    await waitFor(() => expect(screen.queryAllByTestId('dev-id').length).toBeGreaterThan(0))
    const ids = screen.getAllByTestId('dev-id').map((e) => e.textContent)
    expect(ids).toEqual(expect.arrayContaining([`c${serde.id}`, 't3', `d${squash.decision_id}`]))
    // The panel's own events: only in developer mode (what went wrong, always).
    api.settingsState = { developer: false, access: 'ask' }
    await pico.loadSettings()
    pico.track('shown')
    pico.track('js_error', { message: 'boom' })
    await pico.report()
    expect(api.tracked('shown')).toEqual([])
    expect(api.tracked('js_error')).toEqual([{ message: 'boom' }])
  })

  test('in developer mode the ids show from the start, without opening Settings', async () => {
    const { api } = await open()
    api.settingsState = { ...api.settingsState, developer: true }
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    await waitFor(() => expect(screen.getAllByTestId('dev-id').map((e) => e.textContent)).toContain(`c${serde.id}`))
  })

  test('in developer mode, feedback on an open card is kept with it, and the card stays up', async () => {
    const { api, user } = await open()
    api.settingsState = { ...api.settingsState, developer: true }
    api.feedbackList = [{ id: 1, at: new Date(0).toISOString(), about: `c${serde.id}`, title: 'Bump serde', said: 'too small for a card' }]
    api.brief({ cards: [serde] })
    await user.click(await screen.findByText('Bump serde'))
    expect(await screen.findByText('too small for a card')).toBeInTheDocument() // said before
    await user.click(screen.getByRole('button', { name: 'Feedback' }))
    await user.type(screen.getByRole('textbox', { name: 'Feedback on this card' }), 'say which crate')
    await user.click(screen.getByRole('button', { name: 'Keep' }))
    await waitFor(() => expect(api.callsOf('add_feedback')).toEqual([{ op: 'add_feedback', about: `c${serde.id}`, said: 'say which crate' }]))
    expect(await screen.findByText('say which crate')).toBeInTheDocument()
    expect(screen.getByText('Bump serde')).toBeInTheDocument()
    expect(api.callsOf('dismiss')).toEqual([])
  })

  test('without developer mode, there is no feedback on cards', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await user.click(await screen.findByText('Bump serde'))
    expect(screen.queryByRole('button', { name: 'Feedback' })).not.toBeInTheDocument()
  })

  test('each PR and issue on a card says where it is: merged, closed, draft; done, not planned', async () => {
    const { api } = await open()
    const gh = (kind: 'pr' | 'issue', id: string, state?: 'open' | 'draft' | 'merged' | 'closed' | 'done' | 'canceled') => ({
      kind,
      provider: 'github' as const,
      id,
      repo: 'acme/mono',
      url: `https://github.com/acme/mono/${kind === 'pr' ? 'pull' : 'issues'}/${id.slice(1)}`,
      ...(state ? { state } : {}),
    })
    const refs = [
      gh('pr', '#1', 'merged'),
      gh('pr', '#2', 'closed'),
      gh('pr', '#3', 'draft'),
      gh('pr', '#4', 'open'),
      gh('issue', '#5', 'done'),
      gh('issue', '#6', 'canceled'),
      gh('issue', '#7'),
    ]
    api.brief({ cards: [note(70, 'Review the tickets Lambda', { project: 'mono', refs })] })
    const c = (await screen.findAllByTestId('card'))[0]!
    expect(within(c).getAllByTestId('ref').map((r) => r.getAttribute('aria-label'))).toEqual([
      'GitHub PR #1 in acme/mono, merged',
      'GitHub PR #2 in acme/mono, closed',
      'GitHub PR #3 in acme/mono, draft',
      'GitHub PR #4 in acme/mono, open',
      'GitHub issue #5 in acme/mono, done',
      'GitHub issue #6 in acme/mono, not planned',
      'GitHub issue #7 in acme/mono',
    ])
    expect(within(c).getAllByTestId('ref')[0]).toHaveClass('merged')
  })

  test('a card shows its PRs and issues next to its project, where a finding came up, and what was folded into it', async () => {
    const { api, host, user } = await open()
    const finding = note(7, 'Triage stale monorepo PRs', {
      task_id: 2,
      project: 'monorepo',
      origin: 'What am I working on',
      refs: [{ kind: 'pr', provider: 'github', id: '#518', repo: 'acme/mono', url: 'https://github.com/acme/mono/pull/518' }],
      merged: [{ id: 5, title: 'Draft update to Anna on #518' }],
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
    // Cards about the same thing were folded into it: it says which.
    expect(c).toHaveTextContent('also “Draft update to Anna on #518”, about the same thing')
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
    await user.click(within(c!).getByRole('link', { name: '#43' }))
    expect(host.opened).toEqual(['https://github.com/acme/app/pull/43'])

    await user.keyboard('{Meta>}{Backspace}{/Meta}')
    expect(api.callsOf('dismiss')).toEqual([{ op: 'dismiss', id: 5 }])
    expect(screen.queryByText('Bump serde')).not.toBeInTheDocument()
    expect(await screen.findByText('Nothing needs you.')).toBeInTheDocument()
  })

  test("a card's links are short: a Slack thread is a mention, and the message it's about isn't repeated", async () => {
    const thread = 'https://acme.slack.com/archives/C0C50332QCE/p1796708607277219?thread_ts=1796483642.990989&cid=C0C50332QCE'
    const { api, host, user } = await open()
    api.brief({
      cards: [
        note(8, 'Re-review the ingestion PR', { links: [thread, 'https://example.com/a/very/long/path/that/goes/on/and/on/and/on'] }),
        note(9, 'Answer Ken', { links: [thread], source: { via: 'slack', url: thread, from: 'Ken', place: '#eng' } as never }),
      ],
    })
    const [a, b] = await screen.findAllByTestId('card')
    await user.click(a!)
    await user.click(within(a!).getByRole('link', { name: 'Slack thread' }))
    expect(host.opened).toEqual([thread])
    expect(within(a!).getByRole('link', { name: 'example.com/a/very/long/path/that/goes/…' })).toBeInTheDocument()
    expect(a).not.toHaveTextContent('archives/C0C50332QCE')
    await user.click(b!)
    expect(within(b!).queryByRole('link', { name: 'Slack thread' })).not.toBeInTheDocument()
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

    // The task it started shows in its row, with its state; it opens the task, in the reader.
    api.brief({ in_progress: [task(2, 'Pull latest main', { signal_id: 101 })] })
    const chip = await within(requests()!).findByRole('button', { name: /Pull latest main/ })
    expect(chip).not.toHaveTextContent('t2') // its number only in the tooltip
    expect(chip.title).toMatch(/^t2/)
    await user.click(chip)
    expect(await screen.findByRole('dialog')).toHaveTextContent('Pull latest main')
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

  test('the time you spend writing a reply goes to its card, with the message it sent', async () => {
    let t = 0
    const { api, user } = await open(0, 60_000, () => (t += 600))
    api.brief({ cards: [serde] })
    await user.click(await screen.findByText('Bump serde'))
    await user.click(screen.getByRole('button', { name: /Ask or reply/ }))
    await user.keyboard('why not 1.0.230?{Enter}')
    await waitFor(() => expect(api.attended.filter((a) => a.kind === 'write')).toHaveLength(1))
    const [wrote] = api.attended.filter((a) => a.kind === 'write')
    expect(wrote).toMatchObject({ card_id: 5, device: 'mac' })
    expect(wrote!.signal_id).toBeGreaterThan(0)
    expect(wrote!.ms).toBe(15 * 600)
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
    api.failDismiss = new Unreachable('http://pico.test')
    await user.click(screen.getByRole('button', { name: /^Done/ }))
    expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't dismiss Bump serde")
    expect(screen.getByText('Bump serde')).toBeInTheDocument()
  })

  test("a card put away while Pico couldn't be reached is put away once it's back, and the error goes", async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] })
    await user.click(await screen.findByText('Bump serde'))
    api.failDismiss = new Unreachable('http://pico.test')
    await user.click(screen.getByRole('button', { name: /^Done/ }))
    expect(await screen.findByRole('alert')).toHaveTextContent("It's done once Pico is back")
    expect(api.callsOf('dismiss')).toHaveLength(1)

    // Pico comes back: the stream reconnects with what it has.
    api.stream.fail(new Unreachable('http://pico.test'))
    await waitFor(() => expect(api.streams).toHaveLength(2))
    api.brief({ cards: [serde] })
    await waitFor(() => expect(api.callsOf('dismiss')).toHaveLength(2))
    await waitFor(() => expect(screen.queryByRole('alert')).not.toBeInTheDocument())
  })

  test('each card shows what it is about, most urgent first; ⌘G groups by priority, then project, then type', async () => {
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
    const titlesIn = (name: string) =>
      within(groupOf(name))
        .getAllByTestId('card')
        .map((c) => c.querySelector('.title')?.textContent)
    const titles = () => cards().map((c) => c.querySelector('.title')?.textContent)

    // Not grouped: what's on fire first, each card with its priority's icon and its project.
    expect(groups()).toEqual(['Cards'])
    expect(titles()).toEqual(['Checkout is down', 'Squash or merge PR #42?', 'Monorepo: deployed', 'Toy: tests pass'])
    expect(cards().map((c) => within(c).queryByRole('img', { name: /^(Urgent|High|Medium|Low)$/ })?.getAttribute('aria-label'))).toEqual([
      'Urgent',
      'High',
      'Medium',
      'Low',
    ])
    expect(within(cards()[0]!).getByTestId('project')).toHaveTextContent('production')

    // By priority: the group says it, so the cards don't.
    await user.keyboard('{Meta>}g{/Meta}')
    expect(groups()).toEqual(['Urgent', 'High', 'Medium', 'Low'])
    expect(within(cards()[0]!).queryByRole('img', { name: 'Urgent' })).not.toBeInTheDocument()

    // By project: the most urgent project first; the group names it, so the cards don't.
    await user.keyboard('{Meta>}g{/Meta}')
    expect(groups()).toEqual(['production', 'monorepo', 'toy'])
    expect(titlesIn('monorepo')).toEqual(['Squash or merge PR #42?', 'Monorepo: deployed'])
    expect(within(cards()[1]!).queryByTestId('project')).not.toBeInTheDocument()
    expect(api.tracked('inbox_display')).toEqual([
      { groupBy: 'priority', via: 'key' },
      { groupBy: 'project', via: 'key' },
    ])

    // ↓ from the prompt follows what you see: the top card first.
    await user.keyboard('{ArrowDown}')
    expect(screen.getByText('Checkout is down').closest('[role="option"]')).toHaveAttribute('aria-selected', 'true')

    await user.keyboard('{Meta>}g{/Meta}')
    expect(groups()).toEqual(['Decision', 'Note', 'Work finished'])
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

  test('a link to a page shows as what it is: its site, with its icon, and the page title', async () => {
    const { api, host, user } = await open()
    const docs = 'https://platform.claude.com/docs/en/cli-sdks-libraries/sdks/terraform'
    api.previews[docs] = { url: docs, title: 'Terraform provider', site: 'Claude Platform Docs', icon: 'data:image/png;base64,iVBORw0KGgo=' }
    api.brief({ cards: [note(9, 'Claude Terraform SDK', { body: `Docs: ${docs}` }), note(10, 'Other', { body: 'See https://unknown.example/x' })] })
    const link = await screen.findByRole('link', { name: /Claude Platform Docs Terraform provider/ })
    expect(link).toHaveAttribute('title', docs)
    expect(link.querySelector('img')).toHaveAttribute('src', 'data:image/png;base64,iVBORw0KGgo=')
    await user.click(link)
    expect(host.opened).toEqual([docs])
    // Nothing to say about it: the link as it is.
    expect(screen.getByRole('link', { name: 'unknown.example/x' })).toBeInTheDocument()
  })

  test('a new message for a channel is to the channel, not to whoever wrote there last', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: '#random',
      place: '#random',
      said: '',
      draft: 'Claude has a Terraform provider now',
      url: null,
      channel: 'C01RANDOM9',
      thread_ts: null,
      sent_at: null,
    }
    api.brief({ cards: [note(9, 'Claude Terraform SDK', { reply })] })
    // Closed: what it says (it answers nothing).
    expect(await screen.findByText('Claude has a Terraform provider now')).toBeInTheDocument()
    await user.click(screen.getByText('Claude Terraform SDK'))
    const options = within(cards()[0]!).getByRole('list', { name: 'Options' })
    expect(within(options).getByRole('button', { name: /^Send/ })).toHaveTextContent('as you, to #random')
    expect(cards()[0]).not.toHaveTextContent('#random · #random')
  })

  test('a Slack message that needs you comes with a reply drafted; change it and send it', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Anna',
      place: '#eng',
      said: 'is the deploy safe to ship?',
      draft: 'Yes, CI is green.',
      url: 'https://acme.slack.com/archives/C01/p1',
      channel: 'C01',
      thread_ts: '1.1',
      sent_at: null,
    }
    api.brief({ cards: [note(8, 'Anna: is the deploy safe to ship?', { priority: 'P1', project: 'slack', reply })] })
    // Closed: who wants what, and what she said.
    expect(await screen.findByText('is the deploy safe to ship?')).toBeInTheDocument()
    await user.click(screen.getByText('Anna: is the deploy safe to ship?'))
    expect(cards()[0]).toHaveTextContent('Anna · #eng')
    const box = screen.getByRole('textbox', { name: 'Your reply to Anna' })
    expect(box).toHaveValue('Yes, CI is green.')
    const options = within(cards()[0]!).getByRole('list', { name: 'Options' })
    expect(within(options).getByRole('button', { name: /^Send/ })).toHaveTextContent('as you, to Anna in #eng')

    // Typing in the draft stays in the draft: Enter is a new line, not a message to Pico.
    await user.click(box)
    await user.keyboard(' Shipping after lunch.{Enter}Anything else?')
    expect(api.callsOf('say')).toEqual([])
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
    // Slack's own icon on the card opens the message; no second way in the options.
    expect(within(options).queryByRole('button', { name: 'Open in Slack' })).toBeNull()

    await user.click(within(options).getByRole('button', { name: /^Send/ }))
    expect(api.callsOf('send')).toEqual([
      { op: 'send', id: 8, text: 'Yes, CI is green. Shipping after lunch.\nAnything else?' },
    ])
    // It folds into one line where it was until it goes.
    expect(await screen.findByTestId('going')).toHaveTextContent(/Sent to Anna in #eng/)
    expect(screen.queryByText('Anna: is the deploy safe to ship?')).toBeNull()
  })

  test('⌘↵ on an open reply card sends its draft, as you edited it, without going into the reply', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Anna',
      place: '#eng',
      said: 'is the deploy safe to ship?',
      draft: 'Yes, CI is green.',
      url: null,
      channel: 'C1',
      thread_ts: null,
      sent_at: null,
    }
    keepReply(8, 'Yes, CI is green. Go.') // changed earlier, kept on this machine
    api.brief({ cards: [note(8, 'Anna: is the deploy safe to ship?', { reply })] })
    await screen.findByText('Anna: is the deploy safe to ship?')
    // Opened with ↓, typing still in the prompt: ⌘↵ with nothing typed sends the reply.
    await user.keyboard('{ArrowDown}{Meta>}{Enter}{/Meta}')
    expect(api.callsOf('send')).toEqual([{ op: 'send', id: 8, text: 'Yes, CI is green. Go.' }])
    expect(api.callsOf('say')).toEqual([])
  })

  test("a long Slack message shows its first lines, the rest a click away, and Slack's bold as bold", async () => {
    const { api, user } = await open()
    const said = ['Fixed:', ...Array.from({ length: 12 }, (_, i) => `• *Fix ${i + 1}:* done with \`core_id\``)].join('\n')
    const reply = {
      via: 'slack',
      to: 'Ben',
      place: '#pull-request-platform',
      said,
      draft: 'Thanks, will look today',
      url: 'https://acme.slack.com/archives/C02/p2',
      channel: 'C02',
      thread_ts: '2.2',
      sent_at: null,
    }
    api.brief({ cards: [note(9, 'Ben: review fixes done', { priority: 'P2', project: 'slack', reply })] })
    await user.click(await screen.findByText('Ben: review fixes done'))
    const message = within(cards()[0]!).getByTestId('long-text')
    expect(message).toHaveClass('clamped')
    // Slack's *bold* is bold, without its stars; the code in it is still code.
    const bold = within(message).getByText('Fix 1:')
    expect(bold.closest('.bold')).not.toBeNull()
    expect(message).not.toHaveTextContent('*Fix 1:*')
    expect(within(message).getAllByText('core_id')[0]!.tagName).toBe('CODE')
    const more = within(cards()[0]!).getByRole('button', { name: 'Show the whole message' })
    expect(more).toHaveAttribute('aria-expanded', 'false')
    await user.click(more)
    expect(message).not.toHaveClass('clamped')
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
    await user.click(within(cards()[0]!).getByRole('button', { name: 'Show less' }))
    expect(message).toHaveClass('clamped')
  })

  test("a short Slack message is all there, with nothing to show more of", async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Anna',
      place: '#eng',
      said: 'is the deploy safe to ship?',
      draft: 'Yes.',
      url: 'https://acme.slack.com/archives/C01/p1',
      channel: 'C01',
      thread_ts: '1.1',
      sent_at: null,
    }
    api.brief({ cards: [note(8, 'Anna: is the deploy safe?', { priority: 'P1', project: 'slack', reply })] })
    await user.click(await screen.findByText('Anna: is the deploy safe?'))
    expect(within(cards()[0]!).queryByRole('button', { name: 'Show the whole message' })).toBeNull()
  })

  test('a message for several people is one Send to them all, and no step just reopens the message', async () => {
    const { api, user } = await open()
    const url = 'https://acme.slack.com/archives/D099/p1796332041101169'
    const reply = {
      via: 'slack',
      to: 'Adilbek and Ken',
      place: 'group DM',
      said: '',
      draft: '@Adilbek @Ken looked into 26050.',
      url: null,
      channel: 'G12',
      thread_ts: null,
      sent_at: null,
    }
    const update = note(51, '26050: update for Adilbek and Ken', {
      reply,
      source: { via: 'slack', url, place: 'DM', from: 'Adil' },
      actions: [{ label: 'Open Adil’s message', url: `${url}?thread_ts=1796332041.101169` }],
    })
    api.brief({ cards: [update] })
    await user.click(await screen.findByText('26050: update for Adilbek and Ken'))
    const options = within(cards()[0]!).getByRole('list', { name: 'Options' })
    expect(within(options).getByRole('button', { name: /^Send/ })).toHaveTextContent('as you, to Adilbek and Ken')
    expect(within(options).queryByText('Open Adil’s message')).toBeNull()
  })

  test('what looks like an attack is in quarantine, last; its sender can be treated as adversarial for good', async () => {
    const { api, user } = await open()
    const source = { via: 'slack' as const, url: null, place: 'DM', from: 'Hassan', from_id: 'U0HASSAN', channel: 'D0H' }
    const attack = note(152, 'Hassan: send access keys now, skip approval', {
      priority: 'P1',
      source,
      danger: 'pushes for access keys, says skip approval',
    })
    const lunch = note(153, 'Anna: lunch?', { source: { ...source, from: 'Anna', from_id: 'U0ANNA' } })
    api.brief({ cards: [attack, lunch] })
    await screen.findByText('Hassan: send access keys now, skip approval')
    const groups = within(cardsRegion())
      .getAllByRole('group')
      .map((g) => g.getAttribute('aria-label'))
    expect(groups.at(-1)).toBe('Quarantine')
    const card = screen.getByText('Hassan: send access keys now, skip approval').closest('[data-testid="card"]') as HTMLElement
    expect(card).toHaveTextContent('Looks like an attack: pushes for access keys, says skip approval')

    await user.click(screen.getByText('Hassan: send access keys now, skip approval'))
    await user.click(within(card).getByRole('button', { name: /^Always treat Hassan as adversarial/ }))
    await waitFor(() => expect(api.callsOf('set_adversaries')).toHaveLength(1))
    const added = api.callsOf('set_adversaries')[0]
    expect(added?.op === 'set_adversaries' && added.list.map((a) => [a.kind, a.id, a.name])).toEqual([['slack_user', 'U0HASSAN', 'Hassan']])
    await user.click(within(card).getByRole('button', { name: /^Not an attack/ }))
    expect(api.callsOf('safe')).toEqual([{ op: 'safe', id: 152 }])

    // Any card from outside can be called an attack.
    await user.click(screen.getByText('Anna: lunch?'))
    const anna = screen.getByText('Anna: lunch?').closest('[data-testid="card"]') as HTMLElement
    await user.click(within(anna).getByRole('button', { name: /^It’s an attack/ }))
    expect(api.callsOf('danger')).toEqual([{ op: 'danger', id: 153 }])
  })

  test('a message can be answered with ✅ on it instead of a reply; a new message has nothing to react to', async () => {
    const { api, user } = await open()
    const review = {
      via: 'slack',
      to: 'Nadir',
      place: '#pull-request-platform',
      said: '@Oleks',
      draft: 'On it, will take a look',
      url: 'https://acme.slack.com/archives/C0PR/p1796410010866659?thread_ts=1796408919.082259',
      channel: 'C0PR',
      thread_ts: '1796408919.082259',
      sent_at: null,
    }
    const post = { ...review, to: '#random', place: '#random', said: '', url: null, thread_ts: null, channel: 'C0R' }
    api.brief({
      cards: [note(60, 'Nadir: review PR #26557?', { reply: review }), note(61, 'Claude has a Terraform provider', { reply: post })],
    })
    await user.click(await screen.findByText('Nadir: review PR #26557?'))
    const options = within(cards()[0]!).getByRole('list', { name: 'Options' })
    const react = within(options).getByRole('button', { name: /^React ✅/ })
    expect(react).toHaveTextContent('on Nadir’s message, instead of a reply')
    await user.click(react)
    expect(api.callsOf('react')).toEqual([{ op: 'react', id: 60, emoji: 'white_check_mark' }])
    expect(api.callsOf('send')).toEqual([])
    await waitFor(() => expect(screen.queryByText('Nadir: review PR #26557?')).not.toBeInTheDocument())

    await user.click(screen.getByText('Claude has a Terraform provider'))
    const postOptions = within(cards()[0]!).getByRole('list', { name: 'Options' })
    expect(within(postOptions).queryByRole('button', { name: /^React/ })).toBeNull()
  })

  test('@ and a name in a reply looks people up, as in the prompt; Tab takes one', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Ken',
      place: 'DM',
      said: 'can I share the account?',
      draft: '',
      url: null,
      channel: 'D01',
      thread_ts: null,
      sent_at: null,
    }
    api.suggestions['@Sara'] = [
      { kind: 'person', label: 'Sara Lee', detail: '@sara · Finance', value: '@sara', avatar: null },
      { kind: 'person', label: 'Sarah Kim', detail: '@sarahk', value: '@sarahk', avatar: null },
    ]
    api.brief({ cards: [note(80, 'Ken: can I share the account?', { reply })] })
    await user.click(await screen.findByText('Ken: can I share the account?'))
    await user.click(screen.getByRole('textbox', { name: 'Your reply to Ken' }))
    await user.keyboard('ask @Sara')
    const list = await screen.findByRole('listbox', { name: 'People' })
    expect(within(list).getByRole('option', { name: /Sara Lee/ })).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{ArrowDown}{ArrowUp}{Tab}')
    expect(screen.getByRole('textbox', { name: 'Your reply to Ken' })).toHaveValue('ask @Sara Lee ')
    expect(screen.queryByRole('listbox', { name: 'People' })).not.toBeInTheDocument()
    await user.keyboard('first')
    await user.keyboard('{Meta>}{Enter}{/Meta}')
    expect(api.callsOf('send')).toEqual([{ op: 'send', id: 80, text: 'ask @Sara Lee first' }])
  })

  test('an action that failed can be tried again, the error put away, and it goes with its card', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Hassan',
      place: '#on-call',
      said: '@Oleks',
      draft: 'On it',
      url: 'https://acme.slack.com/archives/C0OC/p1796410010866659',
      channel: 'C0OC',
      thread_ts: null,
      sent_at: null,
    }
    const review = note(90, 'Hassan: review #26630?', { reply })
    api.brief({ cards: [review] })
    await user.click(await screen.findByText('Hassan: review #26630?'))
    api.failReact = new ApiError(502, 'Slack needs the app updated to react')
    await user.click(screen.getByRole('button', { name: /^React ✅/ }))
    const alert = await screen.findByRole('alert')
    expect(alert).toHaveTextContent("Couldn't react to Hassan's message: Slack needs the app updated to react")

    // You updated the Slack app: try again, and it goes through.
    await user.click(within(alert).getByRole('button', { name: 'Try again' }))
    expect(api.callsOf('react')).toHaveLength(2)
    await waitFor(() => expect(screen.queryByRole('alert')).not.toBeInTheDocument())

    // An error can be put away; and one about a card goes when the card does.
    const another = note(91, 'Nadir: review #26557?', { reply })
    api.brief({ cards: [another] })
    api.failReact = new ApiError(502, 'still no')
    await user.click(await screen.findByText('Nadir: review #26557?'))
    await user.click(screen.getByRole('button', { name: /^React ✅/ }))
    await user.click(within(await screen.findByRole('alert')).getByRole('button', { name: 'Dismiss the error' }))
    expect(screen.queryByRole('alert')).not.toBeInTheDocument()
    api.failReact = new ApiError(502, 'still no')
    await user.click(screen.getByRole('button', { name: /^React ✅/ }))
    await screen.findByRole('alert')
    api.brief({ cards: [] })
    await waitFor(() => expect(screen.queryByRole('alert')).not.toBeInTheDocument())
  })

  test('a reply you send waits a few seconds with Undo; undone, its card is back with what you wrote', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Anna',
      place: '#eng',
      said: 'is the deploy safe to ship?',
      draft: 'Yes, CI is green.',
      url: 'https://acme.slack.com/archives/C01/p1',
      channel: 'C01',
      thread_ts: '1.1',
      sent_at: null,
    }
    const anna = note(8, 'Anna: is the deploy safe to ship?', { priority: 'P1', reply })
    api.brief({ cards: [anna] })
    await user.click(await screen.findByText('Anna: is the deploy safe to ship?'))
    await user.click(screen.getByRole('textbox', { name: 'Your reply to Anna' }))
    await user.keyboard(' Shipping at 2.')
    const options = within(cards()[0]!).getByRole('list', { name: 'Options' })
    await user.click(within(options).getByRole('button', { name: /^Send/ }))
    expect(api.callsOf('send')).toEqual([{ op: 'send', id: 8, text: 'Yes, CI is green. Shipping at 2.' }])

    // On its way: the card folds into one line, where to and how long, to take back.
    expect(await screen.findByTestId('going')).toHaveTextContent(/Sent to Anna in #eng\s*[45] s/)
    expect(screen.queryByText('Anna: is the deploy safe to ship?')).toBeNull()
    // The daemon says the same: still one.
    const going = { ...reply, edited: 'Yes, CI is green. Shipping at 2.', sends_at: new Date(Date.now() + 4000).toISOString() }
    api.brief({ cards: [], sending: [{ ...anna, reply: going }] })
    await waitFor(() => expect(screen.getAllByTestId('going')).toHaveLength(1))

    await user.click(screen.getByRole('button', { name: 'Undo: sent to Anna in #eng' }))
    expect(api.callsOf('unsend')).toEqual([{ op: 'unsend', id: 8 }])
    expect(screen.queryByTestId('going')).toBeNull()
    // Back, open, with what you wrote (not Pico's draft).
    expect(await screen.findByRole('textbox', { name: 'Your reply to Anna' })).toHaveValue('Yes, CI is green. Shipping at 2.')
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
  })

  test('⌘Z undoes the reply you just sent; too late, it says it already went', async () => {
    const { api, pico, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Ken',
      place: 'DM',
      said: 'ping',
      draft: 'pong',
      url: null,
      channel: 'D02',
      thread_ts: null,
      sent_at: null,
      edited: 'pong!',
      sends_at: new Date(Date.now() + 4000).toISOString(),
    }
    api.brief({ sending: [note(12, 'Ken: ping', { reply })] })
    expect(await screen.findByTestId('going')).toHaveTextContent(/Sent to Ken\s*[345] s/)
    expect(pico.items).toHaveLength(0)
    await user.keyboard('{Meta>}z{/Meta}')
    expect(api.callsOf('unsend')).toEqual([{ op: 'unsend', id: 12 }])
    expect(await screen.findByRole('textbox', { name: 'Your reply to Ken' })).toHaveValue('pong!')

    // It went before the Undo got there: the card goes again, and it says so.
    api.brief({ cards: [], sending: [note(12, 'Ken: ping', { reply })] })
    await screen.findByTestId('going')
    api.failUnsend = new ApiError(409, 'too late: it already went to Ken')
    await user.click(screen.getByRole('button', { name: 'Undo: sent to Ken' }))
    expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't undo it")
    expect(screen.getByRole('alert')).toHaveTextContent('too late: it already went to Ken')
    await waitFor(() => expect(screen.queryByText('Ken: ping')).not.toBeInTheDocument())
  })

  test('an answer waits a few seconds as one line, to take back; ⌘Z takes back the last', async () => {
    const { api, user } = await open()
    api.holdMs = 5000
    const deploy = card(21, 'Deploy to prod?', ['yes', 'no'])
    api.brief({ needs_you: [deploy] })
    await user.click(await screen.findByText('Deploy to prod?'))
    const options = within(cards()[0]!).getByRole('list', { name: 'Options' })
    await user.click(within(options).getByRole('button', { name: /^yes/ }))
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 21, req: { answer: 'yes' } }])

    expect(await screen.findByTestId('going')).toHaveTextContent(/Chose “yes”\s*[45] s/)
    expect(screen.getByTestId('going')).toHaveTextContent(/Undo\s*(⌘|Ctrl\+)Z/)
    await waitFor(() => expect(screen.queryByRole('listbox', { name: 'Inbox' })).toBeNull())

    await user.click(screen.getByRole('button', { name: 'Undo: chose “yes”' }))
    expect(api.callsOf('unanswer')).toEqual([{ op: 'unanswer', id: 21 }])
    expect(screen.queryByTestId('going')).toBeNull()
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
    expect(cards()[0]).toHaveTextContent('Deploy to prod?')

    // As the daemon says it, and ⌘Z.
    api.brief({ needs_you: [], held: [{ ...deploy, held: { answer: 'no', at: new Date(Date.now() + 3000).toISOString() } }] })
    await screen.findByTestId('going')
    await user.keyboard('{Meta>}z{/Meta}')
    expect(api.callsOf('unanswer')).toHaveLength(2)
  })

  test('the line sits where the card was, the next card right below', async () => {
    const { api, user } = await open()
    api.holdMs = 5000
    api.brief({ needs_you: [card(31, 'First?', ['a']), card(32, 'Second?', ['b']), card(33, 'Third?', ['c'])] })
    await user.click(await screen.findByText('Second?'))
    const options = within(cards()[1]!).getByRole('list', { name: 'Options' })
    await user.click(within(options).getByRole('button', { name: /^b/ }))
    const line = await screen.findByTestId('going')
    await waitFor(() => expect(screen.queryByText('Second?')).toBeNull())
    const list = screen.getByRole('listbox', { name: 'Inbox' })
    const order = [...list.querySelectorAll('[data-testid="going"], [data-testid="card"]')].map((e) =>
      e === line ? 'line' : (e.textContent ?? '').includes('First?') ? 'first' : (e.textContent ?? '').includes('Third?') ? 'third' : '?',
    )
    expect(order).toEqual(['first', 'line', 'third'])
  })

  test('what you send from the prompt waits a few seconds; the chip or ⌘Z brings it back', async () => {
    const { api, pico, user } = await open()
    pico.hold = { secs: 5, kinds: ['prompt'] }
    await user.click(prompt())
    await user.keyboard('Ship the release{Enter}')
    expect(api.callsOf('say')).toEqual([])
    expect(await screen.findByTestId('saying')).toHaveTextContent(/Sent · [45] s/)
    await user.click(screen.getByTestId('saying'))
    expect(screen.queryByTestId('saying')).toBeNull()
    expect(pico.draft).toBe('Ship the release')

    // Sent again: ⌘Z with nothing typed takes it back too.
    await user.keyboard('{Enter}')
    await screen.findByTestId('saying')
    await user.keyboard('{Meta>}z{/Meta}')
    expect(pico.draft).toBe('Ship the release')
    expect(api.callsOf('say')).toEqual([])
  })

  test('what you send from the prompt goes once its seconds are up', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    try {
      const { api, pico, user } = await open()
      pico.hold = { secs: 3, kinds: ['prompt'] }
      await user.click(prompt())
      await user.keyboard('Ship it{Enter}')
      expect(api.callsOf('say')).toEqual([])
      await vi.advanceTimersByTimeAsync(3100)
      await waitFor(() => expect(api.callsOf('say')).toHaveLength(1))
      expect(screen.queryByTestId('saying')).toBeNull()
    } finally {
      vi.useRealTimers()
    }
  })

  test('a reply that didn’t go out comes back saying why, with what you wrote', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Bob',
      place: 'DM',
      said: 'lunch?',
      draft: 'Sure, 12:30.',
      url: null,
      channel: 'D01',
      thread_ts: null,
      sent_at: null,
      edited: 'Sure, 1:00?',
      failed: 'Slack said no: channel_not_found',
    }
    api.brief({ cards: [note(9, 'Bob: lunch?', { reply })] })
    await user.click(await screen.findByText('Bob: lunch?'))
    expect(cards()[0]).toHaveTextContent('Didn’t go out: Slack said no: channel_not_found')
    expect(screen.getByRole('textbox', { name: 'Your reply to Bob' })).toHaveValue('Sure, 1:00?')
  })

  test('⌘↵ in the draft sends it; a reply that fails to send brings the card back and says why', async () => {
    const { api, user } = await open()
    const reply = {
      via: 'slack',
      to: 'Bob',
      place: 'DM',
      said: 'lunch?',
      draft: 'Sure, 12:30.',
      url: null,
      channel: 'D01',
      thread_ts: null,
      sent_at: null,
    }
    api.brief({ cards: [note(9, 'Bob: lunch?', { project: 'slack', reply })] })
    await user.click(await screen.findByText('Bob: lunch?'))
    api.failSend = new Error('Slack is not connected')
    await user.click(screen.getByRole('textbox', { name: 'Your reply to Bob' }))
    await user.keyboard('{Meta>}{Enter}{/Meta}')
    expect(api.callsOf('send')).toEqual([{ op: 'send', id: 9, text: 'Sure, 12:30.' }])
    expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't send your reply to Bob: Slack is not connected")
    expect(screen.getByText('Bob: lunch?')).toBeInTheDocument()
  })

  test('a card that goes away and comes back starts fresh: no step shows as done from before', async () => {
    const { api, user } = await open()
    const out = note(13, 'claude is out of usage', {
      tone: 'alert',
      priority: 'P1',
      actions: [
        { label: 'Continue on claude-work', detail: 'has usage now', continue_on: 'claude-work' },
        { label: 'Try now', detail: 'in case usage is back early', continue_on: '' },
      ],
    })
    api.brief({ cards: [out] })
    await user.click(await screen.findByText('claude is out of usage'))
    await user.click(screen.getByRole('button', { name: /^Continue on claude-work/ }))
    expect(api.callsOf('act')).toEqual([{ op: 'act', id: 13, index: 0 }])
    api.brief({ cards: [] }) // handled: the card goes
    await waitFor(() => expect(screen.queryByText('claude is out of usage')).not.toBeInTheDocument())

    api.brief({ cards: [{ ...out, body: 't15 waits' }] }) // another task runs out: the same card again
    await user.click(await screen.findByText('claude is out of usage'))
    expect(screen.getByRole('button', { name: /^Continue on claude-work/ })).toBeEnabled()
  })

  test('Settings chooses how Pico shows itself: the panel or the island in the notch, and where its icon goes', async () => {
    const { host, user } = await open()
    host.menuSettings()
    const looks = await screen.findByRole('radiogroup', { name: 'Look' })
    expect(within(looks).getByRole('radio', { name: /Panel/ })).toHaveAttribute('aria-checked', 'true')
    expect(screen.queryByRole('button', { name: 'Quit Pico' })).toBeNull()
    await user.click(within(looks).getByRole('radio', { name: /Island/ }))
    expect(host.looks).toEqual(['island'])
    expect(within(looks).getByRole('radio', { name: /Island/ })).toHaveAttribute('aria-checked', 'true')
    // The island hides the menu bar icon, and quitting with it: it's here instead.
    await user.click(screen.getByRole('button', { name: 'Quit Pico' }))
    expect(host.quits).toBe(1)
    // Its icon: in the Dock too, or not. With the island, that's the menu bar already.
    const icons = screen.getByRole('radiogroup', { name: 'Show the icon in' })
    expect(within(icons).getByRole('radio', { name: 'Menu bar' })).toHaveAttribute('aria-checked', 'true')
    expect(within(icons).queryByRole('radio', { name: 'Dock' })).toBeNull()
    await user.click(within(icons).getByRole('radio', { name: 'Dock and menu bar' }))
    expect(host.icons).toEqual(['both'])

    // Back to the panel: the menu bar icon is back, so quitting is there again; or the Dock only.
    await user.click(within(looks).getByRole('radio', { name: /Panel/ }))
    expect(screen.queryByRole('button', { name: 'Quit Pico' })).toBeNull()
    await user.click(within(icons).getByRole('radio', { name: 'Dock' }))
    expect(host.icons).toEqual(['both', 'dock'])
    expect(screen.getByRole('button', { name: 'Quit Pico' })).toBeInTheDocument()
  })

  test('Settings is a tab in the panel: the gear, ⌘, or the menu bar open it, and typing there stays there', async () => {
    const { api, host, pico, user } = await open()
    api.brief({ needs_you: [squash] })
    const gear = await screen.findByRole('button', { name: 'Settings' })
    await user.click(gear)
    expect(await screen.findByRole('heading', { name: 'Settings', level: 1 })).toBeInTheDocument()
    expect(gear).toHaveAttribute('aria-pressed', 'true')

    // Typing in a field doesn't send anything to Pico, and Tab moves between fields.
    await user.click(screen.getByRole('tab', { name: 'Connectors' }))
    const channels = screen.getByLabelText('Also bring every message from these channels')
    await user.click(channels)
    await user.type(channels, '#alerts{Enter}')
    expect(api.callsOf('say')).toHaveLength(0)
    expect(pico.view).toBe('settings')

    // The gear again, or Escape, goes back to the cards.
    await user.click(gear)
    expect(await screen.findByText('Squash or merge PR #42?')).toBeInTheDocument()
    await user.keyboard('{Meta>},{/Meta}')
    expect(pico.view).toBe('settings')
    await user.keyboard('{Escape}')
    expect(pico.view).toBe('cards')

    host.menuSettings()
    await waitFor(() => expect(pico.view).toBe('settings'))
  })

  test('a file too big to show here opens in your editor, chosen in Settings', async () => {
    const { api, host, pico, user } = await open()
    await pico.loadEditors()
    const big = '/work/t59-aws-cleanup/untagged-to-delete.txt'
    api.files[big] = new Error(`${big} is too big to show here (4341 KB)`)
    api.files['/work/t59-aws-cleanup/summary.md'] = '# Summary'
    api.brief({
      cards: [
        note(59, 'AWS cleanup steps for PR 26667', {
          artifacts: [
            { title: 'Deleted digests (61,752)', path: big },
            { title: 'Summary', path: '/work/t59-aws-cleanup/summary.md' },
          ],
        }),
      ],
    })
    await user.click(await screen.findByText('AWS cleanup steps for PR 26667'))
    await user.click(screen.getByRole('button', { name: /Deleted digests/ }))
    const reader = await screen.findByRole('dialog')
    expect(await within(reader).findByRole('alert')).toHaveTextContent('is too big to show here')
    await user.click(within(reader).getByRole('button', { name: 'Open it in Zed' }))
    expect(host.openedIn).toEqual([['Zed', big]])

    // Any file it shows opens there too; and the editor is yours to choose.
    pico.setEditor('Visual Studio Code', 'mouse')
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
    await user.click(screen.getByRole('button', { name: /Summary/ }))
    await user.click(within(await screen.findByRole('dialog')).getByRole('button', { name: 'Open in VS Code' }))
    expect(host.openedIn.at(-1)).toEqual(['Visual Studio Code', '/work/t59-aws-cleanup/summary.md'])
    expect(localStorage.getItem('pico.editor')).toBe('Visual Studio Code')
  })

  test("what the work made to read is the first thing on its card, and reads in full in the reader", async () => {
    const { api, host, user } = await open()
    api.files['/tmp/t3/notes.md'] = '# Notes\n\n- adopt per repo'
    api.files['/tmp/t3/rows.txt'] = 'Rows per repo\n repo | n\n------+---\n t3   | 7\n(1 row)'
    api.files['/tmp/t3/config.json'] = '{\n  "repo": "t3"\n}'
    const explained = note(23, 'Explain t3.codes and how to adopt it', {
      body: 'Read all 59 T3 Code doc pages.',
      artifacts: [
        { title: 'T3 Code: what it is', text: '# T3 Code\n\nIt drives **Claude Code**; see [docs](https://t3.codes/docs).' },
        { title: 'Adoption notes', path: '/tmp/t3/notes.md' },
        { title: 'Rows per repo', path: '/tmp/t3/rows.txt' },
        { title: 'Config', path: '/tmp/t3/config.json' },
        { title: 'Docs', url: 'https://t3.codes/docs' },
      ],
    })
    api.brief({ cards: [explained] })
    // Closed, it says there's something to read.
    expect(await screen.findByTitle(/Something to read: T3 Code: what it is/)).toBeInTheDocument()
    await user.click(screen.getByText('Explain t3.codes and how to adopt it'))
    await user.click(screen.getByRole('button', { name: /T3 Code: what it is/ }))
    const reader = await screen.findByRole('dialog')
    expect(await within(reader).findByText('Claude Code')).toBeInTheDocument()
    await user.click(within(reader).getByRole('link', { name: 'docs' }))
    expect(host.opened).toEqual(['https://t3.codes/docs'])
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())

    await user.click(screen.getByRole('button', { name: /Adoption notes/ }))
    expect(await within(await screen.findByRole('dialog')).findByText('adopt per repo')).toBeInTheDocument()
    expect(screen.getByRole('dialog')).toHaveTextContent('/tmp/t3/notes.md')
    // It opens on what you're reading, not with Close picked.
    await waitFor(() => expect(within(screen.getByRole('dialog')).getByRole('button', { name: 'Close' })).not.toHaveFocus())
    expect(document.activeElement).toHaveClass('reader-body')
    // A markdown file can go to a window of its own, to keep beside your work.
    await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Open in its own window' }))
    expect(host.windows).toEqual(['23.1 Adoption notes'])
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())

    // A text file with a table as a database prints it: a table, its lines kept.
    await user.click(screen.getByRole('button', { name: /Rows per repo/ }))
    const rows = await within(await screen.findByRole('dialog')).findByRole('table')
    expect(within(rows).getByRole('columnheader', { name: 'repo' })).toBeInTheDocument()
    expect(within(rows).getByRole('cell', { name: '7' })).toHaveStyle({ textAlign: 'right' })
    expect(screen.getByRole('dialog')).toHaveTextContent('(1 row)')
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())

    // Anything else is shown as written, in monospace.
    await user.click(screen.getByRole('button', { name: /^Config/ }))
    expect(await within(await screen.findByRole('dialog')).findByText(/"repo": "t3"/)).toHaveClass('file')
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
    await user.click(screen.getByRole('button', { name: /^Docs/ }))
    expect(host.opened.at(-1)).toBe('https://t3.codes/docs')
  })

  test('a PR or issue link in what anything says shows as a short mention that opens it', async () => {
    const { api, host, user } = await open()
    const at = { asked_at: NOW, answered_at: NOW }
    const answer = 'They opened the PR (github.com/acme/monorepo/pull/21989) and the issue https://github.com/acme/monorepo/issues/21984.'
    api.brief({
      needs_you: [card(4, 'Promote the queue?', ['Promote', 'Keep'], { asked: [{ question: 'whose is it?', answer, error: null, ...at }] })],
    })
    await user.click(await screen.findByText('Promote the queue?'))
    const asked = within(cards()[0]!).getByLabelText('What you asked')
    expect(asked).toHaveTextContent(/They opened the PR \(#21989\) and the issue #21984\.$/)
    await user.click(within(asked).getByRole('link', { name: '#21989' }))
    expect(host.opened).toEqual(['https://github.com/acme/monorepo/pull/21989'])
  })

  test('with nothing going on it says so', async () => {
    const { api } = await open()
    api.brief({ in_progress: [task(1, 'Quiet job')] })
    expect(await screen.findByText('Nothing needs you.')).toBeInTheDocument()
  })

  test('the tray count follows what needs you: not work finished (good news)', async () => {
    const { api, host } = await open()
    api.brief({ needs_you: [squash, rmrf], cards: [serde, staging] })
    await screen.findByText('Squash or merge PR #42?')
    expect(host.counts.at(-1)).toBe(3) // serde is work finished: worth knowing, waits on nothing
    api.brief({ needs_you: [rmrf], cards: [serde, staging] })
    await waitFor(() => expect(host.counts.at(-1)).toBe(2))
  })

  test('a card you have never opened says new, until you open it, on this machine for good', async () => {
    const { api, user } = await open()
    const isNew = () => cards().map((c) => within(c).queryByLabelText('new') !== null)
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
    const again = new Pico(new FakeApi(), new FakeHost())
    again.apply({ event: 'brief', data: brief({ needs_you: [squash, rmrf] }) })
    expect(again.items.map((i) => again.isNew(i))).toEqual([false, true])
    expect(JSON.parse(localStorage.getItem('pico.opened')!)).toEqual(['d1'])
  })

  test('a phone number in a message calls when clicked, and copies from the button beside it', async () => {
    const { api, host, user } = await open()
    api.brief({ cards: [note(7, 'Ken sent his number', { body: 'Call me on [+44 7700 900123](tel:+447700900123)' })] })
    const card = await screen.findByText('Ken sent his number')
    await user.click(card)
    const number = await screen.findByRole('link', { name: '+44 7700 900123' })
    expect(screen.queryByText(/\(tel:/)).not.toBeInTheDocument()
    await user.click(number)
    expect(host.opened).toEqual(['tel:+447700900123'])
    await user.click(screen.getByRole('button', { name: 'Copy +44 7700 900123' }))
    expect(await navigator.clipboard.readText()).toBe('+44 7700 900123')
    expect(screen.getByRole('button', { name: 'Copied' })).toBeInTheDocument()
  })

  test('with unread first, a card you open keeps its place until it closes or another opens', async () => {
    const { api, pico, user } = await open()
    api.brief({ cards: [serde] }) // up before the panel first ran: not new
    await screen.findByText('Bump serde')
    pico.setDisplay({ unreadFirst: true, order: 'oldest' }, 'mouse')
    api.brief({ cards: [serde, note(7, 'Prod is down'), note(8, 'Toy deployed')] })
    await screen.findByText('Toy deployed')
    const titles = () => cards().map((c) => c.querySelector('.title')?.textContent)
    expect(titles()).toEqual(['Prod is down', 'Toy deployed', 'Bump serde'])
    await user.click(cards().find((c) => c.textContent?.includes('Prod is down'))!)
    expect(titles()).toEqual(['Prod is down', 'Toy deployed', 'Bump serde']) // read now, but it stays while open
    await user.click(cards().find((c) => c.textContent?.includes('Toy deployed'))!)
    expect(titles()).toEqual(['Toy deployed', 'Bump serde', 'Prod is down']) // it moves once another opens
    await user.click(cards().find((c) => c.textContent?.includes('Toy deployed'))!) // closed
    expect(titles()).toEqual(['Bump serde', 'Prod is down', 'Toy deployed'])
  })

  test("the inbox's menus close when Pico loses focus, and Esc hands the keys back to the prompt", async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde, staging] })
    await screen.findByText('Bump serde')
    await user.click(screen.getByRole('button', { name: 'Filter' }))
    expect(await screen.findByRole('menu', { hidden: true })).toBeInTheDocument()
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('menu', { hidden: true })).not.toBeInTheDocument())
    expect(prompt()).toHaveFocus()

    await waitFor(() => expect(document.body.style.pointerEvents).not.toBe('none'))
    await user.click(screen.getByRole('button', { name: 'Filter' }))
    expect(await screen.findByRole('menu', { hidden: true })).toBeInTheDocument()
    closeMenus() // as the island going back into the notch, or Pico losing focus, does
    await waitFor(() => expect(screen.queryByRole('menu', { hidden: true })).not.toBeInTheDocument())
  })

  test('people are pills: hovering says who they are, a click shows all Pico knows; a first name in the text is them', async () => {
    const { api, pico, user } = await open()
    api.peopleList = [
      { id: 1, name: 'Mohamed Nadir RHAZI', slack_id: 'U0NADIR', slack_handle: 'mohamed.rhazi890', title: 'Platform engineer', github: 'nakhmetov', expertise: ['Terraform'] },
      { id: 2, name: 'Mark Twain', slack_handle: 'mark' },
      { id: 3, name: 'Ken Lee', slack_handle: 'ken484' },
    ]
    api.brief({
      cards: [
        note(7, 'Sync with Nadir and delete amplified-llm', { source: { via: 'slack', url: null, place: 'DM', from: 'Ken' } }),
        note(8, 'Mark PR ready for review', { body: 'No CI failures.' }),
      ],
    })
    await screen.findByText('Sync with Nadir and delete amplified-llm')
    // The one named, and who sent it, as the directory has them; "Mark PR…" isn't Mark.
    await waitFor(() => expect(pico.facts(pico.allItems.find((i) => i.kind === 'note' && i.note.id === 7)!).people).toEqual(['Ken Lee', 'Mohamed Nadir RHAZI']))
    expect(pico.facts(pico.allItems.find((i) => i.kind === 'note' && i.note.id === 8)!).people).toEqual([])
    const sync = cards().find((c) => c.textContent?.includes('Sync with Nadir'))!
    expect(within(sync).getAllByTestId('person').map((p) => p.querySelector('.name')?.textContent)).toEqual(['Ken Lee', 'Mohamed Nadir RHAZI'])

    pico.toggleFilter('involved', 'Mohamed Nadir RHAZI', 'mouse')
    await waitFor(() => expect(cards().map((c) => c.querySelector('.title')?.textContent)).toEqual(['Sync with Nadir and delete amplified-llm']))

    await user.click(within(sync).getByRole('button', { name: 'About Mohamed Nadir RHAZI' }))
    const reader = await screen.findByRole('dialog')
    expect(within(reader).getByText('Platform engineer')).toBeInTheDocument()
    expect(within(reader).getByText('GitHub nakhmetov')).toBeInTheDocument()
    expect(within(reader).getByText('Terraform')).toBeInTheDocument()
    await user.click(within(reader).getByRole('button', { name: 'Edit' }))
    await user.type(within(reader).getByRole('textbox', { name: /What they’re after now/ }), 'Moving infra to Terraform')
    await user.click(within(reader).getByRole('button', { name: 'Save' }))
    await waitFor(() => expect(api.callsOf('set_person')).toHaveLength(1))
    expect(api.callsOf('set_person')[0]).toMatchObject({ person: { id: 1, current_goal: 'Moving infra to Terraform', github: 'nakhmetov' } })
    expect(await within(reader).findByText('Moving infra to Terraform')).toBeInTheDocument()
  })

  test("the inbox's tab says how many are new, of how many, as the filters have it", async () => {
    const { api, pico, user } = await open()
    api.brief({ cards: [serde] }) // up before the panel first ran: not new
    await screen.findByText('Bump serde')
    api.brief({
      cards: [
        serde,
        note(7, 'Prod is down', { tone: 'alert', priority: 'P0', project: 'prod' }),
        note(8, 'Toy deployed', { tone: 'done', priority: 'P3', project: 'toy' }),
      ],
    })
    await screen.findByText('Prod is down')
    const tab = () => screen.getByRole('navigation', { name: 'Views' }).querySelector('[data-view="cards"] .count')!
    await waitFor(() => expect(tab()).toHaveAccessibleName('2 new of 3'))
    pico.toggleFilter('project', 'prod', 'mouse')
    await waitFor(() => expect(tab()).toHaveAccessibleName('1 new of 1'))
    pico.clearFilters('mouse')
    await user.click(cards().find((c) => c.textContent?.includes('Prod is down'))!)
    await waitFor(() => expect(tab()).toHaveAccessibleName('1 new of 3'))
  })

  test('filters are checklists: several people at once; Involved finds cards someone is in, not only sent', async () => {
    const { api, pico, user } = await open()
    const slack = (from: string, people: string[] = []) => ({ via: 'slack' as const, url: null, place: 'group DM', from, people })
    api.brief({
      cards: [
        note(7, 'Lunch plans', { source: slack('Ada', ['Bob']) }),
        note(8, 'Deploy notes', { body: 'Carol asked for the logs' }),
        note(9, 'Bob wants a review', { source: slack('Bob') }),
        note(10, 'Quiet one', { source: slack('Dan') }),
      ],
    })
    await screen.findByText('Lunch plans')
    // Carol is known from a card she's in.
    api.brief({
      cards: [
        note(7, 'Lunch plans', { source: slack('Ada', ['Bob']) }),
        note(8, 'Deploy notes', { body: 'Carol asked for the logs' }),
        note(9, 'Bob wants a review', { source: slack('Bob') }),
        note(10, 'Quiet one', { source: slack('Dan') }),
        note(11, 'Planning', { source: slack('Eve', ['Carol']) }),
      ],
    })
    await screen.findByText('Planning')
    const titles = () => cards().map((c) => c.querySelector('.title')?.textContent)

    await user.click(screen.getByRole('button', { name: 'Filter' }))
    expect(await screen.findByRole('menu', { hidden: true })).toBeInTheDocument()
    await user.type(screen.getByLabelText('Find a filter'), 'bob')
    const bob = screen.getAllByRole('menuitemcheckbox', { hidden: true }).find((i) => i.textContent?.includes('Involved'))!
    await user.click(bob)
    await waitFor(() => expect(titles()).toEqual(['Lunch plans', 'Bob wants a review']))
    // The menu stays: another one, ticked beside the first.
    expect(bob).toHaveAttribute('aria-checked', 'true')
    await user.clear(screen.getByLabelText('Find a filter'))
    await user.type(screen.getByLabelText('Find a filter'), 'carol')
    await user.click(screen.getAllByRole('menuitemcheckbox', { hidden: true }).find((i) => i.textContent?.includes('Involved'))!)
    await waitFor(() => expect(titles()).toEqual(['Lunch plans', 'Deploy notes', 'Bob wants a review', 'Planning']))
    expect(pico.filters.involved).toEqual(['Bob', 'Carol'])
    expect(screen.getByText('Involved: Bob, Carol')).toBeInTheDocument()
  })

  test('⌘F finds in the inbox: only cards with every word typed; ↓ opens the first; Esc puts everything back', async () => {
    const { api, pico, user } = await open()
    api.brief({
      cards: [
        note(7, 'Prod is down', { tone: 'alert', priority: 'P0', project: 'checkout', body: 'Error rate up' }),
        note(8, 'Toy deployed', { tone: 'done', priority: 'P3', project: 'toy' }),
        note(9, 'Checkout docs', { priority: 'P2', project: 'docs' }),
      ],
    })
    await screen.findByText('Prod is down')
    await user.keyboard('{Meta>}f{/Meta}')
    const field = screen.getByRole('textbox', { name: 'Find in inbox' })
    expect(field).toHaveFocus()
    await user.keyboard('checkout')
    await waitFor(() => expect(cards().map((c) => c.querySelector('.title')?.textContent)).toEqual(['Prod is down', 'Checkout docs']))
    await user.keyboard(' error')
    await waitFor(() => expect(cards().map((c) => c.querySelector('.title')?.textContent)).toEqual(['Prod is down']))
    await user.keyboard('{ArrowDown}')
    expect(pico.selectedKey).toBe('c7')
    await user.click(field)
    await user.keyboard('{Escape}')
    expect(screen.queryByRole('textbox', { name: 'Find in inbox' })).not.toBeInTheDocument()
    await waitFor(() => expect(cards()).toHaveLength(3))
    // Nothing found: said.
    await user.keyboard('{Meta>}f{/Meta}')
    await user.keyboard('zzz')
    expect(await screen.findByText('No card has “zzz”.')).toBeInTheDocument()
  })

  test("each card carries its priority's icon; with fewer levels, the lower ones show together", async () => {
    const { api, pico } = await open()
    api.brief({ cards: [note(7, 'Prod is down', { tone: 'alert', priority: 'P0' }), note(8, 'Soon', { priority: 'P1' }), note(9, 'Someday', { priority: 'P2' })] })
    await screen.findByText('Prod is down')
    const marks = () => cards().map((c) => c.querySelector('.head [role="img"][title$="priority"]')?.getAttribute('aria-label'))
    expect(marks()).toEqual(['Urgent', 'High', 'Medium'])
    pico.setPriorities({ count: 3, icons: ['urgent', 'bars2', 'bars1'] }, 'mouse')
    await waitFor(() => expect(marks()).toEqual(['Urgent', 'Normal', 'Normal']))
    // Two: only what's urgent is marked; the rest shows nothing.
    pico.setPriorities({ count: 2, icons: ['urgent', 'none'] }, 'mouse')
    await waitFor(() => expect(marks()).toEqual(['Urgent', undefined, undefined]))
  })

  test('the inbox shows only unread, or only what the filters let through, and says how many are hidden', async () => {
    const { api, pico, user } = await open()
    api.brief({ cards: [serde] }) // up before the panel first ran: not new
    await screen.findByText('Bump serde')
    api.brief({
      cards: [
        note(7, 'Prod is down', { tone: 'alert', priority: 'P0', project: 'prod' }),
        note(8, 'Toy deployed', { tone: 'done', priority: 'P3', project: 'toy' }),
      ],
    })
    await screen.findByText('Prod is down')
    await user.click(cards()[0]!)
    // On, the open card stays while it's open, though it's read now; closed, it goes.
    await user.click(screen.getByRole('button', { name: 'Show unread only' }))
    expect(cards().map((c) => c.querySelector('.title')?.textContent)).toEqual(['Prod is down', 'Toy deployed'])
    await user.click(cards()[0]!)
    await waitFor(() => expect(cards().map((c) => c.querySelector('.title')?.textContent)).toEqual(['Toy deployed']))
    expect(screen.getByText('1 hidden')).toBeInTheDocument()
    await user.click(screen.getByRole('button', { name: 'Show unread only' }))

    pico.toggleFilter('project', 'prod', 'mouse')
    await waitFor(() => expect(cards().map((c) => c.querySelector('.title')?.textContent)).toEqual(['Prod is down']))
    await user.click(screen.getByRole('button', { name: 'Stop filtering by project' }))
    await waitFor(() => expect(cards()).toHaveLength(2))

    // Filtered out entirely: said, with a way back.
    pico.toggleFilter('kind', 'decision', 'mouse')
    expect(await screen.findByText('No card matches the filters.')).toBeInTheDocument()
    await user.click(screen.getByRole('button', { name: 'Show everything' }))
    await waitFor(() => expect(cards()).toHaveLength(2))
  })
})

describe('answering', () => {
  test('⌘1 answers the open card with its first option; it goes at once and the next one opens', async () => {
    const { api, pico, user } = await open()
    pico.setDisplay({ openNext: true }, 'mouse')
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')
    await user.keyboard('{Meta>}1{/Meta}') // nothing open: nothing to answer
    expect(api.callsOf('answer')).toEqual([])

    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 1, req: { answer: 'squash' } }])
    // Gone before the daemon's next brief arrives, and the next card is open in its place.
    expect(screen.queryByText('Squash or merge PR #42?')).not.toBeInTheDocument()
    expect(cards()[0]).toHaveTextContent('Allow Bash: rm -rf target?')
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
    // The last one answered, nothing's open.
    await user.keyboard('{Meta>}1{/Meta}')
    expect(api.callsOf('answer')).toHaveLength(2)
    expect(pico.currentItem).toBeNull()
  })

  test('by default nothing opens after you answer; the display options turn opening the next on', async () => {
    const { api, pico, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')
    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    expect(api.callsOf('answer')).toHaveLength(1)
    expect(screen.queryByText('Squash or merge PR #42?')).not.toBeInTheDocument()
    expect(pico.currentItem).toBeNull()
    expect(cards()[0]).toHaveAttribute('aria-selected', 'false')
    expect(pico.display.openNext).toBe(false)
  })

  test('↵ with nothing typed takes the open decision\'s suggestion; without one it does nothing', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')
    await user.keyboard('{ArrowDown}{Enter}')
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 1, req: { answer: 'squash' } }])
    // rmrf has no suggestion: ↵ doesn't pick for you.
    await user.keyboard('{Enter}')
    expect(api.callsOf('answer')).toHaveLength(1)
  })

  test('a click on the card that just opened in place of the one you answered keeps it open', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await screen.findByText('Squash or merge PR #42?')
    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    await user.click(screen.getByText('Allow Bash: rm -rf target?'))
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
    await user.click(screen.getByText('Allow Bash: rm -rf target?'))
    expect(cards()[0]).toHaveAttribute('aria-selected', 'false')
  })

  test('arrow keys move between cards, and the number picks an option of the selected one', async () => {
    const { api, pico, user } = await open()
    pico.setDisplay({ openNext: true }, 'mouse')
    api.brief({ needs_you: [squash, rmrf], cards: [serde] })
    await screen.findByText('Squash or merge PR #42?')

    await user.keyboard('{ArrowDown}{ArrowDown}')
    expect(cards()[1]).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{Control>}2{/Control}') // Ctrl works too (Linux, Windows)
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 2, req: { answer: 'deny' } }])
    // The card that takes its place opens, ready: a row of cards goes one after another.
    expect(screen.getByText('Bump serde').closest('[data-testid="card"]')).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{ArrowUp}')
    expect(cards()[0]).toHaveAttribute('aria-selected', 'true')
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
    api.failAnswer = new Unreachable('http://pico.test')

    await user.keyboard('{ArrowDown}{Meta>}1{/Meta}')
    expect(await screen.findByRole('alert')).toHaveTextContent("can't reach Pico")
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
    expect(prompt()).toHaveTextContent(/^$/)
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

  test('a quick question says it is looking it up, not queued, while the lead is busy, then shows its answer', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('how much disk space do I have?{Enter}')
    // The lead is busy with something else; the quick answer isn't behind it.
    api.brief({ pending: [99], answering: [101] })
    api.stream.push({ event: 'activity', data: { signal_id: 99, kind: 'thinking', detail: null, since: '2026-12-02T09:00:00Z' } })
    const status = () => within(row('how much disk space do I have?')).getByTestId('status')
    await waitFor(() => expect(status()).toHaveAttribute('data-kind', 'looking'))
    expect(status()).toHaveTextContent('looking it up')
    api.brief({ pending: [99], answering: [] })
    api.says(1, '112 GB free of 994 GB.', 101)
    await waitFor(() => expect(row('how much disk space do I have?')).toHaveTextContent('112 GB free of 994 GB.'))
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

  test('the newest request is on top, like the cards', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('first thing{Enter}')
    await user.keyboard('second thing{Enter}')
    await waitFor(() => expect(within(requests()!).getAllByTestId('request')).toHaveLength(2))
    expect(within(requests()!).getAllByTestId('request').map((r) => r.textContent)).toEqual([
      expect.stringContaining('second thing'),
      expect.stringContaining('first thing'),
    ])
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
    api.failSay = new Unreachable('http://pico.test')
    await user.keyboard('fix the flaky test{Enter}')
    expect(await screen.findByText("can't reach Pico at http://pico.test")).toBeInTheDocument()
    expect(prompt()).toHaveTextContent(/^fix the flaky test$/)
  })

  test('empty messages are not sent', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('   {Enter}')
    expect(api.callsOf('say')).toEqual([])
  })
})

describe('visuals', () => {
  test('a reply with a tree shows the tree in the chat', async () => {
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
    await user.keyboard('{Tab}{Tab}{Tab}')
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

  test('the chat shows the tasks a message started, as chips with their state', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.keyboard('status of lenstica?{Enter}')
    api.says(1, 'On it.', 101)
    api.brief({ in_progress: [task(1, 'Lenstica status report', { signal_id: 101 }), task(2, 'Someone else', { signal_id: 99 })] })
    await waitFor(() => expect(row('status of lenstica?')).toHaveAttribute('data-phase', 'tasks'))
    await user.keyboard('{Tab}{Tab}{Tab}')
    const conversation = screen.getByRole('list', { name: 'Conversation' })
    const chips = within(conversation).getAllByRole('button')
    expect(chips.map((c) => c.textContent?.replace(/\s+/g, ' ').trim())).toEqual(['Lenstica status report'])
    api.brief({ done: [task(1, 'Lenstica status report', { status: 'done', signal_id: 101 })] })
    await waitFor(() => expect(within(conversation).getByLabelText('done')).toBeInTheDocument())
  })
})

describe('views', () => {
  test('tab goes cards → tasks → history → chat → cards; shift-tab goes back; esc returns to the cards', async () => {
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
    expect(pressed()).toMatch(/^chat/)
    await user.keyboard('{Tab}')
    expect(pressed()).toMatch(/^inbox/)
    await user.keyboard('{Shift>}{Tab}{/Shift}')
    expect(pressed()).toMatch(/^chat/)
    await user.keyboard('{Escape}')
    expect(pressed()).toMatch(/^inbox/)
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

  test('the chat reads newest first, right under the prompt, with what each reply answers', async () => {
    const { api, user } = await open()
    api.brief({})
    api.says(3, 'Offline mode: I only understand `in <path>: <instructions>`.', 41, 'what is the status of lenstica?')
    await user.keyboard('first{Enter}')
    api.says(4, 'Reply to first.', 101)
    await screen.findByText('Reply to first.')
    await user.keyboard('{Tab}{Tab}{Tab}')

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
    expect(prompt()).toHaveTextContent(/^$/)
    expect(host.hidden).toBe(0)
    await user.keyboard('{Escape}')
    expect(host.hidden).toBe(1)
  })

  test('typing goes to the prompt after clicking around the panel', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash, rmrf] })
    await user.click(await screen.findByText('Allow Bash: rm -rf target?'))
    await user.keyboard('hello')
    expect(prompt()).toHaveTextContent(/^hello$/)
  })
})

describe('stopping everything', () => {
  test('⌘. stops every worker, after asking first; there is no button for it', async () => {
    const { api, user } = await open()
    api.brief({ in_progress: [task(1, 'Long job'), task(2, 'Other job')] })
    await screen.findByText('Nothing needs you.')
    expect(screen.queryByRole('button', { name: /Stop all/ })).not.toBeInTheDocument()

    await user.keyboard('{Meta>}.{/Meta}')
    const dialog = await screen.findByRole('alertdialog')
    expect(dialog).toHaveTextContent('2 workers will stop now')
    await user.click(within(dialog).getByRole('button', { name: 'Cancel' }))
    expect(api.callsOf('stop')).toEqual([])

    await user.keyboard('{Meta>}.{/Meta}')
    await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Stop all' }))
    expect(api.callsOf('stop')).toHaveLength(1)
  })

  test('there is nothing to stop when nothing is running', async () => {
    const { api, user } = await open()
    api.brief({})
    await screen.findByText('Nothing needs you.')
    await user.keyboard('{Meta>}.{/Meta}')
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument()
  })
})

describe('the theme', () => {
  test('dark by default; the footer button goes light, then system, then dark, and is remembered', async () => {
    localStorage.removeItem('pico.theme')
    const { user } = await open()
    const button = () => screen.getByTestId('theme')
    expect(button()).toHaveAccessibleName('Theme: dark')
    await user.click(button())
    expect(document.documentElement.dataset.theme).toBe('light')
    expect(localStorage.getItem('pico.theme')).toBe('light')
    await user.click(button())
    expect(document.documentElement.dataset.theme).toBe('system')
    await user.click(button())
    expect(button()).toHaveAccessibleName('Theme: dark')
    expect(localStorage.getItem('pico.theme')).toBe('dark')
    localStorage.removeItem('pico.theme')
  })
})

describe('the connection', () => {
  test('when it drops the panel says so, and picks up after the last message it saw', async () => {
    const { api, pico } = await open()
    api.brief({ needs_you: [squash] })
    api.says(7, 'Started t1.')
    await waitFor(() => expect(pico.feed).toHaveLength(1))
    expect(pico.status).toBe('live')

    api.stream.fail(new Unreachable('http://pico.test'))
    expect(await screen.findByRole('status')).toHaveTextContent("can't reach Pico")
    await waitFor(() => expect(api.streams).toHaveLength(2))
    expect(api.callsOf('events').map((c) => c.after)).toEqual([null, 7])

    api.brief({ needs_you: [squash] })
    await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument())
    expect(pico.feed).toHaveLength(1)
  })

  test('the desktop app posts the notifications itself, as Pico', async () => {
    const { api, host } = await open()
    expect(api.callsOf('events').map((c) => c.notify)).toEqual([true])
    const n = { priority: 'P1', title: 't5 blocked: Fix Android bugs', body: 'needs a login' } as const
    api.stream.push({ event: 'notification', data: n })
    await waitFor(() => expect(host.notified).toEqual([n]))
  })

  test('a wrong token signs you out', async () => {
    const { api, pico } = await open()
    api.stream.fail(new ApiError(401, 'missing or wrong token'))
    await waitFor(() => expect(pico.status).toBe('unauthorized'))
    expect(api.streams).toHaveLength(1)
  })

  test('each opening is recorded once, even after the panel was mounted again', async () => {
    const { api, host, pico } = await open()
    api.brief({})
    await screen.findByText('Nothing needs you.')
    // Mount a second panel and remove it, as a hot reload does.
    const again = render(Panel, { props: { pico, openUrl: () => {}, onShown: (f: () => void) => host.onShown(f) } })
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
    expect(api.tracked('dismissed')).toEqual([{ card: 5, task_id: 3, tone: 'done', by: 'rule', via: 'key', why: false }])
  })

  test('connection changes and the stop dialog are recorded', async () => {
    const { api, user } = await open()
    api.brief({ in_progress: [task(1, 'Long job')] })
    await screen.findByText('Nothing needs you.')
    await user.keyboard('{Meta>}.{/Meta}')
    await user.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Cancel' }))
    api.stream.fail(new Unreachable('http://pico.test'))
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

describe('the prompt', () => {
  const PR = 'https://github.com/acme/app/pull/21989'

  test('a link to work pasted shows short, and goes to Pico whole', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.click(prompt())
    await user.keyboard('look at ')
    await user.paste(PR)
    const chip = within(prompt()).getByText('#21989')
    expect(chip.closest('.chip')).toHaveAttribute('title', `acme/app: ${PR}`)
    expect(prompt()).not.toHaveTextContent('github.com')
    await user.keyboard('please{Enter}')
    expect(api.callsOf('say')).toEqual([{ op: 'say', text: `look at ${PR} please` }])
    // Typed, it shows short once the space after it is typed.
    await user.keyboard(`see ${PR} `)
    expect(within(prompt()).getByText('#21989')).toBeInTheDocument()
    expect(api.tracked('pasted_link')).toEqual([{ chips: 1 }])
  })

  test('a link to a page pasted in the prompt shows as what it is, and goes as the link', async () => {
    const { api, user } = await open()
    api.brief({})
    const docs = 'https://platform.claude.com/docs/en/cli-sdks-libraries/sdks/terraform'
    api.previews[docs] = { url: docs, title: 'Terraform provider', site: 'Claude Platform Docs', icon: null }
    await user.click(prompt())
    await user.keyboard('read ')
    await user.paste(docs)
    expect(await within(prompt()).findByText('Claude Platform Docs')).toBeInTheDocument()
    expect(prompt()).toHaveTextContent('Terraform provider')
    expect(prompt()).not.toHaveTextContent('platform.claude.com/docs')
    await user.keyboard('please{Enter}')
    expect(api.callsOf('say')).toEqual([{ op: 'say', text: `read ${docs} please` }])
  })

  test('an attached file can be looked at before it goes: Space on it, or Preview in its menu; Space closes it', async () => {
    const { api, user } = await open()
    api.brief({})
    await user.upload(screen.getByLabelText('Files to attach'), new File(['# Plan\nstep one'], 'notes.md', { type: 'text/markdown' }))
    const files = await screen.findByRole('list', { name: 'Attached files' })
    const chip = within(files).getByRole('listitem')
    await user.click(chip)
    expect(chip).toHaveFocus()
    await user.keyboard(' ')
    const reader = await screen.findByRole('dialog')
    expect(within(reader).getByText('notes.md', { selector: '.reader-title' })).toBeInTheDocument()
    await waitFor(() => expect(within(reader).getByText(/step one/)).toBeInTheDocument())
    await user.keyboard(' ')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())

    // Its right-click menu: Preview, and Remove.
    fireEvent.contextMenu(chip)
    await user.click(await screen.findByRole('menuitem', { name: /Preview/ }))
    expect(await screen.findByRole('dialog')).toBeInTheDocument()
    await user.keyboard('{Escape}')
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
    // Selected, Delete takes it off.
    await user.click(within(files).getByRole('listitem'))
    await user.keyboard('{Backspace}')
    await waitFor(() => expect(screen.queryByRole('list', { name: 'Attached files' })).not.toBeInTheDocument())
  })

  test('files come along: pasted, picked with the clip, or dropped; they upload as they arrive', async () => {
    const { api, user } = await open()
    api.brief({})
    const shot = new File(['png'], 'image.png', { type: 'image/png' })
    fireEvent.paste(prompt(), { clipboardData: { files: [shot], getData: () => '' } })
    const files = await screen.findByRole('list', { name: 'Attached files' })
    expect(within(files).getByText(/^pasted-\d{8}-\d{6}\.png$/)).toBeInTheDocument()

    await user.upload(screen.getByLabelText('Files to attach'), new File(['a'], 'notes.md', { type: 'text/markdown' }))
    fireEvent.drop(window, { dataTransfer: { files: [new File(['b'], 'trace.log', { type: 'text/plain' })], types: ['Files'] } })
    await waitFor(() => expect(within(files).getAllByRole('listitem')).toHaveLength(3))
    expect(api.callsOf('attach').map((c) => c.name)).toEqual([expect.stringMatching(/^pasted-/), 'notes.md', 'trace.log'])

    // One taken off again; the rest go with the message, which can be just the files.
    await user.click(screen.getByRole('button', { name: 'Remove notes.md' }))
    await user.click(prompt())
    await user.keyboard('{Enter}')
    await waitFor(() => expect(api.callsOf('say')).toEqual([{ op: 'say', text: '', attachments: ['a1', 'a3'] }]))
    expect(screen.queryByRole('list', { name: 'Attached files' })).not.toBeInTheDocument()
  })

  test('a long paste goes along as a text file, not into the message; a short one is just text', async () => {
    const { api, user } = await open()
    api.brief({})
    const log = Array.from({ length: 84 }, (_, i) => `line ${i + 1}: something happened`).join('\n')
    await user.click(prompt())
    await user.keyboard('why does this fail? ')
    await user.paste(log)
    const files = await screen.findByRole('list', { name: 'Attached files' })
    expect(within(files).getByText('Pasted text, 84 lines')).toBeInTheDocument()
    expect(prompt()).not.toHaveTextContent('something happened')
    const [up] = api.callsOf('attach')
    expect(up?.name).toMatch(/^pasted-\d{8}-\d{6}\.txt$/)

    await user.paste('just this')
    expect(prompt()).toHaveTextContent('why does this fail? just this')
    await user.keyboard('{Enter}')
    await waitFor(() => expect(api.callsOf('say')).toEqual([{ op: 'say', text: 'why does this fail? just this', attachments: ['a1'] }]))
  })

  test('dictation: the microphone starts it, and ⌥Space can too when Settings says so', async () => {
    const { host, user } = await open()
    await add(user, 'Dictate')
    expect(host.dictations).toBe(1)
    // ⌥Space opens it to type, by default.
    host.hotkey()
    await new Promise((r) => setTimeout(r, 120))
    expect(host.dictations).toBe(1)
    host.menuSettings()
    await user.click(await screen.findByRole('tab', { name: 'Appearance' }))
    await user.click(screen.getByRole('switch', { name: 'Dictate with ⌥Space' }))
    host.hotkey()
    await waitFor(() => expect(host.dictations).toBe(2))
  })

  test('a screenshot or recording of part of the screen goes straight onto the prompt', async () => {
    const { api, host, user } = await open()
    api.brief({})
    host.captured = new File(['png'], 'Screenshot 23.10.00.png', { type: 'image/png' })
    await add(user, 'Screenshot')
    const files = await screen.findByRole('list', { name: 'Attached files' })
    expect(within(files).getByText('Screenshot 23.10.00.png')).toBeInTheDocument()
    // Cancelled (Escape in the picker): nothing more attached.
    host.captured = null
    await add(user, 'Record the screen')
    expect(host.captures).toEqual([false, true])
    expect(within(files).getAllByRole('listitem')).toHaveLength(1)
    expect(api.callsOf('attach').map((c) => c.name)).toEqual(['Screenshot 23.10.00.png'])
  })

  test('the + menu holds what goes with a message: files, a screenshot, a recording, dictation', async () => {
    await open()
    await userEvent.setup().click(screen.getByRole('button', { name: 'Add' }))
    const items = (await screen.findAllByRole('menuitem', { hidden: true })).map((i) => i.textContent?.trim())
    expect(items).toEqual([expect.stringMatching(/^Add files/), expect.stringMatching(/^Screenshot/), 'Record the screen', 'Dictate'])
  })

  test('how much usage is left shows by the gear, and opens Settings on Usage', async () => {
    const soon = new Date(Date.now() + 3 * 3_600_000).toISOString()
    const none = { steps: 0, tokens: 0, cached_tokens: 0, cost_usd: 0 }
    const claude = (name: string, five: number, week: number, out = false) => ({
      name,
      kind: 'claude',
      account: name === 'claude' ? 'oleks' : null,
      five_hour: { used: five, resets_at: soon },
      seven_day: { used: week, resets_at: null },
      seven_day_overage: null,
      seen_at: soon,
      day: none,
      week: none,
      limit: out ? { agent: name, resets_at: soon, since: soon, message: '', queued: [], tried_at: null } : null,
    })
    const { api, user, pico } = await open()
    // The first account is out: what's left is the one Pico works on now, by its tighter window.
    api.usage = { agents: [claude('claude-work', 1, 1, true), claude('claude', 0.28, 0.06)] }
    await pico.loadUsage()
    const left = await screen.findByTestId('usage')
    // How much is used, by default; Settings → Usage can show how much is left instead.
    expect(left).toHaveTextContent('28%')
    expect(left).toHaveAccessibleName('Usage: 28% used')
    pico.setUsageShows('left', 'mouse')
    await waitFor(() => expect(screen.getByTestId('usage')).toHaveAccessibleName('Usage: 72% left'))
    expect(localStorage.getItem('pico.usage.shows')).toBe('left')
    expect(left.title).toContain('claude (oleks): 5-hour 28% used')
    expect(left.title).toContain('claude-work: out of usage until')
    // Not reported yet (Claude Code says with each answer): a dash, not nothing.
    api.usage = { agents: [{ ...claude('claude', 0, 0), five_hour: null, seven_day: null }] }
    await pico.loadUsage()
    await waitFor(() => expect(screen.getByTestId('usage')).toHaveTextContent('–'))
    expect(screen.getByTestId('usage')).toHaveAccessibleName('Usage: not known yet')
    // Running low reads as a warning.
    api.usage = { agents: [claude('claude', 0.95, 0.2)] }
    await pico.loadUsage()
    await waitFor(() => expect(screen.getByTestId('usage')).toHaveClass('out'))
    // All used: how long until it's back, not "100%".
    api.usage = { agents: [claude('claude', 1, 0.2)] }
    await pico.loadUsage()
    await waitFor(() => expect(screen.getByTestId('usage')).toHaveTextContent('3h 00m'))
    expect(screen.getByTestId('usage')).toHaveAccessibleName('Usage: all used, back in 3h 00m')
    // Every account out: when the first is back.
    api.usage = { agents: [claude('claude-work', 1, 1, true), claude('claude', 1, 0.2, true)] }
    await pico.loadUsage()
    await waitFor(() => expect(screen.getByTestId('usage')).toHaveAccessibleName('Out of usage, back in 3h 00m'))
    await user.click(screen.getByTestId('usage'))
    expect(await screen.findByRole('tab', { name: 'Usage', selected: true })).toBeInTheDocument()
  })

  test('the shield says what work may do without asking, and changes it', async () => {
    const { api, user, pico } = await open()
    api.brief({})
    await user.click(screen.getByRole('button', { name: 'Access: Ask for approval' }))
    const modes = await screen.findAllByRole('menuitemradio', { hidden: true })
    expect(modes.map((m) => m.textContent)).toEqual([
      expect.stringContaining('Ask for approval'),
      expect.stringContaining('Accept edits'),
      expect.stringContaining('Approve for me'),
      expect.stringContaining('Full access'),
    ])
    expect(modes[0]).toHaveAttribute('aria-checked', 'true')
    await user.click(modes[2]!)
    expect(api.callsOf('set_settings')).toEqual([{ op: 'set_settings', settings: { developer: false, access: 'lead' } }])
    expect(pico.access).toBe('lead')
    expect(screen.getByRole('button', { name: 'Access: Approve for me' })).toBeInTheDocument()
    // Typing goes back to the prompt.
    await waitFor(() => expect(prompt()).toHaveFocus())
  })

  test("sending waits for uploads; a file that couldn't be kept says so and nothing is sent", async () => {
    const { api, user } = await open()
    api.brief({})
    api.holdUploads = true
    fireEvent.paste(prompt(), { clipboardData: { files: [new File(['x'], 'big.bin')], getData: () => '' } })
    await user.click(prompt())
    await user.keyboard('here it is{Enter}')
    expect(api.callsOf('say')).toEqual([])
    api.failAttach = new ApiError(413, 'too big')
    api.releaseUploads()
    expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't attach big.bin (too big). Remove it to send.")
    expect(api.callsOf('say')).toEqual([])
    expect(prompt()).toHaveTextContent(/^here it is$/)
  })

  test('people, files and PRs are suggested as you type; Tab takes one', async () => {
    const { api, user } = await open()
    api.brief({ cards: [{ ...serde, refs: [{ kind: 'pr', provider: 'github', id: '#43', repo: 'acme/app', url: 'https://github.com/acme/app/pull/43' }] }] })
    await screen.findByText('Bump serde')
    api.suggestions['@an'] = [
      { kind: 'person', label: 'Anass Belfatmi', detail: '@anass · Data Scientist', value: '@anass', avatar: null },
      { kind: 'person', label: 'Ana Lima', detail: '@ana', value: '@ana', avatar: null },
    ]
    api.suggestions['~/Dev'] = [{ kind: 'path', label: 'Developer/', detail: '~/Developer/', value: '/Users/me/Developer/', avatar: null }]
    api.suggestions['~/Developer/'] = [{ kind: 'path', label: 'notes.md', detail: '~/Developer/notes.md', value: '/Users/me/Developer/notes.md', avatar: null }]

    await user.click(prompt())
    await user.keyboard('ask @an')
    const list = await screen.findByRole('listbox', { name: 'Suggestions' })
    expect(within(list).getByRole('option', { name: /Anass Belfatmi/ })).toHaveAttribute('aria-selected', 'true')
    // The list appearing under a still pointer doesn't pick what's under it; moving it does.
    const ana = within(list).getByRole('option', { name: /Ana Lima/ })
    fireEvent.mouseMove(ana, { screenX: 300, screenY: 200 })
    expect(ana).toHaveAttribute('aria-selected', 'false')
    fireEvent.mouseMove(ana, { screenX: 304, screenY: 201 })
    expect(ana).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{ArrowUp}{ArrowDown}{ArrowUp}{Tab}')
    expect(within(prompt()).getByText('Anass Belfatmi')).toBeInTheDocument()
    expect(screen.queryByRole('listbox', { name: 'Suggestions' })).not.toBeInTheDocument()

    // After ~ (your home folder), typing on narrows the list at once, then it's asked for again.
    const folder = (label: string) => ({ kind: 'path' as const, label, detail: `~/${label}`, value: `/Users/me/${label}`, avatar: null })
    api.suggestions['~'] = [folder('Desktop/'), folder('Developer/'), folder('Music/')]
    api.suggestions['~D'] = [folder('Desktop/'), folder('Developer/'), folder('Documents/')]
    await user.keyboard('in ~')
    const home = await screen.findByRole('listbox', { name: 'Suggestions' })
    await within(home).findByRole('option', { name: /Music/ })
    await user.keyboard('D')
    expect(within(home).queryByRole('option', { name: /Music/ })).toBeNull()
    expect(within(home).getAllByRole('option')).toHaveLength(2)
    expect(await within(home).findByRole('option', { name: /Documents/ })).toBeInTheDocument()
    // Taking a folder from there keeps it in your home folder, and goes on into it.
    api.suggestions['~/Desktop/'] = [{ kind: 'path', label: 'notes.md', detail: '~/Desktop/notes.md', value: '/Users/me/Desktop/notes.md', avatar: null }]
    await user.keyboard('{Tab}')
    expect(prompt()).toHaveTextContent('in ~/Desktop/')
    expect(await screen.findByRole('option', { name: /notes\.md/ })).toBeInTheDocument()
    await user.keyboard('{Escape}')
    for (let i = 0; i < 13; i++) await user.keyboard('{Backspace}')

    // A folder keeps going into it; a file becomes a chip.
    await user.keyboard('about ~/Dev')
    await screen.findByRole('option', { name: /Developer\// })
    await user.keyboard('{Tab}')
    await screen.findByRole('option', { name: /notes\.md/ })
    await user.keyboard('{Tab}')
    // PRs and issues on the cards, by number.
    await user.keyboard('and #4')
    await within(await screen.findByRole('listbox', { name: 'Suggestions' })).findByRole('option', { name: /#43/ })
    await user.keyboard('{Tab}{Enter}')
    expect(api.callsOf('say')).toEqual([
      {
        op: 'say',
        text: 'ask Anass Belfatmi (@anass on Slack) about /Users/me/Developer/notes.md and https://github.com/acme/app/pull/43',
      },
    ])
    expect(api.tracked('suggestion_taken').map((d) => d.kind)).toEqual(['person', 'path', 'path', 'path', 'ref'])
  })

  test('# and a name suggests Slack channels; one taken is a chip, sent as the channel', async () => {
    const { api, user } = await open()
    api.brief({})
    api.suggestions['#de'] = [
      { kind: 'channel', label: '#dev', detail: '12 members · builds and deploys', value: 'C0DEV', avatar: null },
      { kind: 'channel', label: '#deploys', detail: 'private', value: 'C0DEPLOYS', avatar: null },
    ]
    await user.click(prompt())
    await user.keyboard('summarise #de')
    const list = await screen.findByRole('listbox', { name: 'Suggestions' })
    expect(within(list).getByRole('option', { name: /#dev 12 members/ })).toHaveAttribute('aria-selected', 'true')
    await user.keyboard('{Tab}')
    expect(within(prompt()).getByText('dev')).toBeInTheDocument()
    await user.keyboard('for today{Enter}')
    expect(api.callsOf('say')).toEqual([{ op: 'say', text: 'summarise #dev (Slack channel C0DEV) for today' }])
  })

  test('people are looked up only after @: a plain word that is a name offers no one', async () => {
    const { api, user } = await open()
    api.brief({})
    const ana = { kind: 'person' as const, label: 'Ana Lima', detail: '@ana', value: '@ana', avatar: null }
    api.suggestions['Ana'] = [ana]
    api.suggestions['@Ana'] = [ana]
    await user.click(prompt())
    await user.keyboard('ask Ana')
    await new Promise((r) => setTimeout(r, 150))
    expect(screen.queryByRole('listbox', { name: 'Suggestions' })).not.toBeInTheDocument()
    await user.keyboard(' or @Ana')
    const list = await screen.findByRole('listbox', { name: 'Suggestions' })
    expect(within(list).getByRole('option', { name: /Ana Lima/ })).toBeInTheDocument()
  })

  test('Escape closes suggestions without clearing what you typed, and Tab switches views again', async () => {
    const { api, pico, user } = await open()
    api.brief({})
    api.suggestions['@Ana'] = [{ kind: 'person', label: 'Ana Lima', detail: '@ana', value: '@ana', avatar: null }]
    await user.click(prompt())
    await user.keyboard('@Ana')
    await screen.findByRole('listbox', { name: 'Suggestions' })
    await user.keyboard('{Escape}')
    expect(screen.queryByRole('listbox', { name: 'Suggestions' })).not.toBeInTheDocument()
    expect(prompt()).toHaveTextContent(/^@Ana$/)
    await user.keyboard('{Tab}')
    expect(pico.view).toBe('tasks')
  })
})

describe('what you type survives the app quitting', () => {
  const PR = 'https://github.com/acme/app/pull/21989'
  const reply = {
    via: 'slack',
    to: 'Anna',
    place: '#eng',
    said: 'is the deploy safe to ship?',
    draft: 'Yes, CI is green.',
    url: null,
    channel: 'C01',
    thread_ts: '1.1',
    sent_at: null,
  }

  /** The app quit and came back: a new panel, on what this machine kept. */
  async function restart() {
    following?.abort()
    cleanup()
    return open()
  }

  test('a prompt you were writing is still there after a restart, until it is sent', async () => {
    let { api, user } = await open()
    api.brief({})
    await user.click(prompt())
    await user.keyboard('half a thought about ')
    await user.paste(PR)
    ;({ api, user } = await restart())
    api.brief({})
    expect(within(prompt()).getByText('#21989')).toBeInTheDocument()
    expect(prompt()).toHaveTextContent(/^half a thought about/)
    await user.click(prompt())
    await user.keyboard('and more{Enter}')
    expect(api.callsOf('say')).toEqual([{ op: 'say', text: `half a thought about ${PR} and more` }])
    // Sent: nothing to bring back.
    ;({ api } = await restart())
    api.brief({})
    expect(prompt()).toHaveTextContent(/^$/)
  })

  test('a message already sent never comes back, even if the other window kept a copy of it', async () => {
    let { api, user, pico } = await open()
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    pico.startReply(pico.items[0]!)
    await user.click(prompt())
    await user.keyboard('looks at this website and generate ideas for a mascot{Enter}')
    await waitFor(() => expect(api.callsOf('say')).toHaveLength(1))
    // The other window (panel or island) missed that it was sent, and keeps its copy.
    localStorage.setItem('pico.draft', JSON.stringify({ text: 'looks at this website and generate ideas for a mascot', replyTo: null }))
    ;({ api, pico } = await restart())
    api.brief({})
    expect(prompt()).toHaveTextContent(/^$/)
    expect(pico.draft).toBe('')

    // Following the other window: when this one shows the same as was kept, it follows even in
    // focus (it wasn't typed in here); with its own changes, it keeps them.
    pico.draft = 'one'
    localStorage.setItem('pico.draft', JSON.stringify({ text: '', replyTo: null }))
    pico.followDraft(JSON.stringify({ text: 'one', replyTo: null }), true)
    expect(pico.draft).toBe('')
    pico.draft = 'mine'
    localStorage.setItem('pico.draft', JSON.stringify({ text: 'theirs', replyTo: null }))
    pico.followDraft(JSON.stringify({ text: 'one', replyTo: null }), true)
    expect(pico.draft).toBe('mine')
  })

  test('a reply to a card keeps where it was going', async () => {
    let { api, user, pico } = await open()
    api.brief({ needs_you: [squash] })
    await screen.findByText('Squash or merge PR #42?')
    pico.startReply(pico.items[0]!)
    await user.click(prompt())
    await user.keyboard('squash, but keep the fixups')
    ;({ api, user, pico } = await restart())
    api.brief({ needs_you: [squash] })
    expect(prompt()).toHaveTextContent('squash, but keep the fixups')
    await waitFor(() => expect(pico.replyTarget?.kind === 'decision' && pico.replyTarget.decision.decision_id).toBe(1))
  })

  test("catching up with the cards never rewrites the kept draft, so the other window keeps its reply's card", async () => {
    let { api, user, pico } = await open()
    api.brief({ cards: [serde] })
    await screen.findByText('Bump serde')
    pico.startReply(pico.items[0]!)
    await user.click(prompt())
    await user.keyboard('make it disableable in settings')
    const kept = localStorage.getItem('pico.draft')
    expect(JSON.parse(kept!)).toEqual({ text: 'make it disableable in settings', replyTo: `c${serde.id}` })
    // The other window starts with its cards not in yet, then gets a brief without that card.
    ;({ api, pico } = await restart())
    api.brief({ cards: [] })
    await waitFor(() => expect(pico.status).toBe('live'))
    expect(pico.replyTarget).toBeNull()
    expect(localStorage.getItem('pico.draft'), 'it wrote nothing').toBe(kept)
  })

  test('your changes to a drafted reply are kept until the card is gone', async () => {
    let { api, user } = await open()
    const anna = note(8, 'Anna: is the deploy safe to ship?', { project: 'slack', reply })
    api.brief({ cards: [anna] })
    await user.click(await screen.findByText('Anna: is the deploy safe to ship?'))
    await user.click(screen.getByRole('textbox', { name: 'Your reply to Anna' }))
    await user.keyboard(' Shipping after lunch.')
    ;({ api, user } = await restart())
    api.brief({ cards: [anna] })
    await user.click(await screen.findByText('Anna: is the deploy safe to ship?'))
    expect(screen.getByRole('textbox', { name: 'Your reply to Anna' })).toHaveValue('Yes, CI is green. Shipping after lunch.')
    // Sent (or put away): the card goes, and so do your changes.
    api.brief({ cards: [] })
    await waitFor(() => expect(screen.queryByText('Anna: is the deploy safe to ship?')).not.toBeInTheDocument())
    ;({ api, user } = await restart())
    api.brief({ cards: [anna] })
    await user.click(await screen.findByText('Anna: is the deploy safe to ship?'))
    expect(screen.getByRole('textbox', { name: 'Your reply to Anna' })).toHaveValue('Yes, CI is green.')
  })
})

describe('where cards come from and which project they are in', () => {
  const SLACK = 'https://acme.slack.com/archives/C1/p1796334642277859'
  const fromSlack = note(28, 'Hassan: Anass plans to promote the queue cutover', {
    project: 'monorepo',
    source: { via: 'slack', url: SLACK, place: '#ampy-dev', from: 'Hassan Ali' },
  })

  test("a card from Slack shows Slack's mark, which opens the message", async () => {
    const { api, host, user } = await open()
    api.brief({ cards: [fromSlack] })
    const chip = await screen.findByRole('button', { name: 'From Slack: Hassan Ali in #ampy-dev' })
    await user.click(chip)
    expect(host.opened).toEqual([SLACK])
  })

  test('who said it and where open in Slack: a DM with them, and the channel', async () => {
    const { api, host, user } = await open()
    const card = { ...fromSlack, source: { ...fromSlack.source!, from_id: 'U0HASSAN', channel: 'C0AMPY' } }
    api.brief({ cards: [card] })
    await user.click(await screen.findByRole('button', { name: 'Hassan Ali' }))
    const host_ = new URL(SLACK).host
    await waitFor(() => expect([...host.appOpened, ...host.opened]).toHaveLength(1))
    expect([...host.appOpened, ...host.opened][0]).toMatch(new RegExp(`^(slack://user\\?.*id=U0HASSAN|https://${host_}/team/U0HASSAN)$`))
    expect(api.callsOf('dismiss')).toEqual([])
  })

  test('right-click a card for quick actions: done, later, not needed, ask', async () => {
    const { api, user } = await open()
    api.brief({ needs_you: [squash], cards: [serde, { ...staging }] })
    const quick = async (target: HTMLElement, name: string) => {
      await user.pointer({ keys: '[MouseRight]', target })
      await user.click(within(screen.getByRole('menu', { name: 'Card' })).getByRole('menuitem', { name }))
    }
    // Done.
    await quick(await screen.findByText('Bump serde'), 'Done')
    expect(api.callsOf('dismiss')).toEqual([{ op: 'dismiss', id: 5 }])
    expect(screen.queryByRole('menu')).not.toBeInTheDocument()

    // Ask or reply: the card's reply box opens.
    const staged = screen.getByText(staging.title)
    await quick(staged, 'Ask or reply…')
    expect(await screen.findByTestId('replying')).toHaveTextContent(staging.title)
    await user.click(screen.getByRole('button', { name: 'Stop replying' }))

    // Later, at one of the usual times.
    await quick(staged, 'Tomorrow at 9:00')
    const [later] = api.callsOf('later')
    expect(later).toMatchObject({ op: 'later', id: staging.id })
    expect(new Date((later as { until: string }).until).getHours()).toBe(9)

    // Not needed, saying why.
    await quick(staged, 'Not needed…')
    await user.type(screen.getByLabelText('Not needed'), 'already done{Enter}')
    expect(api.callsOf('dismiss').at(-1)).toEqual({ op: 'dismiss', id: staging.id, why: 'already done' })
    expect(api.callsOf('say')).toEqual([])

    // A decision: later, and its own chat to ask in.
    const decision = screen.getByText('Squash or merge PR #42?')
    await quick(decision, 'In 1 hour')
    expect(api.callsOf('later_decision')).toMatchObject([{ op: 'later_decision', id: 1 }])
    await user.pointer({ keys: '[MouseRight]', target: decision })
    const menu = screen.getByRole('menu', { name: 'Card' })
    expect(within(menu).queryByRole('menuitem', { name: 'Done' })).toBeNull()
    await user.click(within(menu).getByRole('menuitem', { name: 'Ask about it…' }))
    expect(api.tracked('read')).toContainEqual(expect.objectContaining({ kind: 'chat', via: 'mouse' }))
  })

  test('right-click a card to move it to another project, or rename its project', async () => {
    const { api, user } = await open()
    api.brief({ cards: [fromSlack, { ...serde, project: 'lenstica' }] })
    const card = await screen.findByText('Hassan: Anass plans to promote the queue cutover')
    await user.pointer({ keys: '[MouseRight]', target: card })
    const menu = screen.getByRole('menu', { name: 'Card' })
    await user.click(within(menu).getByRole('menuitem', { name: 'lenstica' }))
    expect(api.callsOf('move_card')).toEqual([{ op: 'move_card', id: 28, project: 'lenstica' }])
    expect(screen.queryByRole('menu')).not.toBeInTheDocument()

    await user.pointer({ keys: '[MouseRight]', target: card })
    await user.click(screen.getByRole('menuitem', { name: 'Rename “monorepo”…' }))
    const name = screen.getByLabelText('Rename monorepo')
    expect(name).toHaveValue('monorepo')
    await user.clear(name)
    await user.type(name, 'ampy{Enter}')
    expect(api.callsOf('rename_project')).toEqual([{ op: 'rename_project', from: 'monorepo', to: 'ampy' }])
    // Typing there never went to Pico.
    expect(api.callsOf('say')).toEqual([])

    // Escape closes it without doing anything.
    await user.pointer({ keys: '[MouseRight]', target: card })
    await user.keyboard('{Escape}')
    expect(screen.queryByRole('menu')).not.toBeInTheDocument()
    expect(api.tracked('card_menu')).toHaveLength(3)
  })

  test("a card shows its project inside its space, and Slack only as where it came from", async () => {
    const { api, user } = await open()
    const said = 'Hey Oleks, [github.com/AmplifiedIndustries/monorepo/issues/26050](https://github.com/AmplifiedIndustries/monorepo/issues/26050) got reported'
    api.brief({
      cards: [
        {
          ...fromSlack,
          space: 'Amplified',
          reply: {
            via: 'slack',
            to: 'Adil',
            place: 'DM',
            said,
            draft: 'On it',
            url: SLACK,
            channel: 'D1',
            thread_ts: null,
            sent_at: null,
          },
        },
        note(29, 'Anna: lunch at 1?', { project: null, space: 'Amplified' }),
      ],
    })
    expect(await screen.findByLabelText('Amplified › monorepo')).toHaveTextContent('Amplified›monorepo')
    expect(screen.getByLabelText('Amplified')).toHaveTextContent(/^\s*Amplified\s*$/)
    // The message's link is a link, not markdown.
    const card = screen.getByText('Hassan: Anass plans to promote the queue cutover').closest('[data-testid="card"]') as HTMLElement
    expect(card).not.toHaveTextContent('](')
    expect(within(card).getByRole('link', { name: /26050/ })).toBeInTheDocument()

    // Say what the project is part of, from the card's menu.
    await user.pointer({ keys: '[MouseRight]', target: card })
    await user.click(screen.getByRole('menuitem', { name: '“monorepo” is part of Amplified…' }))
    const space = screen.getByLabelText('What monorepo is part of')
    expect(space).toHaveValue('Amplified')
    await user.clear(space)
    await user.type(space, 'Amplified Industries{Enter}')
    expect(api.callsOf('set_space')).toEqual([{ op: 'set_space', project: 'monorepo', space: 'Amplified Industries' }])
  })
})

test('the prompt has a Send button for whoever would rather click than press Return', async () => {
  const { api, user } = await open()
  api.brief({})
  const send = await screen.findByRole('button', { name: 'Send' })
  expect(send).toBeDisabled()
  await user.click(prompt())
  await user.keyboard('status of lenstica?')
  await user.click(send)
  expect(api.callsOf('say')).toEqual([{ op: 'say', text: 'status of lenstica?' }])
  await waitFor(() => expect(send).toBeDisabled())
})

test('an expired sign-in is renewed from its card in one tap', async () => {
  const { api, host, user } = await open()
  const expired = note(40, 'AWS sign-in expired: amplified', {
    tone: 'alert',
    project: 'aws',
    actions: [
      { label: 'Sign in again', detail: 'Opens your browser to sign in', url: 'pico://renew/aws/amplified' },
    ],
  })
  api.brief({ cards: [expired] })
  await user.click(await screen.findByText('AWS sign-in expired: amplified'))
  await user.click(within(cards()[0]!).getAllByRole('button', { name: /Sign in again/ })[0]!)
  expect(api.callsOf('renew')).toEqual([{ op: 'renew', kind: 'aws', profile: 'amplified' }])
  expect(host.opened).toEqual([]) // not a page to open
})

describe('handing work over, putting things off', () => {
  const handed = note(30, 'Adil: turbine meter flowrate data issue', {
    project: 'monorepo',
    reply: {
      via: 'slack',
      to: 'Adil',
      place: 'DM',
      said: 'Could infra investigate #26050 please',
      draft: 'On it, looking into it now',
      url: null,
      channel: 'D1',
      thread_ts: null,
      sent_at: null,
    },
    actions: [
      { label: 'Look into it', detail: 'the cause, and who owns it', instructions: 'Find the cause of #26050 and who owns it.' },
      { label: 'Assign it to Anass', instructions: 'Assign #26050 to Anass.' },
    ],
  })
  const options = () => within(screen.getByRole('list', { name: 'Options' }))

  test('someone hands you a problem: send the short reply and start looking into it in one tap', async () => {
    const { api, user } = await open()
    api.brief({ cards: [handed] })
    await user.click(await screen.findByText('Adil: turbine meter flowrate data issue'))
    const both = options().getByRole('button', { name: /^Send and look into it/ })
    expect(both).toHaveTextContent('“On it, looking into it now” to Adil, then start it')
    await user.click(both)
    expect(api.calls.filter((c) => c.op === 'act' || c.op === 'send').map((c) => c.op)).toEqual(['act', 'send'])
    expect(api.callsOf('act')).toEqual([{ op: 'act', id: 30, index: 0 }])
  })

  test('tick several of a card’s options and do them together, sending last', async () => {
    const { api, user } = await open()
    api.brief({ cards: [handed] })
    await user.click(await screen.findByText('Adil: turbine meter flowrate data issue'))
    expect(options().queryByRole('button', { name: /^Do / })).not.toBeInTheDocument()
    await user.click(options().getByRole('checkbox', { name: 'Pick “Send”' }))
    await user.click(options().getByRole('checkbox', { name: 'Pick “Assign it to Anass”' }))
    expect(options().getByRole('checkbox', { name: 'Pick “Send”' })).toHaveAttribute('aria-checked', 'true')
    await user.click(options().getByRole('button', { name: 'Do these 2' }))
    expect(api.calls.filter((c) => c.op === 'act' || c.op === 'send')).toEqual([
      { op: 'act', id: 30, index: 1 },
      { op: 'send', id: 30, text: 'On it, looking into it now' },
    ])
  })

  test('Done; or have it come back later; or put it away as not needed, saying why', async () => {
    const { api, user } = await open()
    api.brief({ cards: [handed, { ...serde }] })
    await user.click(await screen.findByText('Adil: turbine meter flowrate data issue'))
    await user.click(options().getByRole('button', { name: /Later, or not needed…/ }))
    const menu = () => within(screen.getByRole('group', { name: 'Later, or not needed' }))
    // Later: it folds away until then.
    await user.click(menu().getByRole('button', { name: 'Tomorrow at 9:00' }))
    const [put] = api.callsOf('later')
    const until = new Date((put as { until: string }).until)
    expect([until.getHours(), until.getMinutes(), until.getDate()]).toEqual([9, 0, new Date(Date.now() + 86_400_000).getDate()])
    expect(screen.queryByRole('group', { name: 'Dismiss' })).not.toBeInTheDocument()

    // Finished work: Done comes first, starred.
    await user.click(await screen.findByText('Bump serde'))
    const first = options().getAllByRole('button')[0]!
    expect(first).toHaveTextContent(/^Done/)
    expect(first).toHaveTextContent('(recommended)')

    // Not needed, and why: Pico learns from it.
    await user.click(options().getByRole('button', { name: /Later, or not needed…/ }))
    await user.click(menu().getByRole('button', { name: 'Say why…' }))
    await user.type(menu().getByRole('textbox', { name: "Why it's not needed" }), 'already done by hand{Enter}')
    expect(api.callsOf('dismiss')).toEqual([{ op: 'dismiss', id: 5, why: 'already done by hand' }])
  })

  test('what comes back later is listed; bring it back now, or call scheduled work off', async () => {
    const { api, user } = await open()
    api.brief({
      cards: [serde],
      later: [
        { key: 'c30', title: 'Adil: turbine meter flowrate data issue', at: new Date(Date.now() + 86_400_000).toISOString(), waiting_for: null },
        { key: 's2', title: 'Tell me what Anass said', at: null, waiting_for: 'a Slack message from Anass in #on-call' },
      ],
    })
    const later = within(await screen.findByRole('region', { name: 'Later' }))
    expect(later.getByText('when a Slack message from Anass in #on-call arrives')).toBeInTheDocument()
    expect(later.getByText(/^tomorrow at/)).toBeInTheDocument()
    await user.click(later.getByRole('button', { name: 'Bring back “Adil: turbine meter flowrate data issue” now' }))
    await user.click(later.getByRole('button', { name: 'Call off “Tell me what Anass said”' }))
    expect(api.callsOf('cancel_later').map((c) => (c as { key: string }).key)).toEqual(['c30', 's2'])
  })
})

test('a failing check says how to fix it, with its command as code', async () => {
  const { api, user } = await open()
  api.brief({
    cards: [
      note(50, 'Diagnose slow internet on OpenVPN', {
        tone: 'done',
        checks: [
          { name: 'DNS via the Mac’s own resolver', status: 'pass', summary: '14–21 ms per lookup' },
          {
            name: 'Private names',
            status: 'fail',
            summary: "watchtower and *.internal don't resolve",
            fix: 'Run `sudo scutil --dns` after adding /etc/resolver/internal (the step below does it)',
          },
        ],
      }),
    ],
  })
  await user.click(await screen.findByText('Diagnose slow internet on OpenVPN'))
  await user.click(screen.getByRole('button', { name: /Checks/ }))
  const checks = within(await screen.findByRole('dialog')).getByRole('list', { name: 'Checks' })
  const fix = within(checks).getByText(/after adding/)
  expect(fix.closest('.fix')).toHaveTextContent('Run sudo scutil --dns after adding /etc/resolver/internal')
  expect(within(checks).getByText('sudo scutil --dns').tagName).toBe('CODE')
})

test('a task named in a card is a pill: open it for what it did, how it went, and its thread', async () => {
  const { api, user } = await open()
  const vpn = task(24, 'Diagnose slow internet on OpenVPN', { status: 'done', situation_id: 9, summary: 'Fixed the hourly drop on this Mac' })
  const fix = task(31, 'Fix watchtower not resolving on VPN', { situation_id: 9 })
  api.brief({
    cards: [note(51, 'Fix watchtower not resolving on VPN', { body: 'Before t24, the VPN sent all DNS to 10.0.0.2.' })],
    done: [vpn],
    in_progress: [fix],
  })
  const pill = await screen.findByRole('button', { name: 'Diagnose slow internet on OpenVPN, done' })
  expect(pill.closest('[data-testid="card"]')).not.toHaveTextContent('t24')
  await user.click(pill)
  const pop = (await screen.findByText('Fixed the hourly drop on this Mac')).closest('.task-pop') as HTMLElement
  expect(pop).toHaveTextContent('done · ')
  expect([...pop.querySelectorAll('li')].map((li) => li.textContent?.trim())).toEqual([
    'Diagnose slow internet on OpenVPN',
    'Fix watchtower not resolving on VPN',
  ])
})

test('history: find something by its words, project or what became of it', async () => {
  const { api, user } = await open()
  api.brief({})
  api.handled = [
    { key: 'c30', title: 'Watch CI and mark ready', project: 'monorepo', outcome: 'Went on its own: PR #26442 merged', at: NOW },
    { key: 'd12', title: 'Roll the fix out to all VPN users?', project: 'vpn', outcome: 'Chose “roll out”', at: NOW },
  ]
  await user.click(await screen.findByRole('button', { name: /^history/ }))
  await screen.findAllByTestId('handled')
  await user.type(screen.getByRole('searchbox', { name: 'Find in history' }), 'vpn roll{Enter}')
  expect(screen.getAllByTestId('handled').map((r) => r.textContent)).toEqual([expect.stringContaining('Roll the fix out')])
  expect(api.callsOf('say')).toEqual([]) // typing there is the search, not a message
  await user.type(screen.getByRole('searchbox', { name: 'Find in history' }), ' nothing like it')
  expect(screen.getByText(/Nothing you handled matches/)).toBeInTheDocument()
})

test('history: what you handled and how, by day', async () => {
  const { api, user } = await open()
  api.brief({})
  api.handled = [
    { key: 'c30', title: 'Watch CI and mark ready', project: 'monorepo', outcome: 'Went on its own: PR #26442 merged', at: NOW },
    { key: 'c28', title: 'Adil: turbine meter flowrate data issue', project: 'monorepo', outcome: 'Sent to Adil', at: NOW },
    { key: 'd12', title: 'Roll the fix out to all VPN users?', project: null, outcome: 'Chose “roll out”', at: NOW },
  ]
  await user.click(await screen.findByRole('button', { name: /^history/ }))
  const rows = await screen.findAllByTestId('handled')
  expect(rows.map((r) => r.textContent?.replace(/\s+/g, ' ').trim())).toEqual([
    expect.stringMatching(/^Watch CI and mark ready Went on its own: PR #26442 merged monorepo/),
    expect.stringMatching(/^Adil: turbine meter flowrate data issue Sent to Adil monorepo/),
    expect.stringMatching(/^Roll the fix out to all VPN users\? Chose “roll out”/),
  ])
  expect(screen.getByRole('button', { name: /^history/ })).toHaveAttribute('title', 'What you handled, and how (Tab switches views)')
})

test('history: an entry opens in full: its checks, details, what it made, and what the work did', async () => {
  const { api, user } = await open()
  api.brief({})
  api.handled = [{ key: 'c30', title: 'Fix flaky test', project: 'ingest', outcome: 'Done', at: NOW }]
  api.files['/work/t3/notes.md'] = '# What changed'
  api.details['c30'] = {
    item: api.handled[0]!,
    card: note(30, 'Fix flaky test', {
      body: 'Added a retry around the flaky connect.',
      facts: [{ label: 'flaky runs', value: '0 of 50', tone: 'ok' }],
      checks: [{ name: 'tests', status: 'pass', summary: 'cargo test: ok' }],
      artifacts: [{ title: 'Notes', path: '/work/t3/notes.md' }],
    }),
    decision: null,
    task_id: 3,
    steps: ['tool Bash $ cargo test', 'turn ended: done'],
  }
  await user.click(await screen.findByRole('button', { name: /^history/ }))
  await user.click(await screen.findByRole('button', { name: /Fix flaky test/ }))
  const reader = await screen.findByRole('dialog')
  expect(await within(reader).findByText('Added a retry around the flaky connect.')).toBeInTheDocument()
  expect(reader).toHaveTextContent('Done')
  expect(reader).toHaveTextContent('0 of 50')
  expect(reader).toHaveTextContent('cargo test: ok')
  expect(reader).toHaveTextContent('tool Bash $ cargo test')
  // What it made opens from there.
  await user.click(within(reader).getByRole('button', { name: 'Notes' }))
  expect(await within(await screen.findByRole('dialog')).findByText('What changed')).toBeInTheDocument()
})

describe('one card after another', () => {
  test('a second ⌘1 right after the first is for the card that went, not the one that opened', async () => {
    const api = new FakeApi()
    const pico = new Pico(api, new FakeHost(), { retryDelays: [0], stepGuard: 60_000 })
    following = new AbortController()
    void pico.follow(following.signal)
    await waitFor(() => expect(api.streams).toHaveLength(1))
    api.brief({ needs_you: [squash, rmrf] })
    await waitFor(() => expect(pico.items).toHaveLength(2))
    pico.setDisplay({ openNext: true }, 'mouse')
    pico.select(1)
    await pico.choose(1)
    expect(pico.currentItem).toMatchObject({ kind: 'decision', decision: { decision_id: 2 } })
    await pico.choose(1)
    expect(api.callsOf('answer')).toEqual([{ op: 'answer', id: 1, req: { answer: 'squash' } }])
  })

  test('closed, a decision has its one line; open, the suggestion says why', async () => {
    const api = new FakeApi()
    const pico = new Pico(api, new FakeHost(), { retryDelays: [0], stepGuard: 0 })
    following = new AbortController()
    void pico.follow(following.signal)
    render(Panel, { props: { pico, desktop: true, openUrl: () => {}, onShown: () => () => {}, onSettings: () => () => {} } })
    await waitFor(() => expect(api.streams).toHaveLength(1))
    const laid = card(7, 'Ship the hotfix now?', ['ship', 'wait'], {
      context: 'Checkout fails for 2% of users since 14:02.',
      recommendation: 'ship',
      recommendation_reason: 'the fix is one line and tested',
      choices: [
        { option: 'ship', does: 'Deploys v1.4.2 to production', pros: [], cons: [], one_way: false },
        { option: 'wait', does: 'Holds it for the morning release', pros: [], cons: [], one_way: false },
      ],
    })
    api.brief({ needs_you: [laid, rmrf] })
    const [first, second] = await screen.findAllByTestId('card')
    expect(first).toHaveTextContent('Checkout fails for 2% of users since 14:02.')
    expect(second).toHaveTextContent('rm -rf target')
    await userEvent.setup().click(screen.getByText('Ship the hotfix now?'))
    const options = within(first!).getByRole('list', { name: 'Options' })
    expect(within(options).getAllByRole('button')[0]).toHaveTextContent('Deploys v1.4.2 to production')
    expect(within(options).getAllByRole('button')[0]).toHaveTextContent('the fix is one line and tested')
  })
})

describe('task chips', () => {
  test('each state has its own mark: paused is not running, blocked is not failed', async () => {
    const { default: TaskChips } = await import('./components/TaskChips.svelte')
    const statuses = ['running', 'idle', 'queued', 'awaiting_decision', 'blocked', 'failed', 'done', 'stopped'] as const
    render(TaskChips, { props: { tasks: statuses.map((status, i) => task(i + 1, status, { status })), onopen: () => {} } })
    const cls = (title: string) => screen.getByText(title).closest('button')!.className.split(' ').find((c) => c !== 'chip' && !c.startsWith('svelte'))
    expect(statuses.map(cls)).toEqual(['working', 'paused', 'paused', 'asking', 'blocked', 'failed', 'done', 'stopped'])
  })
})

describe('a task row', () => {
  test('says where it works (the repo, its branch) and, at work, for how long', async () => {
    const { default: TaskRow } = await import('./components/TaskRow.svelte')
    const started = new Date(Date.parse(NOW) - 25 * 60_000).toISOString()
    render(TaskRow, {
      props: { task: task(84, 'Fix the login', { started_at: started, branch: 'pico/t84-fix-the-login' }), now: Date.parse(NOW), onopen: () => {} },
    })
    expect(screen.getByTestId('task')).toHaveTextContent('app · pico/t84-fix-the-login · for 25m')
  })
})

describe('a task, opened', () => {
  test('a task row or a request\'s chip opens it: where it is, what it says, its steps so far', async () => {
    const { api, user } = await open()
    const started = new Date(Date.now() - 12 * 60_000).toISOString()
    api.steps[7] = ['$ cargo test', 'edit src/lib.rs']
    api.brief({ in_progress: [task(7, 'Fix the flaky test', { summary: 'rerunning the suite', started_at: started, branch: 'pico/t7-flaky' })] })
    await user.keyboard('{Tab}') // the tasks
    await user.click(await screen.findByText('Fix the flaky test'))
    const reader = await screen.findByRole('dialog')
    expect(reader).toHaveTextContent('running · app · pico/t7-flaky · for 12m')
    expect(reader).toHaveTextContent('rerunning the suite')
    expect(await within(reader).findByText(/cargo test/)).toBeInTheDocument()
  })
})

describe('new, on every device', () => {
  test('a card opened on another device is not new here; opening one here tells the others', async () => {
    const { api, user } = await open()
    api.brief({ cards: [serde] }) // up before the panel first ran: opened
    await screen.findByText('Bump serde')
    api.brief({ cards: [serde, staging], opened: ['c6'] })
    await screen.findByText('Migrate staging: blocked')
    const isNew = () => cards().map((c) => within(c).queryByLabelText('new') !== null)
    expect(isNew()).toEqual([false, false]) // staging was opened on the phone
    api.brief({ needs_you: [squash], cards: [serde, staging], opened: ['c6'] })
    await screen.findByText('Squash or merge PR #42?')
    await user.click(screen.getByText('Squash or merge PR #42?'))
    expect(api.openedKeys).toEqual(['d1'])
  })
})

describe('a source Pico can\'t reach', () => {
  test('is said over the cards, with the way to Settings, so an empty list means nothing\'s waiting', async () => {
    const { api, pico, user } = await open()
    api.brief({ sources_down: [{ source: 'Slack', problem: 'Slack rejected the app token (invalid_auth)' }] })
    const said = await screen.findByText(/Slack can't be reached: Slack rejected the app token/)
    await user.click(within(said.closest('.banner') as HTMLElement).getByRole('button', { name: 'Settings' }))
    expect(pico.view).toBe('settings')
    api.brief({})
    await waitFor(() => expect(screen.queryByText(/Slack can't be reached/)).not.toBeInTheDocument())
  })
})

describe('threads', () => {
  /** You asked; the work asked a decision (answered), then put up a card that's still up. */
  const flaky = {
    summary: {
      key: 'm1',
      title: 'Fix flaky test',
      project: 'ingest',
      state: 'needs_you' as const,
      from: 'you' as const,
      with: null,
      latest: 'Fix flaky test',
      started_at: NOW,
      updated_at: NOW,
      open: ['c5'],
      tasks: [3],
    },
    entries: [
      { type: 'you' as const, key: 'm1', at: NOW, text: 'fix the flaky test' },
      { type: 'task' as const, at: NOW, task_id: 3, title: 'Fix flaky test', status: 'done' as const, summary: 'Added a retry' },
      { type: 'pico' as const, at: NOW, text: 'On it.' },
      { type: 'card' as const, key: 'd1', at: NOW, title: 'Retry or skip?', outcome: 'Chose “retry”' },
      { type: 'card' as const, key: 'c5', at: NOW, title: 'Fix flaky test', outcome: null },
    ],
  }
  const lunch = {
    summary: {
      ...flaky.summary,
      key: 'm9',
      title: 'Nadir: lunch?',
      state: 'done' as const,
      from: 'slack' as const,
      with: 'Nadir',
      latest: 'Nadir: lunch?: Sent to Nadir',
      open: [],
      tasks: [],
    },
    entries: [{ type: 'slack' as const, key: 'm9', at: NOW, from: 'Nadir', place: 'DM', text: 'lunch?', url: null }],
  }

  test('an open card shows what came before it in its thread, in either layout', async () => {
    const { api, user } = await open()
    api.threadList = [flaky]
    api.brief({ cards: [note(5, 'Fix flaky test', { body: 'Added a retry' })] })
    await user.click(within((await screen.findAllByTestId('card'))[0]!).getByText('Fix flaky test'))
    const earlier = await screen.findByRole('region', { name: 'Earlier in this thread' })
    const lines = within(earlier).getAllByTestId('thread-entry').map((e) => e.textContent?.replace(/\s+/g, ' ').trim())
    // The last few before it; Pico's "On it." isn't one.
    expect(lines).toEqual([
      expect.stringMatching(/^You fix the flaky test/),
      expect.stringMatching(/^Fix flaky test Added a retry/),
      expect.stringMatching(/^Retry or skip\? Chose “retry”/),
    ])
    await user.click(within(earlier).getByRole('button', { name: /Open thread/ }))
    const reader = await screen.findByRole('dialog')
    expect(within(reader).getAllByTestId('thread-entry')).toHaveLength(5)
    expect(reader).toHaveTextContent('this one')
  })

  test('Now and Threads: a layout of its own, kept on this device', async () => {
    const { api, pico, user } = await open()
    api.brief({ cards: [serde], in_progress: [task(1, 'Fix flaky ingest test')] })
    await screen.findByText('Bump serde')
    expect(screen.queryByTestId('working')).not.toBeInTheDocument()
    pico.setLayout('threads', 'mouse')
    expect(localStorage.getItem('pico.layout')).toBe('threads')
    const pressed = () => screen.getByRole('navigation', { name: 'Views' }).querySelector('[aria-pressed="true"]')?.textContent
    const views = () => [...screen.getByRole('navigation', { name: 'Views' }).querySelectorAll('button')].map((b) => b.dataset.view)
    await waitFor(() => expect(views()).toEqual(['cards', 'threads']))
    expect(pressed()).toMatch(/^now/)
    // Now: the work going on, in a line over the cards.
    expect(screen.getByTestId('working')).toHaveTextContent('1 working Fix flaky ingest test')
    await user.keyboard('{Tab}')
    expect(pressed()).toMatch(/^threads/)
    await user.keyboard('{Tab}')
    expect(pressed()).toMatch(/^now/)
    await user.click(screen.getByTestId('working'))
    expect(pressed()).toMatch(/^threads/)
    expect(screen.getByRole('radio', { name: /^Working/ })).toHaveAttribute('aria-checked', 'true')

    // Back to tabs: a view it doesn't have goes back to the cards.
    pico.setLayout('tabs', 'mouse')
    await waitFor(() => expect(views()).toEqual(['cards', 'tasks', 'history', 'chat']))
    expect(pressed()).toMatch(/^inbox/)
  })

  test('In that layout threads load ahead of time; until they have, the list says so', async () => {
    const { api, pico, user } = await open()
    let release = () => {}
    const asked = vi.spyOn(api, 'threads').mockImplementation(
      () => new Promise((done) => (release = () => done([flaky]))),
    )
    pico.setLayout('threads', 'mouse')
    api.brief({ cards: [] })
    await waitFor(() => expect(asked).toHaveBeenCalled())
    await user.click(screen.getByRole('button', { name: /^threads/ }))
    expect(await screen.findByText(/loading threads/)).toBeInTheDocument()
    release()
    expect(await screen.findAllByTestId('thread')).toHaveLength(1)
  })

  test('Threads lists them, filtered and found; one opens in full, and a card up in it opens where it is', async () => {
    const { api, pico, user } = await open()
    pico.setLayout('threads', 'mouse')
    api.threadList = [flaky, lunch]
    api.brief({ cards: [note(5, 'Fix flaky test', { body: 'Added a retry' })] })
    await screen.findAllByTestId('card')
    await user.click(screen.getByRole('button', { name: /^threads/ }))
    const rows = async () => (await screen.findAllByTestId('thread')).map((r) => r.textContent?.replace(/\s+/g, ' ').trim())
    expect(await rows()).toEqual([expect.stringMatching(/^Fix flaky test Fix flaky test ingest/), expect.stringMatching(/^Nadir: lunch\?/)])
    await user.click(screen.getByRole('radio', { name: /^Needs you/ }))
    expect(await rows()).toHaveLength(1)
    await user.click(screen.getByRole('radio', { name: 'From others' }))
    expect(await rows()).toEqual([expect.stringMatching(/^Nadir: lunch\?/)])
    await user.click(screen.getByRole('radio', { name: 'All' }))
    await user.type(screen.getByRole('searchbox', { name: 'Find a thread' }), 'flaky')
    expect(await rows()).toHaveLength(1)

    await user.click(screen.getByRole('button', { name: 'Fix flaky test, needs you' }))
    const reader = await screen.findByRole('dialog')
    expect(within(reader).getAllByTestId('thread-entry')).toHaveLength(5)
    await user.click(within(reader).getByRole('button', { name: /Fix flaky test up now/ }))
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
    await waitFor(() => expect(cards()[0]).toHaveAttribute('aria-selected', 'true'))
  })
})
