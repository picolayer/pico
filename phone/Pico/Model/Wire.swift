// What the daemon sends and takes: Swift mirrors of the Rust protocol types
// (crates/protocol/src/lib.rs), only the fields the phone uses. Keys are snake_case on the wire.

import Foundation

enum Priority: String, Codable, Sendable, Comparable {
    case p0 = "P0", p1 = "P1", p2 = "P2", p3 = "P3"

    static func < (a: Priority, b: Priority) -> Bool { a.rawValue < b.rawValue }
}

enum Tone: String, Codable, Sendable {
    case info, done, alert
}

enum TaskStatus: String, Codable, Sendable {
    case starting, running, awaitingDecision = "awaiting_decision", blocked, idle, queued, done, failed, stopped

    var isOpen: Bool { ![.done, .failed, .stopped].contains(self) }
}

enum FactTone: String, Codable, Sendable {
    case ok, warn, bad
}

struct Fact: Codable, Hashable, Sendable {
    var label: String
    var value: String
    var tone: FactTone?
}

struct TreeRow: Codable, Hashable, Sendable {
    var depth: Int
    var label: String
    var note: String?
    var tone: FactTone?
}

/// What the lead shows instead of describing: a tree, or facts.
enum Visual: Codable, Hashable, Sendable {
    case tree([TreeRow])
    case facts([Fact])

    private enum Keys: String, CodingKey { case type, rows, facts }

    init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        switch try c.decode(String.self, forKey: .type) {
        case "tree": self = .tree(try c.decode([TreeRow].self, forKey: .rows))
        default: self = .facts((try? c.decode([Fact].self, forKey: .facts)) ?? [])
        }
    }

    func encode(to encoder: any Encoder) throws {
        var c = encoder.container(keyedBy: Keys.self)
        switch self {
        case .tree(let rows):
            try c.encode("tree", forKey: .type)
            try c.encode(rows, forKey: .rows)
        case .facts(let facts):
            try c.encode("facts", forKey: .type)
            try c.encode(facts, forKey: .facts)
        }
    }
}

enum CheckStatus: String, Codable, Sendable {
    case pass, fail, skip
}

struct Check: Codable, Hashable, Sendable {
    var name: String
    var status: CheckStatus
    var summary: String?
    var detail: String?
    var url: String?
    var fix: String?
}

struct NextStep: Codable, Hashable, Sendable {
    var label: String
    var detail: String?
    var instructions: String?
    var url: String?
    var after: String?
    /// Or something Pico does itself, not a worker (`merge`, `delete_branches`): started like
    /// any other step.
    var run: String?
    var taken: StepTaken?

    /// A page to open (a PR, a CI run), not something to start.
    var isLink: Bool { url != nil && instructions == nil && run == nil }
}

struct StepTaken: Codable, Hashable, Sendable {
    var taskId: Int
    var status: TaskStatus
    var at: Date?
}

/// Where a PR or issue is, as GitHub or Linear last said.
enum RefState: String, Codable, Sendable {
    case open, draft, merged, closed, done, canceled
}

struct WorkRef: Codable, Hashable, Sendable {
    var kind: String
    var provider: String
    var id: String
    var repo: String?
    var url: String?
    var state: RefState?
}

struct Artifact: Codable, Hashable, Sendable {
    var title: String
    var path: String?
    var url: String?
}

struct ReplyDraft: Codable, Hashable, Sendable {
    var via: String
    var to: String
    var place: String
    var said: String
    var draft: String
    var url: String?
    var sentAt: Date?
    /// What you sent it as (the draft, maybe changed): back in the box when you undo it, or it
    /// didn't go out.
    var edited: String?
    /// You sent it, and it goes out then: until then, Undo stops it.
    var sendsAt: Date?
    /// Why it didn't go out when you last sent it (Slack said no, or Pico stopped first).
    var failed: String?

