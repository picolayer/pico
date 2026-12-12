// End to end: how you look at the inbox (find, unread only, filters, display options) in the real
// app, against a real hub. Each test is a story you can count on.

import { type Page, expect } from '@playwright/test'
import { launch, putUp, sayElsewhere, test } from './app'

/** What the inbox shows, top to bottom: each row's words, and each group's name as "# name". */
const shown = (view: Page) =>
  view
    .getByTestId('requests')
    .evaluate((list) =>
      [
        ...list.querySelectorAll(
          '[data-testid=group], [data-testid=card]:not([hidden]) .text, [data-testid=row]:not([hidden]) .text',
        ),
      ].map((el) => (el.matches('[data-testid=group]') ? `# ${el.textContent}` : (el.textContent ?? ''))),
    )

/** An inbox with four cards, one opened, and two things you said. */
async function filled() {
  const running = await launch()
  const { dir, view } = running
  await sayElsewhere(dir, 'fix the flaky test')
  await putUp(dir, { kind: 'note', priority: 'p3', title: 'Usage this week', summary: 'it resets Monday' })
  await putUp(dir, { kind: 'choice', priority: 'p2', title: 'Pick a name', options: [{ id: 'a', label: 'A' }] })
  await putUp(dir, { kind: 'note', priority: 'p1', title: 'PR #518 merged' })
  await putUp(dir, {
    kind: 'choice',
    priority: 'p0',
    title: 'The deploy stopped',
    options: [{ id: 'r', label: 'Retry' }],
  })
  await sayElsewhere(dir, 'check the deploy')
  await expect.poll(() => shown(view)).toHaveLength(6)
  // Opened (so no longer new): the merged PR.
  const prompt = view.getByTestId('prompt')
  for (let i = 0; i < 2; i++) await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await prompt.press('Escape')
  await prompt.press('Escape')
  return running
}

test('⌘F finds what has every word typed; Return goes to it; Esc clears, then closes', async () => {
  const { app, view } = await filled()
  const prompt = view.getByTestId('prompt')
  await prompt.press('Meta+f')
  const find = view.getByTestId('find')
  await expect(find).toBeFocused()
  await view.keyboard.type('deploy')
  await expect.poll(() => shown(view)).toEqual(['The deploy stopped', 'check the deploy'])
  await view.keyboard.type(' check')
  await expect.poll(() => shown(view)).toEqual(['check the deploy'])
  await find.press('Enter')
  await expect(prompt).toBeFocused()
  await expect(view.locator('.row.selected .text')).toHaveText('check the deploy')
  await find.focus()
  await find.press('Escape')
  await expect(find).toHaveValue('')
  await expect.poll(() => shown(view)).toHaveLength(6)
  await find.press('Escape')
  await expect(view.getByTestId('find-bar')).toHaveCount(0)
  await expect(prompt).toBeFocused()
  await app.close()
})

test('Show unread only shows the cards not opened yet, and says so on its button', async () => {
  const { app, view } = await filled()
  const unread = view.getByTestId('unread-only')
  await unread.click()
  await expect(unread).toHaveAttribute('aria-pressed', 'true')
  await expect.poll(() => shown(view)).toEqual(['The deploy stopped', 'Pick a name', 'Usage this week'])
  await unread.click()
  await expect.poll(() => shown(view)).toHaveLength(6)
  await app.close()
})

test('Add filter… finds a field, ticks its values, and the filter shows as a chip that changes or goes', async () => {
  const { app, view } = await filled()
  await view.getByTestId('filter').click()
  await expect(view.getByLabel('Add filter')).toBeFocused()
  await view.keyboard.type('prio')
  await expect(view.getByTestId('field-types')).toBeHidden()
  await view.getByTestId('field-priorities').click()
  await view.getByTestId('check-p0').click()
  await view.getByTestId('check-p1').click()
  await expect.poll(() => shown(view)).toEqual(['The deploy stopped', 'PR #518 merged'])
  await view.keyboard.press('Escape')
  await view.keyboard.press('Escape')
  await expect(view.getByTestId('chip-priorities')).toHaveText(/Priorityis any of.*2 priorities/)
  await expect(view.getByTestId('prompt')).toBeFocused()

  // The chip's value: a click opens its values to change.
  await view.getByTestId('chip-priorities-value').click()
  await view.getByTestId('check-p1').click()
  await expect.poll(() => shown(view)).toEqual(['The deploy stopped'])
  await view.keyboard.press('Escape')
  await expect(view.getByTestId('chip-priorities')).toHaveText(/Priorityis.*Urgent/)

  await view.getByTestId('chip-priorities-clear').click()
  await expect(view.getByTestId('filters')).toHaveCount(0)
  await expect.poll(() => shown(view)).toHaveLength(6)
  await app.close()
})

