// What every button on a card's row is: the pointer's (the keyboard's ways are said with the card,
// so it's hidden from a screen reader and takes no Tab stop), keeping the cursor in the prompt,
// and its click not a click on the card (which would open it).

import type { MouseEvent } from 'react'

export function cardButton(o: { className: string; testId: string; title: string; onClick?: () => void }) {
  return {
    className: o.className,
    'data-testid': o.testId,
    title: o.title,
    tabIndex: -1,
    'aria-hidden': true,
    onMouseDown: (e: MouseEvent) => e.preventDefault(),
    onClick: (e: MouseEvent) => {
      e.stopPropagation()
      o.onClick?.()
    },
  } as const
}
