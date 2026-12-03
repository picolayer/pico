// The panel against the real daemon: what a person sees and does, end to end.

import { type Page } from '@playwright/test'
import { type Daemon, TOKEN, expect, test } from './daemon'

async function signIn(page: Page, daemon: Daemon) {
  await page.goto(`${daemon.url}/#token=${TOKEN}`)
  await expect(page.getByText('● live')).toBeVisible()
}

const cards = (page: Page) => page.getByRole('region', { name: 'Cards' })
const card = (page: Page, text: string) => cards(page).getByTestId('card').filter({ hasText: text })
const section = (page: Page, name: string) => page.getByRole('region', { name, exact: true })
const prompt = (page: Page) => page.getByRole('textbox', { name: 'Message to monism' })
const view = (page: Page, name: 'cards' | 'tasks' | 'history') =>
  page.getByRole('navigation', { name: 'Views' }).getByRole('button', { name: new RegExp(`^${name}`) }).click()

test('the default view is cards: decisions, then what finished and what is blocked', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await expect(cards(page).getByTestId('card')).toHaveCount(5)
  const order = await cards(page).getByTestId('card').allTextContents()
  expect(order[0]).toContain('Squash or merge PR #42?')
  expect(order[1]).toContain('Allow Bash: rm -rf target?')
  expect(order[2]).toContain('Migrate staging: blocked') // P1, before the done cards
  await expect(card(page, 'Migrate staging: blocked')).toContainText('Staging DB is down')
  await expect(card(page, 'Bump serde').getByRole('link', { name: /pull\/43/ })).toBeVisible()
  await card(page, 'README refresh').click() // facts show on the selected card
  await expect(card(page, 'README refresh')).toContainText(/proof\s*none given/)
  await expect(page.getByRole('region', { name: 'in progress' })).toHaveCount(0)

  await page.keyboard.press('Tab')
  await expect(section(page, 'in progress')).toContainText('Fix flaky ingest test')
  await expect(section(page, 'blocked')).toContainText('Staging DB is down')
})

test('a card goes when you dismiss it', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await card(page, 'Bump serde').click()
  await page.keyboard.press('ControlOrMeta+Backspace')
  await expect(card(page, 'Bump serde')).toHaveCount(0)
  const brief = await (await daemon.api('/v1/brief')).json()
  expect(brief.cards.map((c: { title: string }) => c.title)).not.toContain('Bump serde')
})

test('the token is kept and taken out of the address bar', async ({ page, daemon }) => {
  await signIn(page, daemon)
  expect(page.url()).toBe(`${daemon.url}/`)
  await page.reload()
  await expect(page.getByText('● live')).toBeVisible()
})

test('allowing a permission from the keyboard lets the worker finish', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.keyboard.press('ArrowDown')
  await expect(cards(page).getByTestId('card').nth(1)).toContainText('$ rm -rf target')
  await page.keyboard.press('ControlOrMeta+1')

  await expect(page.getByText('Allow Bash: rm -rf target?')).toHaveCount(0)
  await expect(card(page, 'Clean build cache')).toContainText('Freed 2.1 GB')
})

test('answering a question with the mouse', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.getByText('Squash or merge PR #42?').click()
  await page.getByRole('button', { name: /merge$/ }).click()
  await expect(card(page, 'Land PR #42')).toContainText('Merged PR #42')
  await expect(card(page, 'Land PR #42').getByRole('link', { name: /pull\/42/ })).toBeVisible()
})

test('telling monism to do something starts a worker', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await prompt(page).fill('in /code/web: Add a dark mode toggle')
  await prompt(page).press('Enter')
  const request = page.getByRole('region', { name: 'Requests' }).getByTestId('request')
  await expect(request).toContainText('in /code/web: Add a dark mode toggle')
  await expect(request.getByRole('button', { name: /Add a dark mode toggle/ })).toContainText(/t\d+/) // handed off
  await view(page, 'tasks')
  await expect(section(page, 'in progress')).toContainText('Add a dark mode toggle')
})

test('stop all stops every worker after you confirm', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.getByRole('button', { name: /stop all/ }).click()
  await page.getByRole('alertdialog').getByRole('button', { name: 'stop all' }).click()
  await expect(page.locator('footer').getByRole('button', { name: /stop all/ })).toBeDisabled()
  const brief = await (await daemon.api('/v1/brief')).json()
  expect(brief.in_progress).toEqual([])
})

