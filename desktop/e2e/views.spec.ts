// End to end: Pico opening as the window or the island instead of the spotlight panel, and
// switching between them in Settings. Each test is a story you can count on.

import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'
import { parse } from '../src/shared/config'
import { ISLAND } from '../src/shared/surfaces'
import { dismissed, hotkey, islandShown, launch, page, pagesOpen, pointer, rows, sayElsewhere } from './app'

test('the window shows the inbox beside its sidebar, and Esc only clears what you typed', async () => {
  const { app, view: window, dir } = await launch({ view: 'window' })
  await expect(window.getByTestId('place-inbox')).toHaveClass(/selected/)
  const prompt = window.getByTestId('prompt')
  await prompt.fill('review the release notes')
  await prompt.press('Enter')
  await sayElsewhere(dir, 'from the phone')
  await expect
    .poll(() => rows(window))
    .toEqual([
      ['from the phone', 'now'],
      ['review the release notes', 'now'],
    ])
  // A window stays until you close it: Esc in an empty prompt doesn't put it away.
  const before = await dismissed(app)
  await prompt.fill('half a thought')
  await prompt.press('Escape')
  await expect(prompt).toHaveValue('')
  await prompt.press('Escape')
  expect(await dismissed(app)).toBe(before)
  await app.close()
})

test('the sidebar hides with its button or ⌃⌘S, and is still hidden after a restart', async () => {
  const { app, view: window, dir } = await launch({ view: 'window' })
  const sidebar = window.locator('nav.sidebar')
  await expect(sidebar).toBeVisible()
  await window.getByTestId('toggle-sidebar').click()
  await expect(sidebar).toHaveCount(0)
  await expect(window.getByTestId('toggle-sidebar')).toHaveAttribute('aria-label', 'Show Sidebar')
  await window.keyboard.press('Control+Meta+s')
  await expect(sidebar).toBeVisible()
  await window.keyboard.press('Control+Meta+s')
  await expect(sidebar).toHaveCount(0)
  await app.close()

  const again = await launch({ dir, view: 'window' })
  await expect(again.view.getByTestId('prompt')).toBeAttached()
  await expect(again.view.locator('nav.sidebar')).toHaveCount(0)
  await again.app.close()
})

test("the window's sidebar opens Settings", async () => {
  const { app, view: window } = await launch({ view: 'window' })
  await window.getByTestId('open-settings').click()
  const settings = await page(app, 'settings')
  await settings.getByTestId('category-appearance').click()
  await expect(settings.getByTestId('view-window')).toHaveAttribute('aria-pressed', 'true')
  await app.close()
})

test('the island shows the inbox; Esc clears what you typed, then puts it away', async () => {
  const { app, view: island, dir } = await launch({ view: 'island' })
  await expect(island.getByTestId('island')).toHaveAttribute('data-phase', 'rest')
  // At rest a screen reader doesn't find it: it's with the app you're in.
  await expect(island.locator('.island-panel')).toHaveAttribute('aria-hidden', 'true')
  await hotkey(app)
  await expect(island.getByTestId('island')).toHaveAttribute('data-phase', 'open')
  const prompt = island.getByTestId('prompt')
  await prompt.fill('is the deploy done?')
  await prompt.press('Enter')
  await expect.poll(() => rows(island)).toEqual([['is the deploy done?', 'now']])
  await prompt.fill('half a thought')
  const before = await dismissed(app)
  await prompt.press('Escape')
  await expect(prompt).toHaveValue('')
  expect(await dismissed(app)).toBe(before)
  await prompt.press('Escape')
  await expect.poll(() => dismissed(app)).toBe(before + 1)
  // Kept by the hub like anything said in the panel.
  await app.close()
  const again = await launch({ dir, view: 'island' })
  await expect.poll(() => rows(again.view)).toEqual([['is the deploy done?', 'now']])
  await again.app.close()
})

