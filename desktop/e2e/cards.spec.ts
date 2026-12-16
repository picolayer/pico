// End to end: cards in the real app, from a real hub, done with by keys and clicks as you would.
// Each test is a story you can count on.

import { expect } from '@playwright/test'
import { cards, launch, putUp, rows, sayElsewhere, test } from './app'

const deploy = {
  kind: 'choice' as const,
  priority: 'p0' as const,
  title: 'The deploy stopped at a migration',
  summary: 'nothing was applied',
  blocks: [
    { type: 'facts' as const, facts: [{ label: 'Error', value: 'lock timeout', tone: 'bad' as const }] },
    { type: 'text' as const, text: 'The lock is gone now.' },
  ],
  options: [
    { id: 'retry', label: 'Retry' },
    { id: 'rollback', label: 'Roll back' },
  ],
  suggested: 'retry',
  why: 'Nothing was applied.',
}
const green = { kind: 'note' as const, priority: 'p2' as const, title: 'CI is green again' }

test('cards show above what you said, most urgent first, and stay new until opened, after a restart too', async () => {
  const { app, view, dir } = await launch()
  await sayElsewhere(dir, 'check the deploy')
  await putUp(dir, green)
  await putUp(dir, { kind: 'note', priority: 'p3', title: 'Usage this week' })
  await putUp(dir, deploy)
  await expect
    .poll(() => cards(view))
    .toEqual([
      ['The deploy stopped at a migration', 'up', 'new'],
      ['CI is green again', 'up', 'new'],
      ['Usage this week', 'up', 'new'],
    ])
  await expect.poll(() => rows(view)).toEqual([['check the deploy', 'now']])

  // ↓ picks the first card, → opens it: what it says, and what you can do.
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  const body = view.getByTestId('card-body')
  await expect(body).toContainText('The lock is gone now.')
  // Each option a button, the suggested one saying why; the facts under Details.
  await expect(view.getByTestId('action')).toHaveText(['RetryNothing was applied.', 'Roll back⌘2'])
  // The tabs come before what you can do.
  const order = await view
    .getByTestId('card-body')
    .evaluate((el) => [...el.children].map((c) => c.className).filter((c) => c === 'card-tabs' || c === 'card-options'))
  expect(order).toEqual(['card-tabs', 'card-options'])
  await expect(view.getByTestId('why')).toHaveText('Nothing was applied.')
  await expect(body).not.toContainText('lock timeout')
  await view.getByTestId('tab-details').click()
  await expect(view.getByTestId('card-about')).toContainText('lock timeout')
  await expect(prompt).toBeFocused()
  // Each action's key, drawn on its button and said with the card.
  await expect(view.getByTestId('action').first().locator('kbd svg')).toBeVisible()
  const picked = view.locator('[role=option][aria-selected=true]')
  await expect(picked).toHaveAccessibleDescription(/Retry: Return\. Roll back: Command 2\./)
  await expect.poll(() => cards(view)).toContainEqual(['The deploy stopped at a migration', 'up'])
  await app.close()

  const again = await launch({ dir })
  await expect.poll(() => cards(again.view)).toContainEqual(['The deploy stopped at a migration', 'up'])
  await expect.poll(() => cards(again.view)).toContainEqual(['CI is green again', 'up', 'new'])
})

test('Return opens the card, Return again takes its suggestion; held with Undo, it goes once the answer counts', async () => {
  const { view, dir } = await launch({ env: { PICO_HOLD_MS: '1500' } })
  await putUp(dir, deploy)
  await expect.poll(() => cards(view)).toHaveLength(1)
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('Enter')
  await expect(view.getByTestId('card-body')).toBeVisible()
  await prompt.press('Enter')
  await expect.poll(() => cards(view)).toEqual([['The deploy stopped at a migration', 'held']])
  await expect(view.locator('.card .outcome')).toHaveText('Chose “Retry”')
  await expect(view.getByTestId('undo')).toBeVisible()
  await expect(view.getByTestId('card-body')).toHaveCount(0)
  await expect.poll(() => cards(view), { timeout: 5000 }).toEqual([])
})

