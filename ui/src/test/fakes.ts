// Test doubles: a daemon you script event by event, and a host that records what the panel asked
// of it. Plus builders for protocol values with sensible defaults.

import type { Api } from '../lib/api/client'
import type { Ack } from '../lib/api/types/Ack'
import type { AnswerRequest } from '../lib/api/types/AnswerRequest'
import type { AnswerResponse } from '../lib/api/types/AnswerResponse'
import type { AskResponse } from '../lib/api/types/AskResponse'
import type { Card } from '../lib/api/types/Card'
import type { CardId } from '../lib/api/types/CardId'
import type { Brief } from '../lib/api/types/Brief'
import type { DecisionId } from '../lib/api/types/DecisionId'
import type { LeadMessage } from '../lib/api/types/LeadMessage'
import type { MessageId } from '../lib/api/types/MessageId'
import type { Notification } from '../lib/api/types/Notification'
import type { NeedsYouItem } from '../lib/api/types/NeedsYouItem'
import type { StopResponse } from '../lib/api/types/StopResponse'
import type { StreamEvent } from '../lib/api/types/StreamEvent'
import type { TaskLine } from '../lib/api/types/TaskLine'
import type { UiEvent } from '../lib/api/types/UiEvent'
import type { UiEvents } from '../lib/api/types/UiEvents'
import type { Host } from '../lib/host'

export const NOW = '2026-12-02T09:00:00Z'

/** One `GET /v1/events` connection: the test pushes events, fails it or ends it. */
export class FakeStream implements AsyncIterable<StreamEvent> {
  private queue: StreamEvent[] = []
  private waiter: { resolve: (r: IteratorResult<StreamEvent>) => void; reject: (e: unknown) => void } | null = null
  private failure: unknown = null
  private ended = false

  constructor(signal: AbortSignal) {
    signal.addEventListener('abort', () => this.end())
  }

  push(ev: StreamEvent): void {
    if (this.waiter) {
      this.waiter.resolve({ value: ev, done: false })
      this.waiter = null
    } else this.queue.push(ev)
  }

  fail(e: unknown): void {
    this.failure = e
    if (this.waiter) {
      this.waiter.reject(e)
      this.waiter = null
    }
  }

  end(): void {
    this.ended = true
    if (this.waiter) {
      this.waiter.resolve({ value: undefined, done: true })
      this.waiter = null
    }
  }

  [Symbol.asyncIterator](): AsyncIterator<StreamEvent> {
    return {
      next: () => {
        const ev = this.queue.shift()
        if (ev) return Promise.resolve({ value: ev, done: false })
        if (this.failure) return Promise.reject(this.failure)
        if (this.ended) return Promise.resolve({ value: undefined, done: true })
        return new Promise((resolve, reject) => (this.waiter = { resolve, reject }))
      },
    }
  }
}

export type Call =
  | { op: 'events'; after: MessageId | null; notify: boolean }
  | { op: 'say'; text: string }
  | { op: 'answer'; id: DecisionId; req: AnswerRequest }
  | { op: 'ask'; id: DecisionId; question: string }
  | { op: 'stop' }
  | { op: 'dismiss'; id: CardId }
  | { op: 'act'; id: CardId; index: number }

export class FakeApi implements Api {
  calls: Call[] = []
  streams: FakeStream[] = []
  /** Make the next call of that kind fail. */
  failSay: unknown = null
  failAnswer: unknown = null
  failUiEvents = false
  /** What the daemon says on receiving a message. */
  sayAck = 'Got it.'
  /** Panel events received, in order. */
  received: UiEvent[] = []
  uiClients: string[] = []
  private nextSignal = 100

  get stream(): FakeStream {
    const s = this.streams.at(-1)
    if (!s) throw new Error('nothing is following the events yet')
    return s
  }

  events(after: MessageId | null, signal: AbortSignal, notify = false): AsyncIterable<StreamEvent> {
    this.calls.push({ op: 'events', after, notify })
    const s = new FakeStream(signal)
    this.streams.push(s)
    return s
  }

  async say(text: string): Promise<Ack> {
    this.calls.push({ op: 'say', text })
    if (this.failSay) throw take(this, 'failSay')
    return { signal_id: ++this.nextSignal, text: this.sayAck }
  }

  async answer(id: DecisionId, req: AnswerRequest): Promise<AnswerResponse> {
    this.calls.push({ op: 'answer', id, req })
    if (this.failAnswer) throw take(this, 'failAnswer')
    return { decision_id: id, answer: req.answer, signal_id: ++this.nextSignal }
  }

  failAsk: unknown = null

  async ask(id: DecisionId, question: string): Promise<AskResponse> {
    this.calls.push({ op: 'ask', id, question })
    if (this.failAsk) throw take(this, 'failAsk')
    return { decision_id: id, index: this.callsOf('ask').filter((c) => c.id === id).length - 1 }
  }

