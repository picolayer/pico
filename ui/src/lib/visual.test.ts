import { expect, test } from 'vitest'
import { drawTree } from './visual'

test('trees draw like `tree` does', () => {
  const rows = drawTree([
    { depth: 0, label: '~/Developer' },
    { depth: 1, label: 'Amplified' },
    { depth: 2, label: 'monorepo' },
    { depth: 1, label: 'lenstica' },
    { depth: 1, label: 'polythings' },
    { depth: 2, label: 'emb' },
    { depth: 2, label: 'frost' },
  ])
  expect(rows.map((r) => r.guides + r.label)).toEqual([
    '~/Developer',
    '├─ Amplified',
    '│  └─ monorepo',
    '├─ lenstica',
    '└─ polythings',
    '   ├─ emb',
    '   └─ frost',
  ])
  expect(rows.map((r) => r.parent)).toEqual([true, true, false, false, true, false, false])
})
