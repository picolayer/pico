// The daemon's HTTP API. Types come from the Rust protocol crate (`./types`, generated).

import type { Ack } from './types/Ack'
import type { Person } from './types/Person'
import type { CardFeedback } from './types/CardFeedback'
import type { Attention } from './types/Attention'
import type { SpendReport } from './types/SpendReport'
import type { AnswerRequest } from './types/AnswerRequest'
import type { AnswerResponse } from './types/AnswerResponse'
import type { AskResponse } from './types/AskResponse'
import type { ArtifactText } from './types/ArtifactText'
import type { Attachment } from './types/Attachment'
import type { LinkPreview } from './types/LinkPreview'
import type { Learned } from './types/Learned'
import type { Settings } from './types/Settings'
import type { WorktreeInfo } from './types/WorktreeInfo'
import type { TaskId } from './types/TaskId'
import type { Adversary } from './types/Adversary'
import type { AgentsUsage } from './types/AgentsUsage'
import type { SlackGroup } from './types/SlackGroup'
import type { Suggestion } from './types/Suggestion'
import type { Brief } from './types/Brief'
import type { HistoryItem } from './types/HistoryItem'
import type { HistoryDetail } from './types/HistoryDetail'
import type { Thread } from './types/Thread'
import type { ThreadSummary } from './types/ThreadSummary'
import type { WritingStyle } from './types/WritingStyle'
import type { LifeContext } from './types/LifeContext'
import type { SlackStatus } from './types/SlackStatus'
import type { Devices } from './types/Devices'
import type { PushTest } from './types/PushTest'
import type { LinkOffer } from './types/LinkOffer'
import type { Card } from './types/Card'
import type { CardId } from './types/CardId'
import type { DecisionId } from './types/DecisionId'
import type { MessageId } from './types/MessageId'
import type { StopResponse } from './types/StopResponse'
import type { StreamEvent } from './types/StreamEvent'
import type { UiEvents } from './types/UiEvents'

/** Where the daemon is and the token to use. */
export type Connection = { url: string; token: string }

/** The daemon answered with an error status. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message)
    this.name = 'ApiError'
  }
}

/** The daemon couldn't be reached at all. */
export class Unreachable extends Error {
  constructor(readonly url: string) {
    super(`can't reach Pico at ${url}`)
    this.name = 'Unreachable'
  }
}

