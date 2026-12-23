import { describe, expect, it } from 'vitest'
import { accelerator } from '../src/shared/hotkey'
import {
  SLOW_MS,
  going,
  ids,
  initial,
  label,
  lastHeld,
  openCard,
  pickedRequest,
  reduce,
  rows,
} from '../src/shared/panel'
import {
  type Card,
  EMPTY_VIEW,
  HUB_SETTINGS,
  type Item,
  type Priority,
  type Request,
  TASK_LIMIT,
  type Task,
  VIEW_LIMIT,
  type View,
  apply,
  preview,
  primary,
} from '../src/shared/protocol'
import { messages } from '../src/shared/i18n'
import { ago } from '../src/shared/time'
import { card as aCard, task } from './fixtures'

const en = messages('en')

const req = (seq: number, text: string, at = 0): Request => ({ key: `k${seq}`, seq, text, at })
const asItem = (r: Request): Item => ({ item: 'request', ...r })
const card = (seq: number, kind: Card['kind'], priority: Priority, more: Partial<Card> = {}): Card =>
  aCard({
    seq,
    kind,
    priority,
    title: `card ${seq}`,
    summary: undefined,
    options: kind === 'choice' ? [{ id: 'a', label: 'A' }] : [],
    ...more,
  })
const up = (c: Card) => ({ cursor: c.seq, key: c.key, value: { item: 'card' as const, ...c } })

describe('the view', () => {
  it('keeps newest first, skips what it has, and drops what goes', () => {
    let v: View = EMPTY_VIEW
    v = apply(v, { cursor: 1, key: 'k1', value: asItem(req(1, 'a')) })
    v = apply(v, { cursor: 2, key: 'k2', value: asItem(req(2, 'b')) })
    expect(v.requests.map((r) => r.text)).toEqual(['b', 'a'])
    expect(apply(v, { cursor: 2, key: 'k3', value: asItem(req(3, 'c')) })).toBe(v)
    expect(apply(v, { cursor: 3, key: 'k1', value: null }).requests.map((r) => r.text)).toEqual(['b'])
  })

  it('keeps entities by key, an entity changed replacing what was, the cards untouched', () => {
    let v: View = EMPTY_VIEW
    const pr = (state: 'open' | 'merged'): Item => ({
      item: 'entity',
      key: 'ref:github/acme/app#518',
      type: 'ref',
      kind: 'pull',
      title: 'Retry jobs',
      state,
    })
    v = apply(v, { cursor: 1, key: 'ref:github/acme/app#518', value: pr('open') })
    v = apply(v, {
      cursor: 2,
      key: 'person:ana',
      value: { item: 'entity', key: 'person:ana', type: 'person', name: 'Ana' },
    })
    const cards = v.cards
    v = apply(v, { cursor: 3, key: 'ref:github/acme/app#518', value: pr('merged') })
    expect(v.entities.map((e) => e.key)).toEqual(['person:ana', 'ref:github/acme/app#518'])
    expect(v.entities[1]).toMatchObject({ state: 'merged' })
    expect(v.cards).toBe(cards)
  })

  it(`holds at most ${VIEW_LIMIT}`, () => {
    let v: View = EMPTY_VIEW
    for (let i = 1; i <= VIEW_LIMIT + 5; i++) v = apply(v, { cursor: i, key: `k${i}`, value: asItem(req(i, `${i}`)) })
    expect(v.requests.length).toBe(VIEW_LIMIT)
    expect(v.requests[0].text).toBe(`${VIEW_LIMIT + 5}`)
  })

  it('takes in how Pico works, changed on another device, the rest untouched', () => {
    const before: View = { ...EMPTY_VIEW, cursor: 1, requests: [req(1, 'a')] }
    const after = apply(before, {
      cursor: 2,
      key: 'settings',
      value: { item: 'settings', ...HUB_SETTINGS, hold: { answers: 30 } },
    })
    expect(after.settings).toEqual({ ...HUB_SETTINGS, hold: { answers: 30 } })
    expect(after.requests).toBe(before.requests)
  })

  it('keeps work newest first, and older work only while it goes on', () => {
    let v: View = EMPTY_VIEW
    const put = (t: Task) => (v = apply(v, { cursor: v.cursor + 1, key: t.key, value: { item: 'task', ...t } }))
    put(task({ seq: 1, state: 'asking' }))
    put(task({ seq: 2, state: 'done' }))
    const { requests, cards } = v
    for (let i = 3; i <= TASK_LIMIT + 2; i++) put(task({ seq: i, state: 'done' }))
    expect(v.tasks).toHaveLength(TASK_LIMIT + 1)
    expect(v.tasks[0].key).toBe(`t${TASK_LIMIT + 2}`)
    expect(v.tasks.at(-1)).toMatchObject({ key: 't1', state: 'asking' })
    // Nothing else changed, so nothing else is drawn again.
    expect([v.requests, v.cards]).toEqual([requests, cards])
    expect(v.requests).toBe(requests)
    put(task({ seq: 1, state: 'stopped' }))
    expect(v.tasks).toHaveLength(TASK_LIMIT)
  })
})

