// Developer mode's feedback: comments left on cards, each with the card as it was, kept one a line
// in developer/feedback.jsonl for going over later. Kept apart from the hub's log, which is what
// Pico's lead reads: feedback is for the people making Pico, never for the lead.

import { randomUUID } from 'node:crypto'
import { appendFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs'
import { dirname } from 'node:path'
import type { Feedback } from '../shared/developer'

export class FeedbackStore {
  private all: Feedback[] = []

  constructor(readonly path: string) {
    if (!existsSync(path)) return
    for (const line of readFileSync(path, 'utf8').split('\n')) {
      if (!line.trim()) continue
      try {
        this.all.push(JSON.parse(line) as Feedback)
      } catch {
        // A line cut short (the app stopped while writing it): the rest still count.
      }
    }
  }

  list(): Feedback[] {
    return this.all
  }

  /** Keep `f`, stamped now with an id of its own. */
  add(f: Omit<Feedback, 'id' | 'at'>): Feedback {
    // Its id and time first, then what it's about: the line reads in that order.
    const kept: Feedback = {
      id: randomUUID(),
      at: new Date().toISOString(),
      card: f.card,
      comment: f.comment,
      page: f.page,
      version: f.version,
      snapshot: f.snapshot,
    }
    mkdirSync(dirname(this.path), { recursive: true })
    appendFileSync(this.path, `${JSON.stringify(kept)}\n`)
    this.all = [...this.all, kept]
    return kept
  }
}
