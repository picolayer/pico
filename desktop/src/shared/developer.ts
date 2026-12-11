// Developer mode (Settings → General → Developer, `[developer] enabled`): for making Pico better.
// Each card and row shows its id (c34 is the card hub.db's event 34 put up; m12 what you said in
// event 12), Pico keeps a log of what it does (telemetry), and cards take feedback: comments kept
// for going over later, apart from everything Pico's lead reads. All of it stays on this Mac.

import type { Card } from './protocol'

/** A comment left on a card, with the card as it was then. */
export interface Feedback {
  id: string
  /** When, ISO 8601. */
  at: string
  /** The card's key (c34). */
  card: string
  comment: string
  /** Where it was left from: panel, island or window. */
  page: string
  version: string
  /** The card as it was (null if it had gone). */
  snapshot: Card | null
}

/** Developer mode's files, in Pico's folder. */
export const DEVELOPER_FILES = {
  /** One JSON object a line: what happened (`event`) and when (`at`), with what it's about. */
  telemetry: 'developer/telemetry.jsonl',
  /** One Feedback a line. */
  feedback: 'developer/feedback.jsonl',
} as const

export type DeveloperFile = keyof typeof DEVELOPER_FILES

/** The longest comment kept. */
export const MAX_COMMENT = 10_000
