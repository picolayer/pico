import { describe, expect, it } from 'vitest'
import { accelerator } from '../src/shared/hotkey'
import { SLOW_MS, initial, label, reduce, rows } from '../src/shared/panel'
import { type Request, VIEW_LIMIT, apply } from '../src/shared/protocol'
import { ago } from '../src/shared/time'

const req = (seq: number, text: string, at = 0): Request => ({ key: `k${seq}`, seq, text, at })

describe('the view', () => {
  it('keeps newest first, skips what it has, and drops what goes', () => {
    let v = { cursor: 0, requests: [] as Request[] }
    v = apply(v, { cursor: 1, key: 'k1', value: req(1, 'a') })
    v = apply(v, { cursor: 2, key: 'k2', value: req(2, 'b') })
    expect(v.requests.map((r) => r.text)).toEqual(['b', 'a'])
    expect(apply(v, { cursor: 2, key: 'k3', value: req(3, 'c') })).toBe(v)
    expect(apply(v, { cursor: 3, key: 'k1', value: null }).requests.map((r) => r.text)).toEqual(['b'])
  })

  it(`holds at most ${VIEW_LIMIT}`, () => {
    let v = { cursor: 0, requests: [] as Request[] }
    for (let i = 1; i <= VIEW_LIMIT + 5; i++) v = apply(v, { cursor: i, key: `k${i}`, value: req(i, `${i}`) })
    expect(v.requests.length).toBe(VIEW_LIMIT)
    expect(v.requests[0].text).toBe(`${VIEW_LIMIT + 5}`)
  })
})

describe('the panel', () => {
  const shown = (s: typeof initial, now: number) => rows(s, now).map((r) => [r.text, label(r.state, now)])

  it('shows what you send at once as "now", and "sending" only if the hub takes over a second', () => {
    const s = reduce(initial, { type: 'send', text: 'fix the test', at: 1000 })
    expect(shown(s, 1000)).toEqual([['fix the test', 'now']])
    expect(shown(s, 1000 + SLOW_MS + 1)).toEqual([['fix the test', 'sending']])
  })

  it("swaps a send for the hub's request whichever answer comes first", () => {
    let s = reduce(initial, { type: 'send', text: 'a', at: 0 })
    s = reduce(s, { type: 'sent', pending: 1, result: { key: 'k1' } })
    s = reduce(s, { type: 'patch', patch: { cursor: 1, key: 'k1', value: req(1, 'a') } })
    expect(s.pending).toEqual([])
    expect(s.view.requests.map((r) => r.text)).toEqual(['a'])

    let t = reduce(initial, { type: 'send', text: 'b', at: 0 })
    t = reduce(t, { type: 'patch', patch: { cursor: 1, key: 'k2', value: req(2, 'b') } })
    t = reduce(t, { type: 'sent', pending: 1, result: { key: 'k2' } })
    expect(t.pending).toEqual([])
  })

  it('says why a send failed', () => {
    let s = reduce(initial, { type: 'send', text: 'a', at: 0 })
    s = reduce(s, { type: 'sent', pending: 1, result: { error: 'the hub is gone' } })
    expect(shown(s, 0)).toEqual([['a', "couldn't send: the hub is gone"]])
  })

  it('picks rows with up and down, within the rows there are', () => {
    let s = reduce(initial, { type: 'loaded', view: { cursor: 2, requests: [req(2, 'b'), req(1, 'a')] } })
    s = reduce(reduce(reduce(s, { type: 'down' }), { type: 'down' }), { type: 'down' })
    expect(s.selected).toBe(1)
    s = reduce(reduce(s, { type: 'up' }), { type: 'up' })
    expect(s.selected).toBeNull()
  })

  it('says how long ago in the fewest characters', () => {
    const now = 10_000_000_000
    expect([ago(now - 5_000, now), ago(now - 240_000, now), ago(now - 7_200_000, now), ago(now + 5_000, now)]).toEqual([
      'now',
      '4m',
      '2h',
      'now',
    ])
  })
})

describe('the hotkey', () => {
  it('is written as config.toml has it and registered as Electron wants it', () => {
    expect(accelerator('alt+shift+space')).toBe('Alt+Shift+Space')
    expect(accelerator('cmd+shift+p')).toBe('Command+Shift+P')
    expect(accelerator('ctrl+option+f5')).toBe('Control+Alt+F5')
    expect(() => accelerator('hyper+k')).toThrow(/modifier/)
    expect(() => accelerator('alt+nope')).toThrow(/no key/)
    expect(() => accelerator('p')).toThrow(/needs a modifier/)
  })
})
