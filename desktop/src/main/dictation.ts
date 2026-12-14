// Turning speech into text for the prompt: macOS's own dictation, or one you've installed. Better
// models keep coming, so any can be added: a file in the data folder's `dictation/` (`whisper.toml`)
// naming it and the command that turns a recording into text:
//
//   name = "Whisper"
//   command = ["/opt/homebrew/bin/whisper-cli", "-m", "/path/to/ggml-large-v3.bin", "-nt", "-np", "-f", "{audio}"]
//
// The prompt records what you say (16 kHz, mono, 16-bit WAV), Pico runs the command with `{audio}`
// as that file (no shell), and what it prints is the text.

import type { Messages } from '../shared/i18n'
import { execFile } from 'node:child_process'
import { mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { basename, join } from 'node:path'
import { parse as parseToml } from 'smol-toml'
import type { Dictator } from '../shared/api'
import { dictate } from './mac'

/** macOS's own dictation: started in the prompt, as Edit → Start Dictation does. */
export const MACOS = 'macos'

/** The most a command may take to turn a recording into text. */
const TIMEOUT_MS = 120_000

interface Installed extends Dictator {
  command: string[]
}

/** The dictation installed in `dir/dictation`, by file name; one that can't be read is left out. */
async function installed(dir: string): Promise<Installed[]> {
  const folder = join(dir, 'dictation')
  const names = await readdir(folder).catch(() => [])
  const found = await Promise.all(
    names
      .filter((n) => n.endsWith('.toml'))
      .sort()
      .map(async (n): Promise<Installed | null> => {
        try {
          const raw = parseToml(await readFile(join(folder, n), 'utf8')) as Record<string, unknown>
          const { name, command } = raw
          if (typeof name !== 'string' || !name.trim()) return null
          if (!Array.isArray(command) || command.length === 0 || !command.every((c) => typeof c === 'string')) {
            return null
          }
          return { id: basename(n, '.toml'), name: name.trim(), command }
        } catch {
          return null
        }
      }),
  )
  return found.filter((d): d is Installed => d !== null && d.id !== MACOS)
}

/** Every way to dictate: macOS's own first, then those installed. */
export async function dictators(dir: string): Promise<Dictator[]> {
  return [{ id: MACOS, name: 'macOS' }, ...(await installed(dir)).map(({ id, name }) => ({ id, name }))]
}

/** Start macOS's dictation in the prompt. */
export function startDictation(): void {
  dictate()
}

/** `wav` (what you said) as text, by dictation `id`; or why not. */
export async function transcribe(
  dir: string,
  id: string,
  wav: Uint8Array,
  t: Messages,
): Promise<{ text: string } | { error: string }> {
  const d = (await installed(dir)).find((x) => x.id === id)
  if (!d) return { error: t.prompt.noDictation(id, join(dir, 'dictation')) }
  const folder = await mkdtemp(join(tmpdir(), 'pico-dictation-'))
  try {
    const audio = join(folder, 'speech.wav')
    await writeFile(audio, wav)
    const [exe, ...args] = d.command.map((c) => c.replaceAll('{audio}', audio))
    const out = await new Promise<string>((done, fail) =>
      execFile(exe, args, { timeout: TIMEOUT_MS, maxBuffer: 4 * 1024 * 1024 }, (e, stdout, stderr) =>
        e ? fail(new Error(String(stderr).trim().split('\n').pop() || e.message)) : done(String(stdout)),
      ),
    )
    return { text: out.replace(/\s+/g, ' ').trim() }
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) }
  } finally {
    await rm(folder, { recursive: true, force: true })
  }
}