    /// A new message in a channel, not an answer to someone's.
    var isChannelPost: Bool { to == place }
    /// It answers someone's Slack message: a reaction can answer it instead.
    var reactable: Bool { !isChannelPost && url != nil && via == "slack" }
    /// Who it goes to, as said: "Sam in #releases", "Ken" (a DM), "#general" (a new message).
    var recipient: String {
        if isChannelPost { return place }
        return place.hasSuffix("DM") ? to : "\(to) in \(place)"
    }
}

struct CardSource: Codable, Hashable, Sendable {
    var via: String
    var url: String?
    var place: String
    var from: String?
    /// Their Slack user id (`U0123`).
    var fromId: String?
    /// The conversation's id (`C0123`).
    var channel: String?
    /// Everyone else in it: who's in the group DM, who's mentioned (names, as `from`).
    var people: [String]?
}

struct MergedCard: Codable, Hashable, Sendable {
    var id: Int
    var title: String
}

/// Something put in front of you that isn't a decision.
struct Card: Codable, Hashable, Sendable, Identifiable {
    var id: Int
    var title: String
    var body: String?
    var tone: Tone
    var taskId: Int?
    var priority: Priority
    /// The message of yours it answers.
    var signalId: Int?
    @OrEmpty var links: [String] = []
    @OrEmpty var checks: [Check] = []
    @OrEmpty var facts: [Fact] = []
    @OrEmpty var actions: [NextStep] = []
    var visual: Visual?
    var project: String?
    @OrEmpty var refs: [WorkRef] = []
    var origin: String?
    var reply: ReplyDraft?
    @OrEmpty var artifacts: [Artifact] = []
    var source: CardSource?
    var space: String?
    @OrEmpty var merged: [MergedCard] = []
    /// Stays up after you act on it (the lead keeps it: it's still critical).
    @OrFalse var keep: Bool = false
    /// It looks like an attack, in a few words: it's in quarantine.
    var danger: String?
    var createdAt: Date
    var updatedAt: Date
}

struct Choice: Codable, Hashable, Sendable {
    var option: String
    var does: String
    @OrEmpty var pros: [String] = []
    @OrEmpty var cons: [String] = []
    @OrFalse var oneWay: Bool = false
}

struct Asked: Codable, Hashable, Sendable {
    var question: String
    var answer: String?
    var error: String?
    var askedAt: Date
}

struct DecisionKind: Codable, Hashable, Sendable {
    var type: String
    var tool: String?
    /// A permission request's input (the command, the file, the page).
    var input: JSONValue?

    /// What a permission request would do, in one line: `$ cargo test`, `Edit src/main.rs`, a page.
    var call: String? {
        guard type == "permission", let tool else { return nil }
        guard case .object(let fields) = input else { return tool }
        func text(_ key: String) -> String? {
            if case .string(let s) = fields[key], !s.isEmpty { s } else { nil }
        }
        if tool == "Bash", let command = text("command") { return "$ \(command)" }
        if let path = text("file_path") ?? text("path") ?? text("notebook_path") { return "\(tool) \(path)" }
        if let url = text("url") { return "\(tool) \(url)" }
        if let pattern = text("pattern") { return "\(tool) \(pattern)" }
        return tool
    }

    /// What the agent said it's for, when it said.
    var reason: String? {
        guard case .object(let fields) = input, case .string(let s) = fields["description"], !s.isEmpty else { return nil }
        return s
    }
}

/// An open decision: something only you can settle.
struct Decision: Codable, Hashable, Sendable, Identifiable {
    var decisionId: Int
    var taskId: Int?
    var taskTitle: String?
    var project: String?
    @OrEmpty var refs: [WorkRef] = []
    var kind: DecisionKind
    var priority: Priority
    var question: String
    var context: String?
    var options: [String]
    @OrEmpty var choices: [Choice] = []
    var recommendation: String?
    var recommendationReason: String?
    @OrEmpty var asked: [Asked] = []
    var source: CardSource?
    var space: String?
    var createdAt: Date
    /// Your answer, on its way: it counts at `held.at` unless you take it back.
    var held: HeldAnswer?

