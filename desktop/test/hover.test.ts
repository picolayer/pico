import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { HOVER_CLOSE_MS, HOVER_OPEN_MS, hovering } from '../src/shared/hover'

describe('the island opening on hover', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())
  const island = () => {
    const open = vi.fn()
    const close = vi.fn()
    return { open, close, hover: hovering(open, close) }
  }
  const shut = { open: false, typing: false }
  const opened = { open: true, typing: false }

  it('opens once the pointer rests on the notch, not as it passes over', () => {
    const { open, hover } = island()
    hover.pointer(true, shut)
    vi.advanceTimersByTime(HOVER_OPEN_MS - 1)
    hover.pointer(false, shut)
    vi.advanceTimersByTime(HOVER_OPEN_MS * 10)
    expect(open).not.toHaveBeenCalled()
    hover.pointer(true, shut)
    vi.advanceTimersByTime(HOVER_OPEN_MS)
    expect(open).toHaveBeenCalledOnce()
  })

  it('closes once the pointer has left, unless it comes back first or you are typing', () => {
    const { close, hover } = island()
    hover.pointer(false, opened)
    vi.advanceTimersByTime(HOVER_CLOSE_MS - 1)
    hover.pointer(true, opened)
    vi.advanceTimersByTime(HOVER_CLOSE_MS * 10)
    expect(close).not.toHaveBeenCalled()
    hover.pointer(false, { open: true, typing: true })
    vi.advanceTimersByTime(HOVER_CLOSE_MS * 10)
    expect(close).not.toHaveBeenCalled()
    hover.pointer(false, opened)
    vi.advanceTimersByTime(HOVER_CLOSE_MS)
    expect(close).toHaveBeenCalledOnce()
  })

  it('calls off what was waiting', () => {
    const { open, hover } = island()
    hover.pointer(true, shut)
    hover.cancel()
    vi.advanceTimersByTime(HOVER_OPEN_MS * 10)
    expect(open).not.toHaveBeenCalled()
  })
})