test('the island hangs from the top edge of the main screen, over the menu bar, centred', async () => {
  const { app } = await launch({ view: 'island' })
  const placed = () =>
    app.evaluate(({ BrowserWindow, screen }) => {
      const w = BrowserWindow.getAllWindows().find((x) => x.webContents.getURL().includes('island.html'))
      const b = w?.getBounds()
      const d = screen.getPrimaryDisplay().bounds
      return b && { top: b.y - d.y, centre: Math.abs(b.x + b.width / 2 - (d.x + d.width / 2)) }
    })
  await expect.poll(placed).toEqual({ top: 0, centre: expect.any(Number) })
  expect((await placed())!.centre).toBeLessThan(2)
  await app.close()
})

test('picking a view in Settings closes the windows of the one before and opens its own', async () => {
  const { app, dir } = await launch({ args: ['--settings'] })
  const settings = await page(app, 'settings')
  const written = () => parse(readFileSync(join(dir, 'config.toml'), 'utf8')).app.view
  const open = () => pagesOpen(app).sort()
  await expect.poll(open).toEqual(['panel', 'settings'])

  await settings.getByTestId('category-appearance').click()
  await settings.getByTestId('view-island').click()
  await expect.poll(written).toBe('island')
  await expect.poll(open).toEqual(['island', 'settings'])
  const island = await page(app, 'island')
  await expect(island.getByTestId('prompt')).toBeAttached()

  await settings.getByTestId('view-window').click()
  await expect.poll(written).toBe('window')
  await expect.poll(open).toEqual(['settings', 'window'])

  await settings.getByTestId('view-spotlight').click()
  await expect.poll(written).toBe('spotlight')
  await expect.poll(open).toEqual(['panel', 'settings'])
  await app.close()
})

test('the hotkey opens the island out of the notch, the prompt below it, and Esc puts it back', async () => {
  const { app, view: island } = await launch({ view: 'island', env: { PICO_NOTCH: '185x32' } })
  const shape = island.getByTestId('island')
  const box = () => island.evaluate(islandShown)
  await expect(shape).toHaveAttribute('data-phase', 'rest')

  await hotkey(app)
  await expect(shape).toHaveAttribute('data-phase', 'open')
  // Out of the notch, it's as wide as the island, and as tall as what it shows below the notch.
  await expect.poll(async () => Math.round((await box()).width)).toBe(ISLAND.width)
  const prompt = (await island.getByTestId('prompt').boundingBox())!
  expect(prompt.y).toBe(32)
  await expect
    .poll(async () => Math.round((await box()).height))
    .toBe(Math.round((await island.locator('.island-body').boundingBox())!.height))
  await expect(island.getByTestId('prompt')).toBeFocused()

  await island.getByTestId('prompt').press('Escape')
  // Back into the notch: its size, and the window can go.
  await expect(shape).toHaveAttribute('data-phase', 'rest')
  expect(await box()).toEqual({ width: 185, height: 32 })
  // And out again.
  await hotkey(app)
  await expect(shape).toHaveAttribute('data-phase', 'open')
  await hotkey(app)
  await expect(shape).toHaveAttribute('data-phase', 'rest')
  await app.close()
})

/** The island over a fresh data folder whose config.toml says `config`. */
async function islandWith(config: string, env: Record<string, string> = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'pico-e2e-'))
  writeFileSync(join(dir, 'config.toml'), `[app]\nview = "island"\n${config}`)
  return launch({ dir, view: 'island', env })
}

test('without a notch, a pill stands where it would be, and the island opens out of it, below it', async () => {
  const { app, view: island } = await launch({ view: 'island' })
  const shape = island.getByTestId('island')
  await island.getByTestId('prompt').waitFor({ state: 'attached' })
  const menuBar = await app.evaluate(({ screen }) => {
    const d = screen.getPrimaryDisplay()
    return d.workArea.y - d.bounds.y || 24
  })
  await expect.poll(async () => (await island.evaluate(islandShown)).height).toBe(menuBar)
  await hotkey(app)
  await expect(shape).toHaveAttribute('data-phase', 'open')
  expect((await island.getByTestId('prompt').boundingBox())!.y).toBe(menuBar)
  await island.getByTestId('prompt').press('Escape')
  await expect(shape).toHaveAttribute('data-phase', 'rest')
  expect((await island.evaluate(islandShown)).height).toBe(menuBar)
  await app.close()
})