    var id: Int { decisionId }
}

/// An answer you gave that counts only at `at`: until then, you can take it back.
struct HeldAnswer: Codable, Hashable, Sendable {
    var answer: String
    var scope: String?
    var reason: String?
    var at: Date
}

/// What answering a decision did: counted (`signalId`), or held until `heldUntil`.
struct AnswerResponse: Decodable, Sendable {
    var decisionId: Int
    var answer: String
    var signalId: Int?
    var heldUntil: Date?
}

/// What can be held a few seconds before it counts, so you can take it back.
enum HoldKind: String, Codable, Hashable, Sendable, CaseIterable, Identifiable {
    case slackReply = "slack_reply"
    case permission
    case workerQuestion = "worker_question"
    case leadQuestion = "lead_question"
    case silentWorker = "silent_worker"
    /// What you tell Pico in the prompt: held here before it goes.
    case prompt

    var id: Self { self }

    /// As Settings says it, as on the Mac.
    var title: String {
        switch self {
        case .slackReply: String(localized: "Slack replies")
        case .permission: String(localized: "Letting work use a tool")
        case .workerQuestion: String(localized: "Questions from work")
        case .leadQuestion: String(localized: "Pico’s questions")
        case .silentWorker: String(localized: "Work gone quiet")
        case .prompt: String(localized: "What you tell Pico")
        }
    }
}

/// How long what you send or decide waits before it counts (`secs`, 0: never), and for what.
struct Hold: Codable, Hashable, Sendable {
    var secs: Int
    var kinds: [HoldKind]

    static let standard = Hold(secs: 5, kinds: HoldKind.allCases)
}

struct TaskLine: Codable, Hashable, Sendable, Identifiable {
    var taskId: Int
    var title: String
    var status: TaskStatus
    var summary: String?
    var repo: String
    var lastActivityAt: Date
    var proof: String?
    @OrFalse var unverified: Bool = false
    var blocker: String?
    /// The message of yours that started it.
    var signalId: Int?
    /// The situation it's part of: tasks in the same one are a thread (one started from
    /// another's card, a follow-up).
    var situationId: Int? = nil
    /// When it started, for how long it's been at it.
    var startedAt: Date? = nil
    /// Its own branch, when it works in a worktree.
    var branch: String? = nil

    var id: Int { taskId }
}

struct UsageLimit: Codable, Hashable, Sendable {
    var agent: String
    var resetsAt: Date?
    var since: Date?
    var message: String
    @OrEmpty var queued: [Int] = []
}

struct LaterItem: Codable, Hashable, Sendable, Identifiable {
    var key: String
    var title: String
    var at: Date?
    var waitingFor: String?

    var id: String { key }
}

/// Everything in front of you now. Built by a query on the Mac; never waits for the lead.
struct Brief: Codable, Hashable, Sendable {
    @OrEmpty var needsYou: [Decision] = []
    @OrEmpty var cards: [Card] = []
    /// Replies you sent that haven't gone out yet: Undo stops them.
    @OrEmpty var sending: [Card] = []
    /// Decisions you answered whose answer is held: taking it back brings them back.
    @OrEmpty var held: [Decision] = []
    @OrEmpty var inProgress: [TaskLine] = []
    @OrEmpty var done: [TaskLine] = []
    @OrEmpty var blocked: [TaskLine] = []
    @OrEmpty var pending: [Int] = []
    /// Quick questions being answered right now, beside the lead.
    @OrEmpty var answering: [Int] = []
    @OrEmpty var usage: [UsageLimit] = []
    @OrEmpty var later: [LaterItem] = []
    /// Which of the cards and decisions up you've opened, on any device (`c5`, `d12`).
    @OrEmpty var opened: [String] = []
    /// Sources Pico can't reach now (Slack signed out): so an empty list means nothing's waiting.
    @OrEmpty var sourcesDown: [SourceDown] = []
}

