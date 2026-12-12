// Profiles Settings as you use it, on the screen: moving between categories (Inbox's cards drawn
// as the inbox draws them), changing the theme and the mode (everything recolours), the font list
// (every font on this Mac, each in its own typeface) opened, scrolled from end to end and
// searched, and Settings' own search. It fails where the budgets in docs/model.md (Fast and
// steady) are broken. `bun run profile`.

import { expect } from '@playwright/test'
import { launch, page, test } from '../e2e/app'
import { save } from './report'
import { frameWork, frames, late, longTasks, responds, step, traced, vsync } from './trace'

test('Settings: categories, themes, the font list and search within budget', async () => {
  const { app } = await launch({ args: ['--settings'], env: { PICO_TEST: 'shown' } })
  const settings = await page(app, 'settings')
  await settings.getByTestId('category-general').waitFor()
  await settings.waitForTimeout(800)
  const fonts = settings.getByRole('option')
  let fontCount = 0

  const t = await traced(app, settings, 'settings', async (mark) => {
    await mark('categories')
    for (let i = 0; i < 3; i++) {
      for (const category of ['appearance', 'inbox', 'general']) {
        await settings.getByTestId(`category-${category}`).click()
        await settings.waitForTimeout(150)
      }
    }
    await settings.getByTestId('category-appearance').click()
    await settings.waitForTimeout(200)
    await mark('mode')
    for (const mode of ['light', 'dark', 'light', 'system']) {
      await settings.getByTestId(`mode-${mode}`).click()
      await settings.waitForTimeout(250)
    }
    await mark('theme')
    for (const theme of ['Indigo', 'Nord', 'Paper', 'Pico']) {
      await settings.getByTestId('theme').click()
      await settings.getByRole('option', { name: theme, exact: true }).click()
      await settings.waitForTimeout(250)
    }
    await mark('fonts')
    await settings.getByTestId('font').click()
    await fonts.first().waitFor()
    await settings.waitForTimeout(400)
    fontCount = await fonts.count()
    // From end to end and back, smoothly: every frame of it is due, so any gap is a late frame.
    for (const to of ['end', 'start']) {
      await mark(`font-glide-${to}`)
      await settings.evaluate((where) => {
        // The list's own scrolling box, in the listbox.
        const list = [...document.querySelectorAll('[role=listbox] *')].find(
          (el) => el.scrollHeight > el.clientHeight + 1 && getComputedStyle(el).overflowY === 'auto',
        )
        list?.scrollTo({ top: where === 'end' ? list.scrollHeight : 0, behavior: 'smooth' })
      }, to)
      await settings.waitForTimeout(1500)
    }
    await mark('font-search')
    await settings.keyboard.type('helv', { delay: 60 })
    await settings.waitForTimeout(200)
    await settings.keyboard.press('Escape')
    await settings.waitForTimeout(300)
    await mark('search')
    await settings.getByTestId('settings-search').focus()
    await settings.keyboard.type('font', { delay: 60 })
    await settings.waitForTimeout(200)
  })

  const frame = vsync(t)
  // Each way on its own: the pause between them isn't a late frame.
  const ways = ['end', 'start'].map((to) => frames(t, step(t, `font-glide-${to}`)))
  const glide = {
    drawn: ways[0].drawn + ways[1].drawn,
    dropped: ways[0].dropped + ways[1].dropped,
    gapsUs: [...ways[0].gapsUs, ...ways[1].gapsUs],
  }
  const report = {
    fonts: fontCount,
    frameMs: Math.round(frame / 10) / 100,
    categories: {
      clickToFrameMs: responds(t, step(t, 'categories'), 'click'),
      work: frameWork(t, step(t, 'categories')),
    },
    mode: { clickToFrameMs: responds(t, step(t, 'mode'), 'click'), work: frameWork(t, step(t, 'mode')) },
    theme: { clickToFrameMs: responds(t, step(t, 'theme'), 'click'), work: frameWork(t, step(t, 'theme')) },
    fontsOpen: {
      clickToFrameMs: responds(t, step(t, 'fonts'), 'click'),
      longTasks: longTasks(t, step(t, 'fonts'), 16),
      work: frameWork(t, step(t, 'fonts')),
    },
    fontGlide: { frames: glide.drawn, dropped: glide.dropped, lateMs: late(glide.gapsUs, frame) },
    fontSearch: {
      keyToFrameMs: responds(t, step(t, 'font-search'), 'keydown'),
      work: frameWork(t, step(t, 'font-search')),
    },
    search: { keyToFrameMs: responds(t, step(t, 'search'), 'keydown'), work: frameWork(t, step(t, 'search')) },
    longTasks: longTasks(t, { from: t.marks[0].ts, to: t.end }, 50),
  }
  console.log(JSON.stringify(report, null, 2))
  const p95 = (r: { p95: number | null }) => r.p95 ?? Infinity
  save(
    'settings',
    {
      categoriesP95Ms: p95(report.categories.clickToFrameMs),
      modeP95Ms: p95(report.mode.clickToFrameMs),
      themeP95Ms: p95(report.theme.clickToFrameMs),
      clickWorkMaxMs: Math.max(report.categories.work.max, report.mode.work.max, report.theme.work.max),
      fontsOpenMs: report.fontsOpen.clickToFrameMs.max ?? Infinity,
      fontSearchP95Ms: p95(report.fontSearch.keyToFrameMs),
      searchP95Ms: p95(report.search.keyToFrameMs),
      fontGlideDropped: report.fontGlide.dropped,
      fontGlideLate: report.fontGlide.lateMs.length,
      longTasks: report.longTasks.length,
    },
    test.info(),
  )
  await app.close()

  // Every change shows in the frame after the input's (an input waits up to a frame for the next
  // one to start, and that one up to a frame to be drawn: two frames is Chromium's own floor);
  // nothing holds the window up for more than a frame.
  const soon = (frame / 1000) * 2.5
  for (const part of [report.categories, report.mode, report.theme]) {
    expect(part.clickToFrameMs.p95 ?? Infinity).toBeLessThan(soon)
    expect(part.work.max).toBeLessThan(frame / 1000)
  }
  for (const part of [report.fontSearch, report.search]) expect(part.keyToFrameMs.p95 ?? Infinity).toBeLessThan(soon)
  expect(report.longTasks).toEqual([])
  // Scrolling: no dropped or late frames.
  expect(report.fontGlide).toMatchObject({ dropped: 0, lateMs: [] })
})
