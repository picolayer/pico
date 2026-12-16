// Pico's folder: ~/Library/Application Support/Pico. Pico Legacy kept its data in "pico", which is
// the same folder on a Mac that doesn't tell case apart: found there (its pico.db, and nothing of
// this Pico's), it's moved aside whole to "Pico Legacy", nothing in it changed. What this Pico kept
// in "pico-next" before is moved in: the app's own (settings, developer mode's files, what the
// windows remember) at once, before anything reads it; the hub's (its database, files, token) once
// the hub that has them open has stopped, before this Pico starts its own.

import { existsSync, mkdirSync, readdirSync, renameSync, rmdirSync } from 'node:fs'
import { join } from 'node:path'
import { answers } from './hub'

/** What in the folder is the hub's: moved only while no hub has it open. */
const HUBS = new Set(['hub.db', 'hub.db-wal', 'hub.db-shm', 'hub.json', 'hub.lock', 'hub.log', 'token', 'files'])

/** Pico's folder in `appData`, Legacy's moved aside and the app's own from before moved in; the
 * hub's from before, by `moveHubIn`. */
export function picoFolder(appData: string): string {
  const dir = join(appData, 'Pico')
  const legacy = join(appData, 'Pico Legacy')
  if (existsSync(join(dir, 'pico.db')) && !existsSync(join(dir, 'hub.db')) && !existsSync(legacy)) {
    renameSync(dir, legacy)
  }
  mkdirSync(dir, { recursive: true })
  moveIn(join(appData, 'pico-next'), dir, (name) => !HUBS.has(name))
  return dir
}

/** The hub's files from before moved into `dir`: the hub still running from there asked to stop
 * first (the next one starts from `dir`). */
export async function moveHubIn(appData: string, dir: string): Promise<void> {
  const before = join(appData, 'pico-next')
  if (!existsSync(before)) return
  const running = await answers(before)
  if (running) {
    await running.stop().catch(() => {})
    for (const until = Date.now() + 5000; (await answers(before)) && Date.now() < until;) {
      await new Promise((r) => setTimeout(r, 25))
    }
  }
  moveIn(before, dir, () => true)
}

/** Each of `from`'s entries that `which` says, moved into `to` unless it has one of that name;
 * `from` gone once it's empty. */
function moveIn(from: string, to: string, which: (name: string) => boolean) {
  if (!existsSync(from)) return
  for (const name of readdirSync(from)) {
    if (which(name) && !existsSync(join(to, name))) renameSync(join(from, name), join(to, name))
  }
  if (readdirSync(from).length === 0) rmdirSync(from)
}
