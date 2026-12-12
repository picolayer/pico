// End to end: developer mode. Turned on in Settings → General → Developer, every row shows its id,
// Pico logs what it does (developer/telemetry.jsonl), and cards take feedback beside Snooze
// (developer/feedback.jsonl), kept with the card as it was; off, none of it.

import { existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect } from '@playwright/test'
import { parse } from '../src/shared/config'
import { launch, page, putUp, sayElsewhere, test } from './app'

type Line = Record<string, unknown> & { event: string }
const logged = (dir: string): Line[] => {
  const path = join(dir, 'developer/telemetry.jsonl')
  if (!existsSync(path)) return []
  return readFileSync(path, 'utf8')
    .trim()
    .split('\n')
    .filter(Boolean)
    .map((l) => JSON.parse(l) as Line)
}
const events = (dir: string) => logged(dir).map((l) => l.event)

async function developing() {
  const dir = mkdtempSync(join(tmpdir(), 'pico-developer-'))
  writeFileSync(join(dir, 'config.toml'), '[developer]\nenabled = true\n')
  const running = await launch({ dir })
  await sayElsewhere(dir, 'check the deploy')
  await putUp(dir, {
    kind: 'choice',
    priority: 'p1',
    title: 'The deploy stopped',
    options: [{ id: 'retry', label: 'Retry' }],
    suggested: 'retry',
  })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green again' })
  await expect(running.view.getByTestId('card')).toHaveCount(2)
  return running
}

test('Settings → General → Developer turns developer mode on and off: every row shows its id', async () => {
  const { app, view: v, dir } = await launch({ args: ['--settings', 'general'] })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green again' })
  await expect(v.getByTestId('card')).toHaveCount(1)
  await expect(v.getByTestId('dev-id')).toHaveCount(0)
  const s = await page(app, 'settings')
  await s.getByTestId('developer-mode').click()
  await expect.poll(() => parse(readFileSync(join(dir, 'config.toml'), 'utf8')).developer.enabled).toBe(true)
  await expect(s.getByTestId('show-telemetry')).toBeVisible()
  await expect(s.getByTestId('feedback-count')).toHaveText('0 comments')
  await expect(v.getByTestId('card').getByTestId('dev-id')).toHaveText(/^c\d+$/)
  await expect.poll(() => events(dir)).toContain('telemetry.started')
  await s.getByTestId('developer-mode').click()
  await expect(v.getByTestId('dev-id')).toHaveCount(0)
  await expect(s.getByTestId('show-telemetry')).toBeHidden()
  await expect.poll(() => events(dir)).toContain('telemetry.stopped')
  await app.close()
})

/** The second line, as cards first look. */
const SECOND = ['context', 'project', 'refs', 'source', 'people']

test('Settings → Inbox → Cards lists the id among the parts in developer mode only; moved, it moves on every row', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'pico-developer-'))
  writeFileSync(join(dir, 'config.toml'), '[developer]\nenabled = true\n')
  const { app, view: v } = await launch({ dir, args: ['--settings', 'inbox'] })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green again' })
  const s = await page(app, 'settings')
  const written = () => parse(readFileSync(join(dir, 'config.toml'), 'utf8'))
  // Ahead of the rest by default, in the preview as on the rows.
  await expect(s.locator('.part').first()).toHaveAttribute('data-testid', 'part-id')
  await expect(s.getByTestId('card-preview').getByTestId('dev-id').first()).toHaveText('c12')
  const lead = () => v.getByTestId('card').locator('.parts > *').first()
  await expect(lead()).toHaveClass(/dev-id/)

  const handle = s.getByTestId('move-id')
  await handle.focus()
  for (let i = 0; i < 4; i++) await handle.press('ArrowDown')
  await expect
    .poll(() => written().inbox.cards.show)
    .toEqual([['unread', 'priority', 'type', 'title', 'id', 'summary', 'spacer', 'age'], SECOND])
  await expect(lead()).not.toHaveClass(/dev-id/)
  await expect(v.getByTestId('card').locator('.text + .dev-id')).toHaveCount(1)
  await s.getByTestId('show-id').click()
  await expect(v.getByTestId('dev-id')).toHaveCount(0)
  await s.getByTestId('show-id').click()

  // Off, the id isn't listed (it doesn't show), and a part moved keeps it where it was.
  await s.getByTestId('category-general').click()
  await s.getByTestId('developer-mode').click()
  await expect.poll(() => written().developer.enabled).toBe(false)
  await s.getByTestId('category-inbox').click()
  await expect(s.getByTestId('part-id')).toHaveCount(0)
  await s.getByTestId('move-age').focus()
  await s.getByTestId('move-age').press('ArrowUp')
  await s.getByTestId('move-age').press('ArrowUp')
  await expect
    .poll(() => written().inbox.cards.show)
    .toEqual([['unread', 'priority', 'type', 'title', 'id', 'age', 'summary', 'spacer'], SECOND])
  await app.close()
})

