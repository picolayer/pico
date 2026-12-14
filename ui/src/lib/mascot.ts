// Pico, the mascot: today's neon ring with a face, as pixel art (docs/design/mascot-ideas.md, PR
// #27). Its faces for the app icon, its poses for the menu bar, and which pose the menu bar shows.
// The panel draws the faces in Settings from here; `scripts/pico-icons.ts` draws every icon from
// here too (the menu bar's template images, the Mac's and the iPhone's app icons).

import type { Brief } from './api/types/Brief'

/** Pico's face as the app icon. */
export type Face = 'happy' | 'surprised' | 'sleepy' | 'uwu'
export const FACES: readonly { value: Face; label: string }[] = [
  { value: 'happy', label: 'Happy' },
  { value: 'surprised', label: 'Surprised' },
  { value: 'sleepy', label: 'Sleepy' },
  { value: 'uwu', label: 'UwU' },
]

/** What Pico in the menu bar shows: what's going on. */
export type Pose = 'idle' | 'working' | 'needs' | 'blocked' | 'done' | 'asleep'
export const POSES: readonly Pose[] = ['idle', 'working', 'needs', 'blocked', 'done', 'asleep']

/** The app's own icon (the ring, in the accent's colour), or Pico. */
export type AppIconLook = 'ring' | 'pico'

/** Pico, the mascot, on the Mac: in the menu bar, and as the app icon if you pick it. */
export interface Mascot {
  /** Pico's face in the menu bar (the default); off, the plain ring. */
  menuBar: boolean
  /** The app icon: the ring (the default) or Pico. */
  appIcon: AppIconLook
  /** Pico's face when it's the app icon. */
  face: Face
}

/** One cell of a sprite: where, its colour, and how opaque. */
export type Cell = [x: number, y: number, colour: string, opacity: number]

/** pico's teal, its darker steps, the mint of its eyes, and the dark of its face. */
export const COLOURS = {
  teal: '#00f0c8',
  t300: '#38ddbb',
  t400: '#00bb9b',
  hole: '#0b1d19',
  mint: '#e9faf5',
  blush: '#ff8cc6',
} as const

// ── The app icon: a 24×24 sprite. The ring is the body (the app icon as it ships); its dark hole
// is the face. ──────────────────────────────────────────────────────────────────────────────────
export const GRID = 24
const MID = 11.5
const rowTeal = (y: number): string =>
  ['#00f0c8', '#00f0c8', '#00e6c0', '#00dcb8', '#00d2b0', '#00c8a8', '#00bea0', '#00b498'][Math.min(7, Math.floor(y / 3))]!

type Pt = [number, number]
const FACE_CELLS: Record<Face, { eyes: Pt[]; mouth: Pt[]; blush?: Pt[]; extra?: Pt[] }> = {
  // Happy: eyes closed in a smile (^ ^) and a wide grin, as when work is done.
  happy: {
    eyes: [[7, 11], [8, 10], [9, 10], [10, 11], [13, 11], [14, 10], [15, 10], [16, 11]],
    mouth: [[8, 14], [15, 14], [9, 15], [10, 15], [11, 15], [12, 15], [13, 15], [14, 15]],
  },
  // Surprised: wide eyes and a small "o", as when something needs you.
  surprised: {
    eyes: [[7, 8], [8, 8], [9, 8], [7, 9], [8, 9], [9, 9], [7, 10], [8, 10], [9, 10], [14, 8], [15, 8], [16, 8], [14, 9], [15, 9], [16, 9], [14, 10], [15, 10], [16, 10]],
    mouth: [[11, 14], [12, 14], [10, 15], [13, 15], [11, 16], [12, 16]],
  },
  // Sleepy: eyes shut, a small mouth, and a z drifting off the top of the ring.
  sleepy: {
    eyes: [[7, 11], [8, 11], [9, 11], [14, 11], [15, 11], [16, 11]],
    mouth: [[11, 15], [12, 15]],
    extra: [[20, 0], [21, 0], [22, 0], [22, 1], [21, 2], [20, 3], [20, 4], [21, 4], [22, 4]],
  },
  // UwU: eyes squeezed into u's, a w for a mouth, and blushing.
  uwu: {
    eyes: [[7, 9], [7, 10], [8, 11], [9, 11], [10, 10], [10, 9], [13, 9], [13, 10], [14, 11], [15, 11], [16, 10], [16, 9]],
    mouth: [[9, 14], [10, 15], [11, 14], [12, 14], [13, 15], [14, 14]],
    blush: [[5, 13], [6, 13], [17, 13], [18, 13]],
  },
}

/** Pico with `face`, cell by cell, on its 24×24 grid. */
export function sprite(face: Face): Cell[] {
  const cells: Cell[] = []
  for (let y = 0; y < GRID; y++)
    for (let x = 0; x < GRID; x++) {
      const d = Math.hypot(x - MID, y - MID)
      if (d <= 8.4) cells.push([x, y, COLOURS.hole, 1])
      else if (d <= 10.7) cells.push([x, y, rowTeal(y), 1])
    }
  // Arms and feet.
  for (const [x, y] of [[0, 13], [23, 13], [0, 14], [23, 14], [7, 23], [8, 23], [15, 23], [16, 23]] as Pt[])
    cells.push([x, y, COLOURS.t400, 1])
  const f = FACE_CELLS[face]
  for (const [x, y] of f.blush ?? []) cells.push([x, y, COLOURS.blush, 0.8])
  for (const [x, y] of [...f.eyes, ...f.mouth]) cells.push([x, y, COLOURS.mint, 1])
  for (const [x, y] of f.extra ?? []) cells.push([x, y, COLOURS.t300, 1])
  return cells
}

