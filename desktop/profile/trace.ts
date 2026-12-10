// Chromium's trace of a page while a profile drives it, and what it says: every frame (drawn,
// dropped, late), how long input took to show (a key, a scroll), and work that held the page up.
// A profile marks where each step starts (`mark`), and asks about the time between marks.

import { writeFileSync } from 'node:fs'
import type { ElectronApplication, Page } from '@playwright/test'

export interface TraceEvent {
  name: string
  cat?: string
  ph: string
  pid: number
  tid: number
  ts: number
  dur?: number
  id2?: { local?: string; global?: string }
  id?: string
  args?: Record<string, unknown> & {
    frame_reporter?: {
      state: string
      has_main_animation?: boolean
      has_compositor_animation?: boolean
      affects_smoothness?: boolean
    }
    event_latency?: { event_type: string }
    data?: Record<string, unknown>
  }
}

export interface Trace {
  events: TraceEvent[]
  /** The page's renderer process, and its main thread. */
  renderer: number
  main: number
  /** Where each step started, in order. */
  marks: { name: string; ts: number }[]
  end: number
}

const CATEGORIES = [
  'benchmark',
  'cc',
  'viz',
  'gpu',
  'blink',
  'toplevel',
  'devtools.timeline',
  'input',
  'latency',
  'disabled-by-default-devtools.timeline.frame',
]

/** Record while `steps` runs on `page`; `mark(name)` starts a step. The trace is also written to
 * out/profile-<name>-trace.json, to open in Perfetto (ui.perfetto.dev). */
export async function traced(
  app: ElectronApplication,
  page: Page,
  name: string,
  steps: (mark: (step: string) => Promise<void>) => Promise<void>,
): Promise<Trace> {
  const cdp = await app.context().newCDPSession(page)
  const complete = new Promise<string>((done) =>
    cdp.once('Tracing.tracingComplete', (e: { stream?: string }) => done(e.stream!)),
  )
  await cdp.send('Tracing.start', {
    transferMode: 'ReturnAsStream',
    streamFormat: 'json',
    traceConfig: { includedCategories: CATEGORIES },
  })
  await steps((step) => page.evaluate((s) => console.timeStamp(s), step))
  await page.evaluate(() => console.timeStamp('end'))
  await cdp.send('Tracing.end')
  const stream = await complete
  let json = ''
  for (;;) {
    const r = await cdp.send('IO.read', { handle: stream })
    json += r.base64Encoded ? Buffer.from(r.data, 'base64').toString() : r.data
    if (r.eof) break
  }
  writeFileSync(`out/profile-${name}-trace.json`, json)
  const events = (JSON.parse(json) as { traceEvents: TraceEvent[] }).traceEvents
  const stamps = events.filter((e) => e.name === 'TimeStamp').sort((a, b) => a.ts - b.ts)
  const renderer = stamps[0].pid
  const main = events.find(
    (e) => e.name === 'thread_name' && e.pid === renderer && e.args?.name === 'CrRendererMain',
  )!.tid
  const marks = stamps
    .filter((e) => e.pid === renderer)
    .map((e) => ({ name: String(e.args?.data?.message ?? ''), ts: e.ts }))
  return { events, renderer, main, marks, end: events.reduce((last, e) => Math.max(last, e.ts), 0) }
}

/** The time a step took, from its mark to the next. */
export function step(t: Trace, name: string, nth = 0): { from: number; to: number } {
  const at = t.marks.filter((m) => m.name === name)[nth]
  if (!at) throw new Error(`no step "${name}"`)
  const next = t.marks.find((m) => m.ts > at.ts)
  return { from: at.ts, to: next?.ts ?? t.end }
}

const ms = (us: number) => Math.round(us / 100) / 10

/** The page's frames in `span`: how many it drew, dropped and drew late (more than half a frame
 * after it was due), and how often it could draw (the display's frame). A dropped frame counts
 * when Chromium says it cost smoothness (something on the screen was moving or answering) and
 * it isn't the first: waking from idle, Chromium counts the frame slot the input came too late for. */