test('the log has what happened: the hub’s calls and changes, each key and how soon it showed, cards opened and answered, errors', async () => {
  const { app, view: v, dir } = await developing()
  const prompt = v.getByTestId('prompt')
  await prompt.pressSequentially('zebra')
  await prompt.press('Meta+a')
  await prompt.press('Backspace')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await prompt.press('Enter')
  await expect(v.locator('[data-testid=card][data-state=held]')).toHaveCount(1)
  // A window's error, and what it says to its console.
  await v.evaluate(() => {
    console.error('something broke here')
    setTimeout(() => {
      throw new Error('boom in the window')
    })
  })
  await expect.poll(() => events(dir)).toContain('error')
  await app.close()
  const lines = logged(dir)
  const one = (event: string, f: (l: Line) => boolean = () => true) => lines.find((l) => l.event === event && f(l))
  expect(one('telemetry.started')).toMatchObject({ version: expect.any(String), os: expect.any(String) })
  expect(one('hub.call', (l) => String(l.path).endsWith('/answer'))).toMatchObject({
    method: 'POST',
    status: 200,
    ms: expect.any(Number),
  })
  expect(one('hub.patch', (l) => l.state === 'held')).toBeTruthy()
  expect(one('key', (l) => l.key === 'ArrowDown')).toMatchObject({
    page: 'panel',
    target: 'prompt',
    ms: expect.any(Number),
  })
  expect(one('card.open')).toMatchObject({ card: expect.stringMatching(/^c\d+$/) })
  expect(one('card.answer')).toMatchObject({ answer: { type: 'chose', option: 'retry' }, problem: null })
  expect(one('window.console', (l) => l.level === 'error')).toMatchObject({ message: 'something broke here' })
  expect(one('error')).toMatchObject({ message: expect.stringContaining('boom in the window') })
  expect(one('app.quit')).toBeTruthy()
  // What's typed isn't logged, only that a key was.
  expect(lines.filter((l) => JSON.stringify(l).includes('zebra'))).toEqual([])
  expect(lines.filter((l) => l.event === 'key' && l.key === 'char').length).toBeGreaterThanOrEqual(5)
})

test('feedback beside Snooze is kept with the card as it was; the row and Settings count it, and it shows when opened again', async () => {
  const { app, view: v, dir } = await developing()
  const green = v.getByTestId('card').nth(1)
  await green.hover()
  await expect(green.getByTestId('feedback')).toBeVisible()
  await green.getByTestId('feedback').click()
  await expect(v.getByTestId('feedback-popup')).toBeVisible()
  await expect(v.getByTestId('feedback-comment')).toBeFocused()
  await expect(v.getByTestId('feedback-save')).toBeDisabled()
  // Dragged smaller (as its corner does), it stays as tall as it opened.
  const comment = v.getByTestId('feedback-comment')
  const opened = (await comment.boundingBox())!.height
  await comment.evaluate((el) => (el.style.height = '4px'))
  expect((await comment.boundingBox())!.height).toBeGreaterThan(opened - 1)
  // Dragged taller than there's room for, it fills the room under the button and stays there.
  const button = (await green.getByTestId('feedback').boundingBox())!
  await comment.evaluate((el) => (el.style.height = '3000px'))
  await expect(v.getByTestId('feedback-popup')).toHaveAttribute('data-side', 'bottom')
  const popup = (await v.getByTestId('feedback-popup').boundingBox())!
  expect(popup.y).toBeGreaterThan(button.y + button.height)
  expect(popup.y + popup.height).toBeLessThanOrEqual(await v.evaluate(() => innerHeight))
  await expect(v.getByTestId('feedback-save')).toBeInViewport()
  await comment.evaluate((el) => (el.style.height = ''))
  await v.keyboard.type('Green, but the flaky test was skipped, not fixed.')
  // ⌘ and ↵ on Save, centred alike.
  const centres = await v
    .getByTestId('feedback-save')
    .locator('kbd svg')
    .evaluateAll((els) => els.map((e) => e.getBoundingClientRect().top + e.getBoundingClientRect().height / 2))
  expect(centres[0]).toBeCloseTo(centres[1], 0)
  await v.keyboard.press('Meta+Enter')
  await expect(v.getByTestId('feedback-popup')).toBeHidden()
  await expect(v.getByTestId('announced')).toHaveText('Feedback saved')
  await expect(v.getByTestId('prompt')).toBeFocused()
  await expect(green.getByTestId('dev-feedback')).toHaveText('1')

  const kept = readFileSync(join(dir, 'developer/feedback.jsonl'), 'utf8').trim().split('\n')
  expect(kept).toHaveLength(1)
  const f = JSON.parse(kept[0]) as Record<string, unknown> & { snapshot: Record<string, unknown> }
  expect(f).toMatchObject({ comment: 'Green, but the flaky test was skipped, not fixed.', page: 'panel' })
  expect(f.card).toBe(await green.getAttribute('data-key'))
  expect(f.snapshot).toMatchObject({ title: 'CI is green again', kind: 'note', state: 'up' })

  await green.hover()
  await green.getByTestId('feedback').click()
  await expect(v.getByTestId('feedback-earlier')).toContainText('Green, but the flaky test was skipped')
  await v.keyboard.press('Escape')
  await expect(v.getByTestId('feedback-popup')).toBeHidden()

  await v.evaluate(() =>
    (window as unknown as { pico: { openSettings(c: string): void } }).pico.openSettings('general'),
  )
  const s = await page(app, 'settings')
  await expect(s.getByTestId('feedback-count')).toHaveText('1 comment')
  await app.close()
})

test('with developer mode off nothing is logged, and rows have no ids or feedback', async () => {
  const { app, view: v, dir } = await launch()
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'CI is green again' })
  await expect(v.getByTestId('card')).toHaveCount(1)
  await v.getByTestId('card').hover()
  await expect(v.getByTestId('snooze')).toBeVisible()
  await expect(v.getByTestId('feedback')).toHaveCount(0)
  await expect(v.getByTestId('dev-id')).toHaveCount(0)
  await v.getByTestId('prompt').press('ArrowDown')
  await app.close()
  expect(existsSync(join(dir, 'developer'))).toBe(false)
})