test('set to nothing where there is no notch, it shows only while the pointer touches the top there', async () => {
  const { app, view: island } = await islandWith('island_opens = "click"\nwithout_notch = "nothing"\n')
  await island.getByTestId('prompt').waitFor({ state: 'attached' })
  const shown = async () => (await island.evaluate(islandShown)).height
  await expect.poll(shown).toBe(0)
  await pointer(app, true)
  await expect.poll(shown).toBeGreaterThan(0)
  await pointer(app, false)
  await expect.poll(shown).toBe(0)
  await app.close()
})

test("the island is the theme's panel in a black frame, and its list has no scrollbar", async () => {
  const { app, view: island } = await islandWith('[appearance]\nmode = "light"\ntheme = "paper"\n', {
    PICO_NOTCH: '185x32',
  })
  await island.getByTestId('prompt').waitFor({ state: 'attached' })
  const looks = await island.evaluate(() => ({
    frame: getComputedStyle(document.querySelector('.island-shape')!).backgroundColor,
    panel: getComputedStyle(document.querySelector('.island-panel')!).backgroundColor,
    theme: getComputedStyle(document.documentElement).getPropertyValue('--pico-panel').trim(),
    scrollbar: getComputedStyle(document.querySelector('[data-testid=requests]')!).scrollbarWidth,
  }))
  expect(looks.frame).toBe('rgb(0, 0, 0)')
  expect(looks.panel).not.toBe('rgb(0, 0, 0)')
  const toRgb = await island.evaluate((c) => {
    const el = document.createElement('div')
    el.style.color = c
    document.body.append(el)
    const rgb = getComputedStyle(el).color
    el.remove()
    return rgb
  }, looks.theme)
  expect(looks.panel).toBe(toRgb)
  expect(looks.scrollbar).toBe('none')
  await app.close()
})

test("Settings' gear in the panel and the island opens Settings", async () => {
  for (const view of ['spotlight', 'island'] as const) {
    const { app, view: page_ } = await launch({ view, env: { PICO_NOTCH: '185x32' } })
    if (view === 'island') await hotkey(app)
    await page_.getByTestId('open-settings').click()
    await expect(await page(app, 'settings')).toBeTruthy()
    await app.close()
  }
})

test('the island grows out of the notch in about a quarter of a second, never past its size, and goes back quicker', async () => {
  const { app, view: island } = await launch({ view: 'island', env: { PICO_NOTCH: '185x32' } })
  await island.getByTestId('prompt').waitFor({ state: 'attached' })
  // Its size every frame for half a second, from now.
  const frames = () =>
    island.evaluate((shown) => {
      const measure = new Function(`return (${shown})()`) as () => { width: number; height: number }
      const seen: { t: number; width: number; height: number }[] = []
      const start = performance.now()
      return new Promise<typeof seen>((done) => {
        const tick = () => {
          seen.push({ t: performance.now() - start, ...measure() })
          if (performance.now() - start < 500) requestAnimationFrame(tick)
          else done(seen)
        }
        requestAnimationFrame(tick)
      })
    }, islandShown.toString())
  const done = (seen: { t: number; width: number }[], width: number) =>
    seen.find((f) => Math.round(f.width) === width)!.t
  const steady = (seen: { width: number }[], growing: boolean) =>
    seen.every((f, i) => i === 0 || (growing ? f.width >= seen[i - 1].width : f.width <= seen[i - 1].width))

  const opening = frames()
  await hotkey(app)
  const open = await opening
  expect(Math.max(...open.map((f) => f.width))).toBeLessThanOrEqual(ISLAND.width)
  expect(steady(open, true)).toBe(true)
  expect(done(open, ISLAND.width)).toBeLessThan(350)

  const closing = frames()
  await hotkey(app)
  const close = await closing
  expect(steady(close, false)).toBe(true)
  expect(done(close, 185)).toBeLessThan(300)
  await app.close()
})

