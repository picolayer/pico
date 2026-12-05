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
    var taken: StepTaken?
}

struct StepTaken: Codable, Hashable, Sendable {
    var taskId: Int
    var status: TaskStatus
}

struct WorkRef: Codable, Hashable, Sendable {
    var kind: String
    var provider: String
    var id: String
    var url: String?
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
}

struct CardSource: Codable, Hashable, Sendable {
    var via: String
    var url: String?
    var place: String
    var from: String?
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

    var id: Int { decisionId }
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

    var id: Int { taskId }
}

struct UsageLimit: Codable, Hashable, Sendable {
    var agent: String
    var resetsAt: Date?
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

enum NoteKind: String, Codable, Sendable {
    case idea, todo, note
}

enum NoteStatus: String, Codable, Sendable {
    case open, done, dropped
}

/// Who wrote an entry: you (your words, as you wrote them) or monism.
enum NoteBy: String, Codable, Sendable {
    case user, monism
}

enum EntryKind: String, Codable, Sendable {
    case said, note, found, event
}

/// One entry in a note. Entries are only ever added: a note's history is its entries.
struct NoteEntry: Codable, Hashable, Sendable {
    var at: Date
    var by: NoteBy
    var kind: EntryKind
    var text: String
    var via: String?
    var taskId: Int?
    @OrEmpty var links: [String] = []
}

/// An idea, a plan or a to-do of yours, kept on your Mac.
struct Note: Codable, Hashable, Sendable, Identifiable {
    var id: Int
    var kind: NoteKind
    var title: String
    var status: NoteStatus
    var dueAt: Date?
    var remindAt: Date?
    var project: String?
    @OrEmpty var entries: [NoteEntry] = []
    @OrEmpty var tasks: [Int] = []
    var createdAt: Date
    var updatedAt: Date
    var doneAt: Date?

    var isOpen: Bool { status == .open }

    /// The last thing said in it (an event isn't).
    var lastSaid: NoteEntry? { entries.last { $0.kind != .event } }

    /// That, on one line: monism's without its markdown's marks.
    var lastLine: String? {
        guard let e = lastSaid else { return nil }
        var text = e.text
        if e.by == .monism {
            for mark in ["**", "__", "`"] { text = text.replacingOccurrences(of: mark, with: "") }
        }
        return text.split(whereSeparator: \.isNewline).joined(separator: " ")
    }
}

/// Everything in front of you now. Built by a query on the Mac; never waits for the lead.
struct Brief: Codable, Hashable, Sendable {
    @OrEmpty var needsYou: [Decision] = []
    @OrEmpty var cards: [Card] = []
    @OrEmpty var inProgress: [TaskLine] = []
    @OrEmpty var done: [TaskLine] = []
    @OrEmpty var blocked: [TaskLine] = []
    @OrEmpty var pending: [Int] = []
    @OrEmpty var usage: [UsageLimit] = []
    @OrEmpty var later: [LaterItem] = []
    @OrEmpty var notes: [Note] = []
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
