// A file's media type, as the hub keeps it, guessed from its name for the kinds people attach.

export const OCTET_STREAM = 'application/octet-stream'

const BY_EXTENSION: Record<string, string> = {
  png: 'image/png',
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  gif: 'image/gif',
  webp: 'image/webp',
  heic: 'image/heic',
  mov: 'video/quicktime',
  mp4: 'video/mp4',
  pdf: 'application/pdf',
  txt: 'text/plain',
  md: 'text/markdown',
  json: 'application/json',
  csv: 'text/csv',
  zip: 'application/zip',
}

/** The media type of a file called `name` (a path is fine), by its extension; `OCTET_STREAM` when
 * it has none or one not listed. A dotfile (`.env`) has no extension. */
export function mediaTypeOf(name: string): string {
  const base = name.slice(Math.max(name.lastIndexOf('/'), name.lastIndexOf('\\')) + 1)
  const dot = base.lastIndexOf('.')
  if (dot <= 0) return OCTET_STREAM
  const ext = base.slice(dot + 1).toLowerCase()
  return Object.hasOwn(BY_EXTENSION, ext) ? BY_EXTENSION[ext] : OCTET_STREAM
}