export interface Api {
  /** Tell the lead `text`, with files attached earlier (`attach`) by id. */
  say(text: string, attachments?: string[]): Promise<Ack>
  /** Keep a file on the daemon's machine for the next message: an image pasted, a file dropped. */
  attach(file: File): Promise<Attachment>
  /** What the word being typed could be: people, paths, projects. */
  suggest(q: string, signal?: AbortSignal): Promise<Suggestion[]>
  /** What a link is (its page's title, its site's name and icon), to show it as a mention. */
  preview(url: string): Promise<LinkPreview | null>
  answer(id: DecisionId, req: AnswerRequest): Promise<AnswerResponse>
  /** Ask about an open decision; the answer comes with it, in the brief. */
  ask(id: DecisionId, question: string): Promise<AskResponse>
  /** What a card's work made for you to read: artifact `index` as text. */
  artifact(id: CardId, index: number): Promise<ArtifactText>
  /** Send a card's drafted reply (Slack), as given: it goes out a few seconds later
   * (`reply.sends_at`), and the card waits in the brief's `sending` until then. */
  sendReply(id: CardId, text: string): Promise<Card>
  /** Undo, before a sent reply goes out: it's a draft again, and the card is back. */
  unsendReply(id: CardId): Promise<Card>
  /** Take back an answer while it's held, before it counts: the decision is back, open. */
  unanswer(id: DecisionId): Promise<unknown>
  /** Answer a card's message with a reaction (`white_check_mark`) instead of a reply; the card goes. */
  react(id: CardId, emoji: string): Promise<Card>
  /** Slack: whether it's connected, the app to create, connecting, and the channels to watch. */
  slack(): Promise<SlackStatus>
  slackManifest(): Promise<unknown>
  slackConnect(userToken: string, appToken: string): Promise<SlackStatus>
  slackDisconnect(): Promise<SlackStatus>
  slackChannels(channels: string[]): Promise<SlackStatus>
  /** Slack's user groups (`@infrastructure-team`), yours first, and which you follow. */
  slackGroups(): Promise<SlackGroup[]>
  /** Follow these groups' mentions (by id), and no others. */
  followSlackGroups(ids: string[]): Promise<SlackGroup[]>
  /** Phones linked to this Mac, and whether they can reach it (Tailscale). */
  devices(): Promise<Devices>
  /** A code for a phone to scan (the one out before stops working). */
  linkPhone(): Promise<LinkOffer>
  /** The phone's token stops working now. */
  unlinkPhone(id: string): Promise<Devices>
  /** A test notification to that phone now; why it didn't go, if it didn't. */
  testPush(id: string): Promise<PushTest>
  stop(): Promise<StopResponse>
  /** The daemon's version (`0.1.0-alpha.11`): the app's too. */
  version(): Promise<string>
  /** Put a card away; `why`, if given, is what Pico learns from. */
  dismissCard(id: CardId, why?: string): Promise<Card>
  /** Out of sight until `until` (an ISO time), then back with a notification. */
  later(id: CardId, until: string): Promise<Brief>
  /** A decision out of sight until `until` (an ISO time), then back with a notification. */
  laterDecision(id: DecisionId, until: string): Promise<Brief>
  /** Bring back what you put off (`c5`) now, or cancel scheduled work (`s3`). */
  cancelLater(key: string): Promise<Brief>
  /** What you handled and how (cards put away, decisions made), newest first. */
  history(): Promise<HistoryItem[]>
  /** One thing from history (`c5`, `d12`) in full, with what the work behind it did. */
  historyDetail(key: string): Promise<HistoryDetail>
  /** What a task has done so far, a line a step, the newest last. */
  taskSteps(id: number): Promise<string[]>
  /** Threads, the one with the newest activity first. */
  threads(): Promise<ThreadSummary[]>
  /** The thread `key` (`c5`, `d12`, `t9`, `m871`) is in, in full. */
  thread(key: string): Promise<Thread>
  /** You opened a card or decision (`c5`, `d12`): not new on any device. */
  markOpened(key: string): Promise<void>
  act(id: CardId, index: number): Promise<Ack>
  /** Put a card, or a decision, in another project (Pico learns where its source belongs). */
  moveCard(id: CardId, project: string): Promise<Card>
  moveDecision(id: DecisionId, project: string): Promise<Brief>
  /** Call a project by another name from now on. */
  renameProject(from: string, to: string): Promise<Brief>
  /** Put `project` in `space` (what it's part of); empty takes it out. */
  setSpace(project: string, space: string): Promise<Brief>
  /** How you write, learned from your Slack messages (null before); `learnSlackStyle` again now. */
  slackStyle(): Promise<WritingStyle | null>
  learnSlackStyle(): Promise<WritingStyle>
  /** Work, personal and so on, kept apart: what belongs to each, in your words. */
  contexts(): Promise<LifeContext[]>
  setContexts(contexts: LifeContext[]): Promise<LifeContext[]>
  /** Say a card is an attack (it goes to quarantine), or that it isn't. */
  markDanger(id: CardId, why?: string): Promise<Card>
  markSafe(id: CardId): Promise<Card>
  /** The sources treated as adversarial, and setting them. */
  adversaries(): Promise<Adversary[]>
  /** Each agent account's plan windows and what Pico used of it. */
  agentsUsage(): Promise<AgentsUsage>
  /** Where the tokens and the time went over the last `days` days: per project, PR or issue,
   * task and card. */
  spend(days: number, top?: number): Promise<SpendReport>
  /** Time you spent reading a card or writing to Pico, as this app saw it. */
  attention(a: Attention): Promise<void>
  setAdversaries(list: Adversary[]): Promise<Adversary[]>
  /** The worktrees Pico made for work, as they are on disk. */
  worktrees(): Promise<WorktreeInfo[]>
  /** Remove a task's worktree; `force` even with work not committed (which it loses). */
  removeWorktree(id: TaskId, force: boolean): Promise<WorktreeInfo[]>
  /** What the daemon keeps of Settings (developer mode). */
  settings(): Promise<Settings>
  setSettings(settings: Settings): Promise<Settings>
  /** What Pico learned about how you want things and how your team works. */
  learned(): Promise<Learned[]>
  /** The rules as you left them: changed, added (id 0), or deleted by leaving them out. */
  setLearned(rules: Learned[]): Promise<Learned[]>
  /** Everyone Pico knows (Slack's directory), with what it learned about them. */
  people(): Promise<Person[]>
  /** What you changed about someone (their name, handle and photo stay Slack's). */
  setPerson(person: Person): Promise<Person>
  /** What you said about cards without putting them away, newest first. */
  feedback(): Promise<CardFeedback[]>
  /** Say something about a card or decision (`c5`, `d12`); it stays up. */
  addFeedback(about: string, said: string): Promise<CardFeedback>
  /** A comment dealt with (saying how), or open again (null). */
  addressFeedback(id: number, addressed: string | null): Promise<CardFeedback>
  /** Sign in again where it expired (`aws`, a profile): it opens your browser. */
  renewSignin(kind: string, profile: string): Promise<unknown>
  /**
   * Follow `GET /v1/events`: the brief now and whenever it changes, and lead messages after
   * `after` (or the last few, when `null`). Ends when the connection drops or `signal` aborts.
   */
  events(after: MessageId | null, signal: AbortSignal, notify?: boolean): AsyncIterable<StreamEvent>
  /** Record what you did in the panel (for debugging and improving it). */
  uiEvents(batch: UiEvents): Promise<void>
}

