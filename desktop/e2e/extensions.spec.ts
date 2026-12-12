// End to end: extensions. A program tells the hub what it is and the fields it offers; it sets
// them on cards through the hub, and Pico draws them with its own parts: each a part in Settings →
// Inbox → Cards, off until you place it, and all of them on a card opened. No extension's code runs
// in Pico.

import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { expect } from '@playwright/test'
import { parse } from '../src/shared/config'
import { claim, launch, page, putUp, setField, test } from './app'

const CI = {
  key: 'extension:ci',
  type: 'extension' as const,
  name: 'CI',
  fields: [
    { id: 'status', label: 'Status' },
    { id: 'coverage', label: 'Coverage', style: 'progress' as const },
  ],
}

test("an extension's fields are parts to place in Settings; placed, a card shows them as set, and open, all of them", async () => {
  const { app, view, dir } = await launch({ args: ['--settings', 'inbox'] })
  await app.evaluate(({ shell }) => {
    const g = globalThis as { opened?: string[] }
    g.opened = []
    shell.openExternal = async (url: string) => void g.opened?.push(url)
  })
  const settings = await page(app, 'settings')
  const written = () => parse(readFileSync(join(dir, 'config.toml'), 'utf8'))
  const card = await putUp(dir, { kind: 'note', priority: 'p2', title: 'The deploy stopped' })

  // Declared while Settings is open: its fields come into the list, off.
  await claim(dir, CI)
  const status = settings.getByTestId('part-ext:ci/status')
  await expect(status).toHaveText(/CI · Status/)
  await expect(settings.getByTestId('show-ext:ci/status')).not.toBeChecked()
  await expect(settings.getByTestId('part-ext:ci/coverage')).toHaveText(/CI · Coverage/)

  await setField(dir, card.key, 'extension:ci', 'status', {
    text: 'failing',
    tone: 'bad',
    url: 'https://ci.example/runs/88',
  })
  await setField(dir, card.key, 'extension:ci', 'coverage', { text: '84%', progress: 84 })
  const row = view.getByTestId('card')
  // Not placed: not on the row.
  await expect(row.locator('.tag.ext')).toHaveCount(0)

  await settings.getByTestId('show-ext:ci/status').click()
  await settings.getByTestId('show-ext:ci/coverage').click()
  await expect.poll(() => written().inbox.cards.show.flat()).toContain('ext:ci/status')
  await expect(row.locator('.tag.ext')).toHaveText('failing')
  await expect(row.locator('.tag.ext')).toHaveClass(/bad/)
  await expect(row.locator('.ext-progress')).toHaveText('84%')
  await expect(row.locator('.ext-progress .bar > span')).toHaveAttribute('style', 'width: 84%;')

  // Its link opens in the browser; the card stays closed.
  await row.getByTestId('ext-link').click()
  await expect
    .poll(() => app.evaluate(() => (globalThis as { opened?: string[] }).opened))
    .toEqual(['https://ci.example/runs/88'])
  await expect(view.getByTestId('card-body')).toHaveCount(0)

  // Open, every field, named.
  const prompt = view.getByTestId('prompt')
  await prompt.press('ArrowDown')
  await prompt.press('ArrowRight')
  await expect(view.getByTestId('ext-fields').locator('dt')).toHaveText(['CI · Coverage', 'CI · Status'])

  // Cleared, it's gone.
  await setField(dir, card.key, 'extension:ci', 'status', null)
  await expect(row.locator('.tag.ext')).toHaveCount(0)
  await app.close()
})
