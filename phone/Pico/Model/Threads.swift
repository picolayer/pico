// Threads (`GET /v1/threads`): everything about one thing, from what started it (you asking, a
// Slack message) through the work, the cards and how you answered them. The Now and Threads
// layout lists them; a card's page shows what came before it in its thread.

import Foundation

/// Where a thread is: something in it needs you, work in it is going, or it's done.
enum ThreadState: String, Codable, Hashable, Sendable {
    case needsYou = "needs_you", working, done
}

/// Who started it: you, someone in Slack, or Pico on its own.
enum ThreadFrom: String, Codable, Hashable, Sendable {
    case you, slack, pico
}

/// One thread in the list.
struct ThreadSummary: Codable, Hashable, Sendable, Identifiable {
    /// Its first item's key (`c5`, `d12`, `t9`, `m871`): any of its items' keys finds it.
    var key: String
    var title: String
    var project: String?
    var state: ThreadState
    var from: ThreadFrom
    /// Who started it, when it wasn't you (the Slack sender).
    var with: String?
    /// What happened last, in a line.
    var latest: String
    var startedAt: Date
    var updatedAt: Date
    /// The cards and decisions in it that are up now (`c5`, `d12`).
    @OrEmpty var open: [String] = []
    /// The work in it.
    @OrEmpty var tasks: [Int] = []

    var id: String { key }
}

/// Something in a thread, in the order it happened.
enum ThreadEntry: Codable, Hashable, Sendable {
    /// What you said to Pico.
    case you(key: String, at: Date, text: String)
    /// What Pico said back.
    case pico(at: Date, text: String)
    /// A Slack message: who, where, what, and a link to it.
    case slack(key: String, at: Date, from: String, place: String, text: String, url: String?)
    /// Work: how it's going, and its latest.
    case task(at: Date, taskId: Int, title: String, status: TaskStatus, summary: String?)
    /// A card or decision (`c5`, `d12`): what became of it, or nil while it's up.
    case card(key: String, at: Date, title: String, outcome: String?)
    /// Anything else worth a line.
    case note(at: Date, text: String)

    private enum Keys: String, CodingKey {
        case type, key, at, text, from, place, url, taskId, title, status, summary, outcome
    }

    init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        let at = try c.decode(Date.self, forKey: .at)
        switch try c.decode(String.self, forKey: .type) {
        case "you": self = .you(key: try c.decode(String.self, forKey: .key), at: at, text: try c.decode(String.self, forKey: .text))
        case "pico": self = .pico(at: at, text: try c.decode(String.self, forKey: .text))
        case "slack":
            self = .slack(key: try c.decode(String.self, forKey: .key), at: at, from: try c.decode(String.self, forKey: .from),
                          place: try c.decode(String.self, forKey: .place), text: try c.decode(String.self, forKey: .text),
                          url: try c.decodeIfPresent(String.self, forKey: .url))
        case "task":
            self = .task(at: at, taskId: try c.decode(Int.self, forKey: .taskId), title: try c.decode(String.self, forKey: .title),
                         status: try c.decode(TaskStatus.self, forKey: .status), summary: try c.decodeIfPresent(String.self, forKey: .summary))
        case "card":
            self = .card(key: try c.decode(String.self, forKey: .key), at: at, title: try c.decode(String.self, forKey: .title),
                         outcome: try c.decodeIfPresent(String.self, forKey: .outcome))
        // A kind this build doesn't know yet: a line of its own, not a thread that won't open.
        default: self = .note(at: at, text: (try? c.decode(String.self, forKey: .text)) ?? "")
        }
    }

    func encode(to encoder: any Encoder) throws {
        var c = encoder.container(keyedBy: Keys.self)
        try c.encode(at, forKey: .at)
        switch self {
        case .you(let key, _, let text):
            try c.encode("you", forKey: .type)
            try c.encode(key, forKey: .key)
            try c.encode(text, forKey: .text)
        case .pico(_, let text):
            try c.encode("pico", forKey: .type)
            try c.encode(text, forKey: .text)
        case .slack(let key, _, let from, let place, let text, let url):
            try c.encode("slack", forKey: .type)
            try c.encode(key, forKey: .key)
            try c.encode(from, forKey: .from)
            try c.encode(place, forKey: .place)
            try c.encode(text, forKey: .text)
            try c.encode(url, forKey: .url)
        case .task(_, let taskId, let title, let status, let summary):
            try c.encode("task", forKey: .type)
            try c.encode(taskId, forKey: .taskId)
            try c.encode(title, forKey: .title)
            try c.encode(status, forKey: .status)
            try c.encode(summary, forKey: .summary)
        case .card(let key, _, let title, let outcome):
            try c.encode("card", forKey: .type)
            try c.encode(key, forKey: .key)
            try c.encode(title, forKey: .title)
            try c.encode(outcome, forKey: .outcome)
        case .note(_, let text):
            try c.encode("note", forKey: .type)
            try c.encode(text, forKey: .text)
        }
    }

    var at: Date {
        switch self {
        case .you(_, let at, _), .pico(let at, _), .slack(_, let at, _, _, _, _), .task(let at, _, _, _, _),
             .card(_, let at, _, _), .note(let at, _): at
        }
    }

    /// The item it is, by its key (`m871`, `c5`, `d12`, `t9`); nil for what has none.
    var key: String? {
        switch self {
        case .you(let key, _, _), .slack(let key, _, _, _, _, _), .card(let key, _, _, _): key
        case .task(_, let id, _, _, _): "t\(id)"
        case .pico, .note: nil
        }
    }
}

