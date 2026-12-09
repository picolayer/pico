import { expect, test } from 'vitest'
import { type Inline, type List, blocks, inline, withoutTitle } from './markdown'

test('a write-up reads as headings, paragraphs, lists, quotes and code', () => {
  const md = [
    '# T3 Code',
    '',
    'It drives **Claude Code** and `codex`',
    'from one place.',
    '',
    '## Features',
    '- Threads and worktrees',
    '- Remote: see [docs](https://t3.codes/docs)',
    '1. Install it',
    '2. Run `t3 up`',
    '> Free (MIT)',
    '```',
    't3 up --json',
    '```',
    '---',
  ].join('\n')
  expect(blocks(md).map((b) => b.kind)).toEqual(['heading', 'para', 'heading', 'list', 'list', 'quote', 'code', 'rule'])
  const [h1, para, h2, bullets, numbered] = blocks(md)
  expect(h1).toEqual({ kind: 'heading', level: 1, inline: [{ kind: 'text', text: 'T3 Code' }] })
  expect(para).toEqual({
    kind: 'para',
    inline: [
      { kind: 'text', text: 'It drives ' },
      { kind: 'bold', text: 'Claude Code' },
      { kind: 'text', text: ' and ' },
      { kind: 'code', text: 'codex' },
      { kind: 'text', text: ' from one place.' },
    ],
  })
  expect(h2).toMatchObject({ level: 2 })
  expect(bullets).toMatchObject({
    ordered: false,
    items: [{ inline: [{ text: 'Threads and worktrees' }], lists: [] }, expect.any(Object)],
  })
  expect(numbered).toMatchObject({ ordered: true })
})

test('links, bare URLs and italics; never HTML', () => {
  expect(inline('see https://t3.codes/docs. Or _this_ <b>x</b>')).toEqual([
    { kind: 'text', text: 'see ' },
    { kind: 'link', text: 't3.codes/docs', url: 'https://t3.codes/docs' },
    { kind: 'text', text: '. Or ' },
    { kind: 'italic', text: 'this' },
    { kind: 'text', text: ' <b>x</b>' },
  ])
})

test('a phone number is a link to call, and so is a tel: link; a mailto: link is a link', () => {
  expect(inline('[+44 7700 900123](tel:+447700900123), or +1 415 555 0134; [me](mailto:a@b.co)')).toEqual([
    { kind: 'link', text: '+44 7700 900123', url: 'tel:+447700900123' },
    { kind: 'text', text: ', or ' },
    { kind: 'link', text: '+1 415 555 0134', url: 'tel:+14155550134' },
    { kind: 'text', text: '; ' },
    { kind: 'link', text: 'me', url: 'mailto:a@b.co' },
  ])
})

import { mention } from './mentions'

test('links to work become short mentions: PRs, issues, Linear, Jira, Slack threads', () => {
  expect(mention('https://github.com/AmplifiedIndustries/monorepo/pull/21989')).toEqual({
    kind: 'pr',
    text: '#21989',
    where: 'AmplifiedIndustries/monorepo',
  })
  expect(mention('https://github.com/acme/app/issues/21984#issuecomment-1')).toMatchObject({ kind: 'issue', text: '#21984' })
  expect(mention('https://linear.app/acme/issue/eng-123/fix-login')).toMatchObject({ kind: 'linear', text: 'ENG-123' })
  expect(mention('https://acme.atlassian.net/browse/OPS-42')).toMatchObject({ kind: 'jira', text: 'OPS-42' })
  expect(mention('https://acme.slack.com/archives/C01/p1764666000000100')).toMatchObject({ kind: 'slack', text: 'Slack thread' })
  expect(mention('https://uptime.betterstack.com/team/t1/incidents/987654')).toMatchObject({ kind: 'incident', text: '#987654' })
  expect(
    mention(
      'https://us-east-1.console.aws.amazon.com/sqs/v3/home?region=us-east-1#/queues/https%3A%2F%2Fsqs.us-east-1.amazonaws.com%2F123%2Fcamera-image-landing',
    ),
  ).toEqual({ kind: 'aws', text: 'camera-image-landing', where: 'AWS SQS' })
  expect(mention('https://us-east-1.console.aws.amazon.com/lambda/home?region=us-east-1#/functions/image-landing')).toMatchObject({
    text: 'image-landing',
  })
  expect(mention('https://s3.console.aws.amazon.com/s3/buckets/camera-photos?region=us-east-1')).toMatchObject({
    text: 'camera-photos',
    where: 'AWS S3',
  })
  expect(mention('https://github.com/acme/app/actions')).toBeNull()
  expect(mention('https://t3.codes/docs')).toBeNull()
})

