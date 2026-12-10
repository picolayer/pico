// End to end: the real panel in the real app, driven by keyboard input as you would, against a
// real hub. Each test is a story the GPUI panel's tests tell too (crates/app/tests/spotlight.rs).

import { expect, test } from '@playwright/test'
import { dismissed, launch, rows, sayElsewhere } from './app'

test('what you send shows at once as "now", is kept by the hub, and is there after a restart', async () => {
  const { app, panel, dir } = await launch()
  await panel.getByTestId('prompt').fill('fix the flaky test')
  await panel.getByTestId('prompt').press('Enter')
  await expect.poll(() => rows(panel)).toEqual([['fix the flaky test', 'now']])
  await expect(panel.getByTestId('prompt')).toHaveValue('')
  await app.close()

  const again = await launch({ dir })
  await expect.poll(() => rows(again.panel)).toEqual([['fix the flaky test', 'now']])
  await again.app.close()
})

test('what someone else tells the hub shows up live', async () => {
  const { app, panel, dir } = await launch()
  await expect(panel.getByText('What you tell Pico shows here.')).toBeVisible()
  await sayElsewhere(dir, 'from the phone')
  await expect.poll(() => rows(panel)).toEqual([['from the phone', 'now']])
  await app.close()
})

test('Esc clears what you typed, then puts the panel away', async () => {
  const { app, panel } = await launch()
  const prompt = panel.getByTestId('prompt')
  await prompt.fill('half a thought')
  const before = await dismissed(app)
  await prompt.press('Escape')
  await expect(prompt).toHaveValue('')
  expect(await dismissed(app)).toBe(before)
  await prompt.press('Escape')
  await expect.poll(() => dismissed(app)).toBe(before + 1)
  await app.close()
})

test('a blank prompt sends nothing', async () => {
  const { app, panel } = await launch()
  await panel.getByTestId('prompt').fill('   ')
  await panel.getByTestId('prompt').press('Enter')
  await expect(panel.getByText('What you tell Pico shows here.')).toBeVisible()
  expect(await rows(panel)).toEqual([])
  await app.close()
})

test('↑ and ↓ pick a row, and Esc lets it go before anything else', async () => {
  const { app, panel, dir } = await launch()
  await sayElsewhere(dir, 'first')
  await sayElsewhere(dir, 'second')
  await expect.poll(() => rows(panel)).toHaveLength(2)
  const prompt = panel.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowDown')
  await expect(panel.locator('.row.selected .text')).toHaveText('first')
  await prompt.press('ArrowUp')
  await expect(panel.locator('.row.selected .text')).toHaveText('second')
  const before = await dismissed(app)
  await prompt.press('Escape')
  await expect(panel.locator('.row.selected')).toHaveCount(0)
  expect(await dismissed(app)).toBe(before)
  await app.close()
})
