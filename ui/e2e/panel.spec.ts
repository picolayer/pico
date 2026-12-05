// The panel against the real daemon: what a person sees and does, end to end.

import { type Page } from '@playwright/test'
import { type Daemon, TOKEN, expect, test } from './daemon'

async function signIn(page: Page, daemon: Daemon) {
  await page.goto(`${daemon.url}/#token=${TOKEN}`)
  await live(page)
}

const cards = (page: Page) => page.getByRole('region', { name: 'Cards' })
/** Connected: the cards are in, and no word about the connection (it only shows when it's wrong). */
async function live(page: Page) {
  await expect(cards(page).getByTestId('card').first()).toBeVisible()
  await expect(page.getByText(/● (connecting|offline|signed out)/)).toHaveCount(0)
}
const card = (page: Page, text: string) => cards(page).getByTestId('card').filter({ hasText: text })
const section = (page: Page, name: string) => page.getByRole('region', { name, exact: true })
const prompt = (page: Page) => page.getByRole('textbox', { name: 'Message to monism' })
const view = (page: Page, name: 'cards' | 'notes' | 'tasks' | 'history' | 'chat') =>
  page.getByRole('navigation', { name: 'Views' }).getByRole('button', { name: new RegExp(`^${name}`) }).click()

test('the default view is cards: decisions, then what finished and what is blocked', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await expect(cards(page).getByTestId('card')).toHaveCount(5)
  const order = await cards(page).getByTestId('card').allTextContents()
  expect(order[0]).toContain('Squash or merge PR #42?')
  expect(order[1]).toContain('Allow Bash: rm -rf target?')
  expect(order[2]).toContain('Migrate staging: blocked') // P1, before the done cards
  await expect(card(page, 'Migrate staging: blocked')).toContainText('Staging DB is down')
  // Its PR shows as a chip next to the title, not again as a link on the open card.
  await expect(card(page, 'Bump serde').getByRole('button', { name: /GitHub PR #43/ })).toBeVisible()
  await card(page, 'Bump serde').click()
  await expect(card(page, 'Bump serde').getByRole('link', { name: /pull\/43/ })).toHaveCount(0)
  await card(page, 'README refresh').click() // facts open in the reader from the open card
  await card(page, 'README refresh').getByRole('button', { name: /Details/ }).click()
  await expect(page.getByRole('dialog')).toContainText(/proof\s*none given/)
  await page.keyboard.press('Escape')
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await expect(page.getByRole('region', { name: 'in progress' })).toHaveCount(0)

  await page.keyboard.press('Tab')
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
  await live(page)
})

/** ↓ from the prompt (at the top) opens the first card; each ↓ after that, the next one. */
async function openNth(page: Page, n: number) {
  for (let i = 0; i < n; i++) await page.keyboard.press('ArrowDown')
}

test('allowing a permission from the keyboard lets the worker finish', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await expect(cards(page).getByTestId('card')).toHaveCount(5)
  await openNth(page, 2) // the second of five
  await expect(cards(page).getByTestId('card').nth(1)).toContainText('$ rm -rf target')
  await page.keyboard.press('ControlOrMeta+1')

  await expect(page.getByText('Allow Bash: rm -rf target?')).toHaveCount(0)
  await expect(card(page, 'Freed 2.1 GB')).toContainText('Clean build cache')
})

test('answering a question with the mouse', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.getByText('Squash or merge PR #42?').click()
  await card(page, 'Squash or merge PR #42?').getByRole('button', { name: /^merge/ }).click()
  await expect(card(page, 'Merged PR #42')).toContainText('Land PR #42')
  await expect(card(page, 'Merged PR #42').getByRole('button', { name: /GitHub PR #42/ })).toBeVisible()
})

test('telling monism to do something starts a worker', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await prompt(page).fill('in /code/web: Add a dark mode toggle')
  await prompt(page).press('Enter')
  const request = page.getByRole('region', { name: 'Requests' }).getByTestId('request')
  await expect(request).toContainText('in /code/web: Add a dark mode toggle')
  await expect(request.getByRole('button', { name: /Add a dark mode toggle/ })).toHaveAttribute('title', /^t\d+/) // handed off
  await view(page, 'tasks')
  await expect(section(page, 'in progress')).toContainText('Add a dark mode toggle')
})

test('⌘. stops every worker after you confirm', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.keyboard.press('ControlOrMeta+.')
  await page.getByRole('alertdialog').getByRole('button', { name: 'stop all' }).click()
  await expect(page.getByRole('alertdialog')).toHaveCount(0)
  await expect
    .poll(async () => ((await (await daemon.api('/v1/brief')).json()) as { in_progress: unknown[] }).in_progress)
    .toEqual([])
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
  await expect(card(page, 'Merged PR #42')).toContainText('Land PR #42')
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
  // The panel's own events are logged in developer mode.
  await daemon.api('/v1/settings', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ developer: true }),
  })
  await signIn(page, daemon)
  await expect(cards(page).getByTestId('card')).toHaveCount(5)
  await openNth(page, 2)
  await page.keyboard.press('ControlOrMeta+1')
  await expect(card(page, 'Freed 2.1 GB')).toContainText('Clean build cache')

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

