// End to end: Pico in any language. In a made-up one (every letter accented, in ⟦ ⟧), any plain
// English left on screen, or said to a screen reader, is a word that didn't come from a catalog;
// written right to left (ar-XB), the windows turn around. What's put up is in Greek, so it can't
// be mistaken for a word of Pico's.

import { type Page, expect } from '@playwright/test'
import { CATEGORIES } from '../src/shared/api'
import { hotkey, launch, openSettings, page, putUp, sayElsewhere, test, withStandIn } from './app'

/** Every word on `p`, drawn or said, that has a plain (unaccented) Latin letter in it: keys,
 * names and what's marked translate="no" aside. */
const untranslated = (p: Page) =>
  p.evaluate(() => {
    // Keys ("⌘G", "⌃⌘S") are keys in every language, and so are names: the agents', and those of the
    // stand-ins' account, plan and model.
    const same = /[⌃⌥⇧⌘]+[A-Z0-9,.]|Claude Code|Codex|ana@example\.com|Max|Opus 5/g
    const latin = { test: (s: string) => /[A-Za-z]/.test(s.replace(same, '')) }
    const skipped = (el: Element) => el.closest('kbd, [translate="no"], script, style, head')
    const found: string[] = []
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const text = n.textContent?.trim() ?? ''
      if (text && latin.test(text) && n.parentElement && !skipped(n.parentElement)) found.push(text)
    }
    for (const el of document.querySelectorAll('[aria-label], [placeholder], [title], [aria-description]')) {
      if (skipped(el)) continue
      for (const name of ['aria-label', 'placeholder', 'title']) {
        const v = el.getAttribute(name)
        // The hotkey's example is written as config.toml takes it.
        const example = name === 'placeholder' && el.getAttribute('data-testid') === 'hotkey'
        if (v && latin.test(v) && !example) found.push(`${name}: ${v}`)
      }
    }
    return found
  })

async function speaking(language: string, view: 'spotlight' | 'window' | 'island', more = '') {
  const running = await launch({ view, config: `language = "${language}"\n${more}` })
  const { dir } = running
  await sayElsewhere(dir, 'φτιάξε το τεστ')
  await putUp(dir, {
    kind: 'choice',
    priority: 'p0',
    title: 'Η ανάπτυξη σταμάτησε',
    summary: 'Ξανά ή πίσω;',
    options: [
      { id: 'r', label: 'Ξανά' },
      { id: 'b', label: 'Πίσω' },
    ],
    suggested: 'r',
    why: 'Είναι ασφαλές',
    blocks: [{ type: 'facts', facts: [{ label: 'Βήμα', value: '3/5', tone: 'bad' }] }],
  })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'Όλα καλά' })
  if (view === 'island') {
    await hotkey(running.app)
  }
  await expect(running.view.getByTestId('card')).toHaveCount(2)
  return running
}

for (const view of ['spotlight', 'window', 'island'] as const) {
  test(`the inbox in the ${view} says nothing that isn't in its language's catalog`, async () => {
    const { view: v } = await speaking('en-XA', view)
    const prompt = v.getByTestId('prompt')
    await prompt.press('ArrowDown')
    await prompt.press('ArrowRight')
    await expect(v.getByTestId('card-body')).toBeVisible()
    expect(await untranslated(v)).toEqual([])
    // Popups, filters as chips, Find, an answer held, a group's head.
    await v.getByTestId('filter').click()
    await v.getByTestId('field-priorities').click()
    await v.getByTestId('check-p0').click()
    expect(await untranslated(v)).toEqual([])
    await v.keyboard.press('Escape')
    await v.keyboard.press('Escape')
    await expect(v.getByTestId('filters')).toBeVisible()
    await prompt.press('Meta+g')
    await v.getByTestId('grouping-type').click()
    expect(await untranslated(v)).toEqual([])
    await v.keyboard.press('Escape')
    await prompt.press('Meta+f')
    await v.keyboard.type('Η')
    expect(await untranslated(v)).toEqual([])
    await v.keyboard.press('Escape')
    await v.keyboard.press('Escape')
    // Snoozing: the menu, Custom snooze both ways, its calendar.
    await prompt.press('Meta+s')
    await expect(v.getByTestId('snooze-menu')).toBeVisible()
    expect(await untranslated(v)).toEqual([])
    await v.getByTestId('snooze-custom').click()
    await expect(v.getByTestId('custom-snooze')).toBeVisible()
    await v.getByTestId('snooze-date').click()
    await expect(v.getByTestId('calendar')).toBeVisible()
    expect(await untranslated(v)).toEqual([])
    await v.keyboard.press('Escape')
    await v.getByTestId('snooze-way-duration').click()
    expect(await untranslated(v)).toEqual([])
    await v.keyboard.press('Escape')
    await expect(v.getByTestId('custom-snooze')).toBeHidden()
    await prompt.press('Enter')
    await expect(v.locator('[data-testid=card][data-state=held]')).toHaveCount(1)
    expect(await untranslated(v)).toEqual([])
  })
}