/// A source Pico can't reach, and why.
struct SourceDown: Codable, Hashable, Sendable {
    var source: String
    var problem: String
}

/// Something the lead said to you.
struct LeadMessage: Codable, Hashable, Sendable, Identifiable {
    var id: Int
    var text: String
    var createdAt: Date
    var signalId: Int?
    var replyTo: String?
    var visual: Visual?
}

struct Messages: Codable, Sendable {
    var messages: [LeadMessage]
}

enum ActivityKind: String, Codable, Sendable {
    case thinking, reading, searching, handingOff = "handing_off", carding, asking, retrying
}

/// What the lead is doing now.
struct LeadActivity: Codable, Hashable, Sendable {
    var signalId: Int
    var kind: ActivityKind
    var detail: String?
    var since: Date
}

struct HistoryItem: Codable, Hashable, Sendable, Identifiable {
    var key: String
    var title: String
    var project: String?
    var outcome: String
    var at: Date

    var id: String { key }
}

struct Ack: Codable, Sendable {
    var signalId: Int
    var text: String
}

struct ArtifactText: Codable, Sendable {
    var title: String
    var text: String
    var path: String?
}

struct LinkResponse: Codable, Sendable {
    var deviceId: String
    var token: String
    var mac: String
}

struct ErrorBody: Codable, Sendable {
    var error: String
}


// MARK: - Settings, usage and the rest of the API

/// How much work may do without asking you (the shield by the prompt). Reading is always fine.
enum Access: String, Codable, Sendable, CaseIterable, Identifiable {
    case ask, edits, lead, full

    var id: Self { self }
}

/// What the Mac keeps of Settings (`/v1/settings`).
struct PicoSettings: Codable, Hashable, Sendable {
    var developer: Bool
    var access: Access
    /// The time zone Pico and its workers tell and read times in (`Europe/Kyiv`); empty: the
    /// Mac's. Left out (nil) of a change, it stays; nil from an older Mac that has none.
    var timeZone: String?
    /// The Mac's own zone, which an empty `timeZone` follows.
    var macTimeZone: String?
    /// How long what you send or decide waits, to take back, and for what. Left out (nil) of a
    /// change, it stays; nil from an older Mac.
    var hold: Hold?
    /// Work that waited for usage resumes on its own when usage is back; off, it waits for you
    /// to resume it from its card. Left out (nil) of a change, it stays; nil from an older Mac,
    /// which always resumes it.
    var autoResume: Bool?
    /// Usage kept back for critical work. Left out (nil) of a change, it stays; nil from an
    /// older Mac, which keeps none.
    var reserve: Reserve?
    /// Agents kept to some projects (one not listed takes any). Left out (nil) of a change, it
    /// stays; nil from an older Mac.
    var agentProjects: [AgentProjects]?
    /// What the lead and its workers run on. Left out (nil) of a change, it stays; nil from an
    /// older Mac, which goes by its config.
    var models: Models?
    /// What they run on now, the defaults worked out (the lead's harness `claude-code`, `api` or
    /// `offline`; an effort left out is the harness's own). Only read; nil when not known.
    var modelsInUse: Models?
    /// How each project's worktrees are made (Settings → Projects). Left out (nil) of a change,
    /// it stays; nil from an older Mac, which makes none.
    var projectSetups: [ProjectSetup]?
    /// Each project's colour and icon (Settings → Projects). Left out (nil) of a change, it
    /// stays; nil from an older Mac, which keeps none.
    var projectLooks: [ProjectLook]?
}

/// How work in a project gets its worktree (Settings → Projects): whether it gets one, files to
/// copy into it from your checkout, and a script that readies it.
struct ProjectSetup: Codable, Hashable, Sendable {
    /// The project, by its folder's name or the name you call it.
    var project: String
    /// Work gets a worktree of its own; off, it runs in your checkout.
    var worktrees = true
    /// Files git doesn't have, copied from your checkout into each new worktree (`.env`).
    var copy: [String] = []
    /// A shell script run in each new worktree before its worker starts (`bun install`).
    var script = ""
    /// How finished work's branch goes back.
    var landing = Landing.auto
}

