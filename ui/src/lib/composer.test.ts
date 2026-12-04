import { expect, test } from 'vitest'
import { backspaceGuard, fill, guardChips, serialize, wordAtCaret } from './composer'

const PR = 'https://github.com/acme/app/pull/21989'

test('a chip starting a line has text before it for the caret, and none of it is sent', () => {
  const root = document.createElement('div')
  root.contentEditable = 'true'
  document.body.append(root)
  fill(root, `${PR} please\nand ${PR}`)
  // Before the first chip: an invisible character (WebKit drew the caret inside the chip).
  expect(root.firstChild?.nodeType).toBe(Node.TEXT_NODE)
  expect(root.firstChild?.textContent).toBe('​')
  expect(serialize(root)).toBe(`${PR} please\nand ${PR} `)

  // Typing in front of it: the word is what you typed, not the invisible character too.
  ;(root.firstChild as Text).data = '​~/De'
  const range = document.createRange()
  range.setStart(root.firstChild!, 5)
  getSelection()!.removeAllRanges()
  getSelection()!.addRange(range)
  expect(wordAtCaret(root)?.text).toBe('~/De')
  root.remove()
})

test('a chip ending a line has text after it for the caret too; Backspace there takes the chip', () => {
  const root = document.createElement('div')
  root.contentEditable = 'true'
  document.body.append(root)
  fill(root, `see ${PR} now`)
  // You delete " now": nothing after the chip, the caret between it and the line's end.
  root.lastChild!.remove()
  const range = document.createRange()
  range.setStart(root, root.childNodes.length)
  getSelection()!.removeAllRanges()
  getSelection()!.addRange(range)
  guardChips(root)
  const after = root.lastChild as Text
  expect(after.textContent).toBe('\u200b')
  // The caret is in it, before it: Backspace from there takes what's before, the chip.
  expect(getSelection()!.anchorNode).toBe(after)
  expect(getSelection()!.anchorOffset).toBe(0)
  expect(backspaceGuard(root)).toBe(false)
  expect(serialize(root)).toBe(`see ${PR}`)
  root.remove()
})

test('Backspace after the character before a chip on a new line goes on to the line break', () => {
  const root = document.createElement('div')
  root.contentEditable = 'true'
  document.body.append(root)
  fill(root, `one\n${PR} two`)
  const guard = [...root.childNodes].find((n) => n.textContent === '\u200b') as Text
  const range = document.createRange()
  range.setStart(guard, 1)
  getSelection()!.removeAllRanges()
  getSelection()!.addRange(range)
  // Not stuck on the invisible character: it goes, and the caret is set for the line break.
  expect(backspaceGuard(root)).toBe(false)
  expect(guard.textContent).toBe('')
  expect(getSelection()!.anchorOffset).toBe(0)
  root.remove()
})