test("Settings says nothing that isn't in its language's catalog, in any category or picker", async () => {
  const { settings: s } = await openSettings({ config: '[app]\nlanguage = "en-XA"\n' })
  for (const c of CATEGORIES.toReversed()) {
    await s.getByTestId(`category-${c}`).click()
    await expect(s.getByTestId(`settings-${c}`)).toBeVisible()
    expect(await untranslated(s)).toEqual([])
  }
  await s.getByTestId('category-inbox').click()
  await s.getByTestId('note-icon').click()
  expect(await untranslated(s)).toEqual([])
  await s.keyboard.press('Escape')
  await s.getByTestId('settings-search').fill('ĉöñţŕåšţ')
  expect(await untranslated(s)).toEqual([])
})

test("the agents, what waits for them and where usage went say nothing that isn't in the catalog", async () => {
  // Out of usage, with a project for the lead's work to be in; and one signed out.
  const back = Math.floor(Date.now() / 1000) + 3 * 3600
  const env = withStandIn(['Έργο'], { claude: { used: [100, 41], back }, codex: { signed_in: false } })
  const { app, view: v } = await launch({ env, config: '[app]\nlanguage = "en-XA"\n' })
  await v.getByTestId('prompt').pressSequentially('φτιάξε το τεστ')
  await v.getByTestId('prompt').press('Enter')
  await v.getByTestId('holdup-count').click()
  await expect(v.getByTestId('holdup-list')).toBeVisible()
  expect(await untranslated(v)).toEqual([])
  await v.getByTestId('gauge').click()
  const s = await page(app, 'settings')
  await expect(s.getByRole('meter')).toHaveCount(2)
  await s.getByTestId('went-cards').click()
  expect(await untranslated(s)).toEqual([])
  await s.getByTestId('category-agents').click()
  await expect(s.getByTestId('sign-in-codex')).toBeVisible()
  expect(await untranslated(s)).toEqual([])
})

test('written right to left, the windows turn around: the buttons before the prompt, submenus opening leftwards', async () => {
  // In the island, which has room for a submenu past either side.
  const { view: v } = await speaking('ar-XB', 'island')
  expect(await v.evaluate(() => document.documentElement.dir)).toBe('rtl')
  const prompt = (await v.getByTestId('prompt').boundingBox())!
  const filter = (await v.getByTestId('filter').boundingBox())!
  expect(filter.x).toBeLessThan(prompt.x)
  // The caret starts at the field's right edge, and moves left as you type.
  // Drawn anew as it moves: where it is once it's there.
  const caret = async () => (await v.locator('.caret').boundingBox())?.x ?? Number.NaN
  await expect(v.locator('.caret')).toBeVisible()
  const empty = await caret()
  expect(empty).toBeGreaterThan(prompt.x + prompt.width - 40)
  await v.keyboard.type('مرحبا')
  await expect.poll(caret).toBeLessThan(empty - 20)
  await v.keyboard.press('Meta+a')
  await v.keyboard.press('Backspace')
  await v.getByTestId('filter').click()
  await v.getByTestId('field-types').click()
  const menu = (await v.locator('[data-slot=dropdown-menu-content]').first().boundingBox())!
  const values = v.locator('[data-slot=dropdown-menu-sub-content]')
  await expect(values).toHaveAttribute('data-side', 'inline-end')
  expect((await values.boundingBox())!.x).toBeLessThan(menu.x)
})

test('Settings → General → Language: System or a language by its own name, written to config.toml', async () => {
  const { settings: s, written } = await openSettings()
  await s.getByTestId('language').click()
  await expect(s.getByRole('option')).toHaveText(['System', 'English'])
  await s.getByRole('option', { name: 'English' }).click()
  await expect.poll(() => written().app.language).toBe('en')
  await expect(s.locator('html')).toHaveAttribute('lang', 'en')
})

test("developer mode says nothing that isn't in its language's catalog (ids aside: they're the hub's)", async () => {
  const { app, view: v } = await speaking('en-XA', 'window', '[developer]\nenabled = true\n')
  const prompt = v.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await expect(v.getByTestId('dev-details')).toBeVisible()
  expect(await untranslated(v)).toEqual([])
  const card = v.getByTestId('card').nth(1)
  await card.hover()
  await card.getByTestId('feedback').click()
  await expect(v.getByTestId('feedback-popup')).toBeVisible()
  expect(await untranslated(v)).toEqual([])
  await v.keyboard.press('Escape')
  await v.evaluate(() =>
    (window as unknown as { pico: { openSettings(c: string): void } }).pico.openSettings('general'),
  )
  const s = await page(app, 'settings')
  await expect(s.getByTestId('show-feedback')).toBeVisible()
  expect(await untranslated(s)).toEqual([])
})

test("the app's menus say nothing that isn't in its language's catalog", async () => {
  const { app } = await speaking('en-XA', 'spotlight')
  const labels = await app.evaluate(({ Menu }) => {
    const all: string[] = []
    const walk = (items: Electron.MenuItem[]) => {
      for (const i of items) {
        if (i.type !== 'separator' && i.label) all.push(i.label)
        if (i.submenu) walk(i.submenu.items)
      }
    }
    // The app's own menu is named for the app, as macOS names it.
    walk(Menu.getApplicationMenu()?.items.flatMap((i, n) => (n === 0 ? (i.submenu?.items ?? []) : [i])) ?? [])
    return all
  })
  expect(labels.length).toBeGreaterThan(15)
  expect(labels.filter((l) => /[A-Za-z]/.test(l))).toEqual([])
})
