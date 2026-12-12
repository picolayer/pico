// What a card is about, close up: anything on a card (a person, a PR or an issue, a project, a
// context, the message it came from) shows a popup about itself under the pointer. One popup for
// every card, told what to show by key (Previews.tsx draws it). Where the inbox hasn't turned them
// on (Settings' preview), things are only drawn.

import { type ReactNode, createContext, useContext } from 'react'
import { PreviewCard } from '@base-ui/react/preview-card'

/** The one popup every trigger opens, told which thing: an entity's key or a message's (`m12`). */
export const previewHandle = PreviewCard.createHandle<string>()

/** Whether things on cards have popups here. */
export const PreviewsOn = createContext(false)

/** `children`, something on a card: its popup under the pointer. A click does what `onClick` says
 * (a person's opens their card), or what a click on the card would. */
export function PreviewTrigger(props: {
  target: string
  className?: string
  onClick?: () => void
  children: ReactNode
}) {
  if (!useContext(PreviewsOn)) return props.children
  const { onClick } = props
  return (
    <PreviewCard.Trigger
      handle={previewHandle}
      payload={props.target}
      delay={350}
      render={
        <span
          className={props.className ?? 'preview-trigger'}
          data-testid="preview-trigger"
          data-preview={props.target}
        />
      }
      onClick={
        onClick &&
        ((e) => {
          e.stopPropagation()
          onClick()
        })
      }
    >
      {props.children}
    </PreviewCard.Trigger>
  )
}