extension ProjectSetup {
    /// What an older Mac leaves out is the default.
    init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        project = try c.decode(String.self, forKey: .project)
        worktrees = try c.decodeIfPresent(Bool.self, forKey: .worktrees) ?? true
        copy = try c.decodeIfPresent([String].self, forKey: .copy) ?? []
        script = try c.decodeIfPresent(String.self, forKey: .script) ?? ""
        landing = (try? c.decodeIfPresent(Landing.self, forKey: .landing)) ?? .auto
    }
}

/// How a finished worktree's branch goes back into the project.
enum Landing: String, Codable, Hashable, Sendable, CaseIterable {
    case auto, pr, merge, mergePush = "merge_push", keep

    /// One the Mac knows and this iPhone doesn't: Automatic.
    init(from decoder: any Decoder) throws {
        self = Landing(rawValue: try decoder.singleValueContainer().decode(String.self)) ?? .auto
    }

    var label: LocalizedStringResource {
        switch self {
        case .auto: "Automatic"
        case .pr: "Pull request"
        case .merge: "Merge"
        case .mergePush: "Merge and push"
        case .keep: "Keep the branch"
        }
    }

    var detail: LocalizedStringResource {
        switch self {
        case .auto: "A pull request on GitHub, else Merge"
        case .pr: "The worker pushes its branch and opens one"
        case .merge: "Its card offers Merge into main"
        case .mergePush: "Merge into main, then push it"
        case .keep: "For you to merge yourself"
        }
    }
}

/// A task's own git worktree: a checkout of its project on a branch of its own.
struct Worktree: Codable, Hashable, Sendable {
    /// Your checkout it was made from.
    var repo: String
    var path: String
    /// Where the worker runs.
    var dir: String
    /// Its own branch (`pico/t84-fix-the-login`).
    var branch: String
    /// What the branch was made from (`main`).
    var base: String
}

/// A worktree Pico made for work, as it is on disk now (`/v1/worktrees`).
struct WorktreeInfo: Codable, Hashable, Sendable, Identifiable {
    var taskId: Int
    var title: String
    var status: TaskStatus
    var project: String
    var worktree: Worktree
    /// It's still on disk (one tidied away is made again if its work continues).
    var exists: Bool
    /// Files changed and not committed.
    var uncommitted: Int
    /// Commits on its branch that its base doesn't have.
    var ahead: Int

    var id: Int { taskId }
}

/// How hard a model thinks: more is slower and uses more.
enum Effort: String, Codable, Hashable, Sendable, CaseIterable {
    case low, medium, high, xhigh, max

    var label: LocalizedStringResource {
        switch self {
        case .low: "Low"
        case .medium: "Medium"
        case .high: "High"
        case .xhigh: "Extra High"
        case .max: "Max"
        }
    }
}

/// What the lead, or its workers, run on; each unset is the default (the Mac's config, else the
/// harness's own). For the lead, the harness is `claude-code` or `api`; for workers, the agent
/// new work goes to.
struct ModelChoice: Codable, Hashable, Sendable {
    var harness: String?
    var model: String?
    var effort: Effort?
}

/// What the lead and its workers run on (Settings → Agents).
struct Models: Codable, Hashable, Sendable {
    var lead = ModelChoice()
    var workers = ModelChoice()
}

/// Usage kept back for what matters: once an agent has used all but `percent` of either plan
/// window, only critical work runs on it: situations at `priority` or more urgent, or work in
/// one of `projects` or `contexts`.
struct Reserve: Codable, Hashable, Sendable {
    var percent: Int
    var priority: Priority
    var projects: [String]
    var contexts: [String]

    static let none = Reserve(percent: 0, priority: .p0, projects: [], contexts: [])
}

/// The projects an agent works on, and only those.
struct AgentProjects: Codable, Hashable, Sendable {
    var agent: String
    var projects: [String]
}

