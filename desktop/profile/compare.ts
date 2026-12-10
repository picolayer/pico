// What the profiles measured this time (out/profile/, every run), against the last release's
// (profile/baseline.json): each number is the median of the runs, then compared. Slower is a time
// 30% and a millisecond worse than before (the hub's, measured in microseconds, twice as slow); any
// more dropped or late frames. It says so, and fails, so a release doesn't go out slower than the
// last. `--save` makes this time's numbers the baseline, to commit with the release (only when
// nothing got slower).
//
// bun profile/compare.ts [--hub budgets.txt] [--save]

import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { cpus, totalmem } from 'node:os'
import { join } from 'node:path'

const DIR = 'out/profile'
const BASELINE = 'profile/baseline.json'

interface Baseline {
  version: string
  date: string
  machine: string
  metrics: Record<string, number>
}

const median = (xs: number[]) => {
  const s = [...xs].sort((a, b) => a - b)
  return s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2
}

/** This time's numbers: `profile.metric`, the median of its runs. */
function measured(): Record<string, number> {
  const runs = new Map<string, number[]>()
  for (const file of existsSync(DIR) ? readdirSync(DIR) : []) {
    const profile = /^(.*)-\d+\.json$/.exec(file)?.[1]
    if (!profile) continue
    const metrics = JSON.parse(readFileSync(join(DIR, file), 'utf8')) as Record<string, number>
    for (const [k, v] of Object.entries(metrics))
      runs.set(`${profile}.${k}`, [...(runs.get(`${profile}.${k}`) ?? []), v])
  }
  return Object.fromEntries([...runs].map(([k, v]) => [k, Math.round(median(v) * 10) / 10]))
}

/** The hub's budgets as `cargo budgets` prints them: "say p95 72.8µs · view p95 4.7µs · … · open 56.3ms". */
function hub(path: string): Record<string, number> {
  const text = readFileSync(path, 'utf8')
  const ms = (n: string, unit: string) =>
    unit === 'µs' ? Number(n) / 1000 : unit === 's' ? Number(n) * 1000 : Number(n)
  const out: Record<string, number> = {}
  for (const m of text.matchAll(/(\w+) p95 ([\d.]+)(µs|ms|s)\b/g)) out[`hub.${m[1]}P95Ms`] = ms(m[2], m[3])
  const open = /open ([\d.]+)(µs|ms|s)\b/.exec(text)
  if (open) out['hub.openMs'] = ms(open[1], open[2])
  return Object.fromEntries(Object.entries(out).map(([k, v]) => [k, Math.round(v * 1000) / 1000]))
}

function slower(name: string, before: number, now: number): boolean {
  if (!name.endsWith('Ms')) return now > before
  if (name.startsWith('hub.')) return now > before * 2
  return now > before * 1.3 && now - before > 1
}

const args = process.argv.slice(2)
const hubFile = args.includes('--hub') ? args[args.indexOf('--hub') + 1] : null
const now = { ...measured(), ...(hubFile ? hub(hubFile) : {}) }
if (Object.keys(now).length === 0) {
  console.error(`nothing measured in ${DIR}: run bun run profile first`)
  process.exit(1)
}
const machine = `${cpus()[0]?.model ?? 'unknown'}, ${Math.round(totalmem() / 2 ** 30)} GB`
const before: Baseline | null = existsSync(BASELINE) ? (JSON.parse(readFileSync(BASELINE, 'utf8')) as Baseline) : null

const rows = Object.keys({ ...before?.metrics, ...now })
  .sort()
  .map((name) => {
    const was = before?.metrics[name]
    const is = now[name]
    const worse = was !== undefined && is !== undefined && slower(name, was, is)
    const change =
      was === undefined || is === undefined
        ? ''
        : was === 0
          ? is === 0
            ? ''
            : '+'
          : `${Math.round(((is - was) / was) * 100)}%`
    return { name, was: was ?? '–', is: is ?? '–', change, worse }
  })
const width = Math.max(...rows.map((r) => r.name.length))
console.log(`${'measured'.padEnd(width)}  last release  now      change`)
for (const r of rows) {
  console.log(
    `${r.name.padEnd(width)}  ${String(r.was).padStart(12)}  ${String(r.is).padStart(7)}  ${r.change.padStart(6)}${r.worse ? '  ← slower' : ''}`,
  )
}
if (before) {
  console.log(`\nlast release: ${before.version}, ${before.date}, on ${before.machine}`)
  if (before.machine !== machine) console.log(`this time on ${machine}: numbers from another machine compare loosely`)
}

const worse = rows.filter((r) => r.worse)
if (args.includes('--save') && worse.length === 0) {
  const version = (JSON.parse(readFileSync('package.json', 'utf8')) as { version: string }).version
  const saved: Baseline = { version, date: new Date().toISOString().slice(0, 10), machine, metrics: now }
  writeFileSync(BASELINE, `${JSON.stringify(saved, null, 2)}\n`)
  console.log(`\nsaved as the baseline for ${version}: commit ${BASELINE} with the release`)
}
if (worse.length) {
  console.log(`\n${worse.length} slower than the last release: ${worse.map((r) => r.name).join(', ')}`)
  if (args.includes('--save')) console.log('not saved as the baseline: make it as fast first, or check it again')
  process.exit(1)
}
