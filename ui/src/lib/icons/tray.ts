// Pico in the menu bar: one pose per state, drawn pixel by pixel on an 18×18 grid (not scaled down
// from the 24×24 sprite), as template images: macOS reads only their alpha and paints them in the
// menu bar's own colour, so every pose reads by its shape alone. `ui/scripts/app-icons.ts` writes
// them to `src-tauri/icons/tray` at @2x; the app shows the one the brief calls for (`trayPose`).
import type { Pose } from './art'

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
const LIMBS = [[0, 8], [0, 9], [17, 8], [17, 9], [5, 17], [6, 17], [11, 17], [12, 17]] as const
const STAR = [[16, 0], [15, 1], [16, 1], [17, 1], [16, 2]] as const
const FACE: Record<Pose, readonly (readonly [number, number])[]> = {
  idle: [[5, 7], [6, 7], [5, 8], [6, 8], [11, 7], [12, 7], [11, 8], [12, 8], [7, 10], [10, 10], [8, 11], [9, 11]],
  working: [[6, 8], [7, 8], [6, 9], [7, 9], [12, 8], [13, 8], [12, 9], [13, 9], [9, 12], [10, 12]],
  needs: [[5, 6], [6, 6], [5, 7], [6, 7], [5, 8], [6, 8], [11, 6], [12, 6], [11, 7], [12, 7], [11, 8], [12, 8], [8, 11], [9, 11], [8, 12], [9, 12]],
  blocked: [[5, 5], [6, 6], [7, 7], [6, 8], [5, 9], [12, 5], [11, 6], [10, 7], [11, 8], [12, 9], [7, 12], [8, 12], [9, 12], [10, 12]],
  done: [[5, 8], [6, 7], [7, 8], [10, 8], [11, 7], [12, 8], [6, 10], [11, 10], [7, 11], [8, 11], [9, 11], [10, 11]],
  asleep: [[5, 8], [6, 8], [7, 8], [10, 8], [11, 8], [12, 8], [8, 11], [9, 11]],
}

const angleAt = (x: number, y: number, mid: number) => ((Math.atan2(y - mid, x - mid) * 180) / Math.PI + 450) % 360

/**
 * One pose as [x, y, alpha] cells. Working: a faint arc runs round the ring (`spin` turns it, in
 * degrees). Needs you: the picolayer star at the top right, with a clear gap cut round it. Blocked:
 * the ring breaks open and the eyes squeeze shut. Asleep: the whole of it dim.
 */
export function trayCells(pose: Pose, spin = 0): [number, number, number][] {
  const mid = 8.5
  const near = (x: number, y: number) => STAR.some(([sx, sy]) => Math.abs(sx - x) <= 1 && Math.abs(sy - y) <= 1)
  const cells: [number, number, number][] = []
  RING.forEach((row, y) =>
    [...row].forEach((ch, x) => {
      if (ch !== '#') return
      const a = angleAt(x, y, mid)
      if (pose === 'blocked' && a >= 26 && a <= 60) return
      if (pose === 'needs' && near(x, y)) return
      let alpha = 1
      if (pose === 'working') {
        const r = (a - spin + 360) % 360
        alpha = r > 250 ? 0.22 : r > 210 ? 0.55 : 1
      }
      cells.push([x, y, alpha])
    }),
  )
  for (const [x, y] of [...LIMBS, ...FACE[pose]]) cells.push([x, y, 1])
  if (pose === 'needs') for (const [x, y] of STAR) cells.push([x, y, 1])
  return pose === 'asleep' ? cells.map(([x, y]) => [x, y, 0.4]) : cells
}

/** What the menu bar's Pico goes by: the connection, and the brief. */
export interface TrayState {
  status: 'connecting' | 'live' | 'offline' | 'unauthorized'
  /** How many cards and decisions need you. */
  needsYou: number
  in_progress: readonly { status: string }[]
  blocked: readonly unknown[]
  done: readonly { last_activity_at: string }[]
  /** Your messages the lead hasn't handled yet. */
  pending: readonly unknown[]
}
/** How long Pico looks pleased after work finishes. */
export const DONE_FOR = 10 * 60_000

/**
 * Pico's pose for the menu bar, as the brief's sections go, most pressing first: asleep while the
 * daemon can't be reached, then what needs you, what's blocked, work going on (a worker at it, or
 * the lead thinking about what you said), work just finished (for ten minutes: `until` says when to
 * look again), and otherwise idle.
 */
export function trayPose(s: TrayState, now = Date.now()): { pose: Pose; until: number | null } {
  if (s.status === 'offline' || s.status === 'unauthorized') return { pose: 'asleep', until: null }
  if (s.needsYou > 0) return { pose: 'needs', until: null }
  if (s.blocked.length > 0) return { pose: 'blocked', until: null }
  if (s.pending.length > 0 || s.in_progress.some((t) => t.status === 'running' || t.status === 'starting')) return { pose: 'working', until: null }
  const last = Math.max(-Infinity, ...s.done.map((t) => Date.parse(t.last_activity_at)).filter(Number.isFinite))
  if (now - last < DONE_FOR) return { pose: 'done', until: last + DONE_FOR }
  return { pose: 'idle', until: null }
}
