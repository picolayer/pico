import { describe, expect, it } from 'vitest'
import { OCTET_STREAM, mediaTypeOf } from '../src/shared/media'

describe("a file's media type", () => {
  it('is guessed from its extension, whatever its case or folder', () => {
    expect(mediaTypeOf('Shot.PNG')).toBe('image/png')
    expect(mediaTypeOf('/Users/me/Desktop/clip.mov')).toBe('video/quicktime')
    expect(mediaTypeOf('photo.jpeg')).toBe('image/jpeg')
    expect(mediaTypeOf('notes.md')).toBe('text/markdown')
    expect(mediaTypeOf('C:\\docs\\report.pdf')).toBe('application/pdf')
  })

  it('is unknown with no extension, one not listed, or one that names a property of every object', () => {
    for (const name of ['Makefile', '.env', 'setup.exe', 'dir.d/file', 'a.constructor', 'a.toString'])
      expect(mediaTypeOf(name), name).toBe(OCTET_STREAM)
  })
})
