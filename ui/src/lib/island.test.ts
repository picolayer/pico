import { render, screen, waitFor, within } from '@testing-library/svelte'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, test, vi } from 'vitest'
import { FakeApi, FakeHost, FakeIsland, brief, card, note, task } from '../test/fakes'
import Island from './components/Island.svelte'
import { CLEAR, EAR, EDGE, OPEN_WIDTH, earWidth, ears, hotArea, shape } from './island'
import { Pico } from './pico.svelte'

const NOTCH = { width: 184, height: 32, real: true }
const QUIET = { running: 0, waiting: 0, decisions: 0, urgent: false }

describe('its shape', () => {
  test('closed it is the notch, with ears when something is going on; it grows to peek and open', () => {
    expect(shape('closed', NOTCH, QUIET, 0, 720)).toEqual({ w: 184, h: 32, r: 16 })
    const busy = { ...QUIET, running: 2 }
    expect(shape('closed', NOTCH, busy, 0, 720).w).toBe(184 + EAR * 2)
    expect(shape('peek', NOTCH, busy, 0, 720)).toMatchObject({ w: 440, h: 82 })
    // Open: the panel's width, as tall as it is (never past the window).
    expect(shape('open', NOTCH, busy, 300, 720)).toEqual({ w: OPEN_WIDTH, h: 332, r: 24 })
    expect(shape('open', NOTCH, busy, 2000, 720).h).toBe(708)
    // A pill where there's no notch.
    expect(shape('closed', { width: 190, height: 24, real: false }, QUIET, 0, 720)).toEqual({ w: 190, h: 24, r: 12 })
    // Pico beside the notch with something to show (just done, say): the ears are out.
    expect(shape('closed', NOTCH, QUIET, 0, 720, true).w).toBe(184 + EAR * 2)
  })

  test('its ears are as wide as the wider one needs, clear of the notch', () => {
    // Pico and a count (31.2 wide) and a count and its point (20): both ears fit Pico's.
    const ear = earWidth(31.2, 20)
    expect(ear).toBe(32 + EDGE + CLEAR)
    expect(shape('closed', NOTCH, { ...QUIET, running: 1 }, 0, 720, true, ear).w).toBe(184 + ear * 2)
    // Never narrower than they were; nothing measured (no layout), the same.
    expect(earWidth(4, 0)).toBe(EAR)
    expect(earWidth(0, 0)).toBe(EAR)
  })

  test('the pointer opens it over the island, a little generously, centred in the window', () => {
    expect(hotArea({ w: 184, h: 32, r: 10 }, 760)).toEqual({ x: 282, y: 0, w: 196, h: 38 })
  })

  test('the ears say what is running and what needs you, and whether any of it is urgent', () => {
    const b = brief({
      in_progress: [task(1, 'Fix CI')],
      needs_you: [card(2, 'Merge?', ['yes', 'no'])],
      cards: [note(3, 'Prod is down', { tone: 'alert', priority: 'P0' })],
    })
    expect(ears(b, 2)).toEqual({ running: 1, waiting: 2, decisions: 1, urgent: true })
    expect(ears(brief(), 0)).toEqual(QUIET)
    // Running is work going on now: not work paused between turns, waiting for usage, or on you.
    const paused = brief({
      in_progress: [
        task(1, 'Watch CI', { status: 'idle' }),
        task(2, 'Ship it', { status: 'queued' }),
        task(3, 'Asks you', { status: 'awaiting_decision' }),
        task(4, 'Fix CI'),
      ],
    })
    expect(ears(paused, 0).running).toBe(1)
  })
})