export class HttpApi implements Api {
  constructor(
    private readonly conn: Connection,
    /** Sent as `X-Pico-Client`, so the daemon's log says where a request came from. */
    private readonly client: 'desktop' | 'browser' = 'browser',
    private readonly fetchFn: typeof fetch = (...args) => fetch(...args),
  ) {}

  say(text: string, attachments: string[] = []): Promise<Ack> {
    return this.request('POST', '/v1/messages', attachments.length > 0 ? { text, attachments } : { text })
  }

  attach(file: File): Promise<Attachment> {
    return this.request('POST', `/v1/attachments?name=${encodeURIComponent(file.name)}`, file)
  }

  preview(url: string): Promise<LinkPreview | null> {
    return this.request('GET', `/v1/preview?url=${encodeURIComponent(url)}`)
  }

  suggest(q: string, signal?: AbortSignal): Promise<Suggestion[]> {
    return this.request('GET', `/v1/suggest?q=${encodeURIComponent(q)}`, undefined, signal)
  }

  answer(id: DecisionId, req: AnswerRequest): Promise<AnswerResponse> {
    return this.request('POST', `/v1/decisions/${id}/answer`, req)
  }

  ask(id: DecisionId, question: string): Promise<AskResponse> {
    return this.request('POST', `/v1/decisions/${id}/ask`, { question })
  }

  artifact(id: CardId, index: number): Promise<ArtifactText> {
    return this.request('GET', `/v1/cards/${id}/artifacts/${index}`)
  }

