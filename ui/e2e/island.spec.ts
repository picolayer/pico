// The island against the real daemon, in a tab (`#island`): what's going on beside the notch,
// and the whole panel when the pointer comes over it.

import { expect, test, TOKEN } from './daemon'

test('the island shows what needs you beside the notch and opens into the panel under the pointer', async ({ page, daemon }) => {
  await page.goto(`${daemon.url}/#island&token=${TOKEN}`)
  const island = page.getByTestId('island')
  // The first time, it says where monism went.
  await expect(page.getByRole('status').filter({ hasText: 'monism lives here now' })).toBeVisible()
  await expect(page.getByLabel(/waiting on you/)).toBeVisible()
  await expect(page.getByLabel(/running/)).toBeVisible()

  await island.hover()
  await expect(island).toHaveAttribute('data-mode', 'open')
  const cards = page.getByRole('region', { name: 'Cards' })
  await expect(cards.getByTestId('card')).toHaveCount(5)
  await expect(cards).toContainText('Squash or merge PR #42?')

  // Typing in it: it stays open when the pointer goes elsewhere.
  await page.getByRole('textbox', { name: 'Message to monism' }).fill('why is CI red')
  await page.mouse.move(20, 700)
  await page.waitForTimeout(500)
  await expect(island).toHaveAttribute('data-mode', 'open')
  // Escape clears it, then puts the island away.
  await page.keyboard.press('Escape')
  await page.keyboard.press('Escape')
  await expect(island).toHaveAttribute('data-mode', 'closed')

  // Nothing typed: it closes as soon as the pointer leaves. (Pointing at the notch itself, the top
  // middle: the island may still be shrinking from closing a moment ago.)
  await page.mouse.move(page.viewportSize()!.width / 2, 4)
  await expect(island).toHaveAttribute('data-mode', 'open')
  await page.mouse.move(20, 700)
  await expect(island).toHaveAttribute('data-mode', 'closed')
})

test('in the light theme the island stays black, with what is in it on white', async ({ page, daemon }) => {
  await page.addInitScript(() => {
    localStorage.setItem('monism.theme', 'light')
    localStorage.setItem('monism.island.hinted', '1')
  })
  await page.goto(`${daemon.url}/#island&token=${TOKEN}`)
  const island = page.getByTestId('island')
  await island.hover()
  await expect(island).toHaveAttribute('data-mode', 'open')
  await expect(island).toHaveClass(/framed/)
  const background = (selector: string) => page.locator(selector).first().evaluate((el) => getComputedStyle(el).backgroundColor)
  expect(await background('[data-testid=island]')).toBe('rgb(0, 0, 0)')
  expect(await background('.prompt')).toBe('rgb(255, 255, 255)')
  expect(await background('.panel > .view')).toBe('rgb(255, 255, 255)')

  // Dark (chosen in Settings, in the island): all of it black, as before.
  await page.getByRole('button', { name: /settings/i }).first().click()
  await page.getByRole('radio', { name: 'dark' }).click()
  await expect(island).not.toHaveClass(/framed/)
  expect(await background('.panel > .view')).toBe('rgba(0, 0, 0, 0)')
})
