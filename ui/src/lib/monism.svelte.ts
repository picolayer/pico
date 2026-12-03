// The panel's state and everything you can do in it. Components only render this and forward
// events; the behavior lives here (and is what the tests drive).

import { type Api, ApiError, describe } from './api/client'
import type { Brief } from './api/types/Brief'
import type { DecisionId } from './api/types/DecisionId'
import type { LeadMessage } from './api/types/LeadMessage'
import type { MessageId } from './api/types/MessageId'
import type { NeedsYouItem } from './api/types/NeedsYouItem'
import type { Scope } from './api/types/Scope'
import type { SignalId } from './api/types/SignalId'
import type { StreamEvent } from './api/types/StreamEvent'
import type { Host } from './host'

export type Status = 'connecting' | 'live' | 'offline' | 'unauthorized'

/** Something you said (with the daemon's acknowledgement), or something the lead said. */
export type FeedItem =
  | {
      kind: 'said'
      id: number
      text: string
      state: 'sending' | 'sent' | 'replied' | 'failed'
      signalId: SignalId | null
      ack: string | null
      error: string | null
    }
  | { kind: 'lead'; id: number; message: LeadMessage }

export const EMPTY_BRIEF: Brief = { needs_you: [], in_progress: [], done: [], blocked: [], pending: [] }

/** How many feed entries the panel keeps. */
const FEED_LIMIT = 6

export type Options = {
  /** Waits between reconnection attempts, in ms; the last one repeats. */
  retryDelays?: number[]
}

export class Monism {
  brief = $state<Brief>(EMPTY_BRIEF)
  status = $state<Status>('connecting')
  feed = $state<FeedItem[]>([])
  /** What's typed in the prompt. */
  draft = $state('')
  /** Index of the selected card in `cards`. */
  selected = $state(0)
  /** How far the next answer reaches. */
  scope = $state<Scope>('once')
  /** Cards answered here whose answer the daemon hasn't confirmed in a brief yet. */
  answering = $state<DecisionId[]>([])
  error = $state<string | null>(null)
  confirmingStop = $state(false)

  /** Open cards, minus the ones just answered. */
  cards = $derived(this.brief.needs_you.filter((c) => !this.answering.includes(c.decision_id)))
  current = $derived<NeedsYouItem | null>(this.cards[Math.min(this.selected, this.cards.length - 1)] ?? null)
  /** The selected card takes a typed answer (only the lead's own questions do). */
  takesText = $derived(this.current?.kind.type === 'lead_question')

  /** The lead is still working on what you said in `item`. */
  thinking(item: FeedItem): boolean {
    return item.kind === 'said' && item.state === 'sent' && item.signalId !== null && this.brief.pending.includes(item.signalId)
  }

  private lastMessage: MessageId | null = null
  private nextId = 1
  private readonly retryDelays: number[]

  constructor(
    private readonly api: Api,
    private readonly host: Host,
    options: Options = {},
  ) {
    this.retryDelays = options.retryDelays ?? [500, 1000, 2000, 5000]
  }

  /** Follow the daemon until `signal` aborts, reconnecting when the connection drops. */
  async follow(signal: AbortSignal): Promise<void> {
    let attempt = 0
    while (!signal.aborted) {
      try {
        for await (const ev of this.api.events(this.lastMessage, signal)) {
          attempt = 0
          this.status = 'live'
          this.apply(ev)
        }
      } catch (e) {
        if (signal.aborted) return
        if (e instanceof ApiError && e.status === 401) {
          this.status = 'unauthorized'
          return
        }
      }
      if (signal.aborted) return
      this.status = 'offline'
      const delay = this.retryDelays[Math.min(attempt, this.retryDelays.length - 1)] ?? 1000
      attempt += 1
      await sleep(delay, signal)
    }
  }

  apply(ev: StreamEvent): void {
    if (ev.event === 'brief') {
      this.brief = ev.data
      const open = new Set(ev.data.needs_you.map((c) => c.decision_id))
      this.answering = this.answering.filter((id) => open.has(id))
      this.selected = Math.max(0, Math.min(this.selected, this.cards.length - 1))
      this.host.needsYou(this.cards.length)
    } else {
      this.receive(ev.data)
    }
  }

