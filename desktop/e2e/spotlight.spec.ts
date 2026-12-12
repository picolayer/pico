// The spotlight panel opens where you are: on the screen the pointer is on, wherever it was last.

import { expect } from '@playwright/test'
import { hotkey, launch, test } from './app'

test('the panel opens centred on the screen the pointer is on, wherever it was before', async () => {
  const { app } = await launch()
  // Left where a screen used to be (unplugged, say).
  await app.evaluate(({ BrowserWindow }) => {
    const w = BrowserWindow.getAllWindows().find((x) => x.webContents.getURL().includes('panel.html'))
    w?.hide()
    w?.setPosition(-9000, -9000)
  })
  await hotkey(app)
  const placed = await app.evaluate(({ BrowserWindow, screen }) => {
    const w = BrowserWindow.getAllWindows().find((x) => x.webContents.getURL().includes('panel.html'))
    const d = screen.getDisplayNearestPoint(screen.getCursorScreenPoint()).bounds
    const b = w?.getBounds()
    return b && { centre: b.x + b.width / 2, screen: d.x + d.width / 2, top: b.y, from: d.y, to: d.y + d.height }
  })
  expect(placed).toBeDefined()
  expect(Math.abs((placed?.centre ?? 0) - (placed?.screen ?? 1))).toBeLessThanOrEqual(1)
  expect(placed?.top).toBeGreaterThanOrEqual((placed?.from ?? 0) - 40)
  expect(placed?.top).toBeLessThan(placed?.to ?? 0)
})
