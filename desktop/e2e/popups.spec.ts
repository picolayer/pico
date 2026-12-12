// What's open over the inbox: in the island, which lets the pointer through everywhere but itself,
// any popup (a person's card, a popup over something on a card) takes every click while it shows,
// so none goes through to the app underneath.

import { expect } from '@playwright/test'
import { claim, hear, hotkey, launch, putUp, test } from './app'

interface Rect {
  x: number
  y: number
  width: number
  height: number
}

/** Where the island last said it is, for the app (in tests the app doesn't watch the pointer). */
const hot = (app: Awaited<ReturnType<typeof launch>>['app']) =>
  app.evaluate(() => (globalThis as { islandHot?: Rect | null }).islandHot ?? null)

test("in the island, a person's card and a popup over a card take every click while they show", async () => {
  const { app, view: island, dir } = await launch({ view: 'island' })
  await app.evaluate(({ BrowserWindow }) => {
    const w = BrowserWindow.getAllWindows().find((x) => x.webContents.getURL().includes('island.html'))
    w?.webContents.ipc.on('pico:island-hot', (_, rect) => {
      ;(globalThis as { islandHot?: unknown }).islandHot = rect
    })
  })
  await claim(dir, { key: 'person:sam', type: 'person', name: 'Sam Ortiz' })
  const message = await hear(dir, { source: 'slack', name: 'Sam Ortiz', person: 'person:sam', text: 'Can it wait?' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'Sam asks', about: ['person:sam'], from: [message.key] })
  await hotkey(app)
  await expect(island.getByTestId('card')).toHaveCount(1)
  const size = await island.evaluate(() => ({ width: innerWidth, height: innerHeight }))
  const whole = { x: 0, y: 0, ...size }
  await expect.poll(() => hot(app)).not.toEqual(whole)

  // A popup over someone on the card.
  await island.getByTestId('card').locator('[data-preview="person:sam"]').hover()
  await expect(island.getByTestId('preview')).toBeVisible()
  await expect.poll(() => hot(app)).toEqual(whole)

  // Their own card.
  await island.getByTestId('person-more').click()
  await expect(island.getByTestId('person-dialog')).toBeVisible()
  await island.mouse.move(0, size.height - 1)
  await expect(island.getByTestId('preview')).toBeHidden()
  await expect.poll(() => hot(app)).toEqual(whole)

  // Put away, the island takes it with it.
  await island.keyboard.press('Escape')
  await expect(island.getByTestId('person-dialog')).toBeHidden()
  await expect.poll(() => hot(app)).not.toEqual(whole)
})
