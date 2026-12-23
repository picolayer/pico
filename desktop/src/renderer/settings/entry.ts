// What Settings is made of: entries, each a setting with its label, its control, and the words that
// find it.

import { type ReactNode, useMemo } from 'react'
import { type Category } from '../../shared/api'
import { type Messages, messages } from '../../shared/i18n'
import { useT } from '../i18n'

const en = messages('en')

/** One setting as Settings shows it, and how search finds it. */
export interface Entry {
  category: Category
  /** The section it's in, if its category has more than one. */
  section: string | null
  /** Its label's element is `setting-<id>`: what names its control to a screen reader. */
  id: string
  label: string
  /** Other words people would search for it with. */
  words: string
  /** Its control, beside the label; or, `wide`, the whole of its rows, with labels of its own. */
  control: ReactNode
  wide?: boolean
  /** Its section's way back to the defaults, as ↺ by the section's name (one entry says it). */
  restore?: Restore
}

export interface Restore {
  id: string
  /** Already as they first were: nothing to restore. */
  done: boolean
  run: () => void
}

/** The same values, as JSON says. */
export const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

/** The settings that have a label and words to be found by. */
type Worded = {
  [K in keyof Messages['settings']]: Messages['settings'][K] extends { label: string; words: string } ? K : never
}[keyof Messages['settings']]

/** What finds a setting: its words in Pico's language, and its name and words in English. */
export function useWords(): (setting: Worded) => string {
  const t = useT()
  return useMemo(() => (k) => `${t.settings[k].words} ${en.settings[k].label} ${en.settings[k].words}`, [t])
}