describe('the panel', () => {
  const shown = (s: typeof initial, now: number) =>
    rows(s, now).map((r) => (r.kind === 'request' ? [r.text, label(en, r.state, now)] : [r.card.title]))

  it('shows what you send at once as "now", and "sending" only if the hub takes over a second', () => {
    const s = reduce(initial, { type: 'send', text: 'fix the test', at: 1000 })
    expect(shown(s, 1000)).toEqual([['fix the test', 'now']])
    expect(shown(s, 1000 + SLOW_MS + 1)).toEqual([['fix the test', 'sending']])
  })

  it("swaps a send for the hub's request whichever answer comes first", () => {
    let s = reduce(initial, { type: 'send', text: 'a', at: 0 })
    s = reduce(s, { type: 'sent', pending: 1, result: { key: 'k1' } })
    s = reduce(s, { type: 'patch', patch: { cursor: 1, key: 'k1', value: asItem(req(1, 'a')) } })
    expect(s.pending).toEqual([])
    expect(s.view.requests.map((r) => r.text)).toEqual(['a'])

    let t = reduce(initial, { type: 'send', text: 'b', at: 0 })
    t = reduce(t, { type: 'patch', patch: { cursor: 1, key: 'k2', value: asItem(req(2, 'b')) } })
    t = reduce(t, { type: 'sent', pending: 1, result: { key: 'k2' } })
    expect(t.pending).toEqual([])
  })

  it('drops a kept send when the view is loaded again: the hub has it, or lost it', () => {
    let s = reduce(initial, { type: 'send', text: 'a', at: 0 })
    s = reduce(s, { type: 'send', text: 'b', at: 0 })
    s = reduce(s, { type: 'sent', pending: 1, result: { key: 'k1' } })
    s = reduce(s, { type: 'loaded', view: { ...EMPTY_VIEW, cursor: 1, requests: [req(1, 'a')] } })
    expect(s.pending.map((p) => p.text)).toEqual(['b'])
    expect(rows(s, 0).filter((r) => r.kind === 'request' && r.text === 'a')).toHaveLength(1)
  })

  it('says why a send failed', () => {
    let s = reduce(initial, { type: 'send', text: 'a', at: 0 })
    s = reduce(s, { type: 'sent', pending: 1, result: { error: { code: 'unreachable', message: 'fetch failed' } } })
    expect(shown(s, 0)).toEqual([['a', "couldn't send: the hub isn't answering"]])
    // A code Pico has no words for is said in the hub's own.
    s = reduce(s, { type: 'sent', pending: 1, result: { error: { code: 'new_code', message: 'the hub is gone' } } })
    expect(shown(s, 0)).toEqual([['a', "couldn't send: the hub is gone"]])
  })

  it('picks rows with up and down, within the rows there are', () => {
    let s = reduce(initial, {
      type: 'loaded',
      view: { ...EMPTY_VIEW, cursor: 2, requests: [req(2, 'b'), req(1, 'a')] },
    })
    s = reduce(reduce(reduce(s, { type: 'down' }), { type: 'down' }), { type: 'down' })
    expect(s.selected).toBe('k1')
    s = reduce(reduce(s, { type: 'up' }), { type: 'up' })
    expect(s.selected).toBeNull()
  })

  it('says how long ago in the fewest characters', () => {
    const now = 10_000_000_000
    const at = (ms: number) => ago(en, now + ms, now)
    expect([at(-5_000), at(-240_000), at(-7_200_000), at(5_000)]).toEqual(['now', '4m', '2h', 'now'])
  })
})

