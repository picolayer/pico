// The inbox's keys, with the cursor in the prompt or Find (Inbox.tsx's top says what each does).

import type { KeyboardEvent } from 'react'
import type { Messages } from '../../shared/i18n'
import { type Action, type Lens, type PanelState, lastHeld, openCard } from '../../shared/panel'
import { type Answer, type Card, actions, primary } from '../../shared/protocol'
import type { Popup } from './Lens'

/** What a key in the inbox can see and do. */
export interface InboxKeys {
  state: PanelState
  /** What's typed in the prompt. */
  text: string
  /** Find is showing. */
  finding: boolean
  /** How many rows are left as you find or filter. */
  shown: number
  find: HTMLInputElement | null
  prompt: HTMLInputElement | null
  t: Messages
  dispatch: (a: Action) => void
  setPopup: (p: Popup) => void
  showFind: () => void
  closeFind: () => void
  setLens: (lens: Partial<Lens>) => void
  setText: (text: string) => void
  openSnooze: (key: string) => void
  answer: (card: Card, answer: Answer) => void
  undo: (card: Card) => void
  open: (card: Card) => void
  /** Put Pico away, where it goes away. */
  dismiss?: () => void
}

export function inboxKey(e: KeyboardEvent<HTMLDivElement>, c: InboxKeys): void {
  // A popup's keys are its own: React brings them here from its portal, outside the inbox.
  if (e.nativeEvent.isComposing || !e.currentTarget.contains(e.target as Node)) return
  const card = openCard(c.state)
  const picked = c.state.view.cards.find((x) => x.key === c.state.selected)
  const pickedCard = picked?.state === 'up' ? picked : null
  const inFind = e.target === c.find
  const typed = (inFind ? c.state.lens.find : c.text) !== ''
  if (e.metaKey && !e.ctrlKey && !e.altKey) {
    if (e.code === 'KeyF') {
      e.preventDefault()
      if (e.shiftKey) c.setPopup('filter')
      else c.showFind()
    } else if (e.code === 'KeyG' && !e.shiftKey) {
      e.preventDefault()
      c.setPopup('display')
    } else if (e.code === 'KeyS' && !e.shiftKey && picked && picked.state !== 'held') {
      e.preventDefault()
      c.openSnooze(picked.key)
    } else if (card && /^Digit[1-9]$/.test(e.code)) {
      // By the key's place, as ⌘S is: an AZERTY's 1 is typed with Shift.
      const a = actions(card, c.t.cards.done)[Number(e.code.slice(5)) - 1]
      if (a) {
        e.preventDefault()
        c.answer(card, a.answer)
      }
    } else if (e.code === 'KeyZ' && !e.shiftKey && !typed) {
      const held = lastHeld(c.state)
      if (held) {
        e.preventDefault()
        c.undo(held)
      }
    }
    return
  }
  if (e.metaKey || e.ctrlKey || e.altKey) return
  if (inFind && e.key === 'Escape') {
    e.preventDefault()
    if (typed) c.setLens({ find: '' })
    else c.closeFind()
  } else if (inFind && e.key === 'Enter') {
    // To what it found: the first, unless one is picked.
    e.preventDefault()
    if (c.state.selected === null) c.dispatch({ type: 'down' })
    c.prompt?.focus()
  } else if (e.key === 'Escape') {
    e.preventDefault()
    if (c.state.open !== null) c.dispatch({ type: 'close' })
    else if (c.state.selected !== null || c.state.last !== null) c.dispatch({ type: 'unselect' })
    else if (typed) c.setText('')
    else if (c.finding) c.closeFind()
    else c.dismiss?.()
  } else if (e.key === 'ArrowDown' && c.shown > 0) {
    e.preventDefault()
    c.dispatch({ type: 'down' })
  } else if (e.key === 'ArrowUp' && (c.state.selected !== null || c.state.last !== null)) {
    e.preventDefault()
    c.dispatch({ type: 'up' })
  } else if (typed || inFind) {
    // Return sends what you typed (the prompt's own); ← and → move in the field.
  } else if (e.key === 'ArrowRight' && pickedCard && !card) {
    e.preventDefault()
    c.open(pickedCard)
  } else if (e.key === 'ArrowLeft' && c.state.open !== null) {
    e.preventDefault()
    c.dispatch({ type: 'close' })
  } else if (e.key === 'Enter') {
    const main = card && primary(card)
    if (card && main) c.answer(card, main)
    else if (pickedCard && !card) c.open(pickedCard)
  }
}
