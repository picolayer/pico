// End to end: snoozing cards as you would. The button under the pointer and its menu, ⌘S from the
// keyboard, Custom snooze (a day from the calendar at a time, or a while from now), Show snoozed
// and Unsnooze, and Settings → Inbox → Snooze changing what every menu offers.

import { type Page, expect } from '@playwright/test'
import { snoozeText } from '../src/shared/snooze'
import { launch, page, putUp, test, written } from './app'

const options = (v: Page) =>
  v.getByTestId('snooze-option').evaluateAll((items) => items.map((i) => i.firstElementChild?.textContent ?? ''))
const snoozedOptions = (dir: string) => written(dir).inbox.snooze.options.map(snoozeText)

async function twoCards() {
  const running = await launch()
  await putUp(running.dir, { kind: 'note', priority: 'p2', title: 'CI is green again' })
  await putUp(running.dir, {
    kind: 'choice',
    priority: 'p1',
    title: 'The deploy stopped',
    options: [{ id: 'r', label: 'Retry' }],
  })
  await expect(running.view.getByTestId('card')).toHaveCount(2)
  return running
}

test('under the pointer a card shows its snooze button; the menu offers what Settings says, soonest first, and a pick puts the card out of sight', async () => {
  const { view: v } = await twoCards()
  const deploy = v.getByTestId('card').filter({ hasText: 'The deploy stopped' })
  const green = v.getByTestId('card').filter({ hasText: 'CI is green again' })
  await expect(deploy.getByTestId('snooze')).toBeHidden()
  await green.hover()
  await expect(green.getByTestId('snooze')).toBeVisible()
  await expect(deploy.getByTestId('snooze')).toBeHidden()
  await green.getByTestId('snooze').click()
  await expect(v.getByTestId('snooze-menu')).toBeVisible()
  const offered = await options(v)
  // Soonest first; where this evening's falls among them depends on the time of day.
  const soon = ['In 15 minutes', 'In 1 hour', 'In 3 hours']
  expect(offered.filter((o) => soon.includes(o))).toEqual(soon)
  expect(offered).toContain('Next week')
  for (const when of await v
    .getByTestId('snooze-option')
    .locator('[data-slot=dropdown-menu-shortcut]')
    .allTextContents())
    expect(when).toMatch(/\d:\d\d/)
  await expect(v.getByTestId('snooze-indefinitely')).toHaveText('Indefinitely')
  await expect(v.getByTestId('snooze-custom')).toHaveText('Custom…')
  // The card isn't opened by the click on its button.
  await expect(v.getByTestId('card-body')).toHaveCount(0)

  await v.getByTestId('snooze-option').filter({ hasText: 'In 1 hour' }).click()
  await expect(green).toHaveCount(0)
  await expect(v.getByTestId('announced')).toHaveText(/^Snoozed “CI is green again” until (\p{L}+ )?\d/u)
  await expect(v.getByTestId('prompt')).toBeFocused()

  // Show snoozed: there, faint, saying when it's back; its menu brings it back now.
  await v.getByTestId('prompt').press('Meta+g')
  await v.getByTestId('show-snoozed').click()
  await v.keyboard.press('Escape')
  await expect(green).toHaveAttribute('data-state', 'later')
  await expect(green.getByTestId('snoozed-until')).toHaveText(/\d:\d\d/)
  await green.hover()
  await green.getByTestId('snooze').click()
  await v.getByTestId('unsnooze').click()
  await expect(green).toHaveAttribute('data-state', 'up')
  await expect(v.getByTestId('announced')).toHaveText('CI is green again is back')
})

test('⌘S snoozes the card picked from the keyboard, open or not; Indefinitely keeps it until it’s brought back', async () => {
  const { view: v } = await twoCards()
  const prompt = v.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await expect(v.getByTestId('card-body')).toBeVisible()
  await prompt.press('Meta+s')
  await expect(v.getByTestId('snooze-menu')).toBeVisible()
  await expect(v.getByTestId('card').nth(0).getByTestId('snooze')).toBeVisible()
  // The keys are the menu's once it has the focus, a moment after it shows.
  await expect(v.locator('[data-testid=snooze-menu]:focus-within')).toBeVisible()
  await v.keyboard.press('ArrowUp')
  await expect(v.getByTestId('snooze-custom')).toHaveAttribute('data-highlighted')
  await v.keyboard.press('ArrowUp')
  await expect(v.getByTestId('snooze-indefinitely')).toHaveAttribute('data-highlighted')
  await v.keyboard.press('Enter')
  const deploy = v.getByTestId('card').filter({ hasText: 'The deploy stopped' })
  await expect(deploy).toHaveCount(0)
  await expect(v.getByTestId('announced')).toHaveText('Snoozed “The deploy stopped”')
  await expect(prompt).toBeFocused()
  await prompt.press('Meta+s')
  await expect(v.getByTestId('snooze-menu')).toBeVisible()
  await v.keyboard.press('Escape')
  await expect(v.getByTestId('snooze-menu')).toBeHidden()
  await expect(prompt).toBeFocused()
  await prompt.press('Meta+g')
  await v.getByTestId('show-snoozed').click()
  await v.keyboard.press('Escape')
  await expect(deploy).toHaveAttribute('data-state', 'later')
  await expect(deploy.getByTestId('snoozed-until')).toHaveText('Snoozed')
})