test('no scrollbar: cards keep their width whether or not the list scrolls', async ({ page, daemon }) => {
  await page.setViewportSize({ width: 900, height: 1400 })
  await signIn(page, daemon)
  const view = page.locator('div.view')
  // No scrollbar to take room (on a Mac set to always show them, it made the cards jitter).
  expect(await view.evaluate((el) => getComputedStyle(el).scrollbarWidth)).toBe('none')
  await expect.poll(() => view.evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(false)
  const wide = (await card(page, 'Bump serde').boundingBox())!.width
  await page.setViewportSize({ width: 900, height: 360 })
  await expect.poll(() => view.evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(true)
  expect((await card(page, 'Bump serde').boundingBox())!.width).toBe(wide)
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
  await view(page, 'chat')
  const conversation = page.locator('.view.chat')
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
  await card(page, 'Bump serde').getByRole('button', { name: /Checks/ }).click()
  await expect(page.getByRole('dialog').getByRole('list', { name: 'Checks' })).toContainText('cargo test --workspace')
  await page.keyboard.press('Escape')
  await card(page, 'Bump serde').getByRole('button', { name: /^Bump tokio too/ }).click()
  await expect(card(page, 'Bump serde')).toHaveCount(0) // decided: the card goes

  const request = page.getByRole('region', { name: 'Requests' }).getByTestId('request')
  await expect(request).toContainText('Bump tokio too')
  await expect(request.getByRole('button', { name: /Bump tokio too/ })).toHaveAttribute('title', /^t\d+/) // the task, live
  await view(page, 'tasks')
  await expect(section(page, 'in progress')).toContainText('Bump tokio too')
})

test("a check's evidence opens on click", async ({ page, daemon }) => {
  await signIn(page, daemon)
  await card(page, 'Bump serde').click()
  await card(page, 'Bump serde').getByRole('button', { name: /Checks/ }).click()
  const checks = page.getByRole('dialog').getByRole('list', { name: 'Checks' })
  await expect(checks.getByText(/test result: ok/)).toHaveCount(0)
  await checks.getByRole('button', { name: /cargo test --workspace/ }).click()
  await expect(checks.getByText(/test result: ok\. 228 passed/)).toBeVisible()
})

test('the light theme is light, and it stays after a reload', async ({ page, daemon }) => {
  await signIn(page, daemon)
  const panelBg = () => page.locator('main.panel').evaluate((el) => getComputedStyle(el).backgroundColor)
  expect(await panelBg()).toBe('rgb(0, 0, 0)')
  await page.getByTestId('theme').click()
  expect(await panelBg()).toBe('rgb(255, 255, 255)')
  await page.reload()
  await live(page)
  expect(await panelBg()).toBe('rgb(255, 255, 255)')
})

test('a decision comes laid out, and you can ask about it before deciding', async ({ page, daemon }) => {
  await signIn(page, daemon)
  const squash = card(page, 'Squash or merge PR #42?')
  await squash.click()
  await expect(squash).toContainText('It has 14 commits, most of them fixups from review.')
  await squash.getByRole('button', { name: 'Pros and cons of “squash”' }).click()
  await expect(page.getByRole('dialog')).toContainText("main's history stays linear")
  await expect(page.getByRole('dialog')).toContainText("Can't easily be undone.")
  await page.keyboard.press('Escape')

  await squash.getByRole('button', { name: /Ask about this/ }).click()
  const chat = page.getByRole('dialog')
  await expect(chat.getByRole('textbox', { name: 'Ask about this decision' })).toBeFocused()
  await page.keyboard.type('what does squash lose?')
  await page.keyboard.press('Enter')
  await expect(chat).toContainText('The fixture can\'t look into "what does squash lose?".')

  // Closed, the answer stays on the card; and you can decide in the chat.
  await page.keyboard.press('Escape')
  await expect(squash).toContainText('The fixture can\'t look into "what does squash lose?".')
  await squash.getByRole('button', { name: /Ask about this/ }).click()
  await chat.getByRole('button', { name: 'squash' }).click()
  await expect(chat).toHaveCount(0)
  await expect(squash).toHaveCount(0)
})

test('the prompt: links paste short, files come along, paths are suggested', async ({ page, daemon }) => {
  await signIn(page, daemon)
  const paste = (data: { text?: string; file?: [string, string] }) =>
    page.evaluate(({ text, file }) => {
      const dt = new DataTransfer()
      if (text) dt.setData('text/plain', text)
      if (file) dt.items.add(new File([file[1]], file[0], { type: 'text/plain' }))
      document.activeElement!.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }))
    }, data)

  await prompt(page).click()
  await page.keyboard.type('look at ')
  await paste({ text: 'https://github.com/acme/app/pull/21989' })
  await expect(prompt(page).locator('.chip')).toHaveText('#21989')
  await expect(prompt(page)).not.toContainText('github.com')

  await paste({ file: ['notes.txt', 'hello'] })
  await expect(page.getByRole('list', { name: 'Attached files' })).toContainText('notes.txt')

  // A path: suggested as it's typed, a file taken with Tab.
  const here = new URL('.', import.meta.url).pathname
  await page.keyboard.type(`and ${here}panel.sp`)
  const offer = page.getByRole('listbox', { name: 'Suggestions' }).getByRole('option', { name: /panel\.spec\.ts/ })
  await expect(offer).toBeVisible()
  await page.keyboard.press('Tab')
  await expect(prompt(page).locator('.chip.path')).toHaveText('panel.spec.ts')
  await page.keyboard.press('Enter')

  const request = page.getByRole('region', { name: 'Requests' }).getByTestId('request')
  await expect(request).toContainText('#21989')
  await expect(request).toContainText('notes.txt')
  await expect(prompt(page)).toHaveText('')
  await expect(page.getByRole('list', { name: 'Attached files' })).toHaveCount(0)
})

