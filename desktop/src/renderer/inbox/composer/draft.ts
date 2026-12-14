// What the prompt makes of a paste: a long one goes along as a text file, not into what you say.

import type { Messages } from '../../../shared/i18n'

/** A paste this long (in lines or characters) is attached as a file instead. */
const LONG_PASTE = { lines: 20, chars: 2000 }

/** `text`, pasted, is long enough to go as a file. */
export function isLongPaste(text: string): boolean {
  return text.length >= LONG_PASTE.chars || text.split('\n').length >= LONG_PASTE.lines
}

/** A long paste's file name: when it was pasted. */
export function pastedName(t: Messages, at = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, '0')
  const date = `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`
  return t.prompt.pastedText(`${date} ${pad(at.getHours())}.${pad(at.getMinutes())}.${pad(at.getSeconds())}`)
}
