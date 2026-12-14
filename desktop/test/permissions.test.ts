import { mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const dir = mkdtempSync(join(tmpdir(), 'pico-permissions-'))
const opened: string[] = []
const asks = vi.fn()

vi.mock('electron', () => ({
  app: { getPath: () => dir },
  shell: { openExternal: (url: string) => void opened.push(url) },
  systemPreferences: { getMediaAccessStatus: () => 'denied', askForMediaAccess: async () => false },
}))
vi.mock('../src/main/mac', () => ({ askScreen: () => asks() }))

describe('Screen Recording', () => {
  beforeEach(() => {
    opened.length = 0
    asks.mockClear()
    vi.resetModules()
  })

  it('asked by Allow, Open System Settings then opens it, at once', async () => {
    const { ask, openPrivacy } = await import('../src/main/permissions')
    await ask('screen')
    expect(asks).toHaveBeenCalledTimes(1)
    openPrivacy('screen')
    expect(asks).toHaveBeenCalledTimes(1)
    expect(opened).toEqual(['x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture'])
  })
})
