// The prompt: over several lines, with chips in its text for who you @-mention, files attached and
// links; files by its buttons, dropped, pasted or found with `@`; a long paste as a file; and
// dictation by what's installed.

import { expect } from '@playwright/test'
import { createServer } from 'node:http'
import { chmodSync, mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { claim, hubView, launch, test } from './app'

/** A one-pixel PNG. */
const PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
  'base64',
)

test('⇧Return starts another line, ↑ moves in the prompt, and Return sends every line', async () => {
  const { view, dir } = await launch()
  const prompt = view.getByTestId('prompt')
  await prompt.pressSequentially('first line')
  await prompt.press('Shift+Enter')
  await prompt.pressSequentially('second line')
  await prompt.press('ArrowUp')
  // ↑ went up a line, not to the rows.
  await prompt.pressSequentially('!')
  await expect(view.locator('.row.selected')).toHaveCount(0)
  await prompt.press('Enter')
  await expect(prompt).toHaveText('')
  await expect.poll(async () => (await hubView(dir)).requests[0]?.text).toBe('first line!\nsecond line')
})

test('a long paste goes along as a text file, not into what you say', async () => {
  const { view, dir } = await launch()
  const prompt = view.getByTestId('prompt')
  const long = Array.from({ length: 30 }, (_, i) => `line ${i}`).join('\n')
  await prompt.focus()
  await view.evaluate((text) => {
    const data = new DataTransfer()
    data.setData('text/plain', text)
    document.activeElement?.dispatchEvent(
      new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }),
    )
  }, long)
  const chip = view.getByTestId('attachment')
  await expect(chip).toHaveText(/Pasted text .*\.txt/)
  await expect(chip).toHaveAttribute('data-state', 'kept')
  await prompt.pressSequentially('see this')
  await prompt.press('Enter')
  await expect(view.getByTestId('sent-file')).toHaveText(/Pasted text/)
  await expect
    .poll(async () => (await hubView(dir)).requests.find((r) => r.text === 'see this')?.files?.[0])
    .toMatchObject({ type: 'text/plain', bytes: Buffer.byteLength(long) })
})

test('a file dropped on Pico is attached, and goes with what you say, even said alone', async () => {
  const { view, dir } = await launch()
  await view.evaluate(
    (bytes) => {
      const data = new DataTransfer()
      data.items.add(new File([new Uint8Array(bytes)], 'dot.png', { type: 'image/png' }))
      document
        .querySelector('.requests')
        ?.dispatchEvent(new DragEvent('drop', { dataTransfer: data, bubbles: true, cancelable: true }))
    },
    [...PNG],
  )
  const chip = view.getByTestId('attachment')
  await expect(chip).toHaveText('dot.png')
  await expect(chip).toHaveAttribute('data-state', 'kept')
  // The picture itself, not a broken one (a page's rules may not let it load).
  await expect.poll(() => chip.locator('img').evaluate((i: HTMLImageElement) => i.naturalWidth)).toBeGreaterThan(0)
  await view.getByTestId('prompt').press('Enter')
  await expect
    .poll(async () => (await hubView(dir)).requests[0]?.files)
    .toEqual([expect.objectContaining({ name: 'dot.png', type: 'image/png', bytes: PNG.length })])
})

test("a file the hub won't keep: what you say isn't sent, and its row says which file and why", async () => {
  const { view } = await launch({ env: { PICO_MAX_FILE: '10' } })
  await view.evaluate(
    (bytes) => {
      const data = new DataTransfer()
      data.items.add(new File([new Uint8Array(bytes)], 'dot.png', { type: 'image/png' }))
      document
        .querySelector('.requests')
        ?.dispatchEvent(new DragEvent('drop', { dataTransfer: data, bubbles: true, cancelable: true }))
    },
    [...PNG],
  )
  await expect(view.getByTestId('attachment')).toHaveAttribute('data-state', 'failed')
  await view.getByTestId('prompt').press('Enter')
  await expect(view.getByTestId('requests')).toContainText("couldn't attach dot.png (it was too big for the hub)")
})