test('an answer from somewhere else shows up here', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await expect(card(page, 'Squash or merge PR #42?')).toHaveCount(1)
  const resp = await daemon.api('/v1/decisions/1/answer', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ answer: 'squash' }),
  })
  expect(resp.ok).toBe(true)
  await expect(card(page, 'Squash or merge PR #42?')).toHaveCount(0)
  await expect(card(page, 'Land PR #42')).toContainText('Merged PR #42')
})

test('without a token it asks you to connect, and a pasted token works', async ({ page, daemon }) => {
  await page.goto(daemon.url)
  await expect(page.getByText("monism isn't connected")).toBeVisible()
  await page.getByLabel(/paste the token/).fill(TOKEN)
  await page.getByRole('button', { name: 'connect' }).click()
  await expect(cards(page)).toContainText('Squash or merge PR #42?')
})

test('a wrong token signs you out', async ({ page, daemon }) => {
  await page.goto(`${daemon.url}/#token=wrong`)
  await expect(page.getByText("monism isn't connected")).toBeVisible()
})

test('what you do in the panel ends up in the log, with the worker events around it', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('ControlOrMeta+1')
  await expect(card(page, 'Clean build cache')).toContainText('Freed 2.1 GB')

  await expect
    .poll(async () => {
      const { entries } = await (await daemon.api('/v1/log?task=t6')).json()
      return entries.map((e: { kind: string; body: { event?: string | { type: string } } }) =>
        e.kind === 'ui' ? `ui:${e.body.event}` : e.kind === 'worker_event' ? `worker:${(e.body.event as { type: string }).type}` : e.kind,
      )
    })
    .toEqual(expect.arrayContaining(['ui:selected', 'ui:answered', 'decision_answered', 'worker:turn_ended']))
  const { entries } = await (await daemon.api('/v1/log?kind=api')).json()
  expect(entries.some((e: { body: { path: string; client: string } }) => e.body.path === '/v1/decisions/d2/answer' || e.body.client === 'browser')).toBe(true)
})

test('scrolling moves the list under the pointer, never the page', async ({ page, daemon }) => {
  // Enough conversation to overflow: the offline lead answers anything that isn't `in <path>: ...`.
  for (let i = 0; i < 14; i++) {
    await daemon.api('/v1/messages', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ text: `question ${i}` }),
    })
  }
  await page.setViewportSize({ width: 900, height: 700 })
  await signIn(page, daemon)
  await view(page, 'history')
  const conversation = page.locator('.view.history')
  await expect(page.getByRole('list', { name: 'Conversation' }).getByRole('listitem')).not.toHaveCount(0)
  await expect.poll(() => conversation.evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(true)

  const panelTop = async () => (await page.locator('main.panel').boundingBox())!.y
  const before = await panelTop()
  const box = (await conversation.boundingBox())!
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
  await page.mouse.wheel(0, -400)
  await expect.poll(() => conversation.evaluate((el) => el.scrollHeight - el.scrollTop - el.clientHeight)).toBeGreaterThan(100)
  // Past the end of the list: the page stays put.
  await page.mouse.wheel(0, -5000)
  await page.mouse.wheel(0, 5000)
  await page.mouse.wheel(0, 5000)
  expect(await page.evaluate(() => document.scrollingElement!.scrollTop)).toBe(0)
  expect(await panelTop()).toBe(before)
  expect(await page.evaluate(() => getComputedStyle(document.documentElement).overscrollBehaviorY)).toBe('none')
})

test("a card's next step is one tap: it starts a worker, shown under it", async ({ page, daemon }) => {
  await signIn(page, daemon)
  await card(page, 'Bump serde').click()
  await expect(card(page, 'Bump serde').getByRole('list', { name: 'Checks' })).toContainText('cargo test --workspace')
  await card(page, 'Bump serde').getByRole('button', { name: /Bump tokio too/ }).click()

  const request = page.getByRole('region', { name: 'Requests' }).getByTestId('request')
  await expect(request).toContainText('Bump tokio too')
  await expect(request.getByRole('button', { name: /Bump tokio too/ })).toContainText(/t\d+/) // the task, live
  await view(page, 'tasks')
  await expect(section(page, 'in progress')).toContainText('Bump tokio too')
})

test("a check's evidence opens on click", async ({ page, daemon }) => {
  await signIn(page, daemon)
  await card(page, 'Bump serde').click()
  const checks = card(page, 'Bump serde').getByRole('list', { name: 'Checks' })
  await expect(checks.getByText(/test result: ok/)).toHaveCount(0)
  await checks.getByRole('button', { name: /cargo test --workspace/ }).click()
  await expect(checks.getByText(/test result: ok\. 228 passed/)).toBeVisible()
})
