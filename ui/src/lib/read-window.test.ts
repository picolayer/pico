import { render, screen } from '@testing-library/svelte'
import { expect, test } from 'vitest'
import { FakeApi, FakeHost, brief, note } from '../test/fakes'
import ReadWindow from './components/ReadWindow.svelte'
import { readingFromHash } from './host'
import { Monism } from './monism.svelte'

test('a window of its own knows what it shows from its address', () => {
  expect(readingFromHash('#read=51.0')).toEqual({ cardId: 51, index: 0 })
  expect(readingFromHash('#token=abc&read=7.2')).toEqual({ cardId: 7, index: 2 })
  expect(readingFromHash('#island')).toBeNull()
  expect(readingFromHash('#read=x')).toBeNull()
})

test('it shows what the work made, as the reader does', async () => {
  const api = new FakeApi()
  api.files['/work/t3-explain/notes.md'] = '# Notes\n\nAdopt it **per repo**.'
  // It doesn't follow what's happening: it just asks for the one thing.
  api.lastBrief = brief({ cards: [note(23, 'Explain t3', { artifacts: [{ title: 'Notes', path: '/work/t3-explain/notes.md' }] })] })
  const monism = new Monism(api, new FakeHost())
  render(ReadWindow, { props: { monism, cardId: 23, index: 0 } })
  expect(await screen.findByRole('heading', { name: 'Notes', level: 1 })).toBeInTheDocument()
  expect(screen.getByText('/work/t3-explain/notes.md')).toBeInTheDocument()
  expect(screen.getByText('per repo')).toBeInTheDocument()
})