test('@ suggests people with their card, and Tab mentions the one picked', async () => {
  const { view, dir } = await launch({ env: { PICO_FIND_IN: mkdtempSync(join(tmpdir(), 'pico-files-')) } })
  await claim(dir, { key: 'person:sam', type: 'person', name: 'Sam Ortiz', title: 'Platform lead' })
  await claim(dir, { key: 'person:ana', type: 'person', name: 'Ana Silva' })
  const prompt = view.getByTestId('prompt')
  await prompt.pressSequentially('ask @sa')
  await expect(view.getByTestId('suggestion')).toHaveText([/Sam Ortiz\s*Platform lead/])
  await expect(view.getByTestId('suggestion-peek')).toContainText('Sam Ortiz')
  await prompt.press('Tab')
  await expect(view.getByTestId('suggestions')).toHaveCount(0)
  await expect(view.getByTestId('mention')).toHaveAttribute('data-entity', 'person:sam')
  await prompt.pressSequentially('about it')
  await prompt.press('Enter')
  await expect
    .poll(async () => (await hubView(dir)).requests[0])
    .toMatchObject({ text: 'ask @Sam Ortiz about it', about: ['person:sam'] })
})

test('@ and a name finds files too, and Return attaches the one picked', async () => {
  const files = mkdtempSync(join(tmpdir(), 'pico-files-'))
  mkdirSync(join(files, 'Taxes'))
  writeFileSync(join(files, 'Taxes', 'report-2026.txt'), 'the numbers')
  const { view } = await launch({ env: { PICO_FIND_IN: files } })
  const prompt = view.getByTestId('prompt')
  await prompt.pressSequentially('@report')
  await expect(view.getByTestId('suggestion')).toHaveText([/report-2026\.txt.*Taxes/])
  await expect(view.getByTestId('suggestion-peek')).toContainText('report-2026.txt')
  await prompt.press('Enter')
  await expect(view.getByTestId('attachment')).toHaveText('report-2026.txt')
  await expect(view.getByTestId('attachment')).toHaveAttribute('data-state', 'kept')
  await expect(prompt).not.toContainText('@report')
})

test('a link pasted is a chip with its page title, and goes as its address', async () => {
  const server = createServer((_, res) => {
    res.writeHead(200, { 'content-type': 'text/html' })
    res.end(
      '<html><head><title>Plain title</title><meta property="og:title" content="The Plan &amp; Why"></head></html>',
    )
  })
  await new Promise<void>((done) => server.listen(0, '127.0.0.1', done))
  const url = `http://127.0.0.1:${(server.address() as { port: number }).port}/plan`
  try {
    const { view, dir } = await launch()
    const prompt = view.getByTestId('prompt')
    await prompt.pressSequentially('read ')
    await view.evaluate((text) => {
      const data = new DataTransfer()
      data.setData('text/plain', text)
      document.activeElement?.dispatchEvent(
        new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }),
      )
    }, url)
    await expect(view.getByTestId('link-chip')).toHaveText('The Plan & Why')
    await prompt.press('Enter')
    await expect.poll(async () => (await hubView(dir)).requests[0]?.text).toBe(`read ${url}`)
  } finally {
    server.close()
  }
})

