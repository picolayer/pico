// End to end: what a card is about, and where it came from. The hub knows the people, projects
// (a subproject under its project), contexts, PRs and issues, and the messages heard elsewhere;
// a card's row shows them on its second line, and open, it shows them in full: the message quoted,
// with a link to where it was said, each PR and issue with how it stands, the people by name.

import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { expect } from '@playwright/test'
import type { Entity } from '../src/shared/protocol'
import { claim, hear, launch, putUp, test } from './app'

const WORLD: Entity[] = [
  { key: 'context:work', type: 'context', name: 'Work' },
  { key: 'project:acme/platform', type: 'project', name: 'platform' },
  { key: 'project:acme/platform/auth', type: 'project', name: 'auth', part_of: 'project:acme/platform' },
  {
    key: 'person:sam',
    type: 'person',
    name: 'Sam Ortiz',
    handle: 'sam',
    title: 'Mobile Lead',
    accounts: [{ source: 'slack', handle: 'sam', url: 'https://acme.slack.com/team/U0SAM' }],
    facts: [
      { label: 'Works on', value: "The mobile app's login", source: 'slack' },
      { label: 'Prefers', value: 'A heads-up a week ahead', source: 'you' },
    ],
  },
  { key: 'person:ana', type: 'person', name: 'Ana Kovač' },
  {
    key: 'ref:github/acme/platform#527',
    type: 'ref',
    kind: 'issue',
    title: "Tokens can't carry the tenant",
    state: 'open',
    number: 527,
  },
  {
    key: 'ref:github/acme/platform#530',
    type: 'ref',
    kind: 'pull',
    title: 'New token format',
    state: 'open',
    repo: 'acme/platform',
    number: 530,
    checks: 'failing',
    url: 'https://github.com/acme/platform/pull/530',
    closes: ['ref:github/acme/platform#527'],
  },
]

async function aboutAuth(env: Record<string, string> = {}) {
  const running = await launch({ env })
  for (const e of WORLD) await claim(running.dir, e)
  const message = await hear(running.dir, {
    source: 'slack',
    conversation: '#mobile',
    name: 'Sam Ortiz',
    person: 'person:sam',
    text: 'Can the auth change land Monday instead?\nOur release goes out Friday.',
    url: 'https://acme.slack.com/archives/C1/p1',
  })
  await putUp(running.dir, {
    kind: 'choice',
    priority: 'p1',
    title: 'Sam asks if the auth change can wait',
    options: [
      { id: 'yes', label: 'Wait until Monday' },
      { id: 'no', label: 'Ship it now' },
    ],
    about: ['context:work', 'project:acme/platform/auth', 'ref:github/acme/platform#530', 'person:ana'],
    from: [message.key],
  })
  await expect(running.view.getByTestId('card')).toHaveCount(1)
  return running
}

test("a card's second line says what it's about: context, project path, PRs, where it came from, people", async () => {
  const { view } = await aboutAuth()
  const second = view.getByTestId('card').locator('.more-line')
  await expect(second.locator('.context')).toHaveText('Work')
  await expect(second.locator('.project')).toHaveText('platform › auth')
  // The PR with the issue it closes (the card names only the PR), in one tag, the issue first.
  await expect(second.locator('.ref-group')).toHaveCount(1)
  await expect(second.locator('.ref-group .ref')).toHaveText(['#527', '#530'])
  await expect(second.locator('.ref-group .ref').last()).toHaveClass(/open/)
  await expect(second.locator('.source')).toHaveText('#mobile')
  // Those it names, then whoever said what it came from.
  await expect(second.locator('.initials')).toHaveText(['AK', 'SO'])
  await expect(second.locator('.initials').first()).toHaveAttribute('title', 'Ana Kovač')
})

