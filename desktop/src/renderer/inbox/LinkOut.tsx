// A link out of Pico, wherever one is on a card: a web page, opened in your browser (nothing else
// opens: a link comes from what someone else said). Its click isn't the card's; on a card or a
// popup over one the keyboard stays in the prompt, so it takes no Tab stop and no focus.

import type { ReactNode } from 'react'
import { isWeb } from '../../shared/about'
import { useApi } from '../api'

export function LinkOut(props: {
  url: string | undefined
  children: ReactNode
  testId?: string
  className?: string
  /** Where the keyboard is (a person's own card): a Tab stop, focused by a click. */
  focusable?: boolean
  /** Inside a row's option, where a button can't be: a span that opens it. */
  span?: boolean
  /** With no web page, nothing (not the children, unlinked). */
  orNothing?: boolean
}) {
  const api = useApi()
  if (!isWeb(props.url)) return props.orNothing ? null : props.children
  const url = props.url
  const common = {
    className: props.className ?? 'link',
    'data-testid': props.testId,
    onMouseDown: props.focusable ? undefined : (e: { preventDefault: () => void }) => e.preventDefault(),
    onClick: (e: { stopPropagation: () => void }) => {
      e.stopPropagation()
      api.openLink(url)
    },
  }
  if (props.span) return <span {...common}>{props.children}</span>
  return (
    <button type="button" tabIndex={props.focusable ? undefined : -1} {...common}>
      {props.children}
    </button>
  )
}