test('Custom snooze: a day from the calendar at a time typed, or a while from now; a time gone can’t be had', async () => {
  const { app, view: v } = await twoCards()
  const green = v.getByTestId('card').filter({ hasText: 'CI is green again' })
  const custom = async () => {
    await green.hover()
    await green.getByTestId('snooze').click()
    await v.getByTestId('snooze-custom').click()
    await expect(v.getByTestId('custom-snooze')).toBeVisible()
  }
  await custom()
  await expect(v.getByTestId('snooze-when')).toHaveText(/^Back (\p{L}+ )?\d/u)
  // Today at midnight: gone. (Today picked: late in the evening the dialog starts on tomorrow.)
  await v.getByTestId('snooze-date').click()
  await v.getByRole('button', { name: new Intl.DateTimeFormat('en', { dateStyle: 'full' }).format(new Date()) }).click()
  await expect(v.getByTestId('calendar')).toBeHidden()
  await v.getByTestId('snooze-time').fill('00:00')
  await expect(v.getByTestId('snooze-when')).toHaveText('That time has passed.')
  await expect(v.getByTestId('snooze-submit')).toBeDisabled()

  // The 15th of next month, at 9:30.
  const now = new Date()
  const day = new Date(now.getFullYear(), now.getMonth() + 1, 15)
  await v.getByTestId('snooze-date').click()
  await expect(v.getByTestId('calendar')).toBeVisible()
  await v.getByRole('button', { name: 'Next month' }).click()
  await v.getByRole('button', { name: new Intl.DateTimeFormat('en', { dateStyle: 'full' }).format(day) }).click()
  await expect(v.getByTestId('calendar')).toBeHidden()
  await expect(v.getByTestId('snooze-date')).toHaveText(
    new Intl.DateTimeFormat('en', { dateStyle: 'medium' }).format(day),
  )
  await v.getByTestId('snooze-time').fill('09:30')
  const month = new Intl.DateTimeFormat('en', { month: 'short' }).format(day)
  await expect(v.getByTestId('snooze-when')).toHaveText(new RegExp(`^Back ${month} 15, 9:30\\sAM$`))
  await v.getByTestId('snooze-time').press('Enter')
  await expect(v.getByTestId('custom-snooze')).toBeHidden()
  await expect(green).toHaveCount(0)

  // A while from now: two days.
  await v.getByTestId('prompt').press('Meta+g')
  await v.getByTestId('show-snoozed').click()
  await v.keyboard.press('Escape')
  await custom()
  await v.getByText('Duration').click()
  await v.getByTestId('snooze-amount').getByRole('textbox').fill('2')
  await v.getByTestId('snooze-unit').click()
  await v.getByRole('option', { name: 'days' }).click()
  const inTwoDays = new Intl.DateTimeFormat('en', { weekday: 'short' }).format(Date.now() + 2 * 86_400_000)
  await expect(v.getByTestId('snooze-when')).toHaveText(new RegExp(`^Back ${inTwoDays} `))
  await v.getByTestId('snooze-submit').click()
  await expect(green.getByTestId('snoozed-until')).toHaveText(new RegExp(`^${inTwoDays} `))

  // Edit snooze options: Settings, where they are.
  await custom()
  await v.getByTestId('edit-snooze-options').click()
  await expect(v.getByTestId('custom-snooze')).toBeHidden()
  const s = await page(app, 'settings')
  await expect(s.getByTestId('snooze-options')).toBeInViewport()
})

