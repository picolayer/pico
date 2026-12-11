import { existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { FeedbackStore } from '../src/main/feedback'
import { Telemetry } from '../src/main/telemetry'
import { parse, template } from '../src/shared/config'
import { set } from '../src/shared/edit'

const lines = (path: string) =>
  readFileSync(path, 'utf8')
    .trim()
    .split('\n')
    .map((l) => JSON.parse(l) as Record<string, unknown>)

describe('developer mode in config.toml', () => {
  it('is off at first, and Settings turns it on keeping the comments', () => {
    const start = template('alt+space')
    expect(parse(start).developer.enabled).toBe(false)
    const on = set(start, { kind: 'developerMode', value: true })
    expect(on).toContain('[developer]\n')
    expect(on).toContain('enabled = true')
    expect(parse(on).developer.enabled).toBe(true)
    expect(() => parse('[developer]\nenabled = "yes"\n')).toThrow(/developer.enabled should be a boolean/)
  })
})

describe('telemetry', () => {
  it('logs only while it’s on, a line for each thing, in the order they happened', async () => {
    const path = join(mkdtempSync(join(tmpdir(), 'pico-telemetry-')), 'developer/telemetry.jsonl')
    const t = new Telemetry(path)
    t.record('before')
    await t.flush()
    expect(existsSync(path)).toBe(false)
    t.set(true)
    t.record('key', { key: 'ArrowDown', ms: 12 })
    t.record('card.open', { card: 'c34' })
    await t.flush()
    t.set(false)
    t.record('after')
    await t.flush()
    const events = lines(path)
    expect(events.map((e) => e.event)).toEqual(['key', 'card.open', 'telemetry.stopped'])
    expect(events[0]).toMatchObject({ key: 'ArrowDown', ms: 12 })
    expect(typeof events[0].at).toBe('string')
  })

  it('starts again past its size, keeping the one before beside it', async () => {
    const path = join(mkdtempSync(join(tmpdir(), 'pico-telemetry-')), 'telemetry.jsonl')
    const t = new Telemetry(path, 400)
    t.set(true)
    for (let i = 0; i < 6; i++) {
      t.record('filler', { i, pad: 'x'.repeat(60) })
      await t.flush()
    }
    const kept = lines(path)
    const before = lines(path.replace('.jsonl', '.1.jsonl'))
    expect(kept.length + before.length).toBeLessThanOrEqual(6)
    expect(readFileSync(path, 'utf8').length).toBeLessThanOrEqual(400)
    expect(kept.at(-1)).toMatchObject({ i: 5 })
  })

  it('writes what’s waiting at once as the app goes', () => {
    const path = join(mkdtempSync(join(tmpdir(), 'pico-telemetry-')), 'telemetry.jsonl')
    const t = new Telemetry(path)
    t.set(true)
    t.record('app.quit')
    t.flushNow()
    expect(lines(path).map((e) => e.event)).toEqual(['app.quit'])
  })
})

describe('feedback', () => {
  it('keeps each comment with its card, read back after a restart, a line cut short skipped', () => {
    const path = join(mkdtempSync(join(tmpdir(), 'pico-feedback-')), 'developer/feedback.jsonl')
    const store = new FeedbackStore(path)
    const kept = store.add({
      card: 'c34',
      comment: 'Should have asked first',
      page: 'island',
      version: '0.1.0',
      snapshot: null,
    })
    expect(kept.id).toMatch(/^[0-9a-f-]{36}$/)
    writeFileSync(path, `${readFileSync(path, 'utf8')}{"id":"cut`)
    const again = new FeedbackStore(path)
    expect(again.list()).toEqual([kept])
    // A line reads in order: which, when, on what card, what was said.
    const first = JSON.parse(readFileSync(path, 'utf8').split('\n')[0]) as Record<string, unknown>
    expect(Object.keys(first).slice(0, 4)).toEqual(['id', 'at', 'card', 'comment'])
  })
})
