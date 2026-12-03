import { describe, expect, test } from 'vitest'
import { BrowserHost } from './host'

/** A window at `href` with working (or broken) storage. */
function fakeWindow(href: string, storage: 'works' | 'throws' = 'works') {
  const url = new URL(href)
  const store = new Map<string, string>()
  const localStorage = {
    getItem: (k: string) => {
      if (storage === 'throws') throw new Error('SecurityError')
      return store.get(k) ?? null
    },
    setItem: (k: string, v: string) => {
      if (storage === 'throws') throw new Error('SecurityError')
      store.set(k, v)
    },
    removeItem: (k: string) => void store.delete(k),
  }
  const win = {
    location: url,
    history: { replaceState: (_: unknown, __: string, path: string) => (url.href = new URL(path, url).href) },
    localStorage,
    document: { title: '' },
    open: () => null,
  }
  return { win: win as unknown as Window, url, store }
}

describe('signing in from a browser', () => {
  test('`monism open` hands over the token in the fragment; it is kept and removed from the address bar', async () => {
    const { win, url, store } = fakeWindow('http://127.0.0.1:7517/#token=abc')
    const host = new BrowserHost(win)
    expect(await host.connection()).toEqual({ url: 'http://127.0.0.1:7517', token: 'abc' })
    expect(url.href).toBe('http://127.0.0.1:7517/')
    expect(store.get('monism.token')).toBe('abc')
    // Reloading later still works.
    expect(await host.connection()).toEqual({ url: 'http://127.0.0.1:7517', token: 'abc' })
  })

  test('without a token there is no connection', async () => {
    const { win } = fakeWindow('http://127.0.0.1:7517/')
    expect(await new BrowserHost(win).connection()).toBeNull()
  })

  test('blocked storage still works for this visit', async () => {
    const { win } = fakeWindow('http://127.0.0.1:7517/#token=abc', 'throws')
    expect(await new BrowserHost(win).connection()).toEqual({ url: 'http://127.0.0.1:7517', token: 'abc' })
  })

  test('the tab title shows how many cards need you', () => {
    const { win } = fakeWindow('http://127.0.0.1:7517/')
    const host = new BrowserHost(win)
    host.needsYou(3)
    expect(win.document.title).toBe('(3) monism')
    host.needsYou(0)
    expect(win.document.title).toBe('monism')
  })
})
