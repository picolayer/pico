import { cleanup, render } from '@testing-library/svelte'
import { afterEach, expect, test, vi } from 'vitest'
import Going from './components/Going.svelte'
import type { Going as GoingT } from './pico.svelte'
import { NOW, card } from '../test/fakes'

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

const fuse = (el: HTMLElement) => parseFloat((el.querySelector('.fuse') as HTMLElement).style.width)

test('taken back and decided again, the fuse starts full again, not where the last one was', async () => {
  vi.useFakeTimers({ now: Date.parse(NOW) })
  const c = card(7 as never, 'Ship it?', ['Yes', 'No'])
  const line = (at: number): GoingT => ({ kind: 'answer', card: c, at })
  const first = render(Going, { items: [line(Date.now() + 5000)], last: null, ontakeback: () => {} })
  expect(fuse(first.container)).toBeCloseTo(100, 0)
  await vi.advanceTimersByTimeAsync(3000)
  expect(fuse(first.container)).toBeLessThan(50)
  first.unmount() // taken back

  const again = render(Going, { items: [line(Date.now() + 5000)], last: null, ontakeback: () => {} })
  expect(fuse(again.container)).toBeCloseTo(100, 0)
})