/// A thread, whole (`GET /v1/threads/{key}`).
struct PicoThread: Codable, Hashable, Sendable {
    var summary: ThreadSummary
    var entries: [ThreadEntry]

    /// What came before `key` in it, oldest first: empty when it's first, or not in it.
    func earlier(than key: String) -> [ThreadEntry] {
        guard let i = entries.firstIndex(where: { $0.key == key }) else { return [] }
        return Array(entries[..<i])
    }

    /// Whether `key` is one of its items.
    func has(_ key: String) -> Bool {
        summary.key == key || entries.contains { $0.key == key }
    }
}

/// The Threads list's filter: which threads it shows.
enum ThreadFilter: String, CaseIterable, Identifiable, Sendable {
    case all, needsYou, working, done, fromMe, fromOthers

    var id: Self { self }

    var title: LocalizedStringResource {
        switch self {
        case .all: "All"
        case .needsYou: "Needs you"
        case .working: "Working"
        case .done: "Done"
        case .fromMe: "From me"
        case .fromOthers: "From others"
        }
    }

    func lets(_ thread: ThreadSummary) -> Bool {
        switch self {
        case .all: true
        case .needsYou: thread.state == .needsYou
        case .working: thread.state == .working
        case .done: thread.state == .done
        case .fromMe: thread.from == .you
        case .fromOthers: thread.from == .slack
        }
    }
}

extension ThreadSummary {
    /// The threads `filter` lets through with every word of `query` in their title or latest
    /// line, newest activity first.
    static func matching(_ query: String, filter: ThreadFilter, in threads: [ThreadSummary]) -> [ThreadSummary] {
        let words = query.lowercased().split(whereSeparator: \.isWhitespace)
        return threads.filter { thread in
            guard filter.lets(thread) else { return false }
            let text = "\(thread.title) \(thread.latest)".lowercased()
            return words.allSatisfy { text.contains($0) }
        }
        .sorted { $0.updatedAt > $1.updatedAt }
    }
}

extension AppModel {
    func loadThreads() async {
        if sample {
            threads = PicoThread.samples.map(\.summary)
            return
        }
        guard let daemon else { return }
        do {
            threads = try await daemon.get("v1/threads?limit=200", as: [ThreadSummary].self)
        } catch {
            problem = error.localizedDescription
        }
    }

    /// The thread `key` (any of its items: `c5`, `d12`, `t9`, `m871`) is in; nil when it's in
    /// none (the Mac says 404).
    func thread(_ key: String) async throws -> PicoThread? {
        if sample { return PicoThread.samples.first { $0.has(key) } }
        guard let daemon else { throw DaemonError(message: String(localized: "Not connected to your Mac.")) }
        do {
            return try await daemon.get("v1/threads/\(key.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? key)", as: PicoThread.self)
        } catch let error as DaemonError where error.status == 404 {
            return nil
        }
    }
}

// MARK: - Made up, for previews and tests

