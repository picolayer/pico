// End to end: the agents and their accounts. The app and its hub, with stand-ins for Claude and
// Codex (scripts/acting.py) signed in to accounts the test makes up: how much of a plan is left,
// work that waits for usage or for you to sign in, which agent does what, and where usage went.

import AxeBuilder from '@axe-core/playwright'
import { type ElectronApplication, type Page, expect } from '@playwright/test'
import { hubView, launch, page, putUp, signedInTo, spending, test, withStandIn } from './app'

/** When the stand-ins' 5 hours start over, in seconds: later than any test runs. */
const back = Math.floor(Date.now() / 1000) + 3 * 3600

async function say(view: Page, text: string) {
  const prompt = view.getByTestId('prompt')
  await prompt.pressSequentially(text)
  await prompt.press('Enter')
  await expect(prompt).toHaveText('')
}

const task = (view: Page) => view.getByTestId('task')
const gauge = (view: Page) => view.getByTestId('gauge')
const holdup = (view: Page) => view.getByTestId('holdup')

/** Settings, opened from the inbox by `open`, at `category`. */
async function settings(app: ElectronApplication, open: () => Promise<void>, category: string): Promise<Page> {
  await open()
  const s = await page(app, 'settings')
  await s.getByTestId(`category-${category}`).click()
  return s
}
const fromGear = (view: Page) => () => view.getByTestId('open-settings').click()

/** Pick `value` from the menu `id` in Settings. */
async function choose(s: Page, id: string, value: string) {
  await s.getByTestId(id).click()
  await s.getByTestId(`${id}-${value}`).click()
  await expect(s.getByRole('listbox')).toHaveCount(0)
}

test('how much of a plan is used is by the gear, or how much is left; a click shows each limit', async () => {
  const { view, app } = await launch({ env: withStandIn([], { claude: { used: [62, 41], back } }) })
  await expect(gauge(view)).toHaveCount(0)
  await say(view, 'hello there')
  await expect(gauge(view)).toHaveText('62%')
  await expect(gauge(view)).toHaveAccessibleName(/^Claude Code, 5 hours: 62% used, resets /)
  const s = await settings(app, () => gauge(view).click(), 'usage')
  const week = s.getByRole('meter', { name: 'Week' })
  await expect(week).toHaveAttribute('aria-valuenow', '41')
  await s.getByTestId('usage-left').click()
  await expect(week).toHaveAttribute('aria-valuenow', '59')
  await expect(week).toHaveAttribute('aria-valuetext', /^59% left, resets /)
  await expect(gauge(view)).toHaveText('38%')
})

test('out of usage, what you say waits on one line that lists it, and goes on once there is more', async () => {
  const env = withStandIn(['ingest'], { claude: { used: [100, 41], back } })
  const { view, dir } = await launch({ env })
  await say(view, 'fix the flaky test in ingest')
  await expect(holdup(view)).toContainText('Claude Code is out of usage, back')
  await say(view, 'and the slow one in ingest')
  await expect(view.getByTestId('holdup-count')).toHaveText('2 waiting')
  // An account's state, not a card for each; and each says why it waits.
  await expect(view.getByTestId('card')).toHaveCount(0)
  await expect(view.getByTestId('row').filter({ hasText: 'Waiting for usage' })).toHaveCount(2)
  await expect(gauge(view)).toHaveText(/^\d+h$/)
  await view.getByTestId('holdup-count').click()
  await expect(view.getByTestId('holdup-list').getByRole('listitem')).toHaveText([
    'fix the flaky test in ingest',
    'and the slow one in ingest',
  ])
  // You bought more: Pico needn't wait for the time it was told.
  signedInTo(env.PICO_STAND_INS, { claude: { used: [5, 41], back } })
  await view.getByTestId('resume').click()
  await expect(holdup(view)).toHaveCount(0)
  await expect(task(view)).toHaveCount(2)
  await expect(task(view).last()).toHaveAttribute('data-state', 'done')
  await expect(gauge(view)).toHaveText('41%')
  expect((await hubView(dir)).agents[0].out).toBeUndefined()
})

test("signed out, one click opens the agent's own sign-in, and what waited goes on", async () => {
  const { view } = await launch({ env: withStandIn([], { claude: { signed_in: false } }) })
  await say(view, 'hello there')
  await expect(holdup(view)).toContainText('Claude Code is signed out')
  await expect(view.getByTestId('row')).toContainText('Waiting for you to sign in')
  await view.getByTestId('sign-in').click()
  await expect(view.getByTestId('reply')).toHaveText('Hello.')
  await expect(holdup(view)).toHaveCount(0)
})

test('what is kept for critical work is kept from the rest, until you say to run it now', async () => {
  const { view, app } = await launch({ env: withStandIn([], { claude: { used: [62, 41], back } }) })
  const s = await settings(app, fromGear(view), 'agents')
  await expect(s.getByTestId('critical')).toHaveCount(0)
  await choose(s, 'keep', '50')
  await choose(s, 'critical', 'p1')
  await say(view, 'tidy the readme')
  await expect(task(view)).toContainText('Usage is kept for critical work')
  await expect(holdup(view)).toContainText("What's left of Claude Code is kept for critical work")
  await view.getByTestId('task-now').click()
  await expect(task(view)).toHaveAttribute('data-state', 'done')
  await expect(holdup(view)).toHaveCount(0)
})

