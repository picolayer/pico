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