test('tables: a header, the rule under it with its alignment, and the rows', () => {
  const md = [
    'Before.',
    '',
    '| Queue | Waiting | Note |',
    '| :--- | ---: | :---: |',
    '| `camera-image-landing` | 12,431 | **backlog** |',
    '| alerts \\| pages | 3 |',
    '',
    'After.',
  ].join('\n')
  const [before, table, after] = blocks(md)
  expect(before).toEqual({ kind: 'para', inline: [{ kind: 'text', text: 'Before.' }] })
  expect(after).toEqual({ kind: 'para', inline: [{ kind: 'text', text: 'After.' }] })
  expect(table).toEqual({
    kind: 'table',
    align: ['left', 'right', 'center'],
    head: [[{ kind: 'text', text: 'Queue' }], [{ kind: 'text', text: 'Waiting' }], [{ kind: 'text', text: 'Note' }]],
    rows: [
      [[{ kind: 'code', text: 'camera-image-landing' }], [{ kind: 'text', text: '12,431' }], [{ kind: 'bold', text: 'backlog' }]],
      [[{ kind: 'text', text: 'alerts | pages' }], [{ kind: 'text', text: '3' }], []],
    ],
  })
  // A line with a pipe but no rule under it is just text.
  expect(blocks('a | b\nc')[0]!.kind).toBe('para')
})

test('a table as a database prints it: psql, and boxed; numbers right-aligned', () => {
  const t = (s: string) => (s === '' ? [] : [{ kind: 'text', text: s }])
  const psql = [
    'Q1 rows per thing',
    ' thing_id | user_id |       first_time       | note',
    '----------+---------+------------------------+------',
    '    50783 |    1973 | 2026-11-01 15:10:31+00 | late',
    '          |    1973 | 2026-11-01 15:12:56+00 |',
    '(2 rows)',
    '',
    'Q2 next',
  ].join('\n')
  const [title, table, footer, next] = blocks(psql, { breaks: true })
  expect(title).toEqual({ kind: 'para', inline: t('Q1 rows per thing') })
  expect(table).toEqual({
    kind: 'table',
    align: ['right', 'right', null, null],
    head: ['thing_id', 'user_id', 'first_time', 'note'].map(t),
    rows: [
      ['50783', '1973', '2026-11-01 15:10:31+00', 'late'].map(t),
      ['', '1973', '2026-11-01 15:12:56+00', ''].map(t),
    ],
    printed: true,
  })
  expect(footer).toEqual({ kind: 'para', inline: t('(2 rows)') })
  expect(next).toEqual({ kind: 'para', inline: t('Q2 next') })

  const boxed = ['+----+-------+', '| id | name  |', '+----+-------+', '|  1 | queue |', '+----+-------+'].join('\n')
  expect(blocks(boxed)).toEqual([
    {
      kind: 'table',
      align: ['right', null],
      head: ['id', 'name'].map(t),
      rows: [['1', 'queue'].map(t)],
      printed: true,
    },
  ])
})

test('plain text keeps its line breaks; markdown runs lines together', () => {
  expect(blocks('Checked:\nqueue ok\ndb slow')[0]).toEqual({
    kind: 'para',
    inline: [{ kind: 'text', text: 'Checked: queue ok db slow' }],
  })
  expect(blocks('Checked:\nqueue ok\ndb slow', { breaks: true })[0]).toEqual({
    kind: 'para',
    inline: [{ kind: 'text', text: 'Checked:\nqueue ok\ndb slow' }],
  })
})

