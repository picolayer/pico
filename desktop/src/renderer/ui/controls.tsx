// Pico's controls, one of each, drawn from the look's CSS variables, so theme, font and corners
// apply to them everywhere.

import { Minus, Plus, Undo2 } from 'lucide-react'
import type { ReactNode } from 'react'

export function Switch(props: { id: string; on: boolean; onChange: (on: boolean) => void }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={props.on}
      data-testid={props.id}
      className={`switch${props.on ? ' on' : ''}`}
      onClick={() => props.onChange(!props.on)}
    >
      <span className="knob" />
    </button>
  )
}

/** One of a few short choices, side by side. */
export function Segmented(props: { id: string; options: string[]; selected: number; onSelect: (i: number) => void }) {
  return (
    <div className="segmented" role="radiogroup">
      {props.options.map((label, i) => (
        <button
          type="button"
          role="radio"
          aria-checked={i === props.selected}
          key={label}
          data-testid={`${props.id}-${i}`}
          className={i === props.selected ? 'selected' : ''}
          onClick={() => props.onSelect(i)}
        >
          {label}
        </button>
      ))}
    </div>
  )
}

export function IconButton(props: { id: string; label: string; children: ReactNode; onClick: () => void }) {
  return (
    <button type="button" className="icon-button" data-testid={props.id} aria-label={props.label} onClick={props.onClick}>
      {props.children}
    </button>
  )
}

export function Button(props: { id: string; enabled?: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button type="button" className="button" data-testid={props.id} disabled={props.enabled === false} onClick={props.onClick}>
      {props.children}
    </button>
  )
}

/** A value with a step down and a step up; the value keeps its width, so the steps never move. */
export function Stepper(props: { id: string; value: string; dim?: boolean; onStep: (up: boolean) => void }) {
  return (
    <div className="stepper">
      <IconButton id={`${props.id}-down`} label="Less" onClick={() => props.onStep(false)}>
        <Minus size={13} />
      </IconButton>
      <span className={`value${props.dim ? ' dim' : ''}`}>{props.value}</span>
      <IconButton id={`${props.id}-up`} label="More" onClick={() => props.onStep(true)}>
        <Plus size={13} />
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
          <Undo2 size={13} />
        </IconButton>
      ) : (
        <span className="reset-slot" />
      )}
      {props.children}
    </div>
  )
}