  react(id: CardId, emoji: string): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/react`, { emoji })
  }

  sendReply(id: CardId, text: string): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/send`, { text })
  }

  unsendReply(id: CardId): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/unsend`)
  }

  unanswer(id: DecisionId): Promise<unknown> {
    return this.request('POST', `/v1/decisions/${id}/unanswer`)
  }

  slack(): Promise<SlackStatus> {
    return this.request('GET', '/v1/slack')
  }

  slackManifest(): Promise<unknown> {
    return this.request('GET', '/v1/slack/manifest')
  }

  slackConnect(userToken: string, appToken: string): Promise<SlackStatus> {
    return this.request('POST', '/v1/slack/connect', { user_token: userToken, app_token: appToken })
  }

  slackDisconnect(): Promise<SlackStatus> {
    return this.request('POST', '/v1/slack/disconnect')
  }

  slackChannels(channels: string[]): Promise<SlackStatus> {
    return this.request('PUT', '/v1/slack/channels', { channels })
  }

  slackGroups(): Promise<SlackGroup[]> {
    return this.request('GET', '/v1/slack/groups')
  }

  followSlackGroups(ids: string[]): Promise<SlackGroup[]> {
    return this.request('PUT', '/v1/slack/groups', { groups: ids })
  }

  devices(): Promise<Devices> {
    return this.request('GET', '/v1/devices')
  }

  linkPhone(): Promise<LinkOffer> {
    return this.request('POST', '/v1/devices/link')
  }

  unlinkPhone(id: string): Promise<Devices> {
    return this.request('POST', `/v1/devices/${encodeURIComponent(id)}/unlink`)
  }

  testPush(id: string): Promise<PushTest> {
    return this.request('POST', `/v1/devices/${encodeURIComponent(id)}/test`)
  }

  async version(): Promise<string> {
    return (await this.request<{ ok: boolean; version: string }>('GET', '/v1/health')).version
  }

  stop(): Promise<StopResponse> {
    return this.request('POST', '/v1/stop')
  }

  dismissCard(id: CardId, why?: string): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/dismiss`, why ? { why } : undefined)
  }

  later(id: CardId, until: string): Promise<Brief> {
    return this.request('POST', `/v1/cards/${id}/later`, { until })
  }

  laterDecision(id: DecisionId, until: string): Promise<Brief> {
    return this.request('POST', `/v1/decisions/${id}/later`, { until })
  }

  cancelLater(key: string): Promise<Brief> {
    return this.request('POST', `/v1/later/${encodeURIComponent(key)}/cancel`)
  }

  historyDetail(key: string): Promise<HistoryDetail> {
    return this.request('GET', `/v1/history/${encodeURIComponent(key)}`)
  }

  threads(): Promise<ThreadSummary[]> {
    return this.request('GET', '/v1/threads')
  }

  thread(key: string): Promise<Thread> {
    return this.request('GET', `/v1/threads/${encodeURIComponent(key)}`)
  }

  taskSteps(id: number): Promise<string[]> {
    return this.request('GET', `/v1/tasks/${id}/steps`)
  }

  async markOpened(key: string): Promise<void> {
    await this.send('POST', `/v1/opened/${encodeURIComponent(key)}`)
  }

  history(): Promise<HistoryItem[]> {
    // As far back as the daemon keeps (500): enough to find last week's in.
    return this.request('GET', '/v1/history?limit=500')
  }

  act(id: CardId, index: number): Promise<Ack> {
    return this.request('POST', `/v1/cards/${id}/act`, { index })
  }

  moveCard(id: CardId, project: string): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/project`, { project })
  }

  moveDecision(id: DecisionId, project: string): Promise<Brief> {
    return this.request('POST', `/v1/decisions/${id}/project`, { project })
  }

  renameProject(from: string, to: string): Promise<Brief> {
    return this.request('POST', '/v1/projects/rename', { from, to })
  }

  setSpace(project: string, space: string): Promise<Brief> {
    return this.request('PUT', '/v1/projects/space', { project, space })
  }

  slackStyle(): Promise<WritingStyle | null> {
    return this.request('GET', '/v1/slack/style')
  }

  learnSlackStyle(): Promise<WritingStyle> {
    return this.request('POST', '/v1/slack/style')
  }

  contexts(): Promise<LifeContext[]> {
    return this.request('GET', '/v1/contexts')
  }

  setContexts(contexts: LifeContext[]): Promise<LifeContext[]> {
    return this.request('PUT', '/v1/contexts', contexts)
  }

  markDanger(id: CardId, why?: string): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/danger`, why ? { why } : {})
  }

  markSafe(id: CardId): Promise<Card> {
    return this.request('POST', `/v1/cards/${id}/safe`)
  }

  adversaries(): Promise<Adversary[]> {
    return this.request('GET', '/v1/adversaries')
  }

  agentsUsage(): Promise<AgentsUsage> {
    return this.request('GET', '/v1/agents/usage')
  }

  spend(days: number, top = 20): Promise<SpendReport> {
    return this.request('GET', `/v1/spend?days=${days}&top=${top}`)
  }

  async attention(a: Attention): Promise<void> {
    // keepalive: still delivered if the page is closing.
    await this.send('POST', '/v1/attention', a, undefined, true)
  }

  setAdversaries(list: Adversary[]): Promise<Adversary[]> {
    return this.request('PUT', '/v1/adversaries', list)
  }

  settings(): Promise<Settings> {
    return this.request('GET', '/v1/settings')
  }

  worktrees(): Promise<WorktreeInfo[]> {
    return this.request('GET', '/v1/worktrees')
  }

  removeWorktree(id: TaskId, force: boolean): Promise<WorktreeInfo[]> {
    return this.request('POST', `/v1/worktrees/${id}/remove`, { force })
  }

  setSettings(settings: Settings): Promise<Settings> {
    return this.request('PUT', '/v1/settings', settings)
  }

  learned(): Promise<Learned[]> {
    return this.request('GET', '/v1/learned')
  }

  setLearned(rules: Learned[]): Promise<Learned[]> {
    return this.request('PUT', '/v1/learned', rules)
  }

  people(): Promise<Person[]> {
    return this.request('GET', '/v1/people')
  }

  setPerson(person: Person): Promise<Person> {
    return this.request('PUT', `/v1/people/${person.id}`, person)
  }

  feedback(): Promise<CardFeedback[]> {
    return this.request('GET', '/v1/feedback')
  }

  addFeedback(about: string, said: string): Promise<CardFeedback> {
    return this.request('POST', '/v1/feedback', { about, said })
  }

  addressFeedback(id: number, addressed: string | null): Promise<CardFeedback> {
    return this.request('PUT', `/v1/feedback/${id}`, addressed === null ? {} : { addressed })
  }

  renewSignin(kind: string, profile: string): Promise<unknown> {
    return this.request('POST', '/v1/signin/renew', { kind, profile })
  }

  async uiEvents(batch: UiEvents): Promise<void> {
    // keepalive: still delivered if the page is closing.
    await this.send('POST', '/v1/ui-events', batch, undefined, true)
  }

  /** The live stream. `notify`: this client posts notifications (the desktop app), so the
   * daemon sends them here instead of posting them itself. */
  async *events(after: MessageId | null, signal: AbortSignal, notify = false): AsyncGenerator<StreamEvent> {
    const params = new URLSearchParams()
    if (after !== null) params.set('after', String(after))
    if (notify) params.set('notify', 'true')
    const query = params.size ? `?${params}` : ''
    const resp = await this.send('GET', `/v1/events${query}`, undefined, signal)
    if (!resp.body) return
    for await (const { event, data } of parseSse(resp.body, signal)) {
      if (event === 'brief' || event === 'message' || event === 'activity' || event === 'notification') {
        yield { event, data: JSON.parse(data) } as StreamEvent
      }
    }
  }

  private async request<T>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
    const resp = await this.send(method, path, body, signal)
    return (await resp.json()) as T
  }

  private async send(
    method: string,
    path: string,
    body?: unknown,
    signal?: AbortSignal,
    keepalive = false,
  ): Promise<Response> {
    const headers: Record<string, string> = {
      Authorization: `Bearer ${this.conn.token}`,
      'X-Pico-Client': this.client,
    }
    // A file goes as it is; anything else as JSON.
    const raw = body instanceof Blob
    if (raw) headers['Content-Type'] = body.type || 'application/octet-stream'
    else if (body !== undefined) headers['Content-Type'] = 'application/json'
    let resp: Response
    try {
      resp = await this.fetchFn(this.conn.url + path, {
        method,
        headers,
        body: raw ? body : body === undefined ? undefined : JSON.stringify(body),
        signal,
        keepalive,
      })
    } catch (e) {
      if (signal?.aborted) throw e
      throw new Unreachable(this.conn.url)
    }
    if (!resp.ok) {
      const text = await resp.text()
      let message = text
      try {
        message = (JSON.parse(text) as { error?: string }).error ?? text
      } catch {
        // not JSON: use the text
      }
      throw new ApiError(resp.status, message || resp.statusText)
    }
    return resp
  }
}

