// What links are, for showing them as mentions: the panel's components ask through this (it
// keeps what it's been told), so a link in any text can show its site's icon and its page's title.

import { getContext, setContext } from 'svelte'
import type { LinkPreview } from './api/types/LinkPreview'

const KEY = Symbol('previews')

export type Previews = (url: string) => Promise<LinkPreview | null>

/** Links shown inside this component can say what they are, asking `previews`. */
export function providePreviews(previews: Previews): void {
  setContext(KEY, previews)
}

/** How to ask what a link is, here (none outside the panel: links stay plain). */
export function previewsHere(): Previews | undefined {
  return getContext<Previews | undefined>(KEY)
}