test('the pointer resting on the notch opens the island; leaving closes it, unless you are typing', async () => {
  const { app, view: island } = await launch({ view: 'island', env: { PICO_NOTCH: '185x32' } })
  const shape = island.getByTestId('island')
  await island.getByTestId('prompt').waitFor({ state: 'attached' })
  // Passing over it doesn't: it has to rest there a moment.
  await pointer(app, true)
  await pointer(app, false)
  await island.waitForTimeout(150)
  await expect(shape).toHaveAttribute('data-phase', 'rest')
  await pointer(app, true)
  await expect(shape).toHaveAttribute('data-phase', 'open')
  await pointer(app, false)
  await expect(shape).toHaveAttribute('data-phase', 'rest')
  // Typing in it, it stays when the pointer goes.
  await pointer(app, true)
  await expect(shape).toHaveAttribute('data-phase', 'open')
  await island.getByTestId('prompt').fill('half a thought')
  await pointer(app, false)
  await island.waitForTimeout(300)
  await expect(shape).toHaveAttribute('data-phase', 'open')
  await app.close()
})

test('set to open on a click, the island ignores the pointer and opens when the notch is clicked', async () => {
  const { app, view: island } = await islandWith('island_opens = "click"\n', { PICO_NOTCH: '185x32' })
  const shape = island.getByTestId('island')
  await island.getByTestId('prompt').waitFor({ state: 'attached' })
  await pointer(app, true)
  await island.waitForTimeout(300)
  await expect(shape).toHaveAttribute('data-phase', 'rest')
  await island.locator('.island-shape').dispatchEvent('mousedown')
  await expect(shape).toHaveAttribute('data-phase', 'open')
  await app.close()
})

test('Settings offers how the island opens, and what stands in without a notch, only for the island', async () => {
  const { app, dir } = await launch({ args: ['--settings'] })
  const settings = await page(app, 'settings')
  const written = () => parse(readFileSync(join(dir, 'config.toml'), 'utf8')).app
  await settings.getByTestId('category-appearance').click()
  const island = settings.getByTestId('settings-appearance').locator('h2', { hasText: /^Island$/ })
  await expect(settings.getByTestId('island-opens-click')).toHaveCount(0)
  await expect(settings.getByTestId('without-notch-pill')).toHaveCount(0)
  await expect(island).toHaveCount(0)
  await settings.getByTestId('view-island').click()
  // In Appearance's Island section, last.
  await expect(island).toBeVisible()
  const section = settings.locator('section', { has: settings.locator('h2', { hasText: /^Island$/ }) })
  await expect(section.locator('.setting .label')).toHaveText(['Opens', 'Without a notch'])
  await settings.getByTestId('island-opens-click').click()
  await expect.poll(() => written().island_opens).toBe('click')
  await settings.getByTestId('island-opens-hover').click()
  await expect.poll(() => written().island_opens).toBe('hover')
  await settings.getByTestId('without-notch-nothing').click()
  await expect.poll(() => written().without_notch).toBe('nothing')
  await app.close()
})

test('a click on the notch again puts the open island back, as Esc does; a click in it does not', async () => {
  const { app, view: island } = await launch({ view: 'island', env: { PICO_NOTCH: '185x32' } })
  const shape = island.getByTestId('island')
  await hotkey(app)
  // Done growing: before then, below the notch is still beside it.
  await expect(shape).toHaveAttribute('data-settled', 'true')
  const middle = (await island.evaluate(() => innerWidth)) / 2
  // In it: the prompt, just below the notch.
  await island.mouse.click(middle, 60)
  await island.waitForTimeout(300)
  await expect(shape).toHaveAttribute('data-phase', 'open')
  // On the notch.
  await island.mouse.click(middle, 10)
  await expect(shape).toHaveAttribute('data-phase', 'rest')
  await app.close()
})
