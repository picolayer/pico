// Test doubles: a daemon you script event by event, and a host that records what the panel asked
// of it. Plus builders for protocol values with sensible defaults.

import { type Api, ApiError } from '../lib/api/client'
import type { Ack } from '../lib/api/types/Ack'
import type { AgentsUsage } from '../lib/api/types/AgentsUsage'
import type { Attention } from '../lib/api/types/Attention'
import type { SpendReport } from '../lib/api/types/SpendReport'
import type { AnswerRequest } from '../lib/api/types/AnswerRequest'
import type { AnswerResponse } from '../lib/api/types/AnswerResponse'
import type { AskResponse } from '../lib/api/types/AskResponse'
import type { ArtifactText } from '../lib/api/types/ArtifactText'
import type { Attachment } from '../lib/api/types/Attachment'
import type { LinkPreview } from '../lib/api/types/LinkPreview'
import type { Suggestion } from '../lib/api/types/Suggestion'
import type { WritingStyle } from '../lib/api/types/WritingStyle'
import type { LifeContext } from '../lib/api/types/LifeContext'
import type { SlackStatus } from '../lib/api/types/SlackStatus'
import type { Devices } from '../lib/api/types/Devices'
import type { PushTest } from '../lib/api/types/PushTest'
import type { LinkOffer } from '../lib/api/types/LinkOffer'
import type { Card } from '../lib/api/types/Card'
import type { HistoryItem } from '../lib/api/types/HistoryItem'
import type { HistoryDetail } from '../lib/api/types/HistoryDetail'
import type { Thread } from '../lib/api/types/Thread'
import type { ThreadSummary } from '../lib/api/types/ThreadSummary'
import type { CardId } from '../lib/api/types/CardId'
import type { Brief } from '../lib/api/types/Brief'
import type { DecisionId } from '../lib/api/types/DecisionId'
import type { LeadMessage } from '../lib/api/types/LeadMessage'
import type { MessageId } from '../lib/api/types/MessageId'
import type { Notification } from '../lib/api/types/Notification'
import type { NeedsYouItem } from '../lib/api/types/NeedsYouItem'
import type { StopResponse } from '../lib/api/types/StopResponse'
import type { SlackGroup } from '../lib/api/types/SlackGroup'
import type { Person } from '../lib/api/types/Person'
import type { CardFeedback } from '../lib/api/types/CardFeedback'
import type { Learned } from '../lib/api/types/Learned'
import type { Settings } from '../lib/api/types/Settings'
import type { WorktreeInfo } from '../lib/api/types/WorktreeInfo'
import type { TaskId } from '../lib/api/types/TaskId'
import type { Adversary } from '../lib/api/types/Adversary'
import type { StreamEvent } from '../lib/api/types/StreamEvent'
import type { TaskLine } from '../lib/api/types/TaskLine'
import type { UiEvent } from '../lib/api/types/UiEvent'
import type { UiEvents } from '../lib/api/types/UiEvents'
import { type AppIcon, type DaemonInfo, type Host, type IslandHost, Listeners, type Look, type Notch, type Rect } from '../lib/host'
import type { Pose } from '../lib/icons/art'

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
  | { op: 'say'; text: string; attachments?: string[] }
  | { op: 'attach'; name: string; type: string; size: number }
  | { op: 'answer'; id: DecisionId; req: AnswerRequest }
  | { op: 'ask'; id: DecisionId; question: string }
  | { op: 'send'; id: CardId; text: string }
  | { op: 'unsend'; id: CardId }
  | { op: 'unanswer'; id: DecisionId }
  | { op: 'slack_connect'; user: string; app: string }
  | { op: 'slack_disconnect' }
  | { op: 'link_phone' }
  | { op: 'unlink_phone'; id: string }
  | { op: 'test_push'; id: string }
  | { op: 'slack_channels'; channels: string[] }
  | { op: 'follow_slack_groups'; ids: string[] }
  | { op: 'stop' }
  | { op: 'dismiss'; id: CardId; why?: string }
  | { op: 'later'; id: CardId; until: string }
  | { op: 'later_decision'; id: DecisionId; until: string }
  | { op: 'cancel_later'; key: string }
  | { op: 'act'; id: CardId; index: number }
  | { op: 'move_card'; id: CardId; project: string }
  | { op: 'move_decision'; id: DecisionId; project: string }
  | { op: 'rename_project'; from: string; to: string }
  | { op: 'set_space'; project: string; space: string }
  | { op: 'learn_style' }
  | { op: 'renew'; kind: string; profile: string }
  | { op: 'set_contexts'; contexts: LifeContext[] }
  | { op: 'set_learned'; rules: Learned[] }
  | { op: 'set_person'; person: Person }
  | { op: 'add_feedback'; about: string; said: string }
  | { op: 'address_feedback'; id: number; addressed: string | null }
  | { op: 'react'; id: CardId; emoji: string }
  | { op: 'set_settings'; settings: Settings }
  | { op: 'remove_worktree'; id: TaskId; force: boolean }
  | { op: 'danger'; id: CardId; why?: string }
  | { op: 'safe'; id: CardId }
  | { op: 'set_adversaries'; list: Adversary[] }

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

  async say(text: string, attachments: string[] = []): Promise<Ack> {
    this.calls.push(attachments.length > 0 ? { op: 'say', text, attachments } : { op: 'say', text })
    if (this.failSay) throw take(this, 'failSay')
    return { signal_id: ++this.nextSignal, text: this.sayAck }
  }

  /** Answers are held this long before they count, as the daemon does (Settings → Undo); 0: not. */
  holdMs = 0

  async answer(id: DecisionId, req: AnswerRequest): Promise<AnswerResponse> {
    this.calls.push({ op: 'answer', id, req })
    if (this.failAnswer) throw take(this, 'failAnswer')
    if (this.holdMs > 0) {
      return { decision_id: id, answer: req.answer, held_until: new Date(Date.now() + this.holdMs).toISOString() }
    }
    return { decision_id: id, answer: req.answer, signal_id: ++this.nextSignal }
  }

  async unanswer(id: DecisionId): Promise<unknown> {
    this.calls.push({ op: 'unanswer', id })
    return { id }
  }

  /** Uploads hold until released (`releaseUploads`), when set; fail with this when it's set. */
  holdUploads = false
  failAttach: unknown = null
  private held: (() => void)[] = []
  releaseUploads() {
    for (const go of this.held.splice(0)) go()
  }

  async attach(file: File): Promise<Attachment> {
    this.calls.push({ op: 'attach', name: file.name, type: file.type, size: file.size })
    if (this.holdUploads) await new Promise<void>((go) => this.held.push(go))
    if (this.failAttach) throw take(this, 'failAttach')
    const id = `a${this.calls.filter((c) => c.op === 'attach').length}`
    return { id, name: file.name, path: `/home/.pico/attachments/${id}/${file.name}`, mime: file.type, size: file.size }
  }

  async moveCard(id: CardId, project: string): Promise<Card> {
    this.calls.push({ op: 'move_card', id, project })
    const card = this.lastBrief?.cards.find((c) => c.id === id)
    if (!card) throw new ApiError(404, `no card ${id}`)
    return { ...card, project }
  }

  async moveDecision(id: DecisionId, project: string): Promise<Brief> {
    this.calls.push({ op: 'move_decision', id, project })
    return this.lastBrief ?? brief()
  }

  async renameProject(from: string, to: string): Promise<Brief> {
    this.calls.push({ op: 'rename_project', from, to })
    return this.lastBrief ?? brief()
  }

  async setSpace(project: string, space: string): Promise<Brief> {
    this.calls.push({ op: 'set_space', project, space })
    return this.lastBrief ?? brief()
  }

  lifeContexts: LifeContext[] = []

  async contexts(): Promise<LifeContext[]> {
    return this.lifeContexts
  }

  async setContexts(contexts: LifeContext[]): Promise<LifeContext[]> {
    this.calls.push({ op: 'set_contexts', contexts })
    this.lifeContexts = contexts.filter((c) => c.name.trim())
    return this.lifeContexts
  }

  /** Who's treated as adversarial. */
  adversaryList: Adversary[] = []

  async markDanger(id: CardId, why?: string): Promise<Card> {
    this.calls.push(why === undefined ? { op: 'danger', id } : { op: 'danger', id, why })
    return note(id, 'marked')
  }

  async markSafe(id: CardId): Promise<Card> {
    this.calls.push({ op: 'safe', id })
    return note(id, 'safe')
  }

  async adversaries(): Promise<Adversary[]> {
    return this.adversaryList
  }

  /** What `GET /v1/agents/usage` says. */
  usage: AgentsUsage = { agents: [] }

  async agentsUsage(): Promise<AgentsUsage> {
    return this.usage
  }

  /** What `GET /v1/spend` says. */
  spent: SpendReport = {
    since: '2026-12-01T09:00:00Z',
    total: {
      tokens: 0,
      cost_usd: 0,
      steps: 0,
      agent_ms: 0,
      user_ms: 0,
      waited_ms: 0,
      system1_tokens: 0,
      system1_cost_usd: 0,
    },
    projects: [],
    refs: [],
    tasks: [],
    cards: [],
    unowned: [],
  }
  spendDays: number[] = []

  async spend(days: number): Promise<SpendReport> {
    this.spendDays.push(days)
    return this.spent
  }

  /** Your time, as the panel reported it. */
  attended: Attention[] = []

  async attention(a: Attention): Promise<void> {
    this.attended.push(a)
  }

  async setAdversaries(list: Adversary[]): Promise<Adversary[]> {
    this.calls.push({ op: 'set_adversaries', list })
    this.adversaryList = list
    return list
  }

  /** What `GET /v1/settings` says. */
  settingsState: Settings = {
    developer: false,
    access: 'ask',
    time_zone: '',
    mac_time_zone: 'Europe/Kyiv',
    hold: { secs: 5, kinds: ['slack_reply', 'permission', 'worker_question', 'lead_question', 'silent_worker'] },
    auto_resume: true,
    reserve: { percent: 0, priority: 'P0', projects: [], contexts: [] },
    agent_projects: [],
    models: { lead: {}, workers: {} },
    models_in_use: { lead: { harness: 'claude-code', model: 'opus' }, workers: { harness: 'claude' } },
    project_setups: [],
    project_looks: [],
  }

  /** What `GET /v1/worktrees` says. */
  worktreeList: WorktreeInfo[] = []

  async worktrees(): Promise<WorktreeInfo[]> {
    return this.worktreeList
  }

  async removeWorktree(id: TaskId, force: boolean): Promise<WorktreeInfo[]> {
    this.calls.push({ op: 'remove_worktree', id, force })
    const w = this.worktreeList.find((w) => w.task_id === id)
    if (w && w.uncommitted > 0 && !force) throw new Error(`${w.uncommitted} files not committed`)
    this.worktreeList = this.worktreeList.filter((w) => w.task_id !== id)
    return this.worktreeList
  }

  async settings(): Promise<Settings> {
    return this.settingsState
  }

  async setSettings(settings: Settings): Promise<Settings> {
    this.calls.push({ op: 'set_settings', settings })
    // As the daemon: a time zone left out stays.
    this.settingsState = {
      ...settings,
      time_zone: settings.time_zone ?? this.settingsState.time_zone,
      mac_time_zone: this.settingsState.mac_time_zone,
      hold: settings.hold ?? this.settingsState.hold,
      auto_resume: settings.auto_resume ?? this.settingsState.auto_resume,
      reserve: settings.reserve ?? this.settingsState.reserve,
      agent_projects: settings.agent_projects ?? this.settingsState.agent_projects,
      models: settings.models ?? this.settingsState.models,
      models_in_use: this.settingsState.models_in_use,
      project_setups: settings.project_setups ?? this.settingsState.project_setups,
      project_looks: settings.project_looks ?? this.settingsState.project_looks,
    }
    return this.settingsState
  }

  /** What `GET /v1/people` says. */
  peopleList: Person[] = []

  async people(): Promise<Person[]> {
    return this.peopleList
  }

  async setPerson(person: Person): Promise<Person> {
    this.calls.push({ op: 'set_person', person })
    this.peopleList = this.peopleList.map((p) => (p.id === person.id ? { ...person, name: p.name } : p))
    return this.peopleList.find((p) => p.id === person.id)!
  }

  /** What `GET /v1/feedback` says (oldest first here; newest first from it). */
  feedbackList: CardFeedback[] = []

  async feedback(): Promise<CardFeedback[]> {
    return [...this.feedbackList].reverse()
  }

  async addFeedback(about: string, said: string): Promise<CardFeedback> {
    this.calls.push({ op: 'add_feedback', about, said })
    const f: CardFeedback = { id: this.feedbackList.length + 1, at: new Date(0).toISOString(), about, title: about, said }
    this.feedbackList.push(f)
    return f
  }

  async addressFeedback(id: number, addressed: string | null): Promise<CardFeedback> {
    this.calls.push({ op: 'address_feedback', id, addressed })
    const f = this.feedbackList.find((x) => x.id === id)!
    if (addressed === null) {
      delete f.addressed
      delete f.addressed_at
    } else Object.assign(f, { addressed, addressed_at: new Date(0).toISOString() })
    return f
  }

  /** What `GET /v1/learned` says. */
  rules: Learned[] = []

  async learned(): Promise<Learned[]> {
    return this.rules
  }

  async setLearned(rules: Learned[]): Promise<Learned[]> {
    this.calls.push({ op: 'set_learned', rules })
    let next = Math.max(0, ...this.rules.map((r) => r.id)) + 1
    this.rules = rules.filter((r) => r.rule.trim()).map((r) => (r.id === 0 ? { ...r, id: next++ } : r))
    return this.rules
  }

  async renewSignin(kind: string, profile: string): Promise<unknown> {
    this.calls.push({ op: 'renew', kind, profile })
    return { started: true }
  }

  writingStyle: WritingStyle | null = null

  async slackStyle(): Promise<WritingStyle | null> {
    return this.writingStyle
  }

  async learnSlackStyle(): Promise<WritingStyle> {
    this.calls.push({ op: 'learn_style' })
    this.writingStyle = { text: '- short and lowercase', messages: 120, learned_at: NOW }
    return this.writingStyle
  }

  /** What `suggest` offers, by the word typed. */
  suggestions: Record<string, Suggestion[]> = {}

  async suggest(q: string): Promise<Suggestion[]> {
    return this.suggestions[q] ?? []
  }

  /** What links are, by URL (none: no preview). */
  previews: Record<string, LinkPreview> = {}
  previewed: string[] = []

  async preview(url: string): Promise<LinkPreview | null> {
    this.previewed.push(url)
    return this.previews[url] ?? null
  }

  failAsk: unknown = null

  async ask(id: DecisionId, question: string): Promise<AskResponse> {
    this.calls.push({ op: 'ask', id, question })
    if (this.failAsk) throw take(this, 'failAsk')
    return { decision_id: id, index: this.callsOf('ask').filter((c) => c.id === id).length - 1 }
  }

  /** What files say, by path, for artifacts read from disk; an Error: reading it fails so. */
  files: Record<string, string | Error> = {}

  async artifact(id: CardId, index: number): Promise<ArtifactText> {
    // An open card's, or one put away (in history): the daemon reads either.
    const card =
      this.lastBrief?.cards.find((c) => c.id === id) ?? Object.values(this.details).find((d) => d.card?.id === id)?.card
    const a = card?.artifacts[index]
    if (!a) throw new ApiError(404, 'no such artifact')
    if (a.text) return { title: a.title, text: a.text, path: null }
    const text = a.path ? this.files[a.path] : undefined
    if (text instanceof Error) throw new ApiError(400, text.message)
    if (text === undefined) throw new ApiError(400, "that's a page: open it in the browser")
    return { title: a.title, text, path: a.path ?? null }
  }

  failSend: unknown = null

  failReact: unknown = null

  async react(id: CardId, emoji: string): Promise<Card> {
    this.calls.push({ op: 'react', id, emoji })
    if (this.failReact) throw take(this, 'failReact')
    return note(id, 'reacted')
  }

  async sendReply(id: CardId, text: string): Promise<Card> {
    this.calls.push({ op: 'send', id, text })
    if (this.failSend) throw take(this, 'failSend')
    const was = (this.lastBrief?.cards ?? []).find((c) => c.id === id) ?? note(id, 'sent')
    const at = new Date(Date.now() + 5000).toISOString()
    return { ...was, reply: was.reply ? { ...was.reply, edited: text, sends_at: at } : null }
  }

  failUnsend: unknown = null

  async unsendReply(id: CardId): Promise<Card> {
    this.calls.push({ op: 'unsend', id })
    if (this.failUnsend) throw take(this, 'failUnsend')
    const was = [...(this.lastBrief?.sending ?? []), ...(this.lastBrief?.cards ?? [])].find((c) => c.id === id) ?? note(id, 'unsent')
    return { ...was, reply: was.reply ? { ...was.reply, sends_at: undefined } : null }
  }

  /** What `GET /v1/slack` says. */
  slackState: SlackStatus = {
    configured: false,
    connected: false,
    team: null,
    user: null,
    last_event: null,
    error: null,
    channels: [],
  }
  /** Set: connecting fails with this message. */
  slackRefuses: string | null = null

  async slack(): Promise<SlackStatus> {
    return this.slackState
  }

  async slackManifest(): Promise<unknown> {
    return { display_information: { name: 'pico' }, settings: { socket_mode_enabled: true } }
  }

  async slackConnect(user: string, app: string): Promise<SlackStatus> {
    this.calls.push({ op: 'slack_connect', user, app })
    if (this.slackRefuses) throw new ApiError(400, this.slackRefuses)
    this.slackState = { ...this.slackState, configured: true, user: 'Oleks', team: 'Acme', team_id: 'T0ACME' }
    return this.slackState
  }

  async slackDisconnect(): Promise<SlackStatus> {
    this.calls.push({ op: 'slack_disconnect' })
    this.slackState = { ...this.slackState, configured: false, connected: false, user: null, team: null }
    return this.slackState
  }

  async slackChannels(channels: string[]): Promise<SlackStatus> {
    this.calls.push({ op: 'slack_channels', channels })
    this.slackState = { ...this.slackState, channels }
    return this.slackState
  }

  /** What `GET /v1/slack/groups` says; a string: it fails with that. */
  groups: SlackGroup[] | string = []

  async slackGroups(): Promise<SlackGroup[]> {
    if (typeof this.groups === 'string') throw new ApiError(502, this.groups)
    return this.groups
  }

  async followSlackGroups(ids: string[]): Promise<SlackGroup[]> {
    this.calls.push({ op: 'follow_slack_groups', ids })
    if (typeof this.groups === 'string') throw new ApiError(502, this.groups)
    this.groups = this.groups.map((g) => ({ ...g, followed: ids.includes(g.id) }))
    return this.groups
  }

  /** Phones linked, and Tailscale on this Mac (set `problem` to have it off). */
  devicesState: Devices = { tailnet: { address: '100.101.1.2', name: 'mac.example.ts.net', problem: null }, devices: [], push_keys: [] }

  async version(): Promise<string> {
    return '0.1.0-alpha.11'
  }

  async devices(): Promise<Devices> {
    return this.devicesState
  }

  async linkPhone(): Promise<LinkOffer> {
    this.calls.push({ op: 'link_phone' })
    const problem = this.devicesState.tailnet.problem
    if (problem) throw new ApiError(409, problem)
    return {
      url: 'pico://link?v=1&host=100.101.1.2&port=7517&code=abc&mac=Mac',
      qr: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><rect width="1" height="1"/></svg>',
      expires_at: new Date(Date.now() + 10 * 60_000).toISOString(),
    }
  }

  /** A phone scans the code: it shows up linked. */
  phoneLinks(name = 'Test iPhone'): void {
    const now = new Date().toISOString()
    this.devicesState = {
      ...this.devicesState,
      devices: [...this.devicesState.devices, { id: `p${this.devicesState.devices.length + 1}`, name, model: 'iPhone', linked_at: now, last_seen: now, push: null }],
    }
  }

  /** What a test notification comes back with. */
  pushTest: PushTest = { sent: true, problem: null }

  async testPush(id: string): Promise<PushTest> {
    this.calls.push({ op: 'test_push', id })
    return this.pushTest
  }

  async unlinkPhone(id: string): Promise<Devices> {
    this.calls.push({ op: 'unlink_phone', id })
    this.devicesState = { ...this.devicesState, devices: this.devicesState.devices.filter((d) => d.id !== id) }
    return this.devicesState
  }

  failDismiss: unknown = null

  async later(id: CardId, until: string): Promise<Brief> {
    this.calls.push({ op: 'later', id, until })
    return this.lastBrief ?? brief()
  }

  async laterDecision(id: DecisionId, until: string): Promise<Brief> {
    this.calls.push({ op: 'later_decision', id, until })
    return this.lastBrief ?? brief()
  }

  handled: HistoryItem[] = []

  /** What `GET /v1/history/{key}` says, by key. */
  details: Record<string, HistoryDetail> = {}

  /** What was marked opened, in order. */
  openedKeys: string[] = []
  async markOpened(key: string): Promise<void> {
    this.openedKeys.push(key)
  }

  /** Each task's steps so far, by id. */
  steps: Record<number, string[]> = {}
  async taskSteps(id: number): Promise<string[]> {
    return this.steps[id] ?? []
  }

  async historyDetail(key: string): Promise<HistoryDetail> {
    const d = this.details[key]
    if (!d) throw new ApiError(404, `${key} isn't in history`)
    return d
  }

  async history(): Promise<HistoryItem[]> {
    return this.handled
  }

  /** The threads `GET /v1/threads` lists. */
  threadList: Thread[] = []
  async threads(): Promise<ThreadSummary[]> {
    return this.threadList.map((t) => t.summary)
  }

  /** The thread any of its items' keys finds. */
  async thread(key: string): Promise<Thread> {
    const t = this.threadList.find(
      (t) => t.summary.key === key || t.entries.some((e) => 'key' in e && e.key === key) || t.entries.some((e) => e.type === 'task' && `t${e.task_id}` === key),
    )
    if (!t) throw new ApiError(404, `${key} isn't in a thread`)
    return t
  }

  async cancelLater(key: string): Promise<Brief> {
    this.calls.push({ op: 'cancel_later', key })
    return this.lastBrief ?? brief()
  }

  async dismissCard(id: CardId, why?: string): Promise<Card> {
    this.calls.push(why === undefined ? { op: 'dismiss', id } : { op: 'dismiss', id, why })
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

  /** The last brief sent. */
  lastBrief: Brief | null = null

  /** The daemon sends a brief. */
  brief(b: Partial<Brief>): void {
    this.lastBrief = brief(b)
    this.stream.push({ event: 'brief', data: this.lastBrief })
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

function take(
  api: FakeApi,
  key: 'failSay' | 'failAnswer' | 'failAsk' | 'failSend' | 'failUnsend' | 'failAttach' | 'failReact',
): unknown {
  const e = api[key]
  api[key] = null
  return e
}

/** The island's window, driven by the test: the pointer, the hotkey, focus leaving. */
export class FakeIsland implements IslandHost {
  readonly peeks = new Listeners<Notification>()
  readonly closes = new Listeners<void>()
  private readonly hovers = new Listeners<boolean>()
  private readonly opens = new Listeners<void>()
  private readonly blurs = new Listeners<void>()
  private readonly notches = new Listeners<Notch>()
  private readonly desktops = new Listeners<boolean>()
  rects: Rect[][] = []
  released = 0
  /** Times the page said it's laid out and can be shown. */
  readies = 0

  async notch(): Promise<Notch> {
    return { width: 184, height: 32, real: true }
  }
  onNotch(f: (n: Notch) => void) {
    return this.notches.add(f)
  }
  onHover(f: (over: boolean) => void) {
    return this.hovers.add(f)
  }
  onOpen(f: () => void) {
    return this.opens.add(f)
  }
  onClose(f: () => void) {
    return this.closes.add(f)
  }
  onBlur(f: () => void) {
    return this.blurs.add(f)
  }
  onPeek(f: (n: Notification) => void) {
    return this.peeks.add(f)
  }
  onDesktops(f: (up: boolean) => void) {
    return this.desktops.add(f)
  }
  hot(rects: Rect[]) {
    this.rects.push(rects)
  }
  release() {
    this.released += 1
  }
  /** Times it took the keyboard (opened by the pointer). */
  taken = 0
  take() {
    this.taken += 1
  }
  ready() {
    this.readies += 1
  }
  /** The pointer comes over the island, or leaves it. */
  point(over: boolean) {
    this.hovers.call(over)
  }
  /** The hotkey. */
  key() {
    this.opens.call()
  }
  blur() {
    this.blurs.call()
  }
  /** macOS shows the desktops (Mission Control), or stops. */
  missionControl(up: boolean) {
    this.desktops.call(up)
  }
}

export class FakeHost implements Host {
  desktop = true
  /** The Dock icons set, as SVG. */
  dockIcons: string[] = []
  setDockIcon(svg: string): void {
    this.dockIcons.push(svg)
  }
  /** Whether it's a release build, and the menu bar's poses shown. */
  isRelease = true
  async release(): Promise<boolean> {
    return this.isRelease
  }
  trayPoses: (Pose | null)[] = []
  trayPose(pose: Pose | null): void {
    this.trayPoses.push(pose)
  }
  /** The daemon as the app runs it, and what was asked of it. */
  daemonInfo: DaemonInfo | null = {
    managed: true,
    needs_approval: false,
    status: 'Running from this app',
    program: '/Applications/Pico.app/Contents/MacOS/pico',
    logs: '/Users/me/Library/Application Support/pico/logs',
  }
  readonly daemons = new Listeners<DaemonInfo>()
  daemonAsked: string[] = []
  async daemon(): Promise<DaemonInfo | null> {
    return this.daemonInfo
  }
  onDaemon(f: (d: DaemonInfo) => void): () => void {
    return this.daemons.add(f)
  }
  async restartDaemon(): Promise<boolean> {
    this.daemonAsked.push('restart')
    return true
  }
  showDaemonLogs(): void {
    this.daemonAsked.push('logs')
  }
  openLoginItems(): void {
    this.daemonAsked.push('login-items')
  }
  async installCli(): Promise<string> {
    this.daemonAsked.push('cli')
    return 'Linked /Users/me/.local/bin/pico: pico runs Pico\'s'
  }
  /** The editors "installed", and what was opened in which. */
  installedEditors = ['Zed', 'Visual Studio Code']
  openedIn: [string, string][] = []
  async editors(): Promise<string[]> {
    return this.installedEditors
  }
  async openInEditor(editor: string, path: string): Promise<void> {
    this.openedIn.push([editor, path])
  }
  hidden = 0
  island?: FakeIsland
  looks: Look[] = []
  async look(): Promise<Look> {
    return this.looks.at(-1) ?? 'panel'
  }
  setLook(look: Look) {
    this.looks.push(look)
  }
  icons: AppIcon[] = []
  async icon(): Promise<AppIcon> {
    return this.icons.at(-1) ?? 'menubar'
  }
  setIcon(icon: AppIcon) {
    this.icons.push(icon)
  }
  /** What the next capture gives (null: cancelled), and what was asked for. */
  captured: File | null = null
  captures: boolean[] = []
  async capture(video: boolean): Promise<File | null> {
    this.captures.push(video)
    return this.captured
  }
  /** Artifacts opened in a window of their own. */
  windows: string[] = []
  readWindow(cardId: number, index: number, title: string) {
    this.windows.push(`${cardId}.${index} ${title}`)
  }
  /** What opened in an app (`slack://…`); `apps` false: no app takes them. */
  appOpened: string[] = []
  apps = true
  async openApp(url: string): Promise<boolean> {
    if (!this.apps) return false
    this.appOpened.push(url)
    return true
  }
  quits = 0
  quit() {
    this.quits++
  }
  private settings: (() => void)[] = []
  onSettings(f: () => void) {
    this.settings.push(f)
    return () => {
      this.settings = this.settings.filter((g) => g !== f)
    }
  }
  /** The menu bar's Settings…. */
  menuSettings() {
    for (const f of this.settings) f()
  }
  private updateChecks: (() => void)[] = []
  onCheckUpdates(f: () => void) {
    this.updateChecks.push(f)
    return () => {
      this.updateChecks = this.updateChecks.filter((g) => g !== f)
    }
  }
  /** The menu bar's Check for Updates…. */
  menuCheckUpdates() {
    for (const f of this.updateChecks) f()
  }
  private hotkeys: (() => void)[] = []
  onHotkey(f: () => void) {
    this.hotkeys.push(f)
    return () => {
      this.hotkeys = this.hotkeys.filter((g) => g !== f)
    }
  }
  /** ⌥Space: brought up (shown), then the hotkey's own event, as the desktop app sends them. */
  hotkey() {
    this.show()
    for (const f of this.hotkeys) f()
  }
  dictations = 0
  dictate() {
    this.dictations++
  }
  counts: number[] = []
  opened: string[] = []
  token: string | null = 'token'
  private shown: (() => void)[] = []

  async connection() {
    return this.token ? { url: 'http://pico.test', token: this.token } : null
  }
  saveToken(token: string) {
    this.token = token
  }
  forgetToken() {
    this.token = null
  }
  hide() {
    this.hidden += 1
    this.island?.closes.call()
  }
  needsYou(count: number) {
    this.counts.push(count)
  }
  notified: Notification[] = []
  notify(n: Notification) {
    this.notified.push(n)
    this.island?.peeks.call(n)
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
  return { needs_you: [], cards: [], sending: [], held: [], in_progress: [], done: [], blocked: [], pending: [], answering: [], usage: [], later: [], opened: [], sources_down: [], ...b }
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
    reply: null,
    artifacts: [],
    merged: [],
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
