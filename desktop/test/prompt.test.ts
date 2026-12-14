import { describe, expect, it } from 'vitest'
import { messages } from '../src/shared/i18n'
import { isLink, pageInfo } from '../src/shared/links'
import { isLongPaste, pastedName } from '../src/renderer/inbox/composer/draft'
import { atQuery, peopleFor } from '../src/renderer/inbox/composer/Suggest'
import type { EntityOf } from '../src/shared/protocol'

describe('links in the prompt', () => {
  it('a pasted link is one web address and nothing else', () => {
    expect(isLink('https://github.com/a/b/pull/1')).toBe(true)
    expect(isLink('  http://example.com/x?y=1 \n')).toBe(true)
    expect(isLink('see https://example.com')).toBe(false)
    expect(isLink('file:///etc/passwd')).toBe(false)
    expect(isLink('javascript:alert(1)')).toBe(false)
    expect(isLink('https://')).toBe(false)
  })

  it("a page's title, site, line and icon: Open Graph's first, references read", () => {
    const html = `<html><head><title>  Plain
      title </title><meta property="og:title" content="The Plan &amp; Why">
      <meta name="description" content="What &#x27;we&#39; do">
      <meta property="og:site_name" content='Acme'>
      <link rel="apple-touch-icon" href="/big.png"><link rel="shortcut icon" href="/favicon.png">
      </head><body><meta property="og:title" content="not this"></body></html>`
    expect(pageInfo(html, 'https://acme.dev/plan/x')).toEqual({
      title: 'The Plan & Why',
      site: 'Acme',
      description: "What 'we' do",
      icon: 'https://acme.dev/favicon.png',
    })
  })

  it('without Open Graph, its <title>; an icon that is no web address is none', () => {
    const info = pageInfo('<title>Hi &lt;there&gt;</title><link rel=icon href="javascript:x">', 'https://a.b/')
    expect(info).toEqual({ title: 'Hi <there>', site: null, description: null, icon: null })
  })

  it("reads only HTML's own character names, not an object's", () => {
    expect(pageInfo('<title>a &constructor; b</title>', 'https://a.b/').title).toBe('a &constructor; b')
  })
})

describe('a long paste', () => {
  it('goes as a file from 20 lines or 2,000 characters', () => {
    expect(isLongPaste('short')).toBe(false)
    expect(isLongPaste('x'.repeat(1999))).toBe(false)
    expect(isLongPaste('x'.repeat(2000))).toBe(true)
    expect(isLongPaste(Array(19).fill('a').join('\n'))).toBe(false)
    expect(isLongPaste(Array(20).fill('a').join('\n'))).toBe(true)
  })

  it('is named for when it was pasted', () => {
    expect(pastedName(messages('en'), new Date(2026, 11, 12, 9, 5, 7))).toBe('Pasted text 2026-12-12 09.05.07.txt')
  })
})

describe('@ in the prompt', () => {
  it('is what follows @ at the caret, after a space or at the start, up to two words', () => {
    expect(atQuery('@')).toEqual({ leadOffset: 0, matchingString: '', replaceableString: '@' })
    expect(atQuery('ask @sam o')).toEqual({ leadOffset: 4, matchingString: 'sam o', replaceableString: '@sam o' })
    expect(atQuery('mail me@home')).toBeNull()
    expect(atQuery('@sam ortiz about')).toBeNull()
  })

  const person = (key: string, name: string, handle?: string): EntityOf<'person'> => ({
    key,
    type: 'person',
    name,
    handle,
  })
  const people = [
    person('person:sam', 'Sam Ortiz', 'sortiz'),
    person('person:zoe', 'Zoë Ånström'),
    person('person:al', 'Al Samuels'),
  ]

  it('suggests people whose words start with each word typed, without case or accents', () => {
    expect(peopleFor(people, 'sa').map((p) => p.key)).toEqual(['person:sam', 'person:al'])
    expect(peopleFor(people, 'sam o').map((p) => p.key)).toEqual(['person:sam'])
    expect(peopleFor(people, 'zoe an').map((p) => p.key)).toEqual(['person:zoe'])
    expect(peopleFor(people, 'sort').map((p) => p.key)).toEqual(['person:sam'])
    expect(peopleFor(people, '').length).toBe(3)
  })
})

describe('what the prompt attaches', () => {
  it('is let go when the draft ends, its picture too, even while it still uploads', async () => {
    const { attach, kept, release, settled } = await import('../src/renderer/inbox/composer/uploads')
    let finish: (r: unknown) => void = () => {}
    const api = {
      upload: () => new Promise((done) => (finish = done)),
      thumbnail: async () => null,
    } as unknown as import('../src/shared/api').PicoApi
    const revoked: string[] = []
    const revoke = URL.revokeObjectURL
    URL.revokeObjectURL = (url: string) => void revoked.push(url)
    try {
      const id = attach(api, { name: 'p.png', type: 'image/png', bytes: new Uint8Array([1, 2, 3]) })
      const sending = settled([id])
      expect(kept()).toBe(1)
      release([id])
      expect(kept()).toBe(0)
      expect(revoked).toHaveLength(1)
      finish({ file: { hash: 'h', name: 'p.png', bytes: 3, type: 'image/png' } })
      expect((await sending)[0].state).toBe('kept')
      expect(kept()).toBe(0)
    } finally {
      URL.revokeObjectURL = revoke
    }
  })
})
