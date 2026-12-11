// Snoozing a card from the inbox: a button on each card (shown while the pointer is over it, or
// while its menu is open: ⌘S opens it for the card picked), and one menu for every card. It offers
// what Settings → Inbox → Snooze says, soonest first, each with when that is; then Indefinitely,
// and Custom… for any time (CustomSnooze.tsx). A snoozed card (shown with Show snoozed) can be
// brought back from it too.

import { type RefObject, memo, useMemo, useRef } from 'react'
import { AlarmClock, AlarmClockOff, Infinity as Forever } from 'lucide-react'
import type { Card } from '../../shared/protocol'
import { type SnoozeOption, snoozeMenu } from '../../shared/snooze'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
  createDropdownMenuHandle,
} from '@/components/ui/dropdown-menu'
import { useT } from '../i18n'

/** The menu every card's button opens, telling it which card (by key). */
const snoozeHandle = createDropdownMenuHandle<string>()

/** The id of card `key`'s button: what the menu opens from. */
export const snoozeTriggerId = (key: string) => `snooze-${key}`

/** A card's button: the pointer's way to snooze it (the keyboard's is ⌘S, said with the card).
 * Drawn again only for another card: its row is drawn again whenever the time moves on. */
export const SnoozeButton = memo(function SnoozeButton(props: { cardKey: string }) {
  const t = useT()
  return (
    <DropdownMenuTrigger<string>
      handle={snoozeHandle}
      payload={props.cardKey}
      id={snoozeTriggerId(props.cardKey)}
      data-card={props.cardKey}
      className="snooze-button"
      data-testid="snooze"
      tabIndex={-1}
      aria-hidden
      title={t.withKeys(t.snooze.snooze, '⌘S')}
      // A click on it isn't one on its card, which would open it; and the cursor stays in the prompt.
      onMouseDown={(e) => e.preventDefault()}
      onClick={(e) => e.stopPropagation()}
    >
      <AlarmClock size={14} />
    </DropdownMenuTrigger>
  )
})

export function SnoozeMenu(props: {
  open: boolean
  /** The card it's for, and when it opened (the times it offers are from then). */
  card: Card | null
  at: number
  options: SnoozeOption[]
  /** Opened from card `key`'s button, or closed. */
  onOpenChange: (open: boolean, key: string | null) => void
  onSnooze: (card: Card, until: number | null) => void
  onUnsnooze: (card: Card) => void
  onCustom: (card: Card) => void
  /** Where the keyboard goes back to as it closes. */
  prompt: RefObject<HTMLInputElement | null>
}) {
  const t = useT()
  const { card } = props
  const choices = props.open ? snoozeMenu(t, props.options, new Date(props.at)) : []
  const anchor = useLastPlace(card?.key ?? null)
  return (
    <DropdownMenu<string>
      handle={snoozeHandle}
      open={props.open && card !== null}
      triggerId={card && snoozeTriggerId(card.key)}
      onOpenChange={(open, details) =>
        props.onOpenChange(open, (details.trigger as HTMLElement | undefined)?.dataset.card ?? null)
      }
    >
      <DropdownMenuContent
        anchor={anchor}
        align="end"
        className="snooze-menu w-max"
        finalFocus={props.prompt}
        aria-label={t.snooze.snooze}
        data-testid="snooze-menu"
      >
        {card?.state === 'later' && (
          <>
            <DropdownMenuItem data-testid="unsnooze" onClick={() => props.onUnsnooze(card)}>
              <AlarmClockOff size={14} />
              {t.snooze.unsnooze}
            </DropdownMenuItem>
            <DropdownMenuSeparator />
          </>
        )}
        {card &&
          choices.map((c) => (
            <DropdownMenuItem key={c.until} data-testid="snooze-option" onClick={() => props.onSnooze(card, c.until)}>
              <span>{c.name}</span>
              <DropdownMenuShortcut>{c.when}</DropdownMenuShortcut>
            </DropdownMenuItem>
          ))}
        {card && (
          <>
            <DropdownMenuItem data-testid="snooze-indefinitely" onClick={() => props.onSnooze(card, null)}>
              <span>{t.snooze.indefinitely}</span>
              {/* Where the others say when: never, until it's brought back. */}
              <DropdownMenuShortcut>
                <Forever size={14} />
              </DropdownMenuShortcut>
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem data-testid="snooze-custom" onClick={() => props.onCustom(card)}>
              {t.snooze.custom}
            </DropdownMenuItem>
          </>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** Card `key`'s button, as the menu is placed by it: where it is, or where it last was once it's
 * gone. A card snoozed goes from the inbox at once, its button with it, while the menu is still
 * fading out; placed by nothing, the menu would flash in the window's corner. */
function useLastPlace(key: string | null) {
  const last = useRef<{ key: string; rect: DOMRect } | null>(null)
  return useMemo(() => {
    const button = () => (key === null ? null : document.getElementById(snoozeTriggerId(key)))
    return {
      getBoundingClientRect: () => {
        const r = button()?.getBoundingClientRect()
        if (key !== null && r && (r.width > 0 || r.height > 0)) last.current = { key, rect: r }
        return (last.current?.key === key ? last.current.rect : r) ?? new DOMRect()
      },
      get contextElement() {
        return button() ?? undefined
      },
    }
  }, [key])
}
