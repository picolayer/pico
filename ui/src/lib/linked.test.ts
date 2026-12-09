import { expect, test } from 'vitest'
import { parts } from './components/Linked.svelte'

test('text shows `code` as code (even a URL in it) and links as links', () => {
  expect(parts('squash-merge https://github.com/o/r/pull/1 with `gh pr merge 1 --squash`, then `curl https://x.io`')).toEqual([
    { text: 'squash-merge ' },
    { text: 'github.com/o/r/pull/1', url: 'https://github.com/o/r/pull/1' },
    { text: ' with ' },
    { text: 'gh pr merge 1 --squash', code: true },
    { text: ', then ' },
    { text: 'curl https://x.io', code: true },
  ])
  expect(parts('a lone ` stays')).toEqual([{ text: 'a lone ` stays' }])
})

test("Slack's *bold*, _italic_ and ~struck~ show as such, and so does Markdown's **bold**", () => {
  expect(parts('• *Chunk-creation deadlocks:* Legacy tables are fixed.')).toEqual([
    { text: '• ' },
    { text: 'Chunk-creation deadlocks:', bold: true },
    { text: ' Legacy tables are fixed.' },
  ])
  expect(parts('_soon_, ~never~, **now**')).toEqual([
    { text: 'soon', italic: true },
    { text: ', ' },
    { text: 'never', strike: true },
    { text: ', ' },
    { text: 'now', bold: true },
  ])
})

test('emphasis goes around code and links, and never inside them or inside words', () => {
  // Ben's message: bold around code.
  expect(parts('• *Relayed `core_id` / `#device-reset` labels:* Relayed')).toEqual([
    { text: '• ' },
    { text: 'Relayed ', bold: true },
    { text: 'core_id', code: true, bold: true },
    { text: ' / ', bold: true },
    { text: '#device-reset', code: true, bold: true },
    { text: ' labels:', bold: true },
    { text: ' Relayed' },
  ])
  expect(parts('• *`errorlogs.transcript`:* Useless table')).toEqual([
    { text: '• ' },
    { text: 'errorlogs.transcript', code: true, bold: true },
    { text: ':', bold: true },
    { text: ' Useless table' },
  ])
  // Not emphasis: snake_case, sums, a `*` in code, a URL's underscores.
  expect(parts('warning_report.py and device_logs_firehose_enabled')).toEqual([
    { text: 'warning_report.py and device_logs_firehose_enabled' },
  ])
  expect(parts('2 * 3 * 4 and 2*3*4')).toEqual([{ text: '2 * 3 * 4 and 2*3*4' }])
  expect(parts('`a *b* c`')).toEqual([{ text: 'a *b* c', code: true }])
  expect(parts('see https://x.io/_a_/b')).toEqual([{ text: 'see ' }, { text: 'x.io/_a_/b', url: 'https://x.io/_a_/b' }])
  expect(parts('*see https://x.io/a*')).toEqual([{ text: 'see ', bold: true }, { text: 'x.io/a', url: 'https://x.io/a', bold: true }])
})

test('a phone number is a number to call: as Slack sends it, or written with its country code', () => {
  expect(parts('Call me on [+44 7700 900123](tel:+447700900123) or mail [ken@x.co](mailto:ken@x.co)')).toEqual([
    { text: 'Call me on ' },
    { text: '+44 7700 900123', url: 'tel:+447700900123' },
    { text: ' or mail ' },
    { text: 'ken@x.co', url: 'mailto:ken@x.co' },
  ])
  expect(parts('my cell: +1 (415) 555-0134.')).toEqual([{ text: 'my cell: ' }, { text: '+1 (415) 555-0134', url: 'tel:+14155550134' }, { text: '.' }])
  expect(parts('+1 to that, 2+2=4')).toEqual([{ text: '+1 to that, 2+2=4' }])
})

test("Slack's ```code block``` shows as a block, on one line or several, with nothing styled in it", () => {
  expect(parts("```aws iam update --policy '{\"a\":\"b\"}'```\nLets *ci* assume it.")).toEqual([
    { text: "aws iam update --policy '{\"a\":\"b\"}'", code: true, block: true },
    { text: 'Lets ' },
    { text: 'ci', bold: true },
    { text: ' assume it.' },
  ])
  expect(parts('Run:\n```\nexport A=*x*\nmake `all`\n```\nthen `ls`.')).toEqual([
    { text: 'Run:' },
    { text: 'export A=*x*\nmake `all`', code: true, block: true },
    { text: 'then ' },
    { text: 'ls', code: true },
    { text: '.' },
  ])
  expect(parts('an empty `````` stays')).toEqual([{ text: 'an empty `````` stays' }])
})
