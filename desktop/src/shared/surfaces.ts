// The sizes of the surfaces Pico opens as, in points, for the windows that hold them and the pages
// that draw them.

/** The spotlight panel, and the room around it in its window for the shadow it draws. */
export const PANEL = { width: 680, height: 440, room: 28 }

/** Settings: as narrow as every category still lays out at with text of `fontSize` points (the
 * snooze options' rows are the widest: measured, 750 points at 13.5, about 29 more a point). */
export const SETTINGS = { height: 560, minHeight: 420 }
export function settingsMinWidth(fontSize: number): number {
  return Math.max(760, Math.ceil(760 + 29 * (fontSize - 13.5)))
}

/** The island open: how wide, how tall it may grow with what it shows (below the notch), its
 * corners, the room below it in its window, and either side of it there: room for its top
 * corners' curves and for popups reaching past it (a filter's values open to the right of its
 * menu, as menus do, not back over it). The pointer goes through all that room. */
export const ISLAND = { width: 640, maxHeight: 420, radius: 24, room: 16, reach: 160 }

/** Where the island opens out of: the notch, in points, or none (a screen without one), and the
 * menu bar's height (a notch, a pill or nothing stands in for one there, as Settings says, as
 * tall as the menu bar). Sent to the island's page each time it opens. */
export interface IslandShape {
  notch: { width: number; height: number } | null
  menuBar: number
}

/** A rectangle in a window, in points from its top left. */
export interface Rect {
  x: number
  y: number
  width: number
  height: number
}

/** On a screen without a notch, the notch the island stands at rest as: as wide as a MacBook's. */
export const STAND_IN_WIDTH = 185
