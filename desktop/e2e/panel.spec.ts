// End to end: the real panel in the real app, driven by keyboard input as you would, against a
// real hub. Each test is a story you can count on.

import { expect } from '@playwright/test'
import { dismissed, launch, rows, sayElsewhere, test } from './app'

test('what you send shows at once as "now", is kept by the hub, and is there after a restart', async () => {
  const { app, view: panel, dir } = await launch()
  await panel.getByTestId('prompt').fill('fix the flaky test')
  await panel.getByTestId('prompt').press('Enter')
  await expect.poll(() => rows(panel)).toEqual([['fix the flaky test', 'now']])
  await expect(panel.getByTestId('prompt')).toHaveValue('')
  await app.close()

  const again = await launch({ dir })
  await expect.poll(() => rows(again.view)).toEqual([['fix the flaky test', 'now']])
  await again.app.close()
})

test('what someone else tells the hub shows up live', async () => {
  const { app, view: panel, dir } = await launch()
  await expect(panel.getByText('What you tell Pico shows here.')).toBeVisible()
  await sayElsewhere(dir, 'from the phone')
  await expect.poll(() => rows(panel)).toEqual([['from the phone', 'now']])
  await app.close()
})

test('Esc clears what you typed, then puts the panel away', async () => {
  const { app, view: panel } = await launch()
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
  const { app, view: panel } = await launch()
  await panel.getByTestId('prompt').fill('   ')
  await panel.getByTestId('prompt').press('Enter')
  await expect(panel.getByText('What you tell Pico shows here.')).toBeVisible()
  expect(await rows(panel)).toEqual([])
  await app.close()
})

test('↑ and ↓ pick a row, and Esc lets it go before anything else', async () => {
  const { app, view: panel, dir } = await launch()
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

test('the caret is 2 points wide, where you type, and gone while text is selected', async () => {
  const { app, view: panel } = await launch()
  const prompt = panel.getByTestId('prompt')
  const caret = panel.locator('.caret')
  // Where the text up to `n` characters ends, measured as the page lays out text, not as the caret does.
  const end = (n: number) =>
    prompt.evaluate((el: HTMLInputElement, n) => {
      const s = getComputedStyle(el)
      const span = document.createElement('span')
      span.style.font = s.font
      span.style.whiteSpace = 'pre'
      span.style.position = 'absolute'
      span.textContent = el.value.slice(0, n)
      document.body.append(span)
      const width = span.getBoundingClientRect().width
      span.remove()
      return el.getBoundingClientRect().left + parseFloat(s.paddingLeft) + width
    }, n)
  // How far the caret is from there (it's drawn a moment after the text changes), and how wide.
  const off = async (n: number) => {
    const box = await caret.boundingBox()
    return box ? Math.abs(box.x - (await end(n))) : Infinity
  }

  await prompt.fill('hello there')
  await expect.poll(() => off(11)).toBeLessThan(1)
  expect((await caret.boundingBox())?.width).toBe(2)
  await prompt.press('ArrowLeft')
  await prompt.press('ArrowLeft')
  await expect.poll(() => off(9)).toBeLessThan(1)
  await prompt.press('Meta+a')
  await expect(caret).toHaveCount(0)
  await prompt.press('ArrowRight')
  await expect(caret).toHaveCount(1)
  await app.close()
})

test('the row picked with ↓ stays in sight as it moves past the bottom of the list', async () => {
  const { app, view: panel, dir } = await launch()
  for (let i = 0; i < 30; i++) await sayElsewhere(dir, `request ${i + 1}`)
  await expect.poll(() => rows(panel)).toHaveLength(30)
  for (let i = 0; i < 25; i++) await panel.getByTestId('prompt').press('ArrowDown')
  await expect(panel.locator('.row.selected .text')).toHaveText('request 6')
  await expect(panel.locator('.row.selected')).toBeInViewport()
  await app.close()
})
