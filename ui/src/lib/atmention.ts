// @mentions in plain text (a reply you're writing): the `@name` being typed, and putting the
// person taken in its place. Sending turns `@Anass Belfatmi` into a real Slack mention.

/** The `@word` that ends at `caret` (after a space or the start), or null. */
export function mentionAt(value: string, caret: number): { start: number; end: number; query: string } | null {
  // Only when the caret ends the word: typing in the middle of one isn't asking for anyone.
  if (caret < value.length && !/\s/.test(value[caret]!)) return null
  const m = /(?:^|\s)(@[^\s@]*)$/.exec(value.slice(0, caret))
  if (!m) return null
  const word = m[1]!
  return { start: caret - word.length, end: caret, query: word }
}

/** `value` with the `@word` at `at` replaced by `@name` and a space; and where the caret goes. */
export function withMention(value: string, at: { start: number; end: number }, name: string): { value: string; caret: number } {
  const before = value.slice(0, at.start)
  const after = value.slice(at.end)
  const put = `@${name}${after.startsWith(' ') ? '' : ' '}`
  return { value: before + put + after, caret: before.length + put.length + (after.startsWith(' ') ? 1 : 0) }
}
