// Drawing helpers for visuals.

import type { TreeRow } from './api/types/TreeRow'

/** A tree row with the lines to draw before it: `│  ` for an ancestor with more to come, then
 * `├─ ` or `└─ ` for the row itself (nothing for the top level). */
export type DrawnRow = TreeRow & { guides: string; parent: boolean }

export function drawTree(rows: TreeRow[]): DrawnRow[] {
  // Whether more rows follow at `depth` before the tree goes back above it.
  const more = (from: number, depth: number) => {
    for (let j = from + 1; j < rows.length; j++) {
      const d = rows[j]!.depth
      if (d === depth) return true
      if (d < depth) return false
    }
    return false
  }
  const open: boolean[] = [] // open[k]: the current ancestor at depth k has later siblings
  return rows.map((row, i) => {
    const last = !more(i, row.depth)
    open[row.depth] = !last
    let guides = ''
    for (let k = 1; k < row.depth; k++) guides += open[k] ? '│  ' : '   '
    if (row.depth > 0) guides += last ? '└─ ' : '├─ '
    const parent = (rows[i + 1]?.depth ?? -1) > row.depth
    return { ...row, guides, parent }
  })
}
