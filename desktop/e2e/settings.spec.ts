// End to end: the real Settings window, driven by clicks and typing as you would, writing a real
// config.toml. Each test is something you'd do in Settings.

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { type Page, expect } from '@playwright/test'
import { defaultCardLook } from '../src/shared/cards'
import { answer, hubView, launch, openSettings, putUp, test } from './app'

test('switches turn the Dock and menu bar icons off and on, keeping your comments', async () => {
  const { settings, written, dir } = await openSettings()
  await settings.getByTestId('dock-icon').click()
  await expect.poll(() => written().app.dock_icon).toBe(false)
  await settings.getByTestId('menu-bar-icon').click()
  await expect.poll(() => written().app.menu_bar_icon).toBe(false)
  await settings.getByTestId('dock-icon').click()
  await expect.poll(() => written().app.dock_icon).toBe(true)
  expect(readFileSync(join(dir, 'config.toml'), 'utf8')).toContain('# Pico in the Dock.')
})

test('a new hotkey is typed and kept with Return', async () => {
  const { settings, written } = await openSettings()
  const field = settings.getByTestId('hotkey')
  await field.fill('cmd+shift+p')
  await field.press('Enter')
  await expect.poll(() => written().app.hotkey).toBe('cmd+shift+p')
})

test('Appearance picks a theme, a mode, a font and its size', async () => {
  const { settings, written } = await openSettings()
  // Each list opens beside its picker, not over it: below it, or above it where there's no room
  // below. Opened once the last list has gone (it fades out), measured once this one has come in.
  const beside = async (id: string) => {
    await expect(settings.getByRole('listbox')).toHaveCount(0)
    await settings.getByTestId(id).click()
    const button = (await settings.getByTestId(id).boundingBox())!
    await expect
      .poll(async () => {
        const list = await settings.getByRole('listbox').boundingBox()
        return list !== null && (list.y >= button.y + button.height || list.y + list.height <= button.y)
      })
      .toBe(true)
  }
  await settings.getByTestId('category-appearance').click()
  await beside('theme')
  await settings.getByRole('option', { name: 'Indigo', exact: true }).click()
  await settings.getByTestId('mode-dark').click()
  await beside('font-size')
  await settings.getByRole('option', { name: '15', exact: true }).click()
  await expect.poll(() => written().appearance.font_size).toBe(15)
  // The font list opens beside the picker, its search field ready: typing narrows it, Return picks.
  await beside('font')
  await expect(settings.getByTestId('font-search')).toBeFocused()
  // The Mac's fonts are there, not only the system's.
  await expect(settings.getByRole('option').nth(1)).toBeVisible()
  await settings.keyboard.type('menl')
  await expect(settings.getByRole('option')).toHaveText(['Menlo'])
  await settings.keyboard.press('Enter')
  await expect
    .poll(() => {
      const a = written().appearance
      return [a.theme, a.mode, a.font, a.font_size]
    })
    .toEqual(['indigo', 'dark', 'Menlo', 15])
  await expect(settings.getByTestId('font')).toHaveText(/Menlo/)
  // Opened again, the list shows the chosen font, far down as it is.
  await settings.getByTestId('font').click()
  await expect(settings.getByRole('option', { name: 'Menlo', exact: true })).toBeInViewport()
  await settings.keyboard.press('Escape')
})

test('updates turn off, and a check says they start with the first release', async () => {
  const { settings, written } = await openSettings()
  await settings.getByTestId('automatic-updates').click()
  await expect.poll(() => written().updates.automatic).toBe(false)
  await settings.getByTestId('update').click()
  await expect(settings.getByText('Updates start with the first release.')).toBeVisible()
})

test('the prompt and its caret grow with the text size', async () => {
  const { view: panel, dir } = await launch()
  const height = async () => (await panel.getByTestId('prompt').boundingBox())?.height ?? 0
  const normal = await height()
  const config = join(dir, 'config.toml')
  writeFileSync(config, readFileSync(config, 'utf8').replace('font_size = 13.5', 'font_size = 24'))
  // The prompt's text is 1.2 times the size, and its line 1.3 times that; the padding stays.
  const lineGrows = (24 - 13.5) * 1.2 * 1.3
  await expect.poll(async () => (await height()) - normal, { timeout: 5000 }).toBeGreaterThan(lineGrows * 0.9)
})