export function frames(t: Trace, span: { from: number; to: number }) {
  const all = t.events
    .filter((e) => e.name === 'PipelineReporter' && e.ph === 'b' && e.pid === t.renderer)
    .filter((e) => e.ts > span.from && e.ts < span.to)
    .sort((a, b) => a.ts - b.ts)
  const state = (e: TraceEvent) => e.args?.frame_reporter?.state ?? ''
  const drawn = all.filter((e) => state(e) === 'STATE_PRESENTED_ALL' || state(e) === 'STATE_PRESENTED_PARTIAL')
  const firstDrawn = drawn[0]?.ts ?? Infinity
  const gaps = drawn.slice(1).map((f, i) => f.ts - drawn[i].ts)
  return {
    drawn: drawn.length,
    dropped: all.filter(
      (e) => state(e) === 'STATE_DROPPED' && e.args?.frame_reporter?.affects_smoothness && e.ts > firstDrawn,
    ).length,
    partial: drawn.filter((e) => state(e) === 'STATE_PRESENTED_PARTIAL').length,
    gapsUs: gaps,
    firstDrawnAfterMs: drawn[0] ? ms(drawn[0].ts - span.from) : null,
  }
}

/** Frames that came late while the page drew one after another (scrolling, moving): a gap of more
 * than one and a half frames between two drawn frames, in ms. */
export function late(gapsUs: number[], vsyncUs: number): number[] {
  return gapsUs.filter((g) => g > vsyncUs * 1.5 && g < 50_000).map(ms)
}

/** The display's frame, in µs: the commonest gap between drawn frames. */
export function vsync(t: Trace): number {
  const drawn = t.events
    .filter((e) => e.name === 'PipelineReporter' && e.ph === 'b' && e.pid === t.renderer)
    .map((e) => e.ts)
    .sort((a, b) => a - b)
  const gaps = drawn
    .slice(1)
    .map((ts, i) => ts - drawn[i])
    .filter((g) => g > 4000 && g < 20_000)
    .sort((a, b) => a - b)
  return gaps[Math.floor(gaps.length / 2)] ?? 8333
}

/** How long the page took to show what each `type` event did (keydown, input…): from the event
 * reaching it to its compositor drawing the frame with the change, in ms (macOS puts that frame on
 * the screen at the next refresh). Each one, and the 50th and 95th percentile. Chromium's own
 * input latency waits for the screen to confirm each frame, which it does late here, so it's no use. */
export function responds(t: Trace, span: { from: number; to: number }, type: string) {
  const onPage = (name: string) =>
    t.events.filter((e) => e.pid === t.renderer && e.ph === 'X' && e.name === name).sort((a, b) => a.ts - b.ts)
  const commits = onPage('ProxyMain::BeginMainFrame').filter((e) => e.tid === t.main)
  const draws = onPage('ProxyImpl::ScheduledActionDraw')
  const after = (list: TraceEvent[], ts: number) => list.find((e) => e.ts >= ts)
  const each = onPage('EventDispatch')
    .filter((e) => e.tid === t.main && e.args?.data?.type === type && e.ts > span.from && e.ts < span.to)
    .map((e) => {
      const commit = after(commits, e.ts + (e.dur ?? 0))
      const draw = commit && after(draws, commit.ts + (commit.dur ?? 0))
      return draw ? ms(draw.ts + (draw.dur ?? 0) - e.ts) : null
    })
    .filter((d): d is number => d !== null)
    .sort((a, b) => a - b)
  return {
    n: each.length,
    p50: each[Math.floor(each.length / 2)] ?? null,
    p95: each[Math.floor(each.length * 0.95)] ?? null,
    max: each.at(-1) ?? null,
  }
}

/** Work on the page's main thread in `span` that took longer than `overMs`: when, how long. */
export function longTasks(t: Trace, span: { from: number; to: number }, overMs: number) {
  return t.events
    .filter(
      (e) =>
        e.pid === t.renderer &&
        e.tid === t.main &&
        e.ph === 'X' &&
        e.name === 'ThreadControllerImpl::RunTask' &&
        e.ts > span.from &&
        e.ts < span.to &&
        (e.dur ?? 0) > overMs * 1000,
    )
    .map((e) => ({ atMs: ms(e.ts - span.from), ms: ms(e.dur ?? 0) }))
}

/** The longest the page's main thread spent making one frame in `span`, and the 95th percentile. */
export function frameWork(t: Trace, span: { from: number; to: number }) {
  const work = t.events
    .filter(
      (e) =>
        e.name === 'ProxyMain::BeginMainFrame' &&
        e.pid === t.renderer &&
        e.tid === t.main &&
        e.ts > span.from &&
        e.ts < span.to,
    )
    .map((e) => (e.dur ?? 0) / 1000)
    .sort((a, b) => a - b)
  return { p95: work[Math.floor(work.length * 0.95)] ?? 0, max: work.at(-1) ?? 0 }
}
