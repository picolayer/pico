import { expect, test, type Page } from '@playwright/test'
import { existsSync, readFileSync } from 'node:fs'
import { WAITLIST_FILE, WAITLIST_URL } from '../playwright.config'

/** A new address each run, so tests don't see each other's signups. */
const fresh = (tag: string) => `${tag}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}@example.com`
/** The Sheet's row for an email: Joined, Email, Name, Role, Source. */
const row = (email: string) => (existsSync(WAITLIST_FILE) ? (JSON.parse(readFileSync(WAITLIST_FILE, 'utf8')) as unknown[][]) : []).find((r) => r[1] === email)

/** The page, failing the test on any error in its console. */
async function open(page: Page) {
  const errors: string[] = []
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text()))
  await page.goto('/')
  return errors
}

test('the page says what Pico is, with nothing broken', async ({ page }) => {
  const errors = await open(page)
  // The policy the build puts in the page, as GitHub Pages can't send headers. Anything it blocks
  // shows up as a console error below.
  const policy = page.locator('meta[http-equiv="Content-Security-Policy"]')
  await expect(policy).toHaveAttribute('content', /script-src 'self';/)
  await expect(policy).toHaveAttribute('content', /connect-src 'self' http:\/\/127\.0\.0\.1:5192;/)
  await expect(page).toHaveTitle(/^Pico/)
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(/One agent you talk to\.\s*It runs the rest\./)
  await expect(page.getByRole('img', { name: /Pico's panel/ })).toBeVisible()
  for (const name of ['How it works', 'Built so you stop being the bottleneck', 'Pico lives in your menu bar', 'Questions', 'Join the waitlist'])
    await expect(page.getByRole('heading', { level: 2, name })).toBeVisible()
  // Every image loads.
  const broken = await page.locator('img').evaluateAll((imgs) => (imgs as HTMLImageElement[]).filter((i) => !i.complete || i.naturalWidth === 0).map((i) => i.src))
  expect(broken).toEqual([])
  expect(errors).toEqual([])
})

test('nothing runs off the side of the screen', async ({ page }) => {
  await open(page)
  const { scroll, width } = await page.evaluate(() => ({ scroll: document.documentElement.scrollWidth, width: window.innerWidth }))
  expect(scroll).toBeLessThanOrEqual(width)
})

test('the header button goes to the form, ready to type in', async ({ page }) => {
  await open(page)
  await page.locator('header').getByRole('link', { name: 'Join the waitlist' }).click()
  await expect(page.getByLabel('Email')).toBeFocused()
  await expect(page.getByLabel('Email')).toBeInViewport()
})

test('joining: the email is checked, then the signup is saved', async ({ page }) => {
  await open(page)
  const email = page.getByLabel('Email')
  const join = page.locator('#join').getByRole('button', { name: 'Join the waitlist' })

  await join.click()
  await expect(page.getByText('Enter an email address, like name@example.com.')).toBeVisible()
  await expect(email).toHaveAttribute('aria-invalid', 'true')
  await expect(email).toBeFocused()

  await email.fill('ada@')
  await join.click()
  await expect(email).toHaveAttribute('aria-invalid', 'true')

  const address = fresh('join')
  await email.fill(address)
  await expect(email).toHaveAttribute('aria-invalid', 'false')
  await page.getByLabel('Name').fill('Ada Lovelace')
  await page.getByLabel('What you do').selectOption('founder')
  await join.click()

  await expect(page.locator('.done-title')).toHaveText("You're on the list.")
  await expect(page.locator('.done')).toBeFocused()
  await expect(page.locator('[data-email]')).toHaveText(address)
  await expect(page.locator('form[data-waitlist]')).toBeHidden()
  await expect.poll(() => row(address)).toEqual([expect.any(String), address, 'Ada Lovelace', 'Founder', 'join'])
})

test("when the waitlist can't save, the form says so and can be sent again", async ({ page }) => {
  await open(page)
  let calls = 0
  // Google answers 200 whatever happened; the body says.
  await page.route(WAITLIST_URL, (route) => {
    calls++
    return calls === 1
      ? route.fulfill({ status: 200, headers: { 'access-control-allow-origin': '*' }, json: { ok: false, error: 'store_failed', message: 'Your signup did not save. Try again in a minute.' } })
      : route.abort('failed')
  })
  await page.getByLabel('Email').fill(fresh('down'))
  const join = page.locator('#join').getByRole('button', { name: 'Join the waitlist' })
  await join.click()
  await expect(page.getByRole('alert').filter({ hasText: 'Your signup did not save. Try again in a minute.' })).toBeVisible()
  await expect(join).toBeEnabled()
  await join.click()
  await expect(page.getByRole('alert').filter({ hasText: 'Check your connection and try again.' })).toBeVisible()
})

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false })

  test("the form still posts, and the waitlist's page says it worked", async ({ page }) => {
    await page.goto('/')
    const address = fresh('nojs')
    await page.getByLabel('Email').fill(address)
    await page.locator('#join').getByRole('button', { name: 'Join the waitlist' }).click()
    await expect(page).toHaveURL(WAITLIST_URL)
    await expect(page.getByRole('heading', { level: 1 })).toHaveText("You're on the list.")
    await expect.poll(() => row(address)?.[1]).toBe(address)
  })
})
