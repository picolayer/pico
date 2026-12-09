// The island: Pico growing out of the notch. Closed, it's the notch, with points of light
// beside it for what's running and what needs you; a notification peeks out for a moment; the
// pointer over it opens the whole panel. These are its sizes; Island.svelte moves between them.

import type { Brief } from './api/types/Brief'
import type { Notch, Rect } from './host'

export type Mode = 'closed' | 'peek' | 'open'

/** What shows beside the notch when it's closed. */
export interface Ears {
  /** Work going on right now (a worker at it), not work paused between turns or waiting. */
  running: number
  /** Cards and decisions waiting on you. */
  waiting: number
  /** Of those, decisions (they need an answer, not just a look). */
  decisions: number
  /** Something urgent among them (P0, or an alert). */
  urgent: boolean
}

export function ears(brief: Brief, waiting: number): Ears {
  const urgent =
    brief.needs_you.some((d) => d.priority === 'P0') ||
    brief.cards.some((c) => c.tone !== 'done' && (c.priority === 'P0' || (c.tone === 'alert' && !c.keep)))
  const running = brief.in_progress.filter((t) => t.status === 'running' || t.status === 'starting').length
  return { running, waiting, decisions: brief.needs_you.length, urgent }
}

/** Whether there's anything to show beside the notch. */
export function lit(e: Ears): boolean {
  return e.running > 0 || e.waiting > 0
}

/** How wide each ear is at least, beside the notch. */
export const EAR = 40
/** What's beside the notch keeps this far from its edge (its corners curve in). */
export const CLEAR = 6
/** The island's own edge: room between it and what's in its ears. */
export const EDGE = 12

/** How wide each ear is, for what's in them (`left` and `right`: the widths of what each shows):
 * the island is centred on the notch, so both are as wide as the wider needs, with room at the
 * island's edge and clear of the notch. Pico and a count didn't fit in `EAR`, and the count sat
 * half under the notch. */
export function earWidth(left: number, right: number): number {
  return Math.max(EAR, Math.ceil(Math.max(left, right)) + EDGE + CLEAR)
}
/** The open island: as wide as the panel. */
export const OPEN_WIDTH = 780
/** A peek: wide enough for a title. */
const PEEK_WIDTH = 440
const PEEK_HEIGHT = 50

/** The island's size and the radius of its lower corners. */
export interface Shape {
  w: number
  h: number
  r: number
}

/** The island's shape in `mode`: `content` is the open panel's natural height, `room` the
 * window's height (it never grows past it). `pico`: Pico, the mascot, is beside the notch (it has
 * something to show), so the ears are out even with nothing counted. `ear`: each ear's width
 * (`earWidth`). */
export function shape(mode: Mode, notch: Notch, e: Ears, content: number, room: number, pico = false, ear = EAR): Shape {
  const closed = notch.width + (lit(e) || pico ? ear * 2 : 0)
  // Round below: half its height, like the Dynamic Island.
  if (mode === 'closed') return { w: closed, h: notch.height, r: Math.round(notch.height / 2) }
  if (mode === 'peek') return { w: Math.max(closed, PEEK_WIDTH), h: notch.height + PEEK_HEIGHT, r: 20 }
  const h = Math.min(Math.max(notch.height + content, notch.height + 120), room - 12)
  return { w: OPEN_WIDTH, h: Math.round(h), r: 24 }
}

/** Where the pointer opens the island (and its clicks are its own): the island, a little
 * generously, centred at the top of a window `width` wide. */
export function hotArea(s: Shape, width: number): Rect {
  const pad = 6
  return { x: Math.round((width - s.w) / 2) - pad, y: 0, w: s.w + pad * 2, h: s.h + pad }
}
