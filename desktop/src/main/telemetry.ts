// Developer mode's telemetry: what Pico does, one JSON object a line (when, what happened, what it's
// about), for finding what went wrong and what to make better. Written in batches off the main
// thread's way; at 20 MB the log starts again, the one before kept beside it (telemetry.1.jsonl).
// On this Mac only: nothing is sent anywhere.

import { appendFileSync, mkdirSync } from 'node:fs'
import { appendFile, mkdir, rename, stat } from 'node:fs/promises'
import { dirname } from 'node:path'

export const MAX_BYTES = 20 * 1024 * 1024

export class Telemetry {
  private on = false
  private lines: string[] = []
  private timer: NodeJS.Timeout | null = null
  private writing: Promise<void> = Promise.resolve()

  constructor(
    readonly path: string,
    private readonly maxBytes = MAX_BYTES,
    private readonly every = 250,
  ) {}

  get enabled(): boolean {
    return this.on
  }

  /** Turn it on or off; what's waiting is written either way. */
  set(on: boolean): void {
    if (on === this.on) return
    if (!on) this.record('telemetry.stopped')
    this.on = on
    if (!on) void this.flush()
  }

  /** `event` happened, about `data`: logged while it's on. */
  record(event: string, data: Record<string, unknown> = {}): void {
    if (!this.on) return
    const at = new Date().toISOString()
    let line: string
    try {
      // When and what first in the line, and never what `data` says they are.
      line = JSON.stringify(Object.assign({ at, event, ...data }, { at, event }))
    } catch (e) {
      line = JSON.stringify({ at, event, unwritable: String(e) })
    }
    this.lines.push(line)
    this.timer ??= setTimeout(() => void this.flush(), this.every)
  }

  /** Write what's waiting; resolves once it's on disk. */
  flush(): Promise<void> {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    if (this.lines.length === 0) return this.writing
    const batch = `${this.lines.join('\n')}\n`
    this.lines = []
    this.writing = this.writing
      .then(async () => {
        await mkdir(dirname(this.path), { recursive: true })
        const size = await stat(this.path).then(
          (s) => s.size,
          () => 0,
        )
        if (size > 0 && size + batch.length > this.maxBytes) {
          await rename(this.path, this.path.replace(/\.jsonl$/, '.1.jsonl'))
        }
        await appendFile(this.path, batch)
      })
      .catch((e: unknown) => console.warn(`telemetry couldn't be written: ${String(e)}`))
    return this.writing
  }

  /** Write what's waiting now, before the app goes. */
  flushNow(): void {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    if (this.lines.length === 0) return
    try {
      mkdirSync(dirname(this.path), { recursive: true })
      appendFileSync(this.path, `${this.lines.join('\n')}\n`)
    } catch (e) {
      console.warn(`telemetry couldn't be written: ${String(e)}`)
    }
    this.lines = []
  }
}