test('open, a card shows the message it came from quoted, its PRs with how they stand, and the people; links open in the browser', async () => {
  const { app, view } = await aboutAuth()
  // What the browser would be asked to open, instead of opening it.
  await app.evaluate(({ shell }) => {
    const g = globalThis as { opened?: string[] }
    g.opened = []
    shell.openExternal = async (url: string) => void g.opened?.push(url)
  })
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  // Under its tabs, each an icon and how many it holds (named under the pointer), one open at a time.
  await expect(view.locator('.card-tab')).toHaveText(['1', '1', '2', '2'])
  expect(await view.locator('.card-tab').evaluateAll((els) => els.map((el) => el.getAttribute('title')))).toEqual([
    'Details',
    'Messages',
    'PRs and issues',
    'People',
  ])
  await expect(view.locator('.card-tab svg')).toHaveCount(4)
  const about = view.getByTestId('card-about')
  await expect(about).toHaveCount(0)
  await view.getByTestId('tab-details').click()
  await expect(about.locator('.where')).toHaveText('Work · platform › auth')
  await view.getByTestId('tab-said').click()
  await expect(about.locator('.where')).toHaveCount(0)
  await expect(about.getByTestId('said').locator('figcaption')).toContainText('Sam Ortiz in #mobile')
  await expect(about.locator('blockquote')).toHaveText(
    'Can the auth change land Monday instead?\nOur release goes out Friday.',
  )
  await view.getByTestId('tab-refs').click()
  await expect(about.getByTestId('ref')).toHaveText([
    "#527Tokens can't carry the tenantOpen",
    '#530New token formatOpen',
  ])
  await expect(about.getByTestId('ref').last()).toHaveClass(/closes/)
  // The issue starts where the rest of the card does; its PR a step in from it.
  const [issue, pull] = await about
    .getByTestId('ref')
    .evaluateAll((els) => els.map((el) => el.querySelector('svg')!.getBoundingClientRect().left))
  const start = await view
    .getByTestId('card-body')
    .evaluate((el) => el.getBoundingClientRect().left + parseFloat(getComputedStyle(el).paddingLeft))
  expect(issue).toBe(start)
  expect(pull).toBeGreaterThan(issue)
  await expect(about.locator('.checks.failing')).toHaveCount(1)
  await view.getByTestId('tab-people').click()
  await expect(about.locator('.people-list li')).toHaveText(['AKAna Kovač', 'SOSam Ortiz'])

  await view.getByTestId('tab-said').click()
  await about.getByTestId('said-link').click()
  await expect
    .poll(() => app.evaluate(() => (globalThis as { opened?: string[] }).opened))
    .toEqual(['https://acme.slack.com/archives/C1/p1'])
  // The click kept the cursor in the prompt, and the card open.
  await expect(prompt).toBeFocused()
  await expect(about).toBeVisible()
})

test('a PR claimed again (merged) changes on the card as it happens', async () => {
  const { view, dir } = await aboutAuth()
  const ref = view.getByTestId('card').locator('.more-line .ref').last()
  await expect(ref).toHaveClass(/open/)
  const pr = WORLD.find((e) => e.key === 'ref:github/acme/platform#530')!
  await claim(dir, { ...pr, state: 'merged', checks: 'passing' } as Entity)
  await expect(ref).toHaveClass(/merged/)
  await expect(ref.locator('svg')).toHaveClass(/lucide-git-merge/)
})

test('on a card of two lines, Snooze sits beside the first, not between them', async () => {
  const { view } = await aboutAuth()
  const card = view.getByTestId('card')
  await card.hover()
  const button = (await card.getByTestId('snooze').boundingBox())!
  const first = (await card.locator('.parts').first().boundingBox())!
  const middle = (b: { y: number; height: number }) => b.y + b.height / 2
  expect(Math.abs(middle(button) - middle(first))).toBeLessThan(2)
})

test('under the pointer, what the buttons would cover on the first line is taken out, the title shortening instead', async () => {
  // A long title pushes what follows it to the end of the line, as in a narrow panel; a short one
  // with no spacer leaves it by the title, nowhere near the buttons.
  const long = 'CI is green '.repeat(12).trim()
  for (const [show, title, hidden] of [
    ['["unread", "type", "title", "spacer", "age"]', 'CI is green', ['status']],
    ['["type", "title", "priority", "spacer", "age", "id"]', long, ['priority', 'status', 'dev-id']],
    ['["type", "title", "age"]', long, ['status']],
    ['["type", "title", "age"]', 'CI is green', []],
  ] as const) {
    const { app, view, dir } = await launch({ config: `[inbox.cards]\nshow = ${show}\n[developer]\nenabled = true\n` })
    await putUp(dir, { kind: 'note', priority: 'p0', title })
    const card = view.getByTestId('card')
    await card.hover()
    await expect(card.getByTestId('snooze')).toBeVisible()
    const line = card.locator('.parts').first()
    const gone = await line
      .locator(':scope > *')
      .evaluateAll((els) => els.filter((el) => getComputedStyle(el).display === 'none').map((el) => el.classList[0]))
    expect(gone, show).toEqual(hidden)
    // Nothing still shown is under them; the title always is.
    const buttons = (await card.getByTestId('feedback').boundingBox())!.x
    const shown = await line
      .locator(':scope > *')
      .evaluateAll((els) =>
        els
          .filter((el) => getComputedStyle(el).display !== 'none' && !el.matches('.spacer, .space'))
          .map((el) => el.getBoundingClientRect().right),
      )
    expect(Math.max(...shown), show).toBeLessThanOrEqual(buttons)
    await expect(card.locator('.text')).toBeVisible()
    await app.close()
  }
})