// ── The menu bar: a template image (macOS paints it black on a light bar, white on a dark one,
// from its alpha alone), so every pose reads by its shape. Drawn on its own 18×18 grid, pixel for
// pixel; the app shows it at 18 points from a 36×36 image (every cell 2×2). ─────────────────────
export const MENU_BAR = 18
const RING = [
  '..................',
  '......######......',
  '....##########....',
  '...####....####...',
  '..###........###..',
  '..##..........##..',
  '.##............##.',
  '.##............##.',
  '.##............##.',
  '.##............##.',
  '.##............##.',
  '.##............##.',
  '..##..........##..',
  '..###........###..',
  '...####....####...',
  '....##########....',
  '......######......',
  '..................',
]
const LIMBS: Pt[] = [[0, 8], [0, 9], [17, 8], [17, 9], [5, 17], [6, 17], [11, 17], [12, 17]]
const STAR: Pt[] = [[16, 0], [15, 1], [16, 1], [17, 1], [16, 2]]
const MENU_FACES: Record<Pose, Pt[]> = {
  idle: [[5, 7], [6, 7], [5, 8], [6, 8], [11, 7], [12, 7], [11, 8], [12, 8], [7, 10], [10, 10], [8, 11], [9, 11]],
  working: [[6, 8], [7, 8], [6, 9], [7, 9], [12, 8], [13, 8], [12, 9], [13, 9], [9, 12], [10, 12]],
  needs: [[5, 6], [6, 6], [5, 7], [6, 7], [5, 8], [6, 8], [11, 6], [12, 6], [11, 7], [12, 7], [11, 8], [12, 8], [8, 11], [9, 11], [8, 12], [9, 12]],
  blocked: [[5, 5], [6, 6], [7, 7], [6, 8], [5, 9], [12, 5], [11, 6], [10, 7], [11, 8], [12, 9], [7, 12], [8, 12], [9, 12], [10, 12]],
  done: [[5, 8], [6, 7], [7, 8], [10, 8], [11, 7], [12, 8], [6, 10], [11, 10], [7, 11], [8, 11], [9, 11], [10, 11]],
  asleep: [[5, 8], [6, 8], [7, 8], [10, 8], [11, 8], [12, 8], [8, 11], [9, 11]],
}
/** How many frames make one turn of the working arc. */
export const SPIN_FRAMES = 8

/** A cell's angle round a centre: 0 at the top, clockwise. */
const angleAt = (x: number, y: number, mid: number) => ((Math.atan2(y - mid, x - mid) * 180) / Math.PI + 450) % 360

/** Pico in the menu bar in `pose`, as [x, y, alpha] cells; `frame` turns the working arc. */
export function menuBarCells(pose: Pose, frame = 0): [number, number, number][] {
  const mid = (MENU_BAR - 1) / 2
  const spin = (frame % SPIN_FRAMES) * (360 / SPIN_FRAMES)
  const nearStar = (x: number, y: number) => STAR.some(([sx, sy]) => Math.abs(sx - x) <= 1 && Math.abs(sy - y) <= 1)
  const cells: [number, number, number][] = []
  RING.forEach((row, y) =>
    [...row].forEach((ch, x) => {
      if (ch !== '#') return
      const a = angleAt(x, y, mid)
      // Blocked: the ring breaks open at the top right.
      if (pose === 'blocked' && a >= 26 && a <= 60) return
      // Needs you: a clear gap round the star.
      if (pose === 'needs' && nearStar(x, y)) return
      // Working: a faint arc with a fading tail runs round the ring.
      let alpha = 1
      if (pose === 'working') {
        const r = (a - spin + 360) % 360
        alpha = r > 250 ? 0.22 : r > 210 ? 0.55 : 1
      }
      cells.push([x, y, alpha])
    }),
  )
  for (const [x, y] of [...LIMBS, ...MENU_FACES[pose]]) cells.push([x, y, 1])
  if (pose === 'needs') for (const [x, y] of STAR) cells.push([x, y, 1])
  // Asleep: the whole of it faded.
  return pose === 'asleep' ? cells.map(([x, y]) => [x, y, 0.4]) : cells
}

/** How long Pico looks pleased after the last task finished. */
export const DONE_FOR_MS = 10 * 60 * 1000

/** What Pico in the menu bar shows: asleep without the daemon; else what needs you first, then
 * what's stuck, then what's running, then (for a while) what just finished. */
export function pose(live: boolean, brief: Brief, needsYou: number, now = Date.now()): Pose {
  if (!live) return 'asleep'
  if (needsYou > 0) return 'needs'
  if (brief.blocked.length > 0) return 'blocked'
  if (brief.in_progress.length > 0 || brief.pending.length > 0 || brief.answering.length > 0) return 'working'
  const finished = Math.max(0, ...brief.done.map((t) => Date.parse(t.last_activity_at) || 0))
  if (finished > 0 && now - finished < DONE_FOR_MS) return 'done'
  return 'idle'
}