/// A window of an agent's plan: how much of it is used (0 to 1, past 1 over the cap).
struct PlanWindow: Codable, Hashable, Sendable {
    var used: Double
    var resetsAt: Date?
}

/// What Pico used of an agent over a period.
struct Spent: Codable, Hashable, Sendable {
    var steps: Int
    var tokens: Int
    var cachedTokens: Int
    var costUsd: Double
}

/// An agent account's usage: its plan's windows, and what Pico used of it.
struct AgentUsage: Codable, Hashable, Sendable, Identifiable {
    var name: String
    var kind: String
    var account: String?
    var fiveHour: PlanWindow?
    var sevenDay: PlanWindow?
    var sevenDayOverage: PlanWindow?
    var seenAt: Date?
    var day: Spent
    var week: Spent
    var limit: UsageLimit?

    var id: String { name }
    /// The tighter of its windows (what's left is what this leaves).
    var used: Double { max(fiveHour?.used ?? 0, sevenDay?.used ?? 0) }
}

struct AgentsUsage: Codable, Hashable, Sendable {
    var agents: [AgentUsage]

    /// The Claude account Pico works on now: the first with usage and a plan it has reported.
    var working: AgentUsage? {
        agents.first { $0.kind == "claude" && $0.limit == nil && ($0.fiveHour != nil || $0.sevenDay != nil) }
    }

    /// How much is left of the account Pico works on, in percent; nil when none has said.
    var percentLeft: Int? {
        working.map { max(0, Int((1 - $0.used) * 100 + 0.5)) }
    }

    /// Every Claude account is out of usage.
    var allOut: Bool {
        let claude = agents.filter { $0.kind == "claude" }
        return !claude.isEmpty && claude.allSatisfy { $0.limit != nil }
    }

    /// When it's all used, when it's back: the first account out to come back, or, when the one
    /// Pico works on is full, its full windows' last reset. Nil while there's usage left.
    var backAt: Date? {
        if allOut { return agents.compactMap { $0.kind == "claude" ? $0.limit?.resetsAt : nil }.min() }
        guard let working, percentLeft == 0 else { return nil }
        return [working.fiveHour, working.sevenDay].compactMap { w in w.flatMap { $0.used >= 0.995 ? $0.resetsAt : nil } }.max()
    }

    /// How long until `at`: "2d 3h", "2h 10m", "45m", "1m" (never "0m": it's about to), as on the Mac.
    nonisolated static func until(_ at: Date, now: Date = .now) -> String {
        let minutes = max(1, Int((at.timeIntervalSince(now) / 60).rounded(.up)))
        if minutes < 60 { return "\(minutes)m" }
        let hours = minutes / 60
        if hours < 24 { return "\(hours)h \(String(format: "%02d", minutes % 60))m" }
        return "\(hours / 24)d \(hours % 24)h"
    }
}

/// Where the tokens and the time went over a period (`GET /v1/spend`): per project, PR or issue,
/// task and card.
struct SpendReport: Codable, Hashable, Sendable {
    var since: Date
    var total: Spend
    var projects: [SpendItem]
    var refs: [SpendItem]
    var tasks: [SpendItem]
    var cards: [SpendItem]
    /// What went under "(no project)", by what started it (a Slack channel, your messages...).
    var unowned: [SpendItem]?
}

/// What something cost: tokens and money, the agents' time and yours.
struct Spend: Codable, Hashable, Sendable {
    var tokens: Int
    var costUsd: Double
    var steps: Int
    var agentMs: Int
    var userMs: Int
    var waitedMs: Int
    /// What a System-1 model (a fast classifier) could have done: steps that only picked or sorted.
    var system1Tokens: Int
    var system1CostUsd: Double

    /// Of the tokens, what a System-1 model could have done, in percent.
    var system1Percent: Int {
        tokens == 0 ? 0 : Int((Double(system1Tokens) / Double(tokens) * 100).rounded())
    }
}