test('people show as Settings says: avatars, or tags with their username, full or first name, their avatar in it or not', async () => {
  const { view, dir } = await aboutAuth()
  const people = () => view.getByTestId('card').locator('.more-line .people > *')
  await expect(people()).toHaveText(['AK', 'SO'])
  // Ana has no username: her name stands in.
  writeFileSync(join(dir, 'config.toml'), '[inbox.cards]\npeople = "username"\n')
  await expect(people()).toHaveText(['Ana Kovač', '@sam'])
  await expect(people().first().locator('.tag')).toHaveCount(1)
  writeFileSync(join(dir, 'config.toml'), '[inbox.cards]\npeople = "name"\n')
  await expect(people()).toHaveText(['Ana Kovač', 'Sam Ortiz'])
  writeFileSync(join(dir, 'config.toml'), '[inbox.cards]\npeople = "first-name"\n')
  await expect(people()).toHaveText(['Ana', 'Sam'])
  // With their avatar in the tag.
  writeFileSync(join(dir, 'config.toml'), '[inbox.cards]\npeople = "avatar-username"\n')
  await expect(people()).toHaveText(['AKAna Kovač', 'SO@sam'])
  await expect(people().locator('.initials')).toHaveCount(2)
  writeFileSync(join(dir, 'config.toml'), '[inbox.cards]\npeople = "avatar-first-name"\n')
  await expect(people()).toHaveText(['AKAna', 'SOSam'])
})

test("a person's picture shows as their avatar, their initials while it can't", async () => {
  const { app, view, dir } = await aboutAuth()
  // A picture that won't load: the initials stay.
  await claim(dir, { key: 'person:ana', type: 'person', name: 'Ana Kovač', avatar: 'https://127.0.0.1:9/ana.png' })
  const ana = view.getByTestId('card').locator('.more-line .initials').first()
  await expect(ana).toHaveText('AK')
  await expect(ana.locator('img')).toHaveCount(0)
  // One that loads (answered here, as Slack's server would): it covers the initials.
  const png = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=',
    'base64',
  )
  await app.evaluate(({ session }, bytes) => {
    const body = Buffer.from(bytes, 'base64')
    session.defaultSession.protocol.handle(
      'https',
      () => new Response(body, { headers: { 'content-type': 'image/png' } }),
    )
  }, png.toString('base64'))
  await claim(dir, { key: 'person:ana', type: 'person', name: 'Ana Kovač', avatar: 'https://avatars.example/ana.png' })
  await expect(ana.locator('img')).toHaveJSProperty('naturalWidth', 1)
})

test('a person under the pointer says who they are; More about them, or a click, opens all Pico knows of them', async () => {
  const { app, view } = await aboutAuth()
  await app.evaluate(({ shell }) => {
    const g = globalThis as { opened?: string[] }
    g.opened = []
    shell.openExternal = async (url: string) => void g.opened?.push(url)
  })
  const sam = view.getByTestId('card').locator('[data-preview="person:sam"]')
  await sam.hover()
  const preview = view.getByTestId('preview')
  await expect(preview).toBeVisible()
  await expect(preview.locator('.who')).toHaveText('SOSam OrtizMobile Lead')
  await expect(preview.locator('.accounts')).toHaveText('Slack@sam')
  await preview.locator('.accounts .link').click()
  await expect
    .poll(() => app.evaluate(() => (globalThis as { opened?: string[] }).opened))
    .toEqual(['https://acme.slack.com/team/U0SAM'])

  await view.getByTestId('person-more').click()
  const dialog = view.getByTestId('person-dialog')
  await expect(dialog).toBeVisible()
  await expect(dialog.getByTestId('learned')).toHaveText(
    "Works onThe mobile app's loginSlackPrefersA heads-up a week aheadyou",
  )
  // The cards about them: one opens, the person's card closing.
  await expect(dialog.getByTestId('person-card')).toHaveText(['Sam asks if the auth change can wait'])
  await dialog.getByTestId('person-card').click()
  await expect(dialog).toBeHidden()
  await expect(view.getByTestId('card-body')).toBeVisible()
  // Opened as any card is: read now.
  await expect(view.locator('[data-testid=card]:has([data-testid=card-body])')).not.toHaveAttribute('data-new')
  await expect(view.getByTestId('prompt')).toBeFocused()

  // A click on someone opens their card at once; one Pico knows little of says so.
  await view.getByTestId('tab-people').click()
  await view.getByTestId('card-about').locator('[data-preview="person:ana"]').click()
  await expect(dialog).toBeVisible()
  await expect(dialog).toContainText("Pico hasn't learned more about Ana yet.")
  await view.keyboard.press('Escape')
  await expect(dialog).toBeHidden()
})

