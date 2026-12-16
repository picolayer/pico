// Pico's folder: Pico Legacy's moved aside whole, what this Pico kept in "pico-next" moved in.

import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { moveHubIn, picoFolder } from '../src/main/folder'

const fill = (dir: string, files: Record<string, string>) => {
  mkdirSync(dir, { recursive: true })
  for (const [name, text] of Object.entries(files)) writeFileSync(join(dir, name), text)
}

describe("Pico's folder", () => {
  it("moves Pico Legacy's aside whole, then this Pico's in: the app's at once, the hub's after", async () => {
    const appData = mkdtempSync(join(tmpdir(), 'pico-appdata-'))
    fill(join(appData, 'Pico'), { 'pico.db': 'legacy', token: 'legacy token' })
    fill(join(appData, 'pico-next'), { 'config.toml': 'mine', 'hub.db': 'events', token: 'my token' })
    mkdirSync(join(appData, 'pico-next', 'developer'))

    const dir = picoFolder(appData)
    expect(dir).toBe(join(appData, 'Pico'))
    expect(readdirSync(join(appData, 'Pico Legacy')).sort()).toEqual(['pico.db', 'token'])
    expect(readFileSync(join(appData, 'Pico Legacy', 'token'), 'utf8')).toBe('legacy token')
    // The app's own now; the hub's not yet (no hub was running, but it's the hub's to move).
    expect(readdirSync(dir).sort()).toEqual(['config.toml', 'developer'])

    await moveHubIn(appData, dir)
    expect(readdirSync(dir).sort()).toEqual(['config.toml', 'developer', 'hub.db', 'token'])
    expect(readFileSync(join(dir, 'token'), 'utf8')).toBe('my token')
    expect(existsSync(join(appData, 'pico-next'))).toBe(false)
  })

  it("leaves a folder that's already this Pico's as it is, and Legacy's aside once only", async () => {
    const appData = mkdtempSync(join(tmpdir(), 'pico-appdata-'))
    fill(join(appData, 'Pico'), { 'hub.db': 'events', 'config.toml': 'mine' })
    fill(join(appData, 'Pico Legacy'), { 'pico.db': 'legacy' })
    const dir = picoFolder(appData)
    await moveHubIn(appData, dir)
    expect(readdirSync(dir).sort()).toEqual(['config.toml', 'hub.db'])
    expect(readdirSync(join(appData, 'Pico Legacy'))).toEqual(['pico.db'])
  })
})
