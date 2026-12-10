// End to end: the real Settings window, driven by clicks and typing as you would, writing a real
// config.toml. Each test is something you'd do in Settings.

import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'
import { parse } from '../src/shared/config'
import { launch, page } from './app'

async function openSettings() {
  const running = await launch({ args: ['--settings'] })
  const settings = await page(running.app, 'settings')
  const written = () => parse(readFileSync(join(running.dir, 'config.toml'), 'utf8'))
  return { ...running, settings, written }
}

test('switches turn the Dock and menu bar icons off and on, keeping your comments', async () => {
  const { app, settings, written, dir } = await openSettings()
  await settings.getByTestId('dock-icon').click()
  await expect.poll(() => written().app.dock_icon).toBe(false)
  await settings.getByTestId('menu-bar-icon').click()
  await expect.poll(() => written().app.menu_bar_icon).toBe(false)
  await settings.getByTestId('dock-icon').click()
  await expect.poll(() => written().app.dock_icon).toBe(true)
  expect(readFileSync(join(dir, 'config.toml'), 'utf8')).toContain('# Pico in the Dock.')
  await app.close()
})

test('a new hotkey is typed and kept with Return', async () => {
  const { app, settings, written } = await openSettings()
  const field = settings.getByTestId('hotkey')
  await field.fill('cmd+shift+p')
  await field.press('Enter')
  await expect.poll(() => written().app.hotkey).toBe('cmd+shift+p')
  await app.close()
})

test('Appearance picks a theme, a mode and a text size', async () => {
  const { app, settings, written } = await openSettings()
  await settings.getByTestId('category-appearance').click()
  await settings.getByTestId('theme-indigo').click()
  await settings.getByTestId('mode-2').click()
  await settings.getByTestId('font-size-up').click()
  await expect
    .poll(() => {
      const a = written().appearance
      return [a.theme, a.mode, a.font_size]
    })
    .toEqual(['indigo', 'dark', 14])
  await app.close()
})

test('corners step for everything or one element, and reset', async () => {
  const { app, settings, written } = await openSettings()
  await settings.getByTestId('category-appearance').click()
  await settings.getByTestId('radius-all-step-down').click()
  await expect.poll(() => written().appearance.radius).toBe(12)
  await settings.getByTestId('radius-badge-step-down').click()
  await expect.poll(() => written().appearance.radii.badge).toBe(10)
  await expect(settings.getByTestId('radius-row-step-down').locator('..')).toContainText('12 · all')
  await settings.getByTestId('radius-badge-reset').click()
  await expect.poll(() => written().appearance.radii.badge).toBeUndefined()
  await app.close()
})

test('steppers stay put as you press them, and line up row to row', async () => {
  const { app, settings, written } = await openSettings()
  await settings.getByTestId('category-appearance').click()
  const at = (id: string) => settings.getByTestId(id).boundingBox()
  // In view first, so the click that follows doesn't scroll it.
  await settings.getByTestId('radius-row-step-up').scrollIntoViewIfNeeded()
  const [up, down] = [await at('radius-row-step-up'), await at('radius-row-step-down')]
  await settings.getByTestId('radius-row-step-up').click()
  await expect.poll(() => written().appearance.radii.row).toBe(10)
  await expect(settings.getByTestId('radius-row-reset')).toBeVisible()
  expect(await at('radius-row-step-up')).toEqual(up)
  expect(await at('radius-row-step-down')).toEqual(down)
  expect((await at('radius-badge-step-up'))?.x).toBe(up?.x)
  expect((await at('radius-row-reset'))?.x).toBeLessThan(down?.x ?? 0)
  await app.close()
})

test('updates turn off, and a check says they start with the first release', async () => {
  const { app, settings, written } = await openSettings()
  await settings.getByTestId('automatic-updates').click()
  await expect.poll(() => written().updates.automatic).toBe(false)
  await settings.getByTestId('update').click()
  await expect(settings.getByText('Updates start with the first release.')).toBeVisible()
  await app.close()
})

test('the prompt and its caret grow with the text size', async () => {
  const { app, panel, dir } = await launch()
  const height = async () => (await panel.getByTestId('prompt').boundingBox())?.height ?? 0
  const normal = await height()
  const config = join(dir, 'config.toml')
  writeFileSync(config, readFileSync(config, 'utf8').replace('font_size = 13.5', 'font_size = 24'))
  // The prompt's text is 1.2 times the size, and its line 1.3 times that; the padding stays.
  const lineGrows = (24 - 13.5) * 1.2 * 1.3
  await expect.poll(async () => (await height()) - normal, { timeout: 5000 }).toBeGreaterThan(lineGrows * 0.9)
  await app.close()
})

test('controls show the arrow, as in Mac apps; only links show the hand', async () => {
  const { app, settings } = await openSettings()
  const cursor = (id: string) => settings.getByTestId(id).evaluate((el) => getComputedStyle(el).cursor)
  for (const id of ['category-general', 'dock-icon', 'update']) expect(await cursor(id), id).toBe('default')
  await settings.getByTestId('category-appearance').click()
  for (const id of ['theme-pico', 'mode-1', 'font-size-up']) expect(await cursor(id), id).toBe('default')
  await app.close()
})