/** Server-sent events from a byte stream: `{event, data}` per event; comments are skipped. */
export async function* parseSse(
  body: ReadableStream<Uint8Array>,
  signal?: AbortSignal,
): AsyncGenerator<{ event: string; data: string }> {
  const reader = body.getReader()
  const decoder = new TextDecoder()
  const abort = () => void reader.cancel().catch(() => {})
  signal?.addEventListener('abort', abort, { once: true })
  let buf = ''
  try {
    for (;;) {
      const { value, done } = await reader.read()
      if (done) return
      buf += decoder.decode(value, { stream: true }).replace(/\r\n?/g, '\n')
      let end: number
      while ((end = buf.indexOf('\n\n')) >= 0) {
        const block = buf.slice(0, end)
        buf = buf.slice(end + 2)
        let event = 'message'
        const data: string[] = []
        for (const line of block.split('\n')) {
          if (line === '' || line.startsWith(':')) continue
          const colon = line.indexOf(':')
          const field = colon < 0 ? line : line.slice(0, colon)
          let value = colon < 0 ? '' : line.slice(colon + 1)
          if (value.startsWith(' ')) value = value.slice(1)
          if (field === 'event') event = value
          else if (field === 'data') data.push(value)
        }
        if (data.length > 0) yield { event, data: data.join('\n') }
      }
    }
  } finally {
    signal?.removeEventListener('abort', abort)
    reader.releaseLock()
  }
}

/** A one-line description of an error for the UI. */
export function describe(e: unknown): string {
  if (e instanceof ApiError || e instanceof Unreachable) return e.message
  if (e instanceof Error) return e.message
  return String(e)
}
