// End to end: say it, and Pico does it. The app and its hub, with a stand-in for Claude that acts by
// what it's told (scripts/acting-claude): work shown under what started it, its questions as cards,
// stopping it, and trying again what couldn't be done.

import AxeBuilder from '@axe-core/playwright'
import { type Page, expect } from '@playwright/test'
import { hubView, launch, test, withStandIn } from './app'

/** Say `text`, as you would. */
async function say(view: Page, text: string) {
  const prompt = view.getByTestId('prompt')
  await prompt.pressSequentially(text)
  await prompt.press('Enter')
  await expect(prompt).toHaveText('')
}

const card = (view: Page) => view.getByTestId('card')
const task = (view: Page) => view.getByTestId('task')

test('work you hand off shows under what you said, in its project, and ends with a card of proof', async () => {
  const { view } = await launch({ env: withStandIn(['ingest']) })
  await say(view, 'fix the flaky test in ingest')
  await expect(task(view)).toHaveAttribute('data-state', 'done')
  await expect(task(view)).toContainText('Fix the flaky test in ingest')
  await expect(task(view)).toContainText('ingest')
  // The work says it: no "On it." as well.
  await expect(view.getByTestId('reply')).toHaveCount(0)
  await expect(card(view)).toHaveCount(1)
  await card(view).click()
  // What could come next, with what it leads to, under its name; the proof under a tab.
  await expect(view.locator('.card-option').first()).toContainText('Open a pull request')
  await expect(view.getByTestId('option-detail')).toHaveText('Others can review it')
  await view.locator('.card-tab').first().click()
  await expect(view.locator('.card-body')).toContainText('12 passed')
})

test('a question comes back to you with its ways compared; the answer goes on with the work', async () => {
  const { view } = await launch({ env: withStandIn() })
  await say(view, 'choose how to parse dates')
  await expect(task(view)).toHaveAttribute('data-state', 'asking')
  await expect(task(view)).toContainText('Waiting for you')
  // Return on what you said opens the card its work has up.
  await view.getByTestId('prompt').press('ArrowDown')
  await view.getByTestId('prompt').press('ArrowDown')
  await expect(view.locator('.said.selected')).toHaveCount(1)
  await view.getByTestId('prompt').press('Enter')
  const first = view.getByTestId('option-detail').first()
  await expect(first).toContainText('Changes one line')
  await expect(first).toContainText('done today')
  await view.getByTestId('prompt').press('Meta+1')
  await expect(task(view)).toHaveAttribute('data-state', 'done')
  await expect(card(view).last()).toContainText('Went the quick way')
})

test('a command it has to ask for waits for you, and runs once you allow it', async () => {
  const { view } = await launch({ env: withStandIn() })
  await say(view, 'run the tests')
  await expect(card(view)).toHaveCount(1)
  await expect(task(view)).toContainText('Waiting for you')
  await card(view).click()
  await expect(view.locator('.card-body')).toContainText('cargo test')
  await view.locator('.card-option', { hasText: 'Allow' }).first().click()
  await expect(task(view)).toHaveAttribute('data-state', 'done')
  await expect(card(view).last()).toContainText('The tests pass')
})

test('work under way stops at once: by its button, or ⌘. on what you said', async () => {
  const { view, dir } = await launch({ env: withStandIn() })
  await say(view, 'slow one')
  await expect(task(view)).toHaveAttribute('data-state', 'working')
  await view.getByTestId('stop').click()
  await expect(task(view)).toHaveAttribute('data-state', 'stopped')
  await expect(view.getByTestId('stop')).toHaveCount(0)
  await say(view, 'slow two')
  await expect(task(view).first()).toHaveAttribute('data-state', 'working')
  await view.getByTestId('prompt').press('ArrowDown')
  await view.getByTestId('prompt').press('Meta+.')
  await expect(task(view).first()).toHaveAttribute('data-state', 'stopped')
  expect((await hubView(dir)).tasks.map((t) => t.state)).toEqual(['stopped', 'stopped'])
})

test('a question is answered under it; what could not be done says why, and is tried again', async () => {
  const { view } = await launch({ env: withStandIn() })
  await say(view, 'hello there')
  await expect(view.getByTestId('reply')).toHaveText('Hello.')
  await expect(view.locator('[role=status]').filter({ hasText: 'Pico: Hello.' })).toHaveCount(1)
  await expect(task(view)).toHaveCount(0)
  await say(view, 'sign me in')
  const failed = view.getByTestId('not-done')
  await expect(failed).toContainText("Claude Code isn't signed in")
  await view.getByTestId('retry').click()
  // Tried, and the same again: nobody signed in meanwhile.
  await expect(view.getByText('Thinking…')).toHaveCount(0)
  await expect(failed).toContainText("Claude Code isn't signed in")
})

test('what comes of what you said is right for a screen reader', async () => {
  const { view } = await launch({ env: withStandIn(), config: '[accessibility]\nmotion = "reduced"\n' })
  await say(view, 'slow one')
  await expect(task(view)).toHaveAttribute('data-state', 'working')
  await expect(
    view.getByRole('option', { name: /You said “slow one”.*Slow one: working.*Command period/ }),
  ).toHaveCount(1)
  const found = await new AxeBuilder({ page: view }).setLegacyMode().disableRules(['region']).analyze()
  expect(found.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)).toEqual([])
})
