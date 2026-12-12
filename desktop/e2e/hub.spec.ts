// The app's hub, kept running: one that dies is started again, and the inbox fills in again.

import { execFileSync } from 'node:child_process'
import { expect } from '@playwright/test'
import { launch, putUp, test } from './app'

test('a hub that dies is started again, and the inbox shows what it puts up', async () => {
  const { view, dir } = await launch()
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'before' })
  await expect(view.getByTestId('card')).toHaveText(/before/)

  execFileSync('pkill', ['-KILL', '-f', `serve --dir ${dir}`])
  await expect(view.getByTestId('card')).toHaveText(/before/)
  // Till the new hub answers, putting up fails; then it's there, on the same log.
  await expect
    .poll(
      () =>
        putUp(dir, { kind: 'note', priority: 'p2', title: 'after' }).then(
          () => true,
          () => false,
        ),
      { timeout: 20_000, intervals: [500] },
    )
    .toBe(true)
  await expect(view.getByTestId('card')).toHaveCount(2, { timeout: 10_000 })
})