/// One project, PR, issue, task or card, and what it cost.
struct SpendItem: Codable, Hashable, Sendable, Identifiable {
    var kind: String
    var id: String
    var title: String
    var url: String?
    var taskId: Int?
    var cardId: Int?
    var spend: Spend
    /// For a task: why it cost what it did.
    var why: SpendWhy?
}

/// What a task's agents did, to see why it cost what it did.
struct SpendWhy: Codable, Hashable, Sendable {
    var turns: Int
    var toolCalls: Int
    var subagents: Int
    var searches: Int
    var web: Int
    var reads: Int
    var rereads: Int
    var reruns: Int
    var edits: Int
    var errors: Int
    /// The above in a few words, the likeliest reasons first.
    var signs: [String]
}

/// A decision as it was decided.
struct DecisionDetail: Codable, Hashable, Sendable {
    var question: String
    var context: String?
    var options: [String]
    @OrEmpty var choices: [Choice] = []
    var recommendation: String?
    @OrEmpty var asked: [Asked] = []
    var answer: String?
    var answeredAt: Date?
}

/// One thing from history, in full: the card or decision as it went, and what its work did.
struct HistoryDetail: Codable, Hashable, Sendable {
    var item: HistoryItem
    var card: Card?
    var decision: DecisionDetail?
    var taskId: Int?
    @OrEmpty var steps: [String] = []
}

enum SuggestionKind: String, Codable, Sendable {
    case person, path, project, channel
}

/// A completion for what you're typing (`/v1/suggest?q=`).
struct Suggestion: Codable, Hashable, Sendable, Identifiable {
    var kind: SuggestionKind
    var label: String
    var detail: String?
    var value: String
    var avatar: String?

    var id: String { "\(kind.rawValue):\(value)" }
}

/// What a link is: its page's title, its site's name and icon (a `data:` URL).
struct LinkPreview: Codable, Hashable, Sendable {
    var url: String
    var title: String?
    var site: String
    var icon: String?
}

/// A file you attached, kept on the Mac for the lead and its work to read.
struct Attachment: Codable, Hashable, Sendable, Identifiable {
    var id: String
    var name: String
    var path: String
    var mime: String
    var size: Int
}

/// Something Pico learned about how you want things, or how your team works.
struct Learned: Codable, Hashable, Sendable, Identifiable {
    var id: Int
    var rule: String
    var team: Bool
    var learnedAt: Date
    var from: String?
}

/// A part of your life kept apart from the others (work, personal).
struct LifeContext: Codable, Hashable, Sendable {
    var name: String
    var about: String
}

enum AdversaryKind: String, Codable, Sendable {
    case slackUser = "slack_user", slackChannel = "slack_channel"
}

/// A source treated as adversarial: everything from it goes to quarantine.
struct Adversary: Codable, Hashable, Sendable, Identifiable {
    var kind: AdversaryKind
    var id: String
    var name: String
    var since: Date
}

/// Whether Slack is connected, and as whom.
struct SlackStatus: Codable, Hashable, Sendable {
    var configured: Bool
    var connected: Bool
    var team: String?
    var teamId: String?
    var user: String?
    var lastEvent: Date?
    var error: String?
    @OrEmpty var channels: [String] = []
}

/// A Slack user group (`@infrastructure-team`).
struct SlackGroup: Codable, Hashable, Sendable, Identifiable {
    var id: String
    var handle: String
    var name: String
    var mine: Bool
    var followed: Bool
}

/// How you write, learned from your own Slack messages: drafts follow it.
struct WritingStyle: Codable, Hashable, Sendable {
    var text: String
    var messages: Int
    var learnedAt: Date
}

/// `/v1/health`: whether Pico answers, and its version.
struct Health: Codable, Sendable {
    var ok: Bool
    var version: String
}

// MARK: - Coding

/// A list the daemon may leave out: empty when it does.
@propertyWrapper
struct OrEmpty<Value: RangeReplaceableCollection & Codable & Hashable & Sendable>: Codable, Hashable, Sendable {
    var wrappedValue: Value