test('Settings → Inbox → Snooze: options changed, added and removed are written to config.toml and every menu offers them', async () => {
  const { app, view: v, dir } = await twoCards()
  await v.evaluate(() => (window as unknown as { pico: { openSettings(c: string): void } }).pico.openSettings('inbox'))
  const s = await page(app, 'settings')
  const rows = s.getByTestId('snooze-row')
  await expect(rows).toHaveCount(6)
  await expect(s.getByTestId('snooze-defaults')).toBeDisabled()

  // Which row says what, in order (the time of day moves Today's to the end once it's passed).
  const names = () =>
    rows.getByTestId('snooze-preview').evaluateAll((ps) => ps.map((p) => p.firstElementChild?.textContent ?? ''))
  const at = async (name: string) => (await names()).indexOf(name)

  // Changed, a row is kept at once but stays where it is until its ✓.
  const first = rows.nth(0).getByTestId('snooze-amount').getByRole('textbox')
  await first.fill('150')
  await first.press('Tab')
  await expect.poll(() => snoozedOptions(dir)[0]).toBe('in 150 minutes')
  await expect(rows.nth(0)).toContainText('In 150 minutes')
  await s.getByTestId('snooze-confirm').click()
  await expect.poll(async () => (await at('In 150 minutes')) > (await at('In 1 hour'))).toBe(true)
  expect(await at('In 150 minutes')).toBeLessThan(await at('In 3 hours'))
  await expect(s.getByTestId('snooze-confirm')).toHaveCount(0)

  await rows.filter({ hasText: 'Next week' }).getByTestId('snooze-remove').click()
  await expect(rows).toHaveCount(5)

  // Added, it's at the end, not kept (or offered) until it's confirmed; then it goes where it falls.
  await s.getByTestId('snooze-add').click()
  await expect(rows).toHaveCount(6)
  const added = rows.nth(5)
  await expect(added).toHaveAttribute('data-draft')
  await expect(added.getByTestId('snooze-kind')).toBeFocused()
  await expect(s.getByTestId('snooze-add')).toHaveCount(0)
  await added.getByTestId('snooze-kind').click()
  await s.getByRole('option', { name: 'Tomorrow' }).click()
  await added.getByTestId('snooze-time').fill('07:30')
  await expect(rows.nth(5)).toContainText('7:30 AM')
  expect(snoozedOptions(dir)).toHaveLength(5)
  await added.getByTestId('snooze-time').press('Enter')
  await expect
    .poll(() => snoozedOptions(dir).sort())
    .toEqual(['in 1 hour', 'in 150 minutes', 'in 3 hours', 'today at 18:00', 'tomorrow at 07:30', 'tomorrow at 09:00'])
  const times = () => rows.getByTestId('snooze-time').evaluateAll((ts) => ts.map((t) => (t as HTMLInputElement).value))
  await expect.poll(async () => (await times()).filter((t) => t !== '18:00')).toEqual(['07:30', '09:00'])

  // Added and thrown away: nothing kept.
  await s.getByTestId('snooze-add').click()
  await rows.nth(6).getByTestId('snooze-remove').click()
  await expect(rows).toHaveCount(6)
  expect(snoozedOptions(dir)).toHaveLength(6)

  // The inbox offers them as they are now.
  const green = v.getByTestId('card').nth(1)
  await green.hover()
  await green.getByTestId('snooze').click()
  await expect.poll(() => options(v)).toContain('In 150 minutes')
  expect(await options(v)).not.toContain('Next week')
  await v.keyboard.press('Escape')

  await s.getByTestId('snooze-defaults').click()
  await expect.poll(() => snoozedOptions(dir)[0]).toBe('in 15 minutes')
  await expect(rows).toHaveCount(6)
})

test('a card going while its menu is open (snoozed by it) leaves the menu where it was, not in the window’s corner', async () => {
  const { view: v } = await twoCards()
  const green = v.getByTestId('card').nth(1)
  await green.hover()
  await green.getByTestId('snooze').click()
  const menu = v.getByTestId('snooze-menu')
  await expect(menu).toBeVisible()
  // Grown in.
  await expect.poll(() => menu.evaluate((el) => el.getAnimations().length)).toBe(0)
  const before = (await menu.boundingBox())!
  // As snoozing it does: the card (and its button) leaves the list while the menu fades out.
  await green.evaluate((el) => {
    ;(el as HTMLElement).hidden = true
  })
  await v.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))))
  const after = (await menu.boundingBox())!
  expect([Math.round(after.x), Math.round(after.y)]).toEqual([Math.round(before.x), Math.round(before.y)])
})