test('bullets under a bullet are its own list, at any depth; blank lines between items keep the list', () => {
  const doc = blocks(
    [
      '- **Automation:**',
      '  - Scheduled tasks and webhook tasks',
      '  - Workflows (Labs)',
      '    1. agent steps',
      '    2. approvals',
      '',
      '- **Remote and mobile:**',
      '\t- T3 Connect',
      'After.',
    ].join('\n'),
  )
  const text = (i: { inline: Inline[] }) => i.inline.map((p) => p.text).join('')
  expect(doc.map((b) => b.kind)).toEqual(['list', 'para'])
  const top = doc[0] as List
  expect(top.items.map(text)).toEqual(['Automation:', 'Remote and mobile:'])
  const automation = top.items[0]!.lists[0]!
  expect(automation.items.map(text)).toEqual(['Scheduled tasks and webhook tasks', 'Workflows (Labs)'])
  expect(automation.items[1]!.lists[0]).toMatchObject({ ordered: true })
  expect(automation.items[1]!.lists[0]!.items.map(text)).toEqual(['agent steps', 'approvals'])
  expect(top.items[1]!.lists[0]!.items.map(text)).toEqual(['T3 Connect'])
})

test("a write-up's first heading isn't shown again under the same title", () => {
  const doc = blocks('# T3 Code: what it is and how you could use it\n\nT3 Code is a control plane.')
  expect(withoutTitle(doc, 'T3 Code: what it is and how you could use it').map((b) => b.kind)).toEqual(['para'])
  expect(withoutTitle(doc, 'Something else').map((b) => b.kind)).toEqual(['heading', 'para'])
  expect(withoutTitle(doc, undefined)).toBe(doc)
})

test('a link inside bold text is still a link', () => {
  expect(inline('**Issue https://github.com/acme/app/issues/21984 has no assignee.** So')).toEqual([
    { kind: 'bold', text: 'Issue ' },
    { kind: 'link', text: 'github.com/acme/app/issues/21984', url: 'https://github.com/acme/app/issues/21984' },
    { kind: 'bold', text: ' has no assignee.' },
    { kind: 'text', text: ' So' },
  ])
  expect(inline('_see [the run](https://ci.example/1)_')).toEqual([
    { kind: 'italic', text: 'see ' },
    { kind: 'link', text: 'the run', url: 'https://ci.example/1' },
  ])
})

import { mentionTitled, shortLink } from './mentions'

test('Claude artifact links become a mention, named by their title when one is known', () => {
  const url = 'https://claude.ai/artifact/GPqjdsM37UhpWLopQ3h9abc'
  expect(mention(url)).toEqual({ kind: 'artifact', text: 'Claude artifact', where: 'Claude artifact' })
  expect(mention('https://claude.ai/public/artifacts/0b1c-2d3e')).toMatchObject({ kind: 'artifact' })
  expect(mention('https://claude.site/artifacts/0b1c-2d3e')).toMatchObject({ kind: 'artifact' })
  expect(mention('https://claude.ai/artifact')).toBeNull()
  expect(mention('https://claude.ai/chat/123')).toBeNull()
  expect(shortLink(url)).toBe('Claude artifact')
  // A title of its own names it; its address, or the page's generic title, doesn't.
  expect(mentionTitled(url, 'DLQ growth report')).toMatchObject({ kind: 'artifact', text: 'DLQ growth report' })
  expect(mentionTitled(url, 'Claude Artifact')?.text).toBe('Claude artifact')
  expect(mentionTitled(url, 'claude.ai/artifact/GPqjdsM37UhpWLopQ3h9…')?.text).toBe('Claude artifact')
  expect(mentionTitled(url, url)?.text).toBe('Claude artifact')
  expect(mentionTitled(url, '  ')?.text).toBe('Claude artifact')
  // Other mentions keep their short names.
  expect(mentionTitled('https://github.com/a/b/pull/7', 'Fix it')?.text).toBe('#7')
  expect(mentionTitled('https://example.com', 'Example')).toBeNull()
})
