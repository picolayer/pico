// Your time, as this app sees it (`POST /v1/attention`), so Settings → Usage can say what each
// project, task and card took of yours as well as the agents'. Two kinds:
// - reading: a card open while the window is in front of you, up to READ_MAX at a time;
// - writing: the time between keystrokes in the prompt (a pause longer than TYPING_GAP isn't
//   writing), counted when what you wrote goes out.

import type { Attention } from './api/types/Attention'

/** What the time went to. */
export type Target = Pick<Attention, 'card_id' | 'task_id' | 'signal_id' | 'decision_id'>

/** Longest pause between keystrokes that still counts as writing. */
export const TYPING_GAP = 30_000
/** Longest one look at a card counts for: open longer than that, you weren't reading it. */
export const READ_MAX = 10 * 60_000
/** Anything shorter isn't worth saying. */
export const MIN_MS = 1000

const same = (a: Target, b: Target | null) =>
  b !== null &&
  a.card_id === b.card_id &&
  a.decision_id === b.decision_id &&
  a.task_id === b.task_id &&
  a.signal_id === b.signal_id

export class AttentionClock {
  #reading: { target: Target; since: number } | null = null
  #writing = 0
  #lastKey: number | null = null

  constructor(
    private readonly report: (a: Attention) => void,
    private readonly device: string,
    private readonly now: () => number = () => Date.now(),
  ) {}

  /** What's in front of you now: a card, or nothing (none open, or the window put away). */
  look(target: Target | null): void {
    if (this.#reading && same(this.#reading.target, target)) return
    const t = this.now()
    if (this.#reading) this.#say('read', this.#reading.target, Math.min(t - this.#reading.since, READ_MAX))
    this.#reading = target ? { target, since: t } : null
  }

  /** A keystroke in the prompt. */
  typed(): void {
    const t = this.now()
    if (this.#lastKey !== null && t - this.#lastKey <= TYPING_GAP) this.#writing += t - this.#lastKey
    this.#lastKey = t
  }

  /** What you were writing went to `target`. */
  wrote(target: Target): void {
    const ms = this.#writing
    this.#writing = 0
    this.#lastKey = null
    this.#say('write', target, ms)
  }

  #say(kind: Attention['kind'], target: Target, ms: number): void {
    if (ms < MIN_MS) return
    this.report({ kind, ms: Math.round(ms), ...target, device: this.device })
  }
}