describe('cards', () => {
  it('show urgent first, then decisions, then the newest, as the hub orders them', () => {
    let v: View = EMPTY_VIEW
    for (const c of [
      card(1, 'note', 'p2'),
      card(2, 'choice', 'p2'),
      card(3, 'note', 'p0'),
      card(4, 'choice', 'p2'),
      card(5, 'note', 'p3'),
    ])
      v = apply(v, up(c))
    expect(v.cards.map((c) => c.key)).toEqual(['c3', 'c4', 'c2', 'c1', 'c5'])
    expect(apply(v, { cursor: 6, key: 'c4', value: null }).cards.map((c) => c.key)).toEqual(['c3', 'c2', 'c1', 'c5'])
  })

  it('come before what you said, and a card arriving above never moves your pick', () => {
    let s = reduce(initial, {
      type: 'loaded',
      view: { ...EMPTY_VIEW, cursor: 2, cards: [card(2, 'note', 'p2')], requests: [req(1, 'a')] },
    })
    expect(rows(s, 0).map((r) => r.id)).toEqual(['c2', 'k1'])
    s = reduce(reduce(s, { type: 'down' }), { type: 'down' })
    expect(s.selected).toBe('k1')
    s = reduce(s, { type: 'patch', patch: up(card(3, 'choice', 'p0')) })
    expect(s.selected).toBe('k1')
    s = reduce(s, { type: 'up' })
    expect(s.selected).toBe('c2')
  })

  it('closed, a card is no longer picked; ↑ or ↓ then picks it again, the keys going on from it', () => {
    const view = {
      ...EMPTY_VIEW,
      cursor: 3,
      cards: [card(3, 'note', 'p1'), card(2, 'note', 'p2'), card(1, 'note', 'p3')],
    }
    let s = reduce(initial, { type: 'loaded', view })
    s = reduce(s, { type: 'open', key: 'c2' })
    s = reduce(s, { type: 'close' })
    expect([s.selected, s.open]).toEqual([null, null])
    expect(reduce(s, { type: 'down' }).selected).toBe('c2')
    expect(reduce(s, { type: 'up' }).selected).toBe('c2')
    expect(reduce(reduce(s, { type: 'down' }), { type: 'down' }).selected).toBe('c1')
    // A click on the open card closes it the same way.
    s = reduce(reduce(s, { type: 'toggle', key: 'c3' }), { type: 'toggle', key: 'c3' })
    expect(s.selected).toBe(null)
    expect(reduce(s, { type: 'down' }).selected).toBe('c3')
  })

  it('open by key, and close once answered or gone; a pick that went keeps its place', () => {
    let s = reduce(initial, {
      type: 'loaded',
      view: {
        ...EMPTY_VIEW,
        cursor: 2,
        cards: [card(2, 'choice', 'p1'), card(1, 'note', 'p2')],
      },
    })
    s = reduce(s, { type: 'open', key: 'c2' })
    expect([s.selected, openCard(s)?.key]).toEqual(['c2', 'c2'])
    const held = { ...card(2, 'choice', 'p1'), state: 'held', answer: { type: 'done' }, until: 5 } as Card
    s = reduce(s, { type: 'patch', patch: { cursor: 3, key: 'c2', value: { item: 'card', ...held } } })
    expect([s.selected, s.open, lastHeld(s)?.key]).toEqual(['c2', null, 'c2'])
    s = reduce(s, { type: 'patch', patch: { cursor: 4, key: 'c2', value: null } })
    expect(s.selected).toBe('c1')
    expect(reduce(s, { type: 'open', key: 'c9' })).toBe(s)
  })

  it('take their suggestion, or a note its Done, by a key; a choice with no suggestion never', () => {
    expect(primary(card(1, 'note', 'p2'))).toEqual({ type: 'done' })
    expect(primary(card(2, 'choice', 'p2', { suggested: 'a' }))).toEqual({ type: 'chose', option: 'a' })
    expect(primary(card(3, 'choice', 'p2'))).toBeNull()
  })
})