test('⇧⌘F opens Add filter…; nothing matching says so; a type filter keeps what you said apart', async () => {
  const { app, view } = await filled()
  await view.getByTestId('prompt').press('Meta+Shift+f')
  await expect(view.getByLabel('Add filter')).toBeFocused()
  await view.keyboard.type('zzz')
  await expect(view.getByText('No such filter')).toBeVisible()
  await view.keyboard.press('Escape')
  await view.getByTestId('filter').click()
  await view.getByTestId('field-types').click()
  await view.getByTestId('check-request').click()
  await expect.poll(() => shown(view)).toEqual(['check the deploy', 'fix the flaky test'])
  await view.keyboard.press('Escape')
  await view.keyboard.press('Escape')
  await expect(view.getByTestId('chip-types')).toHaveText(/Typeis.*What you said/)
  await app.close()
})

test('display options order and group the inbox, and the lens is kept after a restart, but not what was found', async () => {
  const { app, view, dir } = await filled()
  await view.getByTestId('prompt').press('Meta+g')
  await view.getByTestId('ordering-oldest').click()
  await expect
    .poll(() => shown(view))
    .toEqual([
      'fix the flaky test',
      'Usage this week',
      'Pick a name',
      'PR #518 merged',
      'The deploy stopped',
      'check the deploy',
    ])
  await view.getByTestId('grouping-type').click()
  await view.getByTestId('unread-first').click()
  await expect
    .poll(() => shown(view))
    .toEqual([
      '# Decisions',
      'Pick a name',
      'The deploy stopped',
      '# Notes',
      'Usage this week',
      'PR #518 merged',
      '# What you said',
      'fix the flaky test',
      'check the deploy',
    ])
  await view.keyboard.press('Escape')
  await view.getByTestId('prompt').press('Meta+f')
  await view.keyboard.type('deploy')
  await app.close()

  const again = await launch({ dir })
  await expect.poll(() => shown(again.view)).toHaveLength(9)
  await expect(again.view.getByTestId('find-bar')).toHaveCount(0)
  await again.app.close()
})

test('each card leads with how soon it needs you, as Linear marks it, then its kind: a signpost for a decision, a scroll for a note', async () => {
  const { app, view } = await filled()
  const urgent = view.locator('[data-testid=card]', { hasText: 'The deploy stopped' }).locator('svg.priority')
  await expect(urgent).toHaveClass(/urgent/)
  const bars = (title: string) =>
    view
      .locator('[data-testid=card]', { hasText: title })
      .locator('svg.priority rect')
      .evaluateAll((rects) => rects.filter((r) => r.getAttribute('opacity') === '1').length)
  expect([await bars('PR #518 merged'), await bars('Pick a name'), await bars('Usage this week')]).toEqual([3, 2, 1])
  const kind = (title: string) => view.locator('[data-testid=card]', { hasText: title }).locator('svg.lead')
  await expect(kind('Pick a name')).toHaveClass(/lucide-signpost/)
  await expect(kind('PR #518 merged')).toHaveClass(/lucide-scroll-text/)
  await view.getByTestId('filter').click()
  await view.getByTestId('field-types').click()
  await expect(view.getByTestId('check-choice').locator('svg')).toHaveClass(/lucide-signpost/)
  await app.close()
})