test('Settings is a tab in the panel', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await page.getByRole('button', { name: 'Settings' }).click()
  await expect(page.getByRole('heading', { name: 'Settings', level: 1 })).toBeVisible()
  // In tabs: Appearance first, Slack a tab away.
  await expect(page.getByRole('radiogroup', { name: 'Theme' })).toBeVisible()
  await page.getByRole('tab', { name: 'Slack' }).click()
  await expect(page.getByTestId('slack-status')).toBeVisible()
  // Usage: Claude's plan as it last said, Codex's not read yet.
  await page.getByRole('tab', { name: 'Usage' }).click()
  await expect(page.getByRole('meter', { name: 'claude: 5-hour' })).toHaveAttribute('aria-valuenow', '42')
  await expect(page.getByRole('listitem', { name: 'codex' })).toContainText("Its plan isn't read yet.")
  if (process.env.SHOTS) await page.screenshot({ path: process.env.SHOTS + '/settings-usage.png' })
  await page.keyboard.press('Escape')
  await expect(cards(page)).toBeVisible()
})

test('notes: a to-do checked off, and your words added to an idea, kept on the daemon', async ({ page, daemon }) => {
  await signIn(page, daemon)
  await view(page, 'notes')
  await expect(section(page, 'To do')).toContainText('Get groceries')
  await expect(section(page, 'Ideas')).toContainText('monism: Each client already gets the whole brief')
  if (process.env.SHOTS) await page.screenshot({ path: process.env.SHOTS + '/notes.png' })

  await page.getByRole('checkbox', { name: 'Check off “Get groceries”' }).click()
  await expect(section(page, 'Finished')).toContainText('Get groceries')

  await page.getByRole('button', { name: /Cache the brief per client/ }).click()
  const reader = page.getByRole('dialog')
  await reader.getByRole('textbox', { name: 'Add to it' }).fill('only for the phone, the Mac is fine')
  await reader.getByRole('textbox', { name: 'Add to it' }).press('Enter')
  await expect(reader).toContainText('only for the phone, the Mac is fine')
  if (process.env.SHOTS) await page.screenshot({ path: process.env.SHOTS + '/note.png' })

  type Entry = { by: string; kind: string; text: string; via?: string }
  type Kept = { title: string; status: string; entries: Entry[] }
  const notes: Kept[] = await (await daemon.api('/v1/notes')).json()
  expect(notes.find((n) => n.title === 'Get groceries')?.status).toBe('done')
  const idea = notes.find((n) => n.title === 'Cache the brief per client')!
  expect(idea.entries.at(-1)).toMatchObject({ by: 'user', kind: 'said', text: 'only for the phone, the Mac is fine', via: 'browser' })
  // Your words and monism's stay apart.
  expect(idea.entries.map((e) => e.by)).toEqual(['user', 'monism', 'user'])
})
