import '@testing-library/jest-dom/vitest'
import { beforeEach } from 'vitest'

// jsdom has no layout or Web Animations: Svelte's transitions and the panel's size reporting
// need these to exist (they do nothing here).
Element.prototype.animate ??= function () {
  const animation = {
    onfinish: null as null | (() => void),
    cancel() {},
    finish() {},
    play() {},
    pause() {},
    currentTime: 0,
    playState: 'finished',
    finished: Promise.resolve(),
  }
  setTimeout(() => animation.onfinish?.(), 0)
  return animation as unknown as Animation
}
globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
}

// Each test starts on a fresh machine: nothing remembered (theme, grouping, cards opened).
beforeEach(() => localStorage.clear())