test('in the island, a popup reaches past the island and a click beside it closes the popup, not the island', async () => {
  const { app, view, dir } = await launch({ view: 'island' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  await app.evaluate(() => (globalThis as unknown as { picoTesting: { hotkey(): void } }).picoTesting.hotkey())
  await expect(view.getByTestId('island')).toHaveAttribute('data-phase', 'open')
  await view.getByTestId('filter').click()
  await expect(view.getByLabel('Add filter')).toBeFocused()
  await view.mouse.click(5, 300)
  await expect(view.getByLabel('Add filter')).toHaveCount(0)
  await expect(view.getByTestId('island')).toHaveAttribute('data-phase', 'open')
  await app.close()
})

test('in the island, a field’s values open to the right of the filter menu, all of them in sight', async () => {
  const { app, view, dir } = await launch({ view: 'island' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  await app.evaluate(() => (globalThis as unknown as { picoTesting: { hotkey(): void } }).picoTesting.hotkey())
  await expect(view.getByTestId('island')).toHaveAttribute('data-phase', 'open')
  for (const field of ['types', 'priorities']) {
    await view.getByTestId('filter').click()
    await view.getByTestId(`field-${field}`).click()
    const values = view.locator('[data-slot=dropdown-menu-sub-content]')
    await expect(values).toHaveAttribute('data-side', 'inline-end')
    const box = await values.boundingBox()
    const width = await view.evaluate(() => innerWidth)
    expect(box && box.x + box.width).toBeLessThanOrEqual(width)
    await view.keyboard.press('Escape')
    await expect(view.getByLabel('Add filter')).toHaveCount(0)
  }
  await app.close()
})

test('a popup’s keys are its own: ↓ moves in it, not in the inbox, and Esc closes it, not the island', async () => {
  const { app, view, dir } = await launch({ view: 'island' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  await app.evaluate(() => (globalThis as unknown as { picoTesting: { hotkey(): void } }).picoTesting.hotkey())
  await expect(view.getByTestId('island')).toHaveAttribute('data-phase', 'open')
  await view.getByTestId('filter').click()
  await expect(view.getByLabel('Add filter')).toBeFocused()
  await view.keyboard.press('ArrowDown')
  await expect(view.getByTestId('field-types')).toHaveAttribute('data-highlighted')
  await expect(view.locator('.card.selected')).toHaveCount(0)
  await view.keyboard.press('Escape')
  await expect(view.getByLabel('Add filter')).toHaveCount(0)
  await expect(view.getByTestId('prompt')).toBeFocused()
  await expect(view.getByTestId('island')).toHaveAttribute('data-phase', 'open')
  await app.close()
})

test('with unread first, an unread card opened stays where it is until it closes', async () => {
  const { app, view } = await filled()
  const prompt = view.getByTestId('prompt')
  await prompt.press('Meta+g')
  await view.getByTestId('unread-first').click()
  await view.keyboard.press('Escape')
  const order = ['The deploy stopped', 'Pick a name', 'Usage this week', 'PR #518 merged']
  await expect.poll(async () => (await shown(view)).slice(0, 4)).toEqual(order)
  await prompt.press('ArrowDown')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  // Opened, it's read (on every device), and still where it was.
  await expect(view.locator('[data-testid=card][data-new]')).toHaveCount(2)
  expect((await shown(view)).slice(0, 4)).toEqual(order)
  await prompt.press('Escape')
  await expect
    .poll(async () => (await shown(view)).slice(0, 4))
    .toEqual(['The deploy stopped', 'Usage this week', 'PR #518 merged', 'Pick a name'])
  await expect(view.locator('.card.selected')).toHaveCount(0)
  await prompt.press('ArrowDown')
  await expect(view.locator('.card.selected .text')).toHaveText('Pick a name')
  await app.close()
})

test('a popup over the island closes as the island goes back into the notch', async () => {
  const { app, view, dir } = await launch({ view: 'island' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  const hotkey = () =>
    app.evaluate(() => (globalThis as unknown as { picoTesting: { hotkey(): void } }).picoTesting.hotkey())
  await hotkey()
  await expect(view.getByTestId('island')).toHaveAttribute('data-phase', 'open')
  await view.getByTestId('display').click()
  await expect(view.getByTestId('ordering-priority')).toBeVisible()
  await hotkey()
  await expect(view.getByTestId('ordering-priority')).toHaveCount(0)
  await expect(view.getByTestId('island')).not.toHaveAttribute('data-phase', 'open')
  await app.close()
})
