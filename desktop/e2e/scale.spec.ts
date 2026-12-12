// Everything grows with the text size (Settings → Appearance), icons too.

import { mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect } from '@playwright/test'
import { launch, test } from './app'

const gear = async (size?: number) => {
  const dir = mkdtempSync(join(tmpdir(), 'pico-e2e-'))
  if (size) writeFileSync(join(dir, 'config.toml'), `[appearance]\nfont_size = ${size}\n`)
  const { view } = await launch({ dir })
  const icon = view.getByTestId('open-settings').locator('svg')
  await expect(icon).toBeVisible()
  return (await icon.boundingBox())?.width ?? 0
}

test('icons grow with the text size, as the rest does', async () => {
  const at = await gear()
  const bigger = await gear(18)
  expect(bigger / at).toBeCloseTo(18 / 13.5, 1)
})
