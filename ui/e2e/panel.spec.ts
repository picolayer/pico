// The panel against the real daemon: what a person sees and does, end to end.

import { type Page } from '@playwright/test'
import { type Daemon, TOKEN, expect, test } from './daemon'

async function signIn(page: Page, daemon: Daemon) {
  await page.goto(`${daemon.url}/#token=${TOKEN}`)
  await expect(page.getByText('● live')).toBeVisible()
}

const needsYou = (page: Page) => page.getByRole('region', { name: 'Needs you' })
const section = (page: Page, name: string) => page.getByRole('region', { name, exact: true })
const prompt = (page: Page) => page.getByRole('textbox', { name: 'Message to monism' })

test('the brief shows the day: what needs you, in progress, done with proof, blocked', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await expect(needsYou(page).getByTestId('card')).toHaveCount(2)
  await expect(needsYou(page)).toContainText('Squash or merge PR #42?')
  await expect(needsYou(page)).toContainText('Allow Bash: rm -rf target?')
  await expect(section(page, 'in progress')).toContainText('Fix flaky ingest test')
  await expect(section(page, 'done').getByRole('link', { name: /pull\/43/ })).toBeVisible()
  await expect(section(page, 'done')).toContainText('no proof given')
  await expect(section(page, 'blocked')).toContainText('Staging DB is down')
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
  await expect(needsYou(page).getByTestId('card').nth(1)).toContainText('$ rm -rf target')
  await page.keyboard.press('ControlOrMeta+1')

  await expect(page.getByText('Allow Bash: rm -rf target?')).toHaveCount(0)
  await expect(section(page, 'done')).toContainText('Freed 2.1 GB')
  await expect(needsYou(page).getByTestId('card')).toHaveCount(1)
})

test('answering a question with the mouse', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.getByText('Squash or merge PR #42?').click()
  await page.getByRole('button', { name: /merge$/ }).click()
  await expect(section(page, 'done')).toContainText('Merged PR #42')
  await expect(section(page, 'done').getByRole('link', { name: /pull\/42/ })).toBeVisible()
})

test('telling monism to do something starts a worker', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await prompt(page).fill('in /code/web: Add a dark mode toggle')
  await prompt(page).press('Enter')
  await expect(page.getByRole('list', { name: 'Conversation' })).toContainText('❯ in /code/web: Add a dark mode toggle')
  await expect(section(page, 'in progress')).toContainText('Add a dark mode toggle')
  await expect(page.getByText('Thinking…')).toHaveCount(0)
})

test('stop all stops every worker after you confirm', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.getByRole('button', { name: /stop all/ }).click()
  await page.getByRole('alertdialog').getByRole('button', { name: 'stop all' }).click()
  await expect(section(page, 'in progress')).toHaveCount(0)
  const brief = await (await daemon.api('/v1/brief')).json()
  expect(brief.in_progress).toEqual([])
})

test('an answer from somewhere else shows up here', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await expect(needsYou(page).getByTestId('card')).toHaveCount(2)
  const resp = await daemon.api('/v1/decisions/1/answer', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ answer: 'squash' }),
  })
  expect(resp.ok).toBe(true)
  await expect(needsYou(page).getByTestId('card')).toHaveCount(1)
  await expect(section(page, 'done')).toContainText('Merged PR #42')
})

test('without a token it asks you to connect, and a pasted token works', async ({ page, daemon }) => {
  await page.goto(daemon.url)
  await expect(page.getByText("monism isn't connected")).toBeVisible()
  await page.getByLabel(/paste the token/).fill(TOKEN)
  await page.getByRole('button', { name: 'connect' }).click()
  await expect(needsYou(page)).toContainText('Squash or merge PR #42?')
})

test('a wrong token signs you out', async ({ page, daemon }) => {
  await page.goto(`${daemon.url}/#token=wrong`)
  await expect(page.getByText("monism isn't connected")).toBeVisible()
})

test('what you do in the panel ends up in the log, with the worker events around it', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('ControlOrMeta+1')
  await expect(section(page, 'done')).toContainText('Freed 2.1 GB')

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
  const conversation = page.locator('.conversation')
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