test('⌘2 takes the second option, and ⌘Z takes the answer back: the card is up again', async () => {
  const { view, dir } = await launch({ env: { PICO_HOLD_MS: '20000' } })
  await putUp(dir, deploy)
  await expect.poll(() => cards(view)).toHaveLength(1)
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await prompt.press('Meta+2')
  await expect(view.locator('.card .outcome')).toHaveText('Chose “Roll back”')
  await prompt.press('Meta+z')
  await expect.poll(() => cards(view)).toEqual([['The deploy stopped at a migration', 'up']])
})

test('a click opens a card and its buttons answer it; Undo takes it back; Done puts a note away', async () => {
  const { view, dir } = await launch({ env: { PICO_HOLD_MS: '20000' } })
  await putUp(dir, green)
  await expect.poll(() => cards(view)).toHaveLength(1)
  await view.locator('.card-head').click()
  await expect(view.getByTestId('action')).toHaveText(['Done'])
  await view.getByTestId('action').click()
  await expect(view.locator('.card .outcome')).toHaveText('Done')
  await expect(view.getByTestId('prompt')).toBeFocused()
  await view.getByTestId('undo').click()
  await expect.poll(() => cards(view)).toEqual([['CI is green again', 'up']])
})

test('a choice with no suggestion is never taken by Return; ← and Esc close a card before anything else', async () => {
  const { view, dir } = await launch()
  await putUp(dir, { ...deploy, suggested: undefined, why: undefined })
  await expect.poll(() => cards(view)).toHaveLength(1)
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('Enter')
  await prompt.press('Enter')
  await expect(view.getByTestId('card-body')).toBeVisible()
  expect((await cards(view))[0][1]).toBe('up')
  await expect(view.getByTestId('action')).toHaveText(['Retry⌘1', 'Roll back⌘2'])
  await prompt.press('ArrowLeft')
  await expect(view.getByTestId('card-body')).toHaveCount(0)
  await prompt.press('ArrowRight')
  await prompt.press('Escape')
  await expect(view.getByTestId('card-body')).toHaveCount(0)
  // Closed, nothing stays picked; ↓ picks it again.
  await expect(view.locator('.card.selected')).toHaveCount(0)
  await prompt.press('ArrowDown')
  await expect(view.locator('.card.selected')).toHaveCount(1)
})

test('the island and the window show the same cards', async () => {
  for (const name of ['island', 'window'] as const) {
    const { app, view, dir } = await launch({ view: name })
    await putUp(dir, deploy)
    await expect.poll(() => cards(view)).toEqual([['The deploy stopped at a migration', 'up', 'new']])
    await app.close()
  }
})

test('the pointer shades what a click would take: a card, and a menu’s item', async () => {
  const { view, dir } = await launch()
  await putUp(dir, green)
  await putUp(dir, { kind: 'note', priority: 'p3', title: 'Usage this week' })
  await expect(view.getByTestId('card')).toHaveCount(2)
  const shade = (l: ReturnType<typeof view.locator>) => l.evaluate((e) => getComputedStyle(e).backgroundColor)
  const clear = 'rgba(0, 0, 0, 0)'
  const second = view.getByTestId('card').nth(1)
  expect(await shade(second)).toBe(clear)
  await second.hover()
  expect(await shade(second)).not.toBe(clear)
  await view.getByTestId('prompt').hover()
  expect(await shade(second)).toBe(clear)

  await view.getByTestId('filter').click()
  await view.getByTestId('field-priorities').click()
  const p2 = view.getByTestId('check-p2')
  await p2.hover()
  await expect(p2).toHaveAttribute('data-highlighted')
  expect(await shade(p2)).not.toBe(clear)
})

