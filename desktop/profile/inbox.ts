// Profiles the inbox as you use it, in each view (the panel, the window, the island), on the
// screen, with as many requests as it holds and 50 cards above them: shown by the hotkey, typed
// into, moved through with ↑ and ↓, scrolled from end to end, found in (⌘F), cards opened and
// closed, and new requests arriving. It fails where the budgets in docs/model.md (Fast and steady) are broken.
// `bun run profile`.

import { mkdtempSync, readFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect } from '@playwright/test'
import type { SurfaceName } from '../src/shared/config'
import { VIEW_LIMIT } from '../src/shared/protocol'
import { hotkey, launch, sayElsewhere, test } from '../e2e/app'
import { SAID, putUpDemo } from './fixtures'
import { save } from './report'
import { frameWork, frames, late, longTasks, responds, step, traced, vsync } from './trace'

const CARDS = 50

for (const view of ['spotlight', 'window', 'island'] as SurfaceName[]) {
  test(`the inbox in the ${view}: shown, typed in, moved through and scrolled within budget`, async () => {
    const traceFile = join(mkdtempSync(join(tmpdir(), 'pico-profile-')), 'hub-to-screen')
    const {
      app,
      view: page,
      dir,
    } = await launch({
      view,
      env: { PICO_TEST: 'shown', PICO_TRACE_FILE: traceFile, PICO_NOTCH: '' },
    })
    // As many requests as the inbox holds, and more cards than anyone should have waiting.
    for (let i = 0; i < VIEW_LIMIT; i++) await sayElsewhere(dir, `${SAID[i % SAID.length]} (${i + 1})`)
    await putUpDemo(dir, CARDS)
    // All there (only those in sight are made, each saying how many there are).
    await expect(page.locator('[role=option]').first()).toHaveAttribute('aria-setsize', String(VIEW_LIMIT + CARDS))
    // Up, as you'd have it after a while.
    if (view !== 'spotlight') await hotkey(app)
    await page.waitForTimeout(800)

    const t = await traced(app, page, `inbox-${view}`, async (mark) => {
      if (view === 'spotlight') {
        for (let i = 0; i < 3; i++) {
          await mark('show')
          await hotkey(app)
          await page.waitForTimeout(300)
          await mark('hide')
          await hotkey(app)
          await page.waitForTimeout(200)
        }
        await hotkey(app)
        await page.waitForTimeout(300)
      }
      await mark('type')
      // Typed as you would, key by key (Playwright's field typing asks for frames of its own).
      await page.getByTestId('prompt').focus()
      await page.keyboard.type('check the deploy and the flaky test', { delay: 40 })
      await page.waitForTimeout(100)
      await mark('arrows')
      for (let i = 0; i < 20; i++)
        await page.keyboard.press('ArrowDown', { delay: 10 }).then(() => page.waitForTimeout(40))
      for (let i = 0; i < 20; i++)
        await page.keyboard.press('ArrowUp', { delay: 10 }).then(() => page.waitForTimeout(40))
      await page.waitForTimeout(100)
      await mark('scroll')
      const list = (await page.getByTestId('requests').boundingBox())!
      await page.mouse.move(list.x + list.width / 2, list.y + list.height / 2)
      for (let i = 0; i < 120; i++) await page.mouse.wheel(0, i < 60 ? 80 : -80)
      await page.waitForTimeout(300)
      // From end to end and back, smoothly: every frame of it is due, so any gap is a late frame.
      for (const to of ['end', 'start']) {
        await mark(`glide-${to}`)
        await page.evaluate((where) => {
          const list = document.querySelector('[data-testid=requests]')!
          list.scrollTo({ top: where === 'end' ? list.scrollHeight : 0, behavior: 'smooth' })
        }, to)
        await page.waitForTimeout(1200)
      }
      // Found as you type (⌘F): every key narrows the list, then Esc twice brings it all back.
      await mark('find')
      await page.keyboard.press('Meta+f')
      await page.keyboard.type('deploy flaky', { delay: 40 })
      await page.waitForTimeout(150)
      await page.keyboard.press('Escape')
      await page.keyboard.press('Escape')
      await page.waitForTimeout(150)
      // A card opened and closed, again and again: ↓ to the first, Return, ← (which lets it go, so
      // ↓ picks it again). Picking it is a step of its own, so its keys don't count as the glide's
      // frames. With something typed, Return would send it: Esc lets the row go (or clears it), and
      // the rest is deleted.
      await mark('pick')
      await page.keyboard.press('Escape')
      await page.keyboard.press('Meta+a')
      await page.keyboard.press('Backspace')
      await expect(page.getByTestId('prompt')).toHaveText('')
      await page.keyboard.press('ArrowDown')
      await page.waitForTimeout(100)
      await mark('card')
      for (let i = 0; i < 5; i++) {
        await page.keyboard.press('Enter')
        await expect(page.locator('.card.open')).toHaveCount(1)
        await page.waitForTimeout(150)
        await page.keyboard.press('ArrowLeft')
        await expect(page.locator('.card.open')).toHaveCount(0)
        await page.waitForTimeout(150)
        await page.keyboard.press('ArrowDown')
        await page.waitForTimeout(100)
      }
      await mark('new')
      for (let i = 0; i < 5; i++) {
        await sayElsewhere(dir, `arrived while you looked (${i + 1})`)
        await page.waitForTimeout(150)
      }
      await page.waitForTimeout(200)
    })

    const frame = vsync(t)
    const report: Record<string, unknown> = { view, frameMs: Math.round(frame / 10) / 100 }
    if (view === 'spotlight') {
      report.show = [0, 1, 2].map((n) => frames(t, step(t, 'show', n)).firstDrawnAfterMs)
    }
    const typing = step(t, 'type')
    const arrows = step(t, 'arrows')
    const scrolling = step(t, 'scroll')
    const arriving = step(t, 'new')
    const opening = step(t, 'card')
    const finding = step(t, 'find')
    const scrolled = frames(t, scrolling)
    // Each way on its own: the pause between them isn't a late frame.
    const ways = ['end', 'start'].map((to) => frames(t, step(t, `glide-${to}`)))
    const glided = {
      drawn: ways[0].drawn + ways[1].drawn,
      dropped: ways[0].dropped + ways[1].dropped,
      gapsUs: [...ways[0].gapsUs, ...ways[1].gapsUs],
    }
    report.typing = { keyToFrameMs: responds(t, typing, 'keydown'), longTasks: longTasks(t, typing, 16) }
    report.arrows = { keyToFrameMs: responds(t, arrows, 'keydown'), frameWork: frameWork(t, arrows) }
    report.scroll = {
      frames: scrolled.drawn,
      dropped: scrolled.dropped,
      lateMs: late(scrolled.gapsUs, frame),
      frameWork: frameWork(t, scrolling),
    }
    report.glide = { frames: glided.drawn, dropped: glided.dropped, lateMs: late(glided.gapsUs, frame) }
    report.card = { keyToFrameMs: responds(t, opening, 'keydown'), frameWork: frameWork(t, opening) }
    report.find = { keyToFrameMs: responds(t, finding, 'keydown'), frameWork: frameWork(t, finding) }
    const hubToScreen = readFileSync(traceFile, 'utf8').trim().split('\n').map(Number).slice(-5)
    report.arriving = {
      hubToScreenMs: hubToScreen,
      frameWork: frameWork(t, arriving),
      longTasks: longTasks(t, arriving, 16),
    }
    console.log(JSON.stringify(report, null, 2))
    const shows = ((report.show as (number | null)[] | undefined) ?? []).map((ms) => ms ?? Infinity)
    save(
      `inbox-${view}`,
      {
        ...(shows.length ? { showMaxMs: Math.max(...shows) } : {}),
        typingP95Ms: responds(t, typing, 'keydown').p95 ?? Infinity,
        arrowsP95Ms: responds(t, arrows, 'keydown').p95 ?? Infinity,
        arrowsWorkMaxMs: frameWork(t, arrows).max,
        cardP95Ms: responds(t, opening, 'keydown').p95 ?? Infinity,
        cardWorkMaxMs: frameWork(t, opening).max,
        findP95Ms: responds(t, finding, 'keydown').p95 ?? Infinity,
        findWorkMaxMs: frameWork(t, finding).max,
        scrollDropped: scrolled.dropped,
        glideDropped: glided.dropped,
        glideLate: late(glided.gapsUs, frame).length,
        hubToScreenMaxMs: Math.max(...hubToScreen),
        arrivingWorkMaxMs: frameWork(t, arriving).max,
      },
      test.info(),
    )
    await app.close()

    // Hotkey to the panel on screen: 50 ms.
    for (const ms of (report.show as (number | null)[] | undefined) ?? []) expect(ms).toBeLessThan(50)
    // Scrolling: no dropped frames; gliding from end to end, none late either. (Scrolled by the
    // wheel, a gap can be the wheel pausing; gliding, every frame is due.)
    expect(scrolled.dropped).toBe(0)
    expect(glided.dropped).toBe(0)
    expect(report.glide).toMatchObject({ lateMs: [] })
    // Typing and moving between rows show in the frame after the key's (a key waits up to a frame
    // for the next one to start, and that one up to a frame to be drawn: two frames is Chromium's
    // own floor); nothing holds the page up.
    const keys = [
      responds(t, typing, 'keydown'),
      responds(t, arrows, 'keydown'),
      responds(t, opening, 'keydown'),
      responds(t, finding, 'keydown'),
    ]
    for (const k of keys) expect(k.p95 ?? Infinity).toBeLessThan((frame / 1000) * 2.5)
    expect(longTasks(t, typing, 16)).toEqual([])
    expect(frameWork(t, arrows).max).toBeLessThan(frame / 1000)
    // Opening a card lays out what it says: within a frame's work too.
    expect(frameWork(t, opening).max).toBeLessThan(frame / 1000)
    // Something new reaches the screen at once (the budget is a second; it's a frame or two).
    for (const ms of hubToScreen) expect(ms).toBeLessThan(50)
  })
}