describe('what came of what you said', () => {
  const show = (view: Partial<View>) =>
    reduce(initial, {
      type: 'loaded',
      view: { ...EMPTY_VIEW, cursor: 9, ...view },
    })
  const under = (s: typeof initial) => rows(s, 0).flatMap((r) => (r.kind === 'request' ? [r.outcome] : []))

  it('is nothing for what was only kept, and thinking until Pico gets to it', () => {
    const s = show({ requests: [{ ...req(2, 'b'), handling: { type: 'waiting' } }, req(1, 'a')] })
    expect(under(s)).toEqual([null, null])
    const states = rows(s, 0).flatMap((r) => (r.kind === 'request' ? [label(en, r.state, 0)] : []))
    expect(states).toEqual(['Thinking…', 'now'])
  })

  it('is its words back, unless the work it started says as much', () => {
    const handled = (reply: string) => ({ type: 'handled' as const, reply })
    const s = show({
      requests: [
        { ...req(3, 'c'), handling: handled('On it.') },
        { ...req(2, 'b'), handling: handled('On it: the parser first.') },
        { ...req(1, 'a'), handling: handled('On it.') },
      ],
      tasks: [
        task({ seq: 12, request: 'k2' }),
        task({ seq: 11, request: 'k3', title: 'Second' }),
        task({ seq: 10, request: 'k3' }),
      ],
    })
    expect(under(s).map((o) => [o?.reply, o?.work.map((w) => w.task.key)])).toEqual([
      [null, ['t10', 't11']],
      ['On it: the parser first.', ['t12']],
      ['On it.', []],
    ])
  })

  it('has the card its work put up, is found by its work, and says what can be stopped', () => {
    const asks = card(5, 'choice', 'p1', { task: 't2' })
    const s = show({
      requests: [req(1, 'the login page')],
      cards: [asks],
      tasks: [
        task({ seq: 3, title: 'Test it', state: 'done' }),
        task({ seq: 2, title: 'Rewrite the parser', state: 'asking' }),
      ],
    })
    expect(under(s)[0]?.work.map((w) => w.card?.key ?? null)).toEqual(['c5', null])
    const found = reduce(s, { type: 'lens', lens: { find: 'parser' } })
    expect(ids(found)).toEqual(['k1'])
    const picked = pickedRequest({ ...s, selected: 'k1' })
    expect(going(picked?.outcome ?? null).map((t) => t.key)).toEqual(['t2'])
    expect(pickedRequest({ ...s, selected: 'c5' })).toBeNull()
  })
})

describe('long texts', () => {
  it('show and are found by their start, a kept one as much as a whole one', () => {
    const kept = { preview: 'the backfill held the lock', hash: 'ab'.repeat(32), bytes: 90_000 }
    expect([preview('whole'), preview(kept)]).toEqual(['whole', 'the backfill held the lock'])
    const view: View = {
      ...EMPTY_VIEW,
      cursor: 2,
      cards: [card(2, 'note', 'p2', { blocks: [{ type: 'text', text: kept }] })],
      requests: [{ key: 'm1', seq: 1, text: kept, at: 0 }],
    }
    const s = reduce(reduce(initial, { type: 'loaded', view }), { type: 'lens', lens: { find: 'backfill' } })
    expect(rows(s, 0).flatMap((r) => (r.shows ? [r.kind === 'card' ? r.card.key : r.text] : []))).toEqual([
      'c2',
      'the backfill held the lock',
    ])
  })
})