test('a card about nothing shows one line, as before', async () => {
  const { view, dir } = await launch()
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  await expect(view.getByTestId('card')).toHaveCount(1)
  await expect(view.getByTestId('card').locator('.parts')).toHaveCount(1)
})

test('a card reported as a threat goes (Undo takes it back); whoever said what it came from is reported', async () => {
  const { view, dir } = await aboutAuth({ PICO_HOLD_MS: '1500' })
  // Another card about Sam, to see the report on.
  await putUp(dir, { kind: 'note', priority: 'p3', title: 'Sam shipped 2.4', about: ['person:sam'] })
  const reported = () =>
    view.getByTestId('card').filter({ hasText: 'Sam shipped' }).locator('[data-preview="person:sam"] .initials')
  const auth = view.getByTestId('card').filter({ hasText: 'auth change' })

  // Taken back: nothing reported.
  await auth.hover()
  await auth.getByTestId('threat').click()
  await expect(auth).toContainText('Reported as a threat')
  await auth.getByTestId('undo').click()
  await expect(auth.getByTestId('threat')).toHaveCount(1)
  await expect(reported()).not.toHaveClass(/reported/)

  await auth.hover()
  await auth.getByTestId('threat').click()
  await expect(view.getByTestId('card').filter({ hasText: 'auth change' })).toHaveCount(0, { timeout: 8000 })
  await expect(reported()).toHaveClass(/reported/)
  await reported().hover()
  await expect(view.getByTestId('preview').getByTestId('reported')).toHaveText('Reported as a threat')
})

test("a card's buttons, under the pointer, from the right: Done, Snooze, Report, then developer mode's Feedback", async () => {
  const { view, dir } = await launch({ config: '[developer]\nenabled = true\n' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  const card = view.getByTestId('card')
  await card.hover()
  const x = async (id: string) => (await card.getByTestId(id).boundingBox())!.x
  const [feedback, threat, snooze, finish] = [
    await x('feedback'),
    await x('threat'),
    await x('snooze'),
    await x('finish'),
  ]
  expect(feedback).toBeLessThan(threat)
  expect(threat).toBeLessThan(snooze)
  expect(snooze).toBeLessThan(finish)
})

test('under the pointer, a PR, an issue, the message, the project and the context each say more about themselves', async () => {
  const { app, view } = await aboutAuth()
  await app.evaluate(({ shell }) => {
    const g = globalThis as { opened?: string[] }
    g.opened = []
    shell.openExternal = async (url: string) => void g.opened?.push(url)
  })
  const card = view.getByTestId('card')
  const preview = view.getByTestId('preview')
  const show = async (target: string) => {
    await view.mouse.move(0, 0)
    await expect(preview).toBeHidden()
    await card.locator(`[data-preview="${target}"]`).hover()
    await expect(preview).toBeVisible()
  }

  // The PR: how it stands, what it closes, a link to it.
  await show('ref:github/acme/platform#530')
  await expect(preview.locator('.peek-head')).toHaveText('New token format')
  await expect(preview).toContainText('acme/platform #530OpenChecks failed')
  await expect(preview).toContainText('Closes#527')
  await preview.getByTestId('preview-link').click()
  await expect
    .poll(() => app.evaluate(() => (globalThis as { opened?: string[] }).opened))
    .toEqual(['https://github.com/acme/platform/pull/530'])
  // The issue: what closes it.
  await show('ref:github/acme/platform#527')
  await expect(preview).toContainText('Closed by#530')

  // The message: who said it where, quoted.
  const message = await card.locator('.source').locator('xpath=..').getAttribute('data-preview')
  await show(message!)
  await expect(preview.locator('.peek-head')).toHaveText('SOSam Ortiz in #mobile')
  await expect(preview.locator('.peek-quote')).toContainText('Can the auth change land Monday instead?')

  // The project: its path; the context: what's in it.
  await show('project:acme/platform/auth')
  await expect(preview.locator('.peek-head')).toHaveText('platform › auth')
  await expect(preview).toContainText('1 card in the inbox')
  await show('context:work')
  await expect(preview.locator('.peek-head')).toHaveText('Work')
})
