/** How long ago, in the fewest characters: "now", "4m", "2h", "3d". Both in ms since the epoch. */
export function ago(at: number, now: number): string {
  const s = Math.floor(Math.max(0, now - at) / 1000)
  if (s < 60) return 'now'
  if (s < 3600) return `${Math.floor(s / 60)}m`
  if (s < 86_400) return `${Math.floor(s / 3600)}h`
  return `${Math.floor(s / 86_400)}d`
}