  private receive(message: LeadMessage): void {
    this.lastMessage = message.id
    if (this.feed.some((f) => f.kind === 'lead' && f.message.id === message.id)) return
    const said = this.feed.find((f) => f.kind === 'said' && f.signalId === message.signal_id)
    if (said?.kind === 'said') said.state = 'replied'
    this.push({ kind: 'lead', id: this.nextId++, message })
  }

  private push(item: FeedItem): FeedItem {
    this.feed.push(item)
    if (this.feed.length > FEED_LIMIT) this.feed.splice(0, this.feed.length - FEED_LIMIT)
    // The stored (reactive) copy: changes to it show up.
    return this.feed[this.feed.length - 1] as FeedItem
  }

  /** Send what's typed to the lead. */
  async say(): Promise<void> {
    const text = this.draft.trim()
    if (!text) return
    this.draft = ''
    const said = this.push({
      kind: 'said',
      id: this.nextId++,
      text,
      state: 'sending',
      signalId: null,
      ack: null,
      error: null,
    })
    if (said.kind !== 'said') return
    try {
      const ack = await this.api.say(text)
      said.signalId = ack.signal_id
      said.ack = ack.text
      // The reply may have arrived before the acknowledgement.
      const replied = this.feed.some((f) => f.kind === 'lead' && f.message.signal_id === ack.signal_id)
      said.state = replied ? 'replied' : 'sent'
    } catch (e) {
      said.state = 'failed'
      said.error = describe(e)
      if (!this.draft) this.draft = text // give it back to retry
    }
  }

  /** Answer the selected card with option `n` (1-based). */
  choose(n: number): Promise<void> {
    const card = this.current
    const option = card?.options[n - 1]
    if (!card || option === undefined) return Promise.resolve()
    return this.answer(card, option)
  }

  /** Answer the selected card with what's typed (the lead's own questions take any answer). */
  async answerWithDraft(): Promise<void> {
    const card = this.current
    const text = this.draft.trim()
    if (!card || !text || !this.takesText) return
    this.draft = ''
    await this.answer(card, text)
  }

  async answer(card: NeedsYouItem, answer: string): Promise<void> {
    const id = card.decision_id
    const scope = this.scope
    this.answering = [...this.answering, id]
    this.scope = 'once'
    this.error = null
    try {
      await this.api.answer(id, scope === 'once' ? { answer } : { answer, scope })
    } catch (e) {
      // Already answered elsewhere (the CLI, the phone): it's gone either way.
      if (e instanceof ApiError && e.status === 409) return
      this.answering = this.answering.filter((a) => a !== id)
      this.error = `Couldn't answer ${card.question}: ${describe(e)}`
    }
  }

  select(delta: number): void {
    if (this.cards.length === 0) return
    this.selected = (this.selected + delta + this.cards.length) % this.cards.length
  }

  selectCard(id: DecisionId): void {
    const i = this.cards.findIndex((c) => c.decision_id === id)
    if (i >= 0) this.selected = i
  }

  async stopAll(): Promise<void> {
    this.confirmingStop = false
    try {
      await this.api.stop()
    } catch (e) {
      this.error = `Couldn't stop the workers: ${describe(e)}`
    }
  }

  /**
   * The panel's keys. Returns whether the key was handled (the caller then prevents the
   * default). ⌘ on macOS and Ctrl elsewhere both count as the modifier.
   */
  key(e: Pick<KeyboardEvent, 'key' | 'metaKey' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'isComposing'>): boolean {
    if (e.isComposing || this.confirmingStop) return false
    const mod = e.metaKey || e.ctrlKey
    if (mod && /^[1-9]$/.test(e.key)) {
      void this.choose(Number(e.key))
      return true
    }
    if (mod && e.key === '.') {
      this.confirmingStop = true
      return true
    }
    if (e.key === 'Enter' && !e.shiftKey && !e.altKey) {
      if (mod) void this.answerWithDraft()
      else void this.say()
      return true
    }
    if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && !mod && !e.altKey) {
      if (this.cards.length === 0) return false
      this.select(e.key === 'ArrowDown' ? 1 : -1)
      return true
    }
    if (e.key === 'Escape') {
      if (this.error) this.error = null
      else if (this.draft) this.draft = ''
      else this.host.hide()
      return true
    }
    return false
  }
}

function sleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const t = setTimeout(done, ms)
    signal.addEventListener('abort', done, { once: true })
    function done() {
      clearTimeout(t)
      signal.removeEventListener('abort', done)
      resolve()
    }
  })
}