extension PicoThread {
    static var samples: [PicoThread] {
        let now = Date.now
        func ago(_ s: TimeInterval) -> Date { now.addingTimeInterval(-s) }
        return [
            // You asked; Pico answered, started work, put a card up, and the work asks to read logs.
            PicoThread(
                summary: ThreadSummary(key: "m1", title: "Why is checkout failing?", project: "production", state: .needsYou, from: .you,
                                       latest: "Let the worker read the cart service's logs?", startedAt: ago(700), updatedAt: ago(200),
                                       open: ["c3", "d13"], tasks: [32]),
                entries: [
                    .you(key: "m1", at: ago(700), text: "Why is checkout failing?"),
                    .pico(at: ago(650), text: "It's the **14:02 deploy**: the new cart service times out under load."),
                    .card(key: "c3", at: ago(600), title: "Error rate up on checkout", outcome: nil),
                    .task(at: ago(590), taskId: 32, title: "Write up the incident timeline", status: .running, summary: "Reading the deploy log"),
                    .card(key: "d13", at: ago(200), title: "Let the worker read the cart service's logs?", outcome: nil),
                ]
            ),
            // Sam in Slack: a decision you made, then a card to reply to.
            PicoThread(
                summary: ThreadSummary(key: "s1", title: "Friday's deploy", project: "storefront", state: .needsYou, from: .slack, with: "Sam",
                                       latest: "Reply to Sam about the deploy window", startedAt: ago(6000), updatedAt: ago(1800),
                                       open: ["c5"]),
                entries: [
                    .slack(key: "s1", at: ago(6000), from: "Sam", place: "#releases", text: "Can we get the release PR in before Friday?", url: "https://example.slack.com/archives/C1/p0"),
                    .card(key: "d9", at: ago(5400), title: "Squash or merge the release PR?", outcome: "Chose “squash”"),
                    .note(at: ago(5300), text: "The release PR was merged."),
                    .slack(key: "s2", at: ago(1900), from: "Sam", place: "#releases", text: "Does Friday 4pm still work for the deploy?", url: "https://example.slack.com/archives/C1/p1"),
                    .card(key: "c5", at: ago(1800), title: "Reply to Sam about the deploy window", outcome: nil),
                ]
            ),
            PicoThread(
                summary: ThreadSummary(key: "t31", title: "Fix the flaky checkout test", project: "storefront", state: .needsYou, from: .pico,
                                       latest: "Retry the flaky test, or skip it for this release?", startedAt: ago(1000), updatedAt: ago(900),
                                       open: ["d12"], tasks: [31]),
                entries: [
                    .task(at: ago(1000), taskId: 31, title: "Fix the flaky checkout test", status: .awaitingDecision, summary: "Found the race in the cart fixture"),
                    .card(key: "d12", at: ago(900), title: "Retry the flaky test, or skip it for this release?", outcome: nil),
                ]
            ),
            PicoThread(
                summary: ThreadSummary(key: "t29", title: "Rotate the staging keys", project: "ops", state: .working, from: .pico,
                                       latest: "Needs access to the staging vault", startedAt: ago(7000), updatedAt: ago(5400), tasks: [29]),
                entries: [
                    .pico(at: ago(7000), text: "The staging keys are 90 days old: rotating them."),
                    .task(at: ago(5400), taskId: 29, title: "Rotate the staging keys", status: .blocked, summary: "Needs access to the staging vault"),
                ]
            ),
            PicoThread(
                summary: ThreadSummary(key: "m0", title: "Bump tokio and serde", project: "pico", state: .done, from: .you,
                                       latest: "Bumped tokio to 1.54", startedAt: ago(9000), updatedAt: ago(1200), tasks: [30]),
                entries: [
                    .you(key: "m0", at: ago(9000), text: "Bump tokio and serde"),
                    .task(at: ago(8000), taskId: 30, title: "Bump serde", status: .done, summary: "Bumped to 1.0.229; tests pass"),
                    .card(key: "c1", at: ago(1200), title: "Bumped tokio to 1.54", outcome: "Done"),
                ]
            ),
            PicoThread(
                summary: ThreadSummary(key: "s0", title: "The offsite on the 12th", state: .done, from: .slack, with: "Ana",
                                       latest: "Sent to Ana", startedAt: ago(93000), updatedAt: ago(90000)),
                entries: [
                    .slack(key: "s0", at: ago(93000), from: "Ana", place: "DM", text: "Can you make the offsite on the 12th?", url: "https://example.slack.com/archives/D2/p3"),
                    .card(key: "c0", at: ago(90000), title: "Reply to Ana about the offsite", outcome: "Sent to Ana"),
                ]
            ),
        ]
    }
}