    init(wrappedValue: Value = Value()) {
        self.wrappedValue = wrappedValue
    }

    init(from decoder: any Decoder) throws {
        wrappedValue = try decoder.singleValueContainer().decode(Value.self)
    }

    func encode(to encoder: any Encoder) throws {
        var c = encoder.singleValueContainer()
        try c.encode(wrappedValue)
    }
}

/// A flag the daemon may leave out: false when it does.
@propertyWrapper
struct OrFalse: Codable, Hashable, Sendable {
    var wrappedValue: Bool

    init(wrappedValue: Bool = false) {
        self.wrappedValue = wrappedValue
    }

    init(from decoder: any Decoder) throws {
        wrappedValue = try decoder.singleValueContainer().decode(Bool.self)
    }

    func encode(to encoder: any Encoder) throws {
        var c = encoder.singleValueContainer()
        try c.encode(wrappedValue)
    }
}

extension KeyedDecodingContainer {
    func decode<V>(_ type: OrEmpty<V>.Type, forKey key: Key) throws -> OrEmpty<V> {
        try decodeIfPresent(type, forKey: key) ?? OrEmpty()
    }

    func decode(_ type: OrFalse.Type, forKey key: Key) throws -> OrFalse {
        try decodeIfPresent(type, forKey: key) ?? OrFalse()
    }
}

enum Wire {
    static let decoder: JSONDecoder = {
        let d = JSONDecoder()
        d.keyDecodingStrategy = .convertFromSnakeCase
        d.dateDecodingStrategy = .custom { decoder in
            let text = try decoder.singleValueContainer().decode(String.self)
            guard let date = parseDate(text) else {
                throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: "not a time: \(text)"))
            }
            return date
        }
        return d
    }()

    static let encoder: JSONEncoder = {
        let e = JSONEncoder()
        e.keyEncodingStrategy = .convertToSnakeCase
        e.dateEncodingStrategy = .iso8601
        return e
    }()

    /// RFC 3339 as chrono writes it: `2026-12-04T03:17:18.123456789Z`, any number of fraction
    /// digits (or none), `Z` or an offset.
    static func parseDate(_ text: String) -> Date? {
        var base = text
        var fraction = 0.0
        if let dot = text.firstIndex(of: ".") {
            let rest = text[text.index(after: dot)...]
            let digits = rest.prefix(while: \.isNumber)
            fraction = Double("0." + digits) ?? 0
            base = String(text[..<dot]) + rest.dropFirst(digits.count)
        }
        guard let date = try? Date(base, strategy: .iso8601) else { return nil }
        return date.addingTimeInterval(fraction)
    }
}

extension HoldKind {
    /// The kind of hold an answer to a decision of `kind` takes.
    static func of(_ kind: DecisionKind) -> HoldKind {
        HoldKind(rawValue: kind.type) ?? .leadQuestion
    }
}

/// Something you sent or decided, on its way: it counts at `at` unless you take it back.
enum Going: Hashable, Sendable, Identifiable {
    case reply(Card)
    case answer(Decision)

    var id: String {
        switch self {
        case .reply(let c): "c\(c.id)"
        case .answer(let d): "d\(d.decisionId)"
        }
    }

    var at: Date {
        switch self {
        case .reply(let c): c.reply?.sendsAt ?? .distantPast
        case .answer(let d): d.held?.at ?? .distantPast
        }
    }

    /// "Sent to Anna in #eng", "Chose “Allow”": what its line says, as on the Mac.
    var what: String {
        switch self {
        case .reply(let card): String(localized: "Sent to \(card.reply?.recipient ?? card.title)")
        case .answer(let d): String(localized: "Chose “\(d.held?.answer ?? "")”")
        }
    }

    /// "4 s" until it counts; "…" once it's due.
    func left(at now: Date) -> String {
        let left = Int(at.timeIntervalSince(now).rounded(.up))
        return left > 0 ? String(localized: "\(left) s") : "…"
    }
}
