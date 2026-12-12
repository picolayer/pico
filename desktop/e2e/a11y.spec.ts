// End to end: Pico as a screen reader finds it, in every view and in Settings. axe checks each
// window against WCAG's rules; the rest is what VoiceOver would say as you use the inbox.

import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import AxeBuilder from '@axe-core/playwright'
import { type Page, expect } from '@playwright/test'
import { parse } from '../src/shared/config'
import { builtIn } from '../src/shared/themes'
import { claim, hear, hotkey, launch, page, putUp, sayElsewhere, test } from './app'

/** What axe finds wrong in `p`, as "rule: element (what)" lines (none is right). */
async function violations(p: Page, rules?: string[]): Promise<string[]> {
  // Drawn, popups and all.
  await p.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))))
  // Electron has no new tabs for axe's own runner: it looks at the page in place.
  const axe = () => new AxeBuilder({ page: p }).setLegacyMode()
  const runs = rules
    ? [axe().withRules(rules)]
    : [
        axe().disableRules(['region']),
        // A popup menu or list stands apart from the page's landmarks as a dialog does (which axe
        // allows): it opens over the page, from the control it belongs to, and goes.
        axe().withRules(['region']).exclude('[role=menu]').exclude('[role=listbox]'),
      ]
  const found = []
  // One at a time: axe runs once at a time in a page.
  for (const run of runs) found.push(...(await run.analyze()).violations)
  return found.flatMap((v) =>
    v.nodes.map((n) => `${v.id}: ${n.target.join(' ')} (${n.failureSummary?.split('\n')[1]?.trim()})`),
  )
}