test('Settings says whose account each agent is on, and picks which does what, on which model', async () => {
  const env = withStandIn(['ingest'], { codex: { used: [12, 5], back } })
  const { view, app, dir } = await launch({ env })
  const s = await settings(app, fromGear(view), 'agents')
  await expect(s.getByTestId('account-claude')).toHaveText('ana@example.com · Max')
  await expect(s.getByTestId('account-codex')).toHaveText('ana@example.com · Plus')
  await expect(s.getByTestId('work-agent')).toContainText('Default (Claude Code)')
  await choose(s, 'work-agent', 'codex')
  // Its own default, and what that is now.
  await expect(s.getByTestId('work-model')).toContainText('Default (GPT-5.5-Codex)')
  await choose(s, 'work-model', 'gpt-5.5-codex-mini')
  await choose(s, 'work-effort', 'high')
  await expect(s.getByTestId('work-effort')).toContainText('High')
  await expect(s.getByTestId('lead-agent')).toContainText('Default (Claude Code)')
  await s.getByTestId('stand-in').click()
  await expect
    .poll(async () => (await hubView(dir)).settings.agents)
    .toMatchObject({
      lead: {},
      work: { agent: 'codex', runs_on: { codex: { model: 'gpt-5.5-codex-mini', effort: 'high' } } },
      stand_in: true,
    })
  await say(view, 'fix the flaky test in ingest')
  await expect(task(view)).toHaveAttribute('data-state', 'done')
  // Claude is kept to one project; Codex still takes any.
  await s.getByTestId('only-claude').click()
  await s.getByRole('menuitemcheckbox', { name: 'ingest' }).click()
  await s.keyboard.press('Escape')
  await expect(s.getByTestId('only-claude')).toHaveText('ingest')
  await expect.poll(async () => Object.keys((await hubView(dir)).settings.agents.only ?? {})).toEqual(['claude'])
  // Codex did the work, and it doesn't say what that cost.
  await s.getByTestId('category-usage').click()
  await s.getByTestId('went-tasks').click()
  const row = s.getByTestId('went-row').filter({ hasText: 'Fix the flaky test in ingest' })
  await expect(row).toHaveCount(1)
  await expect(row.locator('td').first()).toHaveText(/^\$0\.\d\d\+$/)
  await expect(row.locator('td').nth(1)).toHaveText(/K$/)
})

test("an agent that isn't there says so, and can't be picked", async () => {
  const { view, app } = await launch({ env: withStandIn() })
  const s = await settings(app, fromGear(view), 'agents')
  await expect(s.getByTestId('account-codex')).toHaveText('Not installed')
  await s.getByTestId('work-agent').click()
  await expect(s.getByRole('option', { name: 'Codex (not installed)' })).toBeDisabled()
})

test('your time is counted: writing to Pico, and a card open in front of you', async () => {
  const { view, dir } = await launch({ env: withStandIn(['ingest']) })
  const prompt = view.getByTestId('prompt')
  await prompt.pressSequentially('fix the test ', { delay: 100 })
  await prompt.pressSequentially('in ingest')
  await prompt.press('Enter')
  await expect(task(view)).toHaveAttribute('data-state', 'done')
  // As it is with Pico in front of you; the tests' windows never are.
  const inFront = (yes: boolean) =>
    view.evaluate((yes) => {
      document.hasFocus = () => yes
      window.dispatchEvent(new Event(yes ? 'focus' : 'blur'))
    }, yes)
  await inFront(true)
  await view.getByTestId('card').click()
  await expect(view.getByTestId('card-body')).toBeVisible()
  // Read for a second and a half: that long has to pass.
  await view.waitForTimeout(1500)
  await inFront(false)
  await expect
    .poll(async () => {
      const { all, tasks, cards } = await spending(dir)
      return [all.wrote_ms > 1000, all.read_ms >= 1500, tasks[0].wrote_ms > 1000, cards[0].read_ms >= 1500]
    })
    .toEqual([true, true, true, true])
})

test("the gauge and what waits break none of axe's rules, nor does Settings", async () => {
  const env = withStandIn(['ingest'], { claude: { used: [100, 41], back }, codex: { signed_in: false } })
  const { view, app, dir } = await launch({ env, config: '[accessibility]\nmotion = "reduced"\n' })
  const violations = async (p: Page) => {
    const found = await new AxeBuilder({ page: p }).setLegacyMode().disableRules(['region']).analyze()
    return found.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)
  }
  await putUp(dir, { kind: 'note', title: 'CI is green' })
  await say(view, 'fix the flaky test in ingest')
  await view.getByTestId('holdup-count').click()
  await expect(view.getByTestId('holdup-list')).toBeVisible()
  expect(await violations(view)).toEqual([])
  const s = await settings(app, () => gauge(view).click(), 'usage')
  await expect(s.getByRole('meter')).toHaveCount(2)
  expect(await violations(s)).toEqual([])
  await s.getByTestId('category-agents').click()
  await expect(s.getByTestId('account-codex')).toContainText('Signed out')
  expect(await violations(s)).toEqual([])
})