test('controls show the arrow, as in Mac apps; only links show the hand', async () => {
  const { settings } = await openSettings()
  const cursor = (id: string) => settings.getByTestId(id).evaluate((el) => getComputedStyle(el).cursor)
  for (const id of ['category-general', 'dock-icon', 'update']) expect(await cursor(id), id).toBe('default')
  await settings.getByTestId('category-appearance').click()
  for (const id of ['view-window', 'theme', 'mode-light', 'font', 'font-size'])
    expect(await cursor(id), id).toBe('default')
})

test('search finds settings in any category; Esc clears it; ⌘F goes to it', async () => {
  const { settings } = await openSettings()
  const search = settings.getByTestId('settings-search')
  const label = (text: string) => settings.locator('.setting .label', { hasText: new RegExp(`^${text}$`) })
  await search.fill('dock')
  await expect(label('Dock icon')).toBeVisible()
  await expect(label('Hotkey')).toHaveCount(0)
  // Appearance's settings, found while General is open.
  await search.fill('font')
  await expect(settings.getByTestId('font')).toBeVisible()
  await expect(label('Dock icon')).toHaveCount(0)
  await search.fill('nothing like this')
  await expect(settings.getByText('No settings for “nothing like this”.')).toBeVisible()
  await search.press('Escape')
  await expect(search).toHaveValue('')
  await expect(label('Hotkey')).toBeVisible()
  await settings.getByTestId('dock-icon').focus()
  await settings.keyboard.press('Meta+f')
  await expect(search).toBeFocused()
})

test('each category opens at its top, however far down the last one was', async () => {
  const { settings: s } = await openSettings()
  await s.getByTestId('category-inbox').click()
  const top = () => s.getByRole('main').evaluate((e) => e.scrollTop)
  await s.getByRole('main').evaluate((e) => e.scrollTo(0, 200))
  expect(await top()).toBe(200)
  await s.getByTestId('category-appearance').click()
  await expect.poll(top).toBe(0)
})

test('⌘W closes Settings, as in every Mac app', async () => {
  const { app } = await openSettings()
  const close = await app.evaluate(({ Menu }) => {
    const items = Menu.getApplicationMenu()?.items.flatMap((m) => m.submenu?.items ?? []) ?? []
    const item = items.find((i) => i.role === 'close')
    return item && { label: item.label, accelerator: item.accelerator }
  })
  expect(close).toEqual({ label: 'Close Window', accelerator: 'CommandOrControl+W' })
})

test('settings stay no wider than reads well in a wide window, in its middle', async () => {
  const { app, settings } = await openSettings()
  await app.evaluate(({ BrowserWindow }) => {
    const w = BrowserWindow.getAllWindows().find((x) => x.webContents.getURL().includes('settings.html'))
    w?.setBounds({ width: 1600, height: 700 })
  })
  await expect.poll(() => settings.evaluate(() => window.innerWidth)).toBe(1600)
  const group = (await settings.locator('.group').first().boundingBox())!
  const content = (await settings.locator('.content').boundingBox())!
  expect(group.width).toBe(640)
  expect(Math.abs(group.x + group.width / 2 - (content.x + content.width / 2))).toBeLessThan(1)
  // The category's name above them, lined up with them.
  expect((await settings.locator('.content h1').boundingBox())!.x).toBe(group.x)
})

test("macOS draws Pico's windows in Pico's mode, not the system's", async () => {
  const { app, settings } = await openSettings()
  const macos = () => app.evaluate(({ nativeTheme }) => nativeTheme.themeSource)
  await expect.poll(macos).toBe('system')
  await settings.getByTestId('category-appearance').click()
  await settings.getByTestId('mode-light').click()
  await expect.poll(macos).toBe('light')
  await settings.getByTestId('mode-dark').click()
  await expect.poll(macos).toBe('dark')
})