test("the screenshot and recording buttons attach what macOS's tool took", async () => {
  // macOS's tool, standing in: it writes a picture (or a "recording") where it's told.
  const bin = mkdtempSync(join(tmpdir(), 'pico-bin-'))
  const tool = join(bin, 'screencapture')
  const shot = join(bin, 'shot.png')
  writeFileSync(shot, PNG)
  writeFileSync(tool, `#!/bin/sh\nfor last; do :; done\ncp '${shot}' "$last"\n`)
  chmodSync(tool, 0o755)
  const { view } = await launch({ env: { PICO_SCREENCAPTURE: tool } })
  const prompt = view.getByTestId('prompt')
  await prompt.pressSequentially('see')
  const tall = (await prompt.boundingBox())?.height
  await view.getByTestId('screenshot').click()
  const shotChip = view.getByTestId('attachment')
  await expect(shotChip).toHaveText(/^Screenshot .*\.png$/)
  // It sits in the line as a word does: the prompt no taller, its name level with the words.
  expect((await prompt.boundingBox())?.height).toBe(tall)
  const middle = (selector: string) =>
    view
      .locator(selector)
      .first()
      .evaluate((e) => {
        const r = e.getBoundingClientRect()
        return r.top + r.height / 2
      })
  expect(
    Math.abs(
      (await middle('[data-testid=attachment] .chip-name')) -
        (await middle('[data-testid=prompt] [data-lexical-text]')),
    ),
  ).toBeLessThan(1.5)
  // The screenshot shows in the prompt, as the Finder pictures it.
  await expect
    .poll(() => shotChip.locator('img').evaluate((i: HTMLImageElement) => i.naturalWidth), { timeout: 10_000 })
    .toBeGreaterThan(0)
  await view.getByTestId('record').click()
  await expect(view.getByTestId('attachment').nth(1)).toHaveText(/^Recording .*\.mov$/)
  await expect(view.getByTestId('attachment').nth(1)).toHaveAttribute('data-state', 'kept')
})

test("a screenshot macOS didn't allow says so, with the way to System Settings", async () => {
  // macOS's tool, standing in, as it is when Pico isn't allowed to see the screen: nothing made.
  const bin = mkdtempSync(join(tmpdir(), 'pico-bin-'))
  const tool = join(bin, 'screencapture')
  writeFileSync(tool, '#!/bin/sh\nexit 1\n')
  chmodSync(tool, 0o755)
  const { app, view } = await launch({ env: { PICO_SCREENCAPTURE: tool, PICO_SCREEN_ACCESS: 'denied' } })
  await app.evaluate(({ shell }) => {
    const opened: string[] = []
    ;(globalThis as { opened?: string[] }).opened = opened
    shell.openExternal = async (url: string) => void opened.push(url)
  })
  await view.getByTestId('screenshot').click()
  await expect(view.getByTestId('prompt-notice')).toContainText('Screen Recording')
  await expect(view.getByTestId('attachment')).toHaveCount(0)
  await view.getByTestId('open-privacy').click()
  await expect
    .poll(() => app.evaluate(() => (globalThis as { opened?: string[] }).opened))
    .toEqual(['x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture'])
})

test('the attach button attaches the files picked', async () => {
  const files = mkdtempSync(join(tmpdir(), 'pico-files-'))
  const notes = join(files, 'notes.md')
  writeFileSync(notes, '# notes')
  const { app, view } = await launch()
  await app.evaluate(
    ({ dialog }, picked) => {
      dialog.showOpenDialog = (async () => ({ canceled: false, filePaths: picked })) as typeof dialog.showOpenDialog
    },
    [notes],
  )
  await view.getByTestId('attach').click()
  await expect(view.getByTestId('attachment')).toHaveText('notes.md')
  await expect(view.getByTestId('attachment')).toHaveAttribute('data-state', 'kept')
})

test('dictation installed in Pico writes what you said where the caret is', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'pico-e2e-'))
  mkdirSync(join(dir, 'dictation'))
  writeFileSync(
    join(dir, 'dictation', 'echo.toml'),
    'name = "Echo"\ncommand = ["/bin/echo", "hello from", "dictation"]\n',
  )
  const { view } = await launch({
    dir,
    config: '[inbox]\ndictation = "echo"\n',
    args: ['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream'],
  })
  const dictate = view.getByTestId('dictate')
  await dictate.click()
  await expect(dictate).toHaveAttribute('data-state', 'listening')
  await view.waitForTimeout(500)
  await dictate.click()
  await expect(view.getByTestId('prompt')).toHaveText('hello from dictation')
})
