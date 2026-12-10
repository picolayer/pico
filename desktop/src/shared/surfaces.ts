// The sizes of the surfaces Pico opens as, in points, for the windows that hold them and the pages
// that draw them.

/** The spotlight panel, and the room around it in its window for the shadow it draws. */
export const PANEL = { width: 680, height: 440, room: 28 }

/** The island open: how wide, how tall it may grow with what it shows (below the notch), its
 * corners, and the room around it in its window for its top corners' curves. */
export const ISLAND = { width: 640, maxHeight: 420, radius: 24, room: 16 }

/** Where the island opens out of: the notch, in points, or none (a screen without one, where it
 * drops from the top edge). Sent to the island's page each time it opens. */
export interface IslandShape {
  notch: { width: number; height: number } | null
}