/** The parts of the first card in `where`, as they come along its first line. */
const partsOf = (where: Page | ReturnType<Page['getByTestId']>) =>
  where
    .getByTestId('card')
    .first()
    .locator('.card-head :is(.lead-parts, .parts:not(.more-line)) > *')
    .evaluateAll((els) =>
      els.flatMap((el) => {
        const names = {
          new: 'unread',
          priority: 'priority',
          lead: 'type',
          text: 'title',
          summary: 'summary',
          status: 'age',
        }
        const found = Object.entries(names).find(([c]) => el.classList.contains(c))
        return found ? [found[1]] : []
      }),
    )

/** The second line, as cards first look. */
const SECOND = ['context', 'project', 'refs', 'source', 'people']
const FIRST = ['id', 'unread', 'priority', 'type', 'title', 'summary', 'spacer', 'age']

test('Inbox → Cards: a part turned off goes from the preview and the inbox; ↑ ↓ on its handle move it', async () => {
  const { settings, written, view, dir } = await openSettings({ category: 'inbox' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green', summary: 'all 12 checks passed' })
  await expect(view.getByTestId('card')).toHaveCount(1)
  const preview = settings.getByTestId('card-preview')
  // Drawn once Settings has its settings (the Inbox category is the last made).
  await expect.poll(() => partsOf(preview)).toEqual(['unread', 'priority', 'type', 'title', 'summary', 'age'])
  expect(await partsOf(view)).toEqual(['unread', 'priority', 'type', 'title', 'summary', 'age'])

  await settings.getByTestId('show-age').click()
  await expect
    .poll(() => written().inbox.cards.show)
    .toEqual([['id', 'unread', 'priority', 'type', 'title', 'summary', 'spacer'], SECOND])
  await expect.poll(() => partsOf(preview)).toEqual(['unread', 'priority', 'type', 'title', 'summary'])
  await expect.poll(() => partsOf(view)).toEqual(['unread', 'priority', 'type', 'title', 'summary'])

  const handle = settings.getByTestId('move-priority')
  await handle.focus()
  await handle.press('ArrowDown')
  await handle.press('ArrowDown')
  await expect
    .poll(() => written().inbox.cards.show)
    .toEqual([['id', 'unread', 'type', 'title', 'priority', 'summary', 'spacer'], SECOND])
  await expect(handle).toBeFocused()
  await expect.poll(() => partsOf(view)).toEqual(['unread', 'type', 'title', 'priority', 'summary'])
  // Turned on again, it's where it was in the list.
  await settings.getByTestId('show-age').click()
  await expect
    .poll(() => written().inbox.cards.show)
    .toEqual([['id', 'unread', 'type', 'title', 'priority', 'summary', 'spacer', 'age'], SECOND])
})

test('Inbox → Cards: a part dragged by its handle goes where it is dropped, the preview following', async () => {
  const { settings, written } = await openSettings({ category: 'inbox' })
  const preview = settings.getByTestId('card-preview')
  await settings.getByTestId('move-age').scrollIntoViewIfNeeded()
  const grip = (await settings.getByTestId('move-age').boundingBox())!
  const top = (await settings.getByTestId('part-unread').boundingBox())!
  await settings.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2)
  await settings.mouse.down()
  await settings.mouse.move(grip.x + grip.width / 2, top.y + top.height / 2, { steps: 10 })
  await expect.poll(() => partsOf(preview)).toEqual(['age', 'unread', 'priority', 'type', 'title', 'summary'])
  await settings.mouse.up()
  await expect
    .poll(() => written().inbox.cards.show)
    .toEqual([['id', 'age', 'unread', 'priority', 'type', 'title', 'summary', 'spacer'], SECOND])
  await expect(settings.locator('.part').first()).toHaveAttribute('data-testid', 'part-age')
})

test('Inbox → Cards: one to three lines; a part moves onto another line past where it starts', async () => {
  const { settings, written, view, dir } = await openSettings({ category: 'inbox' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  await expect(settings.getByTestId('card-lines-2')).toHaveAttribute('aria-pressed', 'true')
  await expect(settings.getByTestId('line-start-2')).toHaveText('Line 2')
  // The preview's second line shows what its samples are about.
  const second = settings.getByTestId('card-preview').getByTestId('card').first().locator('.more-line')
  await expect(second.locator('.context')).toHaveText('Work')
  await expect(second.locator('.project')).toHaveText('platform › ingest-api')

  await settings.getByTestId('card-lines-1').click()
  await expect.poll(() => written().inbox.cards.show).toEqual([[...FIRST, ...SECOND]])
  expect(readFileSync(join(dir, 'config.toml'), 'utf8')).toMatch(/^show = \["id", .*"people"\]$/m)
  await expect(settings.getByTestId('line-start-2')).toHaveCount(0)

  await settings.getByTestId('card-lines-3').click()
  await expect.poll(() => written().inbox.cards.show).toEqual([[...FIRST, ...SECOND], [], []])
  // People, moved down past where line 2 starts, is on line 2; once more, on line 3.
  const handle = settings.getByTestId('move-people')
  await handle.focus()
  await handle.press('ArrowDown')
  await expect.poll(() => written().inbox.cards.show).toEqual([[...FIRST, ...SECOND.slice(0, -1)], ['people'], []])
  await handle.press('ArrowDown')
  await expect.poll(() => written().inbox.cards.show).toEqual([[...FIRST, ...SECOND.slice(0, -1)], [], ['people']])
  await expect(handle).toBeFocused()
  // The inbox's cards have it too: the title's line stays, an empty line takes no room.
  await expect(view.getByTestId('card').locator('.parts')).toHaveCount(1)
})

test('Inbox → Cards: a spacer sends what follows it to the end of the line, a space moves it by a cell; each is removed by its ×', async () => {
  const { settings, written, view, dir } = await openSettings({ category: 'inbox' })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green' })
  const card = view.getByTestId('card')
  const right = async (sel: string) => {
    const b = (await card.locator(sel).first().boundingBox())!
    return b.x + b.width
  }
  const head = async () => {
    const b = (await card.locator('.card-head').boundingBox())!
    return b.x + b.width
  }
  // As cards first look: the spacer before the age, so the age is at the end.
  expect(await head()).toBeGreaterThan((await right('.status')) - 1)
  expect(await head()).toBeLessThan((await right('.status')) + 14)
  // Taken out, the age comes along after the title.
  await settings.getByTestId('remove-spacer-0').click()
  await expect
    .poll(() => written().inbox.cards.show[0])
    .toEqual(['id', 'unread', 'priority', 'type', 'title', 'summary', 'age'])
  await expect.poll(async () => (await head()) - (await right('.status'))).toBeGreaterThan(100)
  const near = await right('.status')

  // A space added (at the end of the last line), moved up before the age: the age a cell further.
  await settings.getByTestId('add-space').click()
  await expect(settings.getByTestId('part-space-0')).toBeVisible()
  const space = settings.getByTestId('move-space-0')
  await space.focus()
  for (let i = 0; i < 7; i++) await space.press('ArrowUp')
  await expect
    .poll(() => written().inbox.cards.show[0])
    .toEqual(['id', 'unread', 'priority', 'type', 'title', 'summary', 'space', 'age'])
  await expect(space).toBeFocused()
  await expect.poll(async () => (await right('.status')) - near).toBeGreaterThan(18)

  // And a spacer: the age at the end again.
  await settings.getByTestId('add-spacer').click()
  const spacer = settings.getByTestId('move-spacer-0')
  await spacer.focus()
  for (let i = 0; i < 7; i++) await spacer.press('ArrowUp')
  await expect
    .poll(() => written().inbox.cards.show[0])
    .toEqual(['id', 'unread', 'priority', 'type', 'title', 'summary', 'space', 'spacer', 'age'])
  await expect.poll(async () => (await head()) - (await right('.status'))).toBeLessThan(14)
})

test("Inbox → Icons: each type's icon is picked from a grid, by search or a click; each section's ↺ restores its own", async () => {
  const { settings, written, view, dir } = await openSettings({ category: 'inbox' })
  await settings.getByTestId('decision-icon').click()
  await expect(settings.getByTestId('decision-icon-search')).toBeFocused()
  await settings.keyboard.type('scale')
  await expect(settings.locator('[data-testid^=icon-]')).toHaveCount(1)
  await settings.keyboard.press('Enter')
  await expect.poll(() => written().inbox.cards.decision_icon).toBe('scale')
  await expect(settings.getByTestId('card-preview').locator('svg.lead.lucide-scale')).toHaveCount(1)
  await settings.getByTestId('note-icon').click()
  await settings.getByTestId('icon-info').click()
  await expect.poll(() => written().inbox.cards.note_icon).toBe('info')

  // The inbox, and its Type filter, show them.
  await putUp(dir, { kind: 'choice', priority: 'p1', title: 'Pick a name', options: [{ id: 'a', label: 'A' }] })
  await expect(view.locator('[data-testid=card] svg.lead.lucide-scale')).toHaveCount(1)
  await view.getByTestId('filter').click()
  await view.getByTestId('field-types').click()
  await expect(view.getByTestId('check-note').locator('svg')).toHaveClass(/lucide-info/)
  await view.keyboard.press('Escape')

  // Each section's ↺ shows only once it has something to restore, and restores only its own.
  const first = defaultCardLook()
  await expect(settings.getByTestId('cards-defaults')).toBeHidden()
  await settings.getByTestId('show-summary').click()
  await settings.getByTestId('people').click()
  await settings.getByTestId('people-name').click()
  await expect.poll(() => written().inbox.cards.people).toBe('name')
  await settings.getByTestId('cards-defaults').click()
  await expect.poll(() => written().inbox.cards).toEqual({ ...first, decision_icon: 'scale', note_icon: 'info' })
  await expect(settings.getByTestId('cards-defaults')).toBeHidden()
  await settings.getByTestId('icons-defaults').click()
  await expect.poll(() => written().inbox.cards).toEqual(first)
  await expect(view.locator('[data-testid=card] svg.lead.lucide-signpost')).toHaveCount(1)
  await expect(settings.getByTestId('icons-defaults')).toBeHidden()
})

test('search finds how cards look by what they show', async () => {
  const { settings } = await openSettings()
  await settings.getByTestId('settings-search').fill('summary')
  await expect(settings.getByTestId('card-designer')).toBeVisible()
  await expect(settings.getByRole('heading', { name: 'Inbox' })).toBeVisible()
})

test('Settings can’t be made narrower than it lays out at, wider with larger text: the snooze options’ rows always fit', async () => {
  for (const [size, least] of [
    [13.5, 760],
    [20, 949],
  ]) {
    const { app, settings: s } = await openSettings({
      category: 'inbox',
      config: `[appearance]\nfont_size = ${size}\n`,
    })
    await expect(s.getByTestId('snooze-options')).toBeVisible()
    const width = await app.evaluate(({ BrowserWindow }) => {
      const w = BrowserWindow.getAllWindows().find((b) => b.webContents.getURL().includes('settings'))!
      w.setSize(500, 600)
      return w.getSize()[0]
    })
    expect(width).toBe(least)
    await expect
      .poll(() =>
        s.getByTestId('snooze-row').evaluateAll((rows) =>
          rows.filter((row) => {
            const x = row.querySelector('[data-testid=snooze-remove]')!.getBoundingClientRect()
            const cut = [...row.querySelectorAll('[data-testid=snooze-preview] > *, [data-testid=snooze-time]')].some(
              (e) => (e as HTMLElement).scrollWidth > (e as HTMLElement).clientWidth + 1,
            )
            return (
              cut ||
              [...row.querySelectorAll('[data-testid=snooze-preview] > *')].some((c) => {
                const p = c.getBoundingClientRect()
                return p.top < x.bottom && p.bottom > x.top && p.right > x.left
              })
            )
          }),
        ),
      )
      .toHaveLength(0)
    await app.close()
  }
})

test('config.toml and a theme changed by hand apply at once, Settings showing them', async () => {
  const { settings, dir } = await openSettings({ category: 'appearance' })
  const shown = () =>
    settings.evaluate(() =>
      (
        window as unknown as {
          pico: { settings(): Promise<{ config: { appearance: { theme: string } }; themes: { name: string }[] }> }
        }
      ).pico.settings(),
    )
  mkdirSync(join(dir, 'themes'), { recursive: true })
  writeFileSync(join(dir, 'themes', 'mine.toml'), 'base = "ink"\n')
  await expect.poll(async () => (await shown()).themes.map((t) => t.name)).toContain('mine')
  const text = readFileSync(join(dir, 'config.toml'), 'utf8')
  writeFileSync(join(dir, 'config.toml'), text.replace(/theme = "[a-z]+"/, 'theme = "mine"'))
  await expect.poll(async () => (await shown()).config.appearance.theme).toBe('mine')
})

test('Appearance → Scrollbar: none drawn at first (all still scrolls); on, the inbox and Settings have them', async () => {
  const { settings, written, view } = await openSettings({ category: 'appearance' })
  const list = view.getByTestId('requests')
  const content = settings.locator('.content')
  await expect(list).toHaveCSS('scrollbar-width', 'none')
  await expect(content).toHaveCSS('scrollbar-width', 'none')
  await expect(list).toHaveCSS('overflow-y', 'auto')
  await expect(settings.getByTestId('scrollbars')).not.toBeChecked()
  await settings.getByTestId('scrollbars').click()
  await expect.poll(() => written().appearance.scrollbars).toBe(true)
  await expect(list).toHaveCSS('scrollbar-width', 'thin')
  await expect(content).toHaveCSS('scrollbar-width', 'thin')
  await settings.getByTestId('scrollbars').click()
  await expect(list).toHaveCSS('scrollbar-width', 'none')
})

test('Permissions shows what macOS allows Pico, and the way to change it', async () => {
  const { app, settings: s } = await openSettings({
    category: 'permissions',
    env: { PICO_SCREEN_ACCESS: 'denied', PICO_MICROPHONE_ACCESS: 'granted' },
  })
  await app.evaluate(({ shell }) => {
    const opened: string[] = []
    ;(globalThis as { opened?: string[] }).opened = opened
    shell.openExternal = async (url: string) => void opened.push(url)
  })
  await expect(s).toHaveTitle('Permissions')
  await expect(s.getByTestId('permission-screen')).toHaveText('Not allowed')
  await expect(s.getByTestId('permission-microphone')).toHaveText('Allowed')
  await s.getByTestId('privacy-screen').click()
  await s.getByTestId('privacy-microphone').click()
  await expect
    .poll(() => app.evaluate(() => (globalThis as { opened?: string[] }).opened))
    .toEqual([
      'x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture',
      'x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone',
    ])
})

test('a permission macOS has not asked about yet is asked for from Permissions', async () => {
  const { settings: s } = await openSettings({
    category: 'permissions',
    env: { PICO_SCREEN_ACCESS: 'not-determined', PICO_MICROPHONE_ACCESS: 'not-determined' },
  })
  await expect(s.getByTestId('permission-screen')).toHaveText('Not asked yet')
  await s.getByTestId('allow-screen').click()
  await expect(s.getByTestId('allow-screen')).toBeVisible()
  await s.getByTestId('settings-search').fill('screenshot')
  await expect(s.getByText('Screen Recording')).toBeVisible()
})

test('with no time to undo, an answer counts at once, and the choice is every device’s', async () => {
  const { view, settings, dir } = await openSettings({ category: 'inbox' })
  await expect(settings.getByTestId('undo')).toContainText('5s')
  await settings.getByTestId('undo').click()
  await settings.getByRole('option', { name: 'None' }).click()
  await expect.poll(async () => (await hubView(dir)).settings.hold.answers).toBe(0)
  await expect(settings.getByTestId('undo')).toContainText('None')
  const card = await putUp(dir, { kind: 'note', title: 'Deployed', priority: 'p2' })
  await expect(view.getByTestId('card')).toHaveCount(1)
  await answer(dir, card.key, { type: 'done' })
  await expect(view.getByTestId('card')).toHaveCount(0)
  expect((await hubView(dir)).cards).toEqual([])
})
