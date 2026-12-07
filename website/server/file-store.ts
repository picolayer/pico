// The local server's store: one JSON line per signup in a file (`website/.data/waitlist.jsonl` by
// default, kept out of git). Not for a deployment: a serverless function's disk doesn't last.
import { appendFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs'
import { dirname } from 'node:path'
import type { Store } from './stores.js'
import type { Signup } from './waitlist.js'

export function fileStore(path: string): Store {
  return {
    name: 'file',
    async add(signup) {
      mkdirSync(dirname(path), { recursive: true })
      const taken = existsSync(path) && readSignups(path).some((s) => s.email === signup.email)
      if (taken) return 'exists'
      appendFileSync(path, `${JSON.stringify(signup)}\n`)
      return 'added'
    },
  }
}

export function readSignups(path: string): Signup[] {
  if (!existsSync(path)) return []
  return readFileSync(path, 'utf8')
    .split('\n')
    .filter(Boolean)
    .map((line) => JSON.parse(line) as Signup)
}
