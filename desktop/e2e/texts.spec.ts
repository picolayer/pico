// A long text (kept by the hub as a file): its start on the card, and all of it when asked for.

import { expect } from '@playwright/test'
import { claim, hear, launch, putUp, test } from './app'

test('a long message shows its start, and all of it with Show all', async () => {
  const { view, dir } = await launch()
  await claim(dir, { key: 'person:sam', type: 'person', name: 'Sam Ortiz' })
  const long = `${'The release notes, in full. '.repeat(300)}The end.`
  const message = await hear(dir, { source: 'slack', name: 'Sam Ortiz', person: 'person:sam', text: long })
  await putUp(dir, { kind: 'note', priority: 'p2', title: 'Sam sent the notes', from: [message.key] })
  await view.getByTestId('card').locator('.card-head').click()
  await view.getByTestId('tab-said').click()
  const said = view.getByTestId('said')
  await expect(said.locator('blockquote')).not.toContainText('The end.')
  await said.getByTestId('show-all').click()
  await expect(said.locator('blockquote')).toContainText('The end.')
  await expect(said.getByTestId('show-all')).toHaveCount(0)
})
