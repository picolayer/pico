import type { Messages } from './i18n'

/** How long ago, in the fewest characters `t`'s language has: "now", "4m", "2h", "3d". Both in ms
 * since the epoch. */
export function ago(t: Messages, at: number, now: number): string {
  const s = Math.floor(Math.max(0, now - at) / 1000)
  if (s < 60) return t.time.now
  if (s < 3600) return t.time.short.minutes(Math.floor(s / 60))
  if (s < 86_400) return t.time.short.hours(Math.floor(s / 3600))
  return t.time.short.days(Math.floor(s / 86_400))
}

/** How long ago, in words, for a screen reader: "now", "4 minutes ago", "yesterday". */
export function agoSpoken(t: Messages, at: number, now: number): string {
  const s = Math.floor(Math.max(0, now - at) / 1000)
  if (s < 60) return t.time.ago.now
  if (s < 3600) return t.time.ago.minutes(Math.floor(s / 60))
  if (s < 86_400) return t.time.ago.hours(Math.floor(s / 3600))
  return t.time.ago.days(Math.floor(s / 86_400))
}