describe('the lens', () => {
  const view: View = {
    ...EMPTY_VIEW,
    cursor: 9,
    cards: [
      card(5, 'choice', 'p0', { title: 'The deploy stopped', at: 500 }),
      card(4, 'note', 'p1', { title: 'PR merged', at: 400, state: 'up', new: false } as Partial<Card>),
      card(3, 'choice', 'p2', { title: 'Pick a name', at: 300 }),
      card(2, 'note', 'p3', { title: 'Usage this week', at: 200, summary: 'resets Monday' }),
    ],
    requests: [req(9, 'check the deploy', 900), req(1, 'fix the flaky test', 100)],
  }
  const loaded = reduce(initial, { type: 'loaded', view })
  const look = (lens: Partial<typeof initial.lens>) => reduce(loaded, { type: 'lens', lens })
  const titles = (s: typeof initial) =>
    rows(s, 0).flatMap((r) => (r.shows ? [r.kind === 'card' ? r.card.title : r.text] : []))

  it('shows everything by priority until told otherwise: cards most urgent first, then what you said', () => {
    expect(titles(loaded)).toEqual([
      'The deploy stopped',
      'PR merged',
      'Pick a name',
      'Usage this week',
      'check the deploy',
      'fix the flaky test',
    ])
  })

  it('finds rows with every word typed, in any case, in what a card says too', () => {
    expect(titles(look({ find: 'DEPLOY' }))).toEqual(['The deploy stopped', 'check the deploy'])
    expect(titles(look({ find: 'deploy check' }))).toEqual(['check the deploy'])
    expect(titles(look({ find: 'monday' }))).toEqual(['Usage this week'])
  })

  it('finds a card by what it says now, and moves with ↓ as it changes (the order is kept between asks)', () => {
    const finding = look({ find: 'renamed' })
    expect(titles(finding)).toEqual([])
    const was = finding.view.cards[0]
    const renamed = reduce(finding, { type: 'patch', patch: up({ ...was, seq: 100, title: 'renamed' }) })
    expect(titles(renamed)).toEqual(['renamed'])
    expect(reduce(renamed, { type: 'down' }).selected).toBe(was.key)
  })

  it('shows only cards not opened yet, unread only', () => {
    expect(titles(look({ unreadOnly: true }))).toEqual(['The deploy stopped', 'Pick a name', 'Usage this week'])
  })

  it('filters by type and by priority, any of the values picked in each, both at once', () => {
    expect(titles(look({ types: ['choice'] }))).toEqual(['The deploy stopped', 'Pick a name'])
    expect(titles(look({ levels: ['p0', 'p1'] }))).toEqual(['The deploy stopped', 'PR merged'])
    expect(titles(look({ types: ['note'], levels: ['p0', 'p1'] }))).toEqual(['PR merged'])
    expect(titles(look({ levels: ['none'] }))).toEqual(['check the deploy', 'fix the flaky test'])
  })

  it('orders newest or oldest first across cards and what you said, and puts unread first if asked', () => {
    expect(titles(look({ ordering: 'newest' }))[0]).toBe('check the deploy')
    expect(titles(look({ ordering: 'oldest' }))).toEqual([
      'fix the flaky test',
      'Usage this week',
      'Pick a name',
      'PR merged',
      'The deploy stopped',
      'check the deploy',
    ])
    expect(titles(look({ ordering: 'newest', unreadFirst: true })).slice(0, 3)).toEqual([
      'The deploy stopped',
      'Pick a name',
      'Usage this week',
    ])
  })

  it('groups by priority or type, each group headed once, in its order', () => {
    const heads = (s: typeof initial) => rows(s, 0).flatMap((r) => (r.heads === null ? [] : [r.heads]))
    expect(heads(look({ grouping: 'priority' }))).toEqual(['p0', 'p1', 'p2', 'p3', 'none'])
    expect(heads(look({ grouping: 'type' }))).toEqual(['choice', 'note', 'request'])
    expect(titles(look({ grouping: 'type', ordering: 'oldest' })).slice(0, 2)).toEqual([
      'Pick a name',
      'The deploy stopped',
    ])
    expect(heads(loaded)).toEqual([])
  })

  it('keeps an unread card opened where it was, unread first, until it closes or another opens', () => {
    const read = (s: typeof initial, key: string) => {
      const c = s.view.cards.find((x) => x.key === key)!
      const patch = {
        cursor: s.view.cursor + 1,
        key,
        value: { item: 'card' as const, ...c, state: 'up' as const, new: false },
      }
      return reduce(s, { type: 'patch', patch })
    }
    let s = look({ unreadFirst: true, ordering: 'newest' })
    expect(titles(s).slice(0, 3)).toEqual(['The deploy stopped', 'Pick a name', 'Usage this week'])
    s = read(reduce(s, { type: 'open', key: 'c3' }), 'c3')
    expect(titles(s).slice(0, 3)).toEqual(['The deploy stopped', 'Pick a name', 'Usage this week'])
    s = reduce(s, { type: 'close' })
    expect(titles(s).slice(0, 3)).toEqual(['The deploy stopped', 'Usage this week', 'check the deploy'])
    // Opening another lets it go too.
    s = read(reduce(s, { type: 'open', key: 'c2' }), 'c2')
    s = reduce(s, { type: 'open', key: 'c4' })
    expect(titles(s).slice(0, 2)).toEqual(['The deploy stopped', 'check the deploy'])
  })

  it('shows an unread card opened with unread only until it closes, and ↓ goes on from where it was', () => {
    let s = look({ unreadOnly: true })
    s = reduce(s, { type: 'open', key: 'c3' })
    const c = s.view.cards.find((x) => x.key === 'c3')!
    s = reduce(s, {
      type: 'patch',
      patch: { cursor: 20, key: 'c3', value: { item: 'card', ...c, state: 'up', new: false } },
    })
    expect(titles(s)).toEqual(['The deploy stopped', 'Pick a name', 'Usage this week'])
    s = reduce(s, { type: 'down' })
    expect([s.selected, s.open]).toEqual(['c2', null])
    expect(titles(s)).toEqual(['The deploy stopped', 'Usage this week'])
  })

  it('moves the pick and closes the card when the lens hides them, and ↓ goes only through what shows', () => {
    let s = reduce(loaded, { type: 'open', key: 'c3' })
    s = reduce(s, { type: 'lens', lens: { types: ['note'] } })
    expect(s.open).toBeNull()
    expect(s.selected).toBe('c2')
    s = reduce(reduce(s, { type: 'down' }), { type: 'down' })
    expect(s.selected).toBe('c2')
    expect(ids(s)).toEqual(['c4', 'c2'])
  })
})

describe('the hotkey', () => {
  it('is written as config.toml has it and registered as Electron wants it', () => {
    expect(accelerator('alt+shift+space')).toBe('Alt+Shift+Space')
    expect(accelerator('cmd+shift+p')).toBe('Command+Shift+P')
    expect(accelerator('ctrl+option+f5')).toBe('Control+Alt+F5')
    expect(() => accelerator('hyper+k')).toThrow(/modifier/)
    expect(() => accelerator('alt+nope')).toThrow(/no key/)
    // Names an object has of its own aren't keys.
    expect(() => accelerator('alt+constructor')).toThrow(/no key/)
    expect(() => accelerator('tostring+k')).toThrow(/modifier/)
    expect(() => accelerator('p')).toThrow(/needs a modifier/)
  })
})