  failDismiss: unknown = null

  async dismissCard(id: CardId): Promise<Card> {
    this.calls.push({ op: 'dismiss', id })
    if (this.failDismiss) {
      const e = this.failDismiss
      this.failDismiss = null
      throw e
    }
    return note(id, 'dismissed')
  }

  async act(id: CardId, index: number): Promise<Ack> {
    this.calls.push({ op: 'act', id, index })
    return { signal_id: ++this.nextSignal, text: 'Got it.' }
  }

  async uiEvents(batch: UiEvents): Promise<void> {
    if (this.failUiEvents) throw new Error('telemetry down')
    this.uiClients.push(batch.client)
    this.received.push(...batch.events)
  }

  /** The panel events named `event`, with their details. */
  tracked(event: string): Record<string, unknown>[] {
    return this.received.filter((e) => e.event === event).map((e) => e.detail as Record<string, unknown>)
  }

  async stop(): Promise<StopResponse> {
    this.calls.push({ op: 'stop' })
    return { stopped_tasks: [] }
  }

  /** The daemon sends a brief. */
  brief(b: Partial<Brief>): void {
    this.stream.push({ event: 'brief', data: brief(b) })
  }

  /** The lead says something; `reply_to` is what of yours it answers. */
  says(
    id: MessageId,
    text: string,
    signal_id: number | null = null,
    reply_to: string | null = null,
    visual: LeadMessage['visual'] = null,
  ): void {
    this.stream.push({ event: 'message', data: message(id, text, signal_id, reply_to, visual) })
  }

  callsOf<K extends Call['op']>(op: K): Extract<Call, { op: K }>[] {
    return this.calls.filter((c): c is Extract<Call, { op: K }> => c.op === op)
  }
}

function take(api: FakeApi, key: 'failSay' | 'failAnswer' | 'failAsk'): unknown {
  const e = api[key]
  api[key] = null
  return e
}

export class FakeHost implements Host {
  desktop = true
  hidden = 0
  counts: number[] = []
  opened: string[] = []
  token: string | null = 'token'
  private shown: (() => void)[] = []

  async connection() {
    return this.token ? { url: 'http://monism.test', token: this.token } : null
  }
  saveToken(token: string) {
    this.token = token
  }
  forgetToken() {
    this.token = null
  }
  hide() {
    this.hidden += 1
  }
  needsYou(count: number) {
    this.counts.push(count)
  }
  notified: Notification[] = []
  notify(n: Notification) {
    this.notified.push(n)
  }
  openUrl(url: string) {
    this.opened.push(url)
  }
  onShown(f: () => void) {
    this.shown.push(f)
    return () => {
      this.shown = this.shown.filter((g) => g !== f)
    }
  }
  show() {
    for (const f of this.shown) f()
  }
  heights: number[] = []
  fit(height: number) {
    this.heights.push(height)
  }
}

export function brief(b: Partial<Brief> = {}): Brief {
  return { needs_you: [], cards: [], in_progress: [], done: [], blocked: [], pending: [], usage: [], ...b }
}

/** A card that isn't a decision. */
export function note(id: CardId, title: string, more: Partial<Card> = {}): Card {
  return {
    id,
    title,
    body: null,
    tone: 'info',
    task_id: null,
    situation_id: null,
    priority: 'P2',
    links: [],
    checks: [],
    facts: [],
    actions: [],
    visual: null,
    signal_id: null,
    keep: false,
    project: null,
    refs: [],
    origin: null,
    by: 'lead',
    created_at: NOW,
    updated_at: NOW,
    ...more,
  }
}

export function card(id: DecisionId, question: string, options: string[], more: Partial<NeedsYouItem> = {}): NeedsYouItem {
  return {
    decision_id: id,
    task_id: id,
    task_title: `Task ${id}`,
    project: null,
    refs: [],
    kind: { type: 'worker_question' },
    priority: 'P1',
    question,
    context: null,
    options,
    choices: [],
    recommendation: null,
    recommendation_reason: null,
    asked: [],
    created_at: NOW,
    ...more,
  }
}

export function task(id: number, title: string, more: Partial<TaskLine> = {}): TaskLine {
  return {
    task_id: id,
    situation_id: id,
    title,
    status: 'running',
    summary: null,
    repo: '/code/app',
    last_activity_at: NOW,
    signal_id: null,
    line: title,
    unverified: false,
    ...more,
  }
}

export function message(
  id: MessageId,
  text: string,
  signal_id: number | null = null,
  reply_to: string | null = null,
  visual: LeadMessage['visual'] = null,
): LeadMessage {
  return { id, text, created_at: NOW, signal_id, reply_to, visual }
}
