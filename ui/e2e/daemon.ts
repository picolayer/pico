// A fresh fixture daemon per test: `crates/daemon/examples/fixture.rs`, already built by `bun run e2e`.

import { test as base, expect } from '@playwright/test'
import { type ChildProcess, spawn } from 'node:child_process'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'

const FIXTURE = fileURLToPath(new URL('../../target/debug/examples/fixture', import.meta.url))
export const TOKEN = 'e2e-token'

export type Daemon = { url: string; api: (path: string, init?: RequestInit) => Promise<Response> }

export const test = base.extend<{ daemon: Daemon }>({
  daemon: async ({}, use) => {
    const child: ChildProcess = spawn(FIXTURE, [], { env: { ...process.env, PORT: '0' }, stdio: ['ignore', 'pipe', 'inherit'] })
    const url = await new Promise<string>((resolve, reject) => {
      child.once('error', reject)
      child.once('exit', (code) => reject(new Error(`the fixture daemon exited (${code})`)))
      createInterface({ input: child.stdout! }).on('line', (line) => {
        if (line.startsWith('READY ')) resolve(line.slice('READY '.length))
      })
    })
    const api = (path: string, init: RequestInit = {}) =>
      fetch(url + path, { ...init, headers: { Authorization: `Bearer ${TOKEN}`, ...init.headers } })
    await use({ url, api })
    child.kill('SIGINT')
  },
})

export { expect }
