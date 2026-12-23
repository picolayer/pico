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

/** How long until `at`, in the fewest characters, rounded up: "12m", "3h", "2d". */
export function until(t: Messages, at: number, now: number): string {
  const minutes = Math.max(1, Math.ceil((at - now) / 60_000))
  if (minutes < 60) return t.time.short.minutes(minutes)
  if (minutes < 48 * 60) return t.time.short.hours(Math.ceil(minutes / 60))
  return t.time.short.days(Math.ceil(minutes / (24 * 60)))
}

/** How long something took, to two units: "40s", "12m", "3h 5m", "2d 4h". */
export function lasted(t: Messages, ms: number): string {
  const { seconds, minutes, hours, days } = t.time.short
  const s = Math.round(ms / 1000)
  if (s < 1) return `<${seconds(1)}`
  if (s < 60) return seconds(s)
  const m = Math.round(s / 60)
  if (m < 60) return minutes(m)
  const h = Math.floor(m / 60)
  const two = (large: string, small: string | null) => (small ? `${large} ${small}` : large)
  if (h < 24) return two(hours(h), m % 60 ? minutes(m % 60) : null)
  return two(days(Math.floor(h / 24)), h % 24 ? hours(h % 24) : null)
}
