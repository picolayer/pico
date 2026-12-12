// Profiles the island as you see it: on the screen, with requests in it, opening and closing five
// times (it doesn't take the keyboard), while Chromium records how every frame went. It fails if a frame of the
// animation was dropped, came late, or took the page too long to make. `bun run profile`.
//
// PICO_RECORD=<file.mkv> also records the screen around the notch at up to 120 frames a second
// (ffmpeg, with Screen Recording allowed), to look at frame by frame.

import { spawn } from 'node:child_process'
import { writeFileSync } from 'node:fs'
import { expect } from '@playwright/test'
import { hotkey, launch, sayElsewhere, test } from '../e2e/app'
import { save } from './report'
import type { TraceEvent } from './trace'

test('the island opens and closes without dropping a frame', async () => {
  const { app, view: island, dir } = await launch({ view: 'island', env: { PICO_TEST: 'shown' } })
  await island.getByTestId('prompt').waitFor({ state: 'attached' })
  // As full as it is in use: rows of what you've told Pico.
  const said = ['check the deploy', 'fix the flaky test in the hub', 'reply to Adil about the review', 'is CI green?']
  for (const text of [...said, ...said]) await sayElsewhere(dir, text)
  await island.getByTestId('row').nth(7).waitFor({ state: 'attached' })
  // Placed over the notch and drawn at rest.
  await island.waitForTimeout(1500)

  const recording = process.env.PICO_RECORD
    ? spawn('ffmpeg', [
        ...'-hide_banner -loglevel error -y -f avfoundation -capture_cursor 0'.split(' '),
        ...'-framerate 120 -pixel_format bgr0 -i 1:none'.split(' '),
        ...'-vf crop=1440:480:(iw-1440)/2:0 -c:v libx264 -preset ultrafast -crf 0'.split(' '),
        process.env.PICO_RECORD,
      ])
    : null

  const cdp = await app.context().newCDPSession(island)
  const complete = new Promise<string>((done) =>
    cdp.once('Tracing.tracingComplete', (e: { stream?: string }) => done(e.stream!)),
  )
  await cdp.send('Tracing.start', {
    transferMode: 'ReturnAsStream',
    streamFormat: 'json',
    traceConfig: {
      includedCategories: [
        'benchmark',
        'cc',
        'viz',
        'gpu',
        'blink',
        'toplevel',
        'devtools.timeline',
        'disabled-by-default-devtools.timeline.frame',
        'disabled-by-default-cc.debug.scheduler.frames',
      ],
    },
  })
  // Each move leaves a mark in the trace as it starts (console.timeStamp).
  const moves: ('open' | 'close')[] = []
  for (let i = 0; i < 5; i++) {
    for (const what of ['open', 'close'] as const) {
      moves.push(what)
      await island.evaluate((w) => console.timeStamp(w), what)
      await hotkey(app)
      await island.waitForTimeout(600)
    }
  }
  await cdp.send('Tracing.end')
  const stream = await complete
  let json = ''
  for (;;) {
    const r = await cdp.send('IO.read', { handle: stream })
    json += r.base64Encoded ? Buffer.from(r.data, 'base64').toString() : r.data
    if (r.eof) break
  }
  recording?.stdin.write('q')
  await app.close()

  const events = (JSON.parse(json) as { traceEvents: TraceEvent[] }).traceEvents
  const renderer = events.find((e) => e.name === 'process_name' && e.args?.name === 'Renderer')!.pid
  const main = events.find(
    (e) => e.name === 'thread_name' && e.pid === renderer && e.args?.name === 'CrRendererMain',
  )!.tid
  // Every frame drawn while the island moved (the compositor moves its clip; the page, what else
  // changes), by the move it belongs to: after its mark.
  const marks = events.filter((e) => e.name === 'TimeStamp' && e.pid === renderer).sort((a, b) => a.ts - b.ts)
  const frames = events
    .filter((e) => e.name === 'PipelineReporter' && e.ph === 'b' && e.pid === renderer)
    .filter((e) => e.args?.frame_reporter?.has_main_animation || e.args?.frame_reporter?.has_compositor_animation)
    .sort((a, b) => a.ts - b.ts)
  const end = events.reduce((last, e) => Math.max(last, e.ts), 0)
  const runs = marks.map((mark, i) => frames.filter((f) => f.ts > mark.ts && f.ts < (marks[i + 1]?.ts ?? end)))
  const drops = events.filter(
    (e) =>
      e.name === 'PipelineReporter' &&
      e.ph === 'b' &&
      e.pid === renderer &&
      e.args?.frame_reporter?.state === 'STATE_DROPPED' &&
      e.args?.frame_reporter?.affects_smoothness,
  )
  const partial = events.filter(
    (e) =>
      e.name === 'PipelineReporter' &&
      e.ph === 'b' &&
      e.pid === renderer &&
      e.args?.frame_reporter?.state === 'STATE_PRESENTED_PARTIAL',
  )
  // Every frame it drew, moving or not.
  const drawn = events.filter(
    (e) =>
      e.name === 'PipelineReporter' &&
      e.ph === 'b' &&
      e.pid === renderer &&
      e.args?.frame_reporter?.state.startsWith('STATE_PRESENTED'),
  )
  const states: Record<string, number> = {}
  for (const f of runs.flat()) states[f.args!.frame_reporter!.state] = (states[f.args!.frame_reporter!.state] ?? 0) + 1
  const gaps = runs.flatMap((run) => run.slice(1).map((f, i) => (f.ts - run[i].ts) / 1000)).sort((a, b) => a - b)
  // runs: the frames after each mark, until the next.
  const vsync = gaps[Math.floor(gaps.length / 2)]
  const ms = (us: number) => Math.round(us / 100) / 10
  // A move lasts as long as its animation (styles.css, .island): 0.26 s out, 0.2 s back in.
  const lasts = { open: 260, close: 200 }
  const perMove = runs.map((run, i) => {
    const moving = run.filter((f) => f.ts <= run[0].ts + (lasts[moves[i]] + 10) * 1000)
    const during = (list: TraceEvent[]) =>
      list.filter((f) => f.ts > (moving[0]?.ts ?? Infinity) && f.ts <= (moving.at(-1)?.ts ?? 0)).length
    return {
      move: `${i + 1} ${moves[i]}`,
      frames: moving.length,
      // From the hotkey to its first frame.
      startsAfterMs: run[0] ? ms(run[0].ts - marks[i].ts) : null,
      droppedWhileMoving: during(drops),
      // Shown without the page's part of that frame: the page's update came a frame later.
      partialWhileMoving: during(partial),
      lateGapsMs: moving
        .slice(1)
        .flatMap((f, j) => (f.ts - moving[j].ts > vsync * 1500 ? [ms(f.ts - moving[j].ts)] : [])),
      // Once it has stopped (50 ms after its last moving frame), until the next move: nothing to draw.
      framesWhenStill: drawn.filter(
        (f) => f.ts > (run.at(-1)?.ts ?? marks[i].ts) + 50_000 && f.ts < (marks[i + 1]?.ts ?? end),
      ).length,
    }
  })
  const work = events
    .filter((e) => e.name === 'ProxyMain::BeginMainFrame' && e.pid === renderer && e.tid === main)
    .map((e) => (e.dur ?? 0) / 1000)
    .sort((a, b) => a - b)
  const report = {
    frames: runs.flat().length,
    states,
    frameEveryMs: Math.round(vsync * 100) / 100,
    perMove,
    pageWorkMs: { p50: work[Math.floor(work.length / 2)], p95: work[Math.floor(work.length * 0.95)], max: work.at(-1) },
  }
  console.log(JSON.stringify(report, null, 2))
  save(
    'island',
    {
      startMaxMs: Math.max(...perMove.map((m) => m.startsAfterMs ?? Infinity)),
      droppedWhileMoving: perMove.reduce((n, m) => n + m.droppedWhileMoving, 0),
      lateWhileMoving: perMove.reduce((n, m) => n + m.lateGapsMs.length, 0),
      framesWhenStillMax: Math.max(...perMove.map((m) => m.framesWhenStill)),
      pageWorkP95Ms: report.pageWorkMs.p95 ?? 0,
      pageWorkMaxMs: report.pageWorkMs.max ?? 0,
    },
    test.info(),
  )
  // The whole trace, to open in Perfetto (ui.perfetto.dev) or chrome://tracing.
  writeFileSync('out/profile-island-trace.json', json)

  expect(report.frames).toBeGreaterThan(moves.length * 15)
  // Once it's moving, no frame is dropped. (Its first frame can be: Chromium waking from idle
  // counts the frame slot the hotkey came too late for, and the move simply starts a frame later.)
  expect(perMove.map((m) => m.droppedWhileMoving)).toEqual(perMove.map(() => 0))
  expect(perMove.flatMap((m) => m.lateGapsMs)).toEqual([])
  // Still, it draws nothing (a few frames as it settles).
  expect(Math.max(...perMove.map((m) => m.framesWhenStill))).toBeLessThanOrEqual(4)
  // It starts moving within two frames of the hotkey.
  expect(Math.max(...perMove.map((m) => m.startsAfterMs ?? Infinity))).toBeLessThan(vsync * 3)
  // The page's part of a frame is small; it never holds up the island, which the compositor moves.
  expect(report.pageWorkMs.p95).toBeLessThan(vsync / 2)
  expect(report.pageWorkMs.max).toBeLessThan(vsync)
})