test("a card opening taller than the list doesn't move it: its top stays where it was, and after it closes", async () => {
  const { view, dir } = await launch()
  const long = Array.from({ length: 30 }, (_, i) => ({
    type: 'text' as const,
    text: `Line ${i + 1} of what happened.`,
  }))
  await putUp(dir, { kind: 'note', priority: 'p0', title: 'A long story', blocks: long })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  await expect.poll(() => cards(view)).toHaveLength(2)
  const card = view.getByTestId('card').first()
  const top = () => card.evaluate((el) => el.getBoundingClientRect().top)
  const before = await top()
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await expect(view.getByTestId('card-body')).toBeVisible()
  expect(await top()).toBe(before)
  await prompt.press('Escape')
  await expect(view.getByTestId('card-body')).toHaveCount(0)
  expect(await top()).toBe(before)
})

test('a card further down opens where it is: the list doesn’t scroll to it', async () => {
  const { view, dir } = await launch()
  const long = Array.from({ length: 30 }, (_, i) => ({
    type: 'text' as const,
    text: `Line ${i + 1} of what happened.`,
  }))
  for (let i = 0; i < 4; i++) await putUp(dir, { kind: 'note', priority: 'p0', title: `Above ${i}` })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'A long story', blocks: long })
  await putUp(dir, { kind: 'note', priority: 'p3', title: 'Below' })
  await expect.poll(() => cards(view)).toHaveLength(6)
  const card = view.getByTestId('card').nth(4)
  const top = () => card.evaluate((el) => Math.round(el.getBoundingClientRect().top))
  const before = await top()
  await card.locator('.card-head').click()
  await expect(view.getByTestId('card-body')).toBeVisible()
  expect(await top()).toBe(before)
  await view.getByTestId('prompt').press('Escape')
  await expect(view.getByTestId('card-body')).toHaveCount(0)
  expect(await top()).toBe(before)
})

test('the rightmost button puts a card away, nothing more to do: a note Done, a decision dismissed; Undo takes it back', async () => {
  const { view, dir } = await launch({ env: { PICO_HOLD_MS: '20000' } })
  await putUp(dir, deploy)
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green again' })
  await expect.poll(() => cards(view)).toHaveLength(2)
  const decision = view.getByTestId('card').first()
  await decision.hover()
  await expect(decision.getByTestId('finish')).toHaveAttribute('title', 'Dismiss: nothing more to do')
  await decision.getByTestId('finish').click()
  await expect
    .poll(async () => (await cards(view))[0].slice(0, 2))
    .toEqual(['The deploy stopped at a migration', 'held'])
  await expect(decision).toContainText('Done')
  await decision.getByTestId('undo').click()
  await expect.poll(async () => (await cards(view))[0][1]).toBe('up')
  const note = view.getByTestId('card').nth(1)
  await note.hover()
  await expect(note.getByTestId('finish')).toHaveAttribute('title', 'Done')
  await note.getByTestId('finish').click()
  await expect.poll(async () => (await cards(view))[1][1]).toBe('held')
})

test("a decision's options show their words whole, however many, each as wide as the others; a note's Done as wide as its words", async () => {
  const { view, dir } = await launch({ view: 'window' })
  const long =
    'Ship the new token format today behind a flag that is off for the mobile app, and turn it on for everyone once their Friday release is out'
  await putUp(dir, {
    kind: 'choice',
    priority: 'p1',
    title: 'Can the auth change wait?',
    options: [
      { id: 'flag', label: long },
      { id: 'wait', label: 'Wait until Monday' },
    ],
    suggested: 'wait',
  })
  await putUp(dir, green)
  await expect(view.getByTestId('card')).toHaveCount(2)
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  const [first, second] = await view
    .getByTestId('action')
    .evaluateAll((els) =>
      els.map((el) => ({ ...el.getBoundingClientRect().toJSON(), cut: el.scrollWidth > el.clientWidth })),
    )
  expect(first.cut).toBe(false)
  // On more than one line, and as wide as the short one.
  expect(first.height).toBeGreaterThan(second.height * 1.4)
  expect(first.width).toBe(second.width)
  await expect(view.getByTestId('action').first()).toContainText(long)

  await view.getByTestId('card').last().locator('.card-head').click()
  await expect(view.getByTestId('action')).toHaveText(['Done'])
  const done = (await view.getByTestId('action').boundingBox())!
  const body = (await view.getByTestId('card-body').boundingBox())!
  expect(done.width).toBeLessThan(body.width / 2)
})
