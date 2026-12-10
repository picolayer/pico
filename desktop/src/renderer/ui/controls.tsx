// Pico's own controls, made of shadcn's: a stepper whose buttons never move, and a reset that
// keeps its place when there's nothing to reset.

import { Minus, Plus, Undo2 } from 'lucide-react'
import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'

/** An icon button with an accessible name. */
function IconButton(props: { id: string; label: string; onClick: () => void; children: ReactNode }) {
  return (
    <Button variant="outline" size="icon" data-testid={props.id} aria-label={props.label} onClick={props.onClick}>
      {props.children}
    </Button>
  )
}

/** A value with a step down and a step up; the value keeps its width, so the steps never move. */
export function Stepper(props: { id: string; value: string; dim?: boolean; onStep: (up: boolean) => void }) {
  return (
    <div className="stepper">
      <IconButton id={`${props.id}-down`} label="Less" onClick={() => props.onStep(false)}>
        <Minus />
      </IconButton>
      <span className={`value${props.dim ? ' dim' : ''}`}>{props.value}</span>
      <IconButton id={`${props.id}-up`} label="More" onClick={() => props.onStep(true)}>
        <Plus />
      </IconButton>
    </div>
  )
}

/** A stepper with a reset to its left, in a place kept for it when there's nothing to reset. */
export function Resettable(props: { id: string; set: boolean; onReset: () => void; children: ReactNode }) {
  return (
    <div className="resettable">
      {props.set ? (
        <IconButton id={`${props.id}-reset`} label="Reset" onClick={props.onReset}>
          <Undo2 />
        </IconButton>
      ) : (
        <span className="reset-slot" />
      )}
      {props.children}
    </div>
  )
}