async function withCards(view: 'spotlight' | 'window' | 'island', config = '') {
  const dir = mkdtempSync(join(tmpdir(), 'pico-a11y-'))
  // Nothing fading in or out while axe looks: text half faded measures as too faint.
  const still = '[accessibility]\nmotion = "reduced"\n'
  writeFileSync(join(dir, 'config.toml'), `[app]\nview = "${view}"\n${config}${still}`)
  const running = await launch({ dir, view })
  await sayElsewhere(running.dir, 'fix the flaky test')
  // What the first card is about, and where it came from: its second line, and open, all of it.
  await claim(running.dir, { key: 'context:work', type: 'context', name: 'Work' })
  await claim(running.dir, { key: 'project:app', type: 'project', name: 'app', url: 'https://example.com/app' })
  await claim(running.dir, { key: 'person:ana', type: 'person', name: 'Ana Kovač' })
  await claim(running.dir, {
    key: 'ref:github/acme/app#43',
    type: 'ref',
    kind: 'pull',
    title: 'Fix the lock',
    state: 'open',
    number: 43,
    checks: 'pending',
    url: 'https://example.com/pull/43',
  })
  const heard = await hear(running.dir, {
    source: 'slack',
    conversation: '#deploys',
    name: 'deploy-bot',
    text: 'migrate 0042 failed: lock timeout',
    url: 'https://example.com/m/1',
  })
  await putUp(running.dir, {
    kind: 'choice',
    priority: 'p0',
    title: 'The deploy stopped',
    about: ['context:work', 'project:app', 'ref:github/acme/app#43', 'person:ana'],
    from: [heard.key],
    summary: 'Retry, or roll back?',
    options: [
      { id: 'r', label: 'Retry' },
      { id: 'b', label: 'Roll back' },
    ],
    blocks: [{ type: 'facts', facts: [{ label: 'Step', value: '3 of 5', tone: 'bad' }] }],
  })
  await putUp(running.dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  if (view === 'island') await hotkey(running.app)
  await expect(running.view.getByTestId('card')).toHaveCount(2)
  return running
}

test("a person's popup and card break none of axe's rules", async () => {
  const { app, view } = await withCards('window')
  const ana = view.getByTestId('card').first().locator('[data-person="person:ana"]')
  await ana.hover()
  await expect(view.getByTestId('person-preview')).toBeVisible()
  expect(await violations(view)).toEqual([])
  await ana.click()
  await expect(view.getByTestId('person-dialog')).toBeVisible()
  expect(await violations(view)).toEqual([])
  await app.close()
})

for (const view of ['spotlight', 'window', 'island'] as const) {
  test(`the inbox in the ${view} breaks none of axe's rules, a card open or a popup over it`, async () => {
    const { app, view: v } = await withCards(view)
    const prompt = v.getByTestId('prompt')
    await prompt.press('ArrowDown')
    await prompt.press('ArrowRight')
    expect(await violations(v)).toEqual([])
    await v.getByTestId('filter').click()
    await v.getByTestId('field-types').click()
    expect(await violations(v)).toEqual([])
    await v.keyboard.press('Escape')
    await prompt.press('Meta+g')
    expect(await violations(v)).toEqual([])
    await v.keyboard.press('Escape')
    // Snoozing: the menu, Custom snooze, and its calendar.
    await prompt.press('Meta+s')
    await expect(v.getByTestId('snooze-menu')).toBeVisible()
    expect(await violations(v)).toEqual([])
    await v.getByTestId('snooze-custom').click()
    await expect(v.getByTestId('custom-snooze')).toBeVisible()
    expect(await violations(v)).toEqual([])
    await v.getByTestId('snooze-date').click()
    await expect(v.getByTestId('calendar')).toBeVisible()
    expect(await violations(v)).toEqual([])
    await app.close()
  })
}

test('developer mode breaks none of axe’s rules: ids on the rows, an open card’s details, feedback', async () => {
  const { app, view: v } = await withCards('window', '[developer]\nenabled = true\n')
  const prompt = v.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await expect(v.getByTestId('dev-details')).toBeVisible()
  expect(await violations(v)).toEqual([])
  const card = v.getByTestId('card').nth(1)
  await card.hover()
  await card.getByTestId('feedback').click()
  await expect(v.getByTestId('feedback-popup')).toBeVisible()
  expect(await violations(v)).toEqual([])
  await app.close()
})

test('Settings breaks none of axe’s rules, in each category and its pickers', async () => {
  const { app } = await launch({ args: ['--settings'] })
  const s = await page(app, 'settings')
  for (const c of ['general', 'appearance', 'inbox']) {
    await s.getByTestId(`category-${c}`).click()
    await expect(s.getByRole('heading', { level: 1 })).toHaveText(c.charAt(0).toUpperCase() + c.slice(1))
    expect(await violations(s)).toEqual([])
  }
  await s.getByTestId('decision-icon').click()
  expect(await violations(s)).toEqual([])
  await app.close()
})

test('a screen reader hears the inbox: each row whole as ↑ ↓ pick it, an open card described, what happens said', async () => {
  const { app, view: v, dir } = await withCards('spotlight')
  const prompt = v.getByRole('combobox', { name: 'Tell Pico' })
  await expect(prompt).toBeFocused()
  const list = v.getByRole('listbox', { name: 'Inbox' })
  const options = list.getByRole('option')
  const said = [
    'Unread, urgent decision: The deploy stopped. Retry, or roll back? now',
    'Unread, medium-priority note: CI is green. now',
    'You said “fix the flaky test”, now',
  ]
  await expect(options).toHaveCount(said.length)
  for (const [i, name] of said.entries()) await expect(options.nth(i)).toHaveAccessibleName(name)
  const picked = async () => {
    const id = await prompt.getAttribute('aria-activedescendant')
    return id === null ? null : v.locator(`[id="${id}"]`)
  }
  expect(await picked()).toBeNull()
  await prompt.press('ArrowDown')
  await prompt.press('ArrowDown')
  await expect((await picked())!).toHaveAccessibleName('Unread, medium-priority note: CI is green. now')
  await expect((await picked())!).toHaveAttribute('aria-selected', 'true')
  await prompt.press('ArrowRight')
  await expect((await picked())!).toHaveAccessibleDescription('Done: Return. Command S snoozes it.')
  await expect((await picked())!).toHaveAccessibleName('Medium-priority note: CI is green. now')
  await prompt.press('Enter')
  await expect(v.getByTestId('announced')).toHaveText('Done. Command Z undoes it.')
  await prompt.press('Meta+z')
  await expect(v.getByTestId('announced')).toHaveText('CI is green is back')

  await putUp(dir, { kind: 'note', priority: 'p1', title: 'PR #518 merged' })
  await expect(v.getByTestId('announced')).toHaveText('New high-priority note: PR #518 merged')
  await v.getByTestId('unread-only').click()
  await expect(v.getByTestId('announced')).toHaveText('2 shown')
  await app.close()
})

test('every control in Settings is named by its label', async () => {
  const { app } = await launch({ args: ['--settings'] })
  const s = await page(app, 'settings')
  for (const name of ['Dock icon', 'Menu bar icon', 'Check automatically']) {
    await expect(s.getByRole('switch', { name })).toBeVisible()
  }
  await expect(s.getByRole('textbox', { name: 'Hotkey' })).toBeVisible()
  await s.getByTestId('category-appearance').click()
  for (const name of ['View', 'Mode']) await expect(s.getByRole('group', { name })).toBeVisible()
  for (const name of ['Theme', 'Font', 'Font size']) {
    await expect(s.getByRole('combobox', { name, exact: true })).toBeVisible()
  }
  await s.getByTestId('category-inbox').click()
  for (const name of ['Decision icon', 'Note icon']) await expect(s.getByRole('combobox', { name })).toBeVisible()
  await expect(s.getByRole('switch', { name: 'Show Summary' })).toBeVisible()
  await expect(s.getByRole('button', { name: 'Move Priority' })).toBeVisible()
  expect(await s.title()).toBe('Inbox')
  await app.close()
})

test('every theme, light and dark, has text as clear as WCAG AA asks, a card open', async () => {
  test.setTimeout(120_000)
  for (const theme of builtIn().map((t) => t.name)) {
    for (const mode of ['light', 'dark']) {
      const { app, view: v } = await withCards('spotlight', `[appearance]\ntheme = "${theme}"\nmode = "${mode}"\n`)
      await v.getByTestId('prompt').press('ArrowDown')
      await v.getByTestId('prompt').press('ArrowRight')
      await expect(v.getByTestId('card-body')).toBeVisible()
      expect((await violations(v, ['color-contrast'])).map((x) => `${theme} ${mode}: ${x}`)).toEqual([])
      await app.close()
    }
  }
})

test('Settings → Appearance → Accessibility: contrast, colour blindness and motion reach every view at once', async () => {
  const { app, dir } = await launch({ args: ['--settings', 'appearance'] })
  const settings = await page(app, 'settings')
  const inbox = await page(app, 'panel')
  const written = () => parse(readFileSync(join(dir, 'config.toml'), 'utf8')).accessibility
  const root = (name: string) => inbox.evaluate((n) => document.documentElement.dataset[n], name)
  const red = () => inbox.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--pico-red'))

  await settings.getByTestId('contrast-more').click()
  await expect.poll(() => written().contrast).toBe('more')
  await expect.poll(() => root('contrast')).toBe('more')
  await settings.getByTestId('contrast-standard').click()
  await expect.poll(() => root('contrast')).toBe('standard')

  const before = await red()
  await settings.getByTestId('color-vision-red-green').click()
  await expect.poll(() => written().color_vision).toBe('red-green')
  await expect.poll(red).not.toBe(before)

  await settings.getByTestId('motion-reduced').click()
  await expect.poll(() => written().motion).toBe('reduced')
  await expect.poll(() => root('motion')).toBe('reduced')
  await app.close()
})