describe('in the notch', () => {
  let following: AbortController | undefined
  afterEach(() => {
    following?.abort()
    vi.useRealTimers()
    localStorage.clear()
  })

  async function open() {
    localStorage.setItem('pico.island.hinted', '1')
    const api = new FakeApi()
    const host = new FakeHost()
    const island = new FakeIsland()
    host.island = island
    const pico = new Pico(api, host, { retryDelays: [0] })
    following = new AbortController()
    void pico.follow(following.signal)
    render(Island, { props: { pico, island, openUrl: (url: string) => host.openUrl(url) } })
    await waitFor(() => expect(api.streams).toHaveLength(1))
    const shell = () => screen.getByTestId('island')
    return { api, host, island, pico, shell, user: userEvent.setup() }
  }

  test('it says it can be shown once, even in a window that draws no frames before it is shown', async () => {
    // A window that's never been on screen draws nothing: no frame ever comes.
    const frames = vi.spyOn(window, 'requestAnimationFrame').mockImplementation(() => 0)
    try {
      const { island } = await open()
      await waitFor(() => expect(island.readies).toBe(1))
    } finally {
      frames.mockRestore()
    }
  })

  test('when a frame comes first, that is when it says so, and only once', async () => {
    const { island } = await open()
    await waitFor(() => expect(island.readies).toBe(1))
    await new Promise((r) => setTimeout(r, 200))
    expect(island.readies).toBe(1)
  })

  test('closed, it shows what is running and what needs you beside the notch', async () => {
    const { api, island, shell } = await open()
    api.brief({
      in_progress: [task(1, 'Fix CI'), task(2, 'Bump deps')],
      needs_you: [card(3, 'Merge PR #42?', ['yes', 'no'])],
      // Good news is worth knowing, but doesn't wait on you.
      cards: [note(4, 'Bumped serde', { tone: 'done' })],
    })
    expect(await screen.findByLabelText('2 running')).toBeInTheDocument()
    // The inbox's count, as its tab says it (work finished too); up before the panel first ran:
    // seen, so nothing new and not lit.
    expect(screen.getByLabelText('2 in the inbox')).toBeInTheDocument()
    const point = (label: string) => screen.getByLabelText(label).nextElementSibling!
    expect(point('2 in the inbox')).toHaveClass('quiet')
    const more = { in_progress: [task(1, 'Fix CI'), task(2, 'Bump deps')], needs_you: [card(3, 'Merge PR #42?', ['yes', 'no']), card(4, 'Ship it?', ['yes', 'no'])] }
    api.brief(more)
    await waitFor(() => expect(point('1 new of 2 in the inbox')).toHaveClass('decision'))
    // Opened on another device: still counted, no longer lit.
    api.brief({ ...more, opened: ['d4'] })
    await waitFor(() => expect(point('2 in the inbox')).toHaveClass('quiet'))
    expect(shell().dataset.mode).toBe('closed')
    // Its clicks are only its own where it is: the notch and its ears.
    await waitFor(() => expect(island.rects.at(-1)).toEqual([hotArea({ w: 184 + EAR * 2, h: 32, r: 10 }, window.innerWidth)]))
    // The panel inside can't be reached while it's closed.
    expect(shell().querySelector('.inside')).toHaveAttribute('aria-hidden', 'true')
    expect(within(shell()).queryByRole('textbox')).toBeNull()
  })

  test('Pico, the mascot, sits beside the notch in its pose, while there is something to show', async () => {
    const { api, pico } = await open()
    api.brief({ in_progress: [task(1, 'Fix CI')] })
    expect(await screen.findByTestId('island-pico')).toHaveAttribute('data-pose', 'working')
    api.brief({ in_progress: [task(1, 'Fix CI')], needs_you: [card(3, 'Merge PR #42?', ['yes', 'no'])] })
    await waitFor(() => expect(screen.getByTestId('island-pico')).toHaveAttribute('data-pose', 'needs'))
    // Nothing going on: the notch alone. Off in Settings: never.
    api.brief({})
    await waitFor(() => expect(screen.queryByTestId('island-pico')).toBeNull())
    pico.setTrayPico(false, 'mouse')
    api.brief({ in_progress: [task(1, 'Fix CI')] })
    expect(await screen.findByLabelText('1 running')).toBeInTheDocument()
    expect(screen.queryByTestId('island-pico')).toBeNull()
  })

  test('the pointer over it opens the list and the prompt; away, it closes again', async () => {
    const { api, island, shell } = await open()
    api.brief({ needs_you: [card(3, 'Merge PR #42?', ['yes', 'no'])] })
    await screen.findByLabelText('1 in the inbox')

    island.point(true)
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
    // Opened by the pointer: Pico comes in front, ready to type, as the hotkey brings it.
    expect(island.taken).toBe(1)
    const inside = shell().querySelector<HTMLElement>('.inside')!
    expect(inside).toHaveAttribute('aria-hidden', 'false')
    expect(within(inside).getByText('Merge PR #42?')).toBeInTheDocument()
    expect(within(inside).getByRole('textbox')).toBeInTheDocument()
    await waitFor(() => expect(island.rects.at(-1)?.[0]?.w).toBe(OPEN_WIDTH + 12))

    island.point(false)
    await waitFor(() => expect(shell().dataset.mode).toBe('closed'))
  })

  test('passing over it on the way somewhere else does not open it', async () => {
    const { island, shell } = await open()
    island.point(true)
    island.point(false)
    await new Promise((r) => setTimeout(r, 150))
    expect(shell().dataset.mode).toBe('closed')
  })

  test('while you are typing in it, it stays open when the pointer leaves; Escape puts it away', async () => {
    const { island, pico, shell, user } = await open()
    island.point(true)
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
    await user.click(within(shell()).getByRole('textbox'))
    await user.keyboard('why is CI red')
    expect(pico.draft).toBe('why is CI red')
    island.point(false)
    await new Promise((r) => setTimeout(r, 400))
    expect(shell().dataset.mode).toBe('open')

    // Escape clears what you typed, then puts it away (and gives the keyboard back).
    await user.keyboard('{Escape}{Escape}')
    await waitFor(() => expect(shell().dataset.mode).toBe('closed'))
    expect(island.released).toBe(1)
  })

  test('choosing in a menu that opened out of it keeps it open; when the menu goes, so does it', async () => {
    const { island, shell, user } = await open()
    island.point(true)
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
    await user.click(within(shell()).getByRole('button', { name: 'Add' }))
    await waitFor(() => expect(document.querySelector('.menu')).not.toBeNull())
    // The pointer goes down onto the menu: outside the island.
    island.point(false)
    await new Promise((r) => setTimeout(r, 400))
    expect(shell().dataset.mode).toBe('open')
    // The menu closes with the pointer still out there: it goes back into the notch.
    await user.keyboard('{Escape}')
    await waitFor(() => expect(document.querySelector('.menu')).toBeNull())
    await waitFor(() => expect(shell().dataset.mode).toBe('closed'), { timeout: 2000 })
  })

  test('closed, it keeps what was open in it, out of sight; opened again, it is as you left it', async () => {
    const { island, pico, shell } = await open()
    island.key()
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
    pico.read({ kind: 'artifact', cardId: 1, index: 0, title: 'Report' }, 'mouse')
    island.blur()
    await waitFor(() => expect(shell().dataset.mode).toBe('closed'))
    expect(pico.reading).not.toBeNull()
    expect(document.documentElement).toHaveClass('island-shut') // the reader hides with it
    island.key()
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
    expect(document.documentElement).not.toHaveClass('island-shut')
    expect(pico.reading).toMatchObject({ kind: 'artifact', title: 'Report' })
  })

  test('the hotkey opens it ready to type; clicking elsewhere closes it', async () => {
    const { island, shell } = await open()
    island.key()
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
    expect(island.taken, 'the hotkey brings it in front itself').toBe(0)
    island.blur()
    await waitFor(() => expect(shell().dataset.mode).toBe('closed'))
  })

  test('set to open on click, pointing at it does nothing until you click', async () => {
    localStorage.setItem('pico.island.opens', 'click')
    const { island, shell, user } = await open()
    island.point(true)
    await new Promise((r) => setTimeout(r, 150))
    expect(shell().dataset.mode).toBe('closed')
    await user.click(shell())
    expect(shell().dataset.mode).toBe('open')
  })

  test('a notification peeks out of the notch for a moment, instead of a banner', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    const { api, shell } = await open()
    api.stream.push({ event: 'notification', data: { priority: 'P1', title: 'Anna: is the deploy safe?', body: 'In DM' } })
    await waitFor(() => expect(shell().dataset.mode).toBe('peek'))
    expect(within(shell()).getByRole('status')).toHaveTextContent('Anna: is the deploy safe? In DM')
    vi.advanceTimersByTime(5100)
    await waitFor(() => expect(shell().dataset.mode).toBe('closed'))
    expect(within(shell()).queryByRole('status')).toBeNull()
  })

  test('while macOS shows the desktops (Mission Control), nothing of it answers', async () => {
    const { api, island, shell, user } = await open()
    island.key()
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
    island.missionControl(true)
    await waitFor(() => expect(shell().dataset.mode).toBe('closed'))

    // Resting on it, clicking it, the hotkey, a notification: nothing opens or peeks, not even
    // for a moment.
    const modes: string[] = []
    const watch = new MutationObserver(() => modes.push(shell().dataset.mode ?? ''))
    watch.observe(shell(), { attributes: true, attributeFilter: ['data-mode'] })
    island.point(true)
    await new Promise((r) => setTimeout(r, 150))
    await user.click(shell())
    island.key()
    api.stream.push({ event: 'notification', data: { priority: 'P1', title: 'Anna: is the deploy safe?', body: 'In DM' } })
    await new Promise((r) => setTimeout(r, 150))
    watch.disconnect()
    expect(modes.filter((m) => m !== 'closed')).toEqual([])
    expect(shell().dataset.mode).toBe('closed')
    expect(island.taken).toBe(0)

    // Gone, the pointer opens it again.
    island.missionControl(false)
    island.point(false)
    island.point(true)
    await waitFor(() => expect(shell().dataset.mode).toBe('open'))
  })

  test('the first time, it says where Pico went', async () => {
    const { shell } = await open()
    expect(shell().dataset.mode).toBe('closed')
    localStorage.clear()
    following?.abort()
    document.body.innerHTML = ''
    const again = new FakeIsland()
    const host = new FakeHost()
    host.island = again
    render(Island, { props: { pico: new Pico(new FakeApi(), host, {}), island: again, openUrl: () => {} } })
    expect(await screen.findByRole('status')).toHaveTextContent('Pico lives here now')
    expect(localStorage.getItem('pico.island.hinted')).toBe('1')
  })
})
