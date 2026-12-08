// Your time, as the iPhone sees it (`POST /v1/attention`), as on the Mac (`ui/src/lib/attention.ts`),
// so Settings → Usage can say what each project, task and card took of yours as well as the
// agents'. Two kinds:
// - reading: a card's detail open while the app is in front, up to `readMax` at a time;
// - writing: the time between keystrokes in the prompt (a pause longer than `typingGap` isn't
//   writing), counted when what you wrote goes out.

import Foundation

/// What the time went to.
struct AttentionTarget: Hashable, Sendable {
    var cardId: Int?
    var taskId: Int?
    var signalId: Int?
    var decisionId: Int?
}

/// One stretch of your time, as the daemon keeps it.
struct Attention: Codable, Hashable, Sendable {
    enum Kind: String, Codable, Sendable { case read, write }
    var kind: Kind
    var ms: Int
    var cardId: Int?
    var taskId: Int?
    var signalId: Int?
    var decisionId: Int?
    var device: String?
}

@MainActor
final class AttentionClock {
    /// Longest pause between keystrokes that still counts as writing.
    static let typingGap: TimeInterval = 30
    /// Longest one look at a card counts for: open longer than that, you weren't reading it.
    static let readMax: TimeInterval = 10 * 60
    /// Anything shorter isn't worth saying.
    static let minimum: TimeInterval = 1

    private let report: (Attention) -> Void
    private let now: () -> Date
    private var reading: (target: AttentionTarget, since: Date)?
    private var writing: TimeInterval = 0
    private var lastKey: Date?

    init(now: @escaping () -> Date = Date.init, report: @escaping (Attention) -> Void) {
        self.now = now
        self.report = report
    }

    /// What's in front of you now: a card, or nothing (none open, or the app put away).
    func look(_ target: AttentionTarget?) {
        if let reading, reading.target == target { return }
        let t = now()
        if let reading { say(.read, reading.target, min(t.timeIntervalSince(reading.since), Self.readMax)) }
        reading = target.map { ($0, t) }
    }

    /// A keystroke in the prompt.
    func typed() {
        let t = now()
        if let lastKey, t.timeIntervalSince(lastKey) <= Self.typingGap { writing += t.timeIntervalSince(lastKey) }
        lastKey = t
    }

    /// What you were writing went to `target`.
    func wrote(_ target: AttentionTarget) {
        let seconds = writing
        writing = 0
        lastKey = nil
        say(.write, target, seconds)
    }

    private func say(_ kind: Attention.Kind, _ target: AttentionTarget, _ seconds: TimeInterval) {
        guard seconds >= Self.minimum else { return }
        report(Attention(
            kind: kind,
            ms: Int((seconds * 1000).rounded()),
            cardId: target.cardId,
            taskId: target.taskId,
            signalId: target.signalId,
            decisionId: target.decisionId,
            device: "iphone"
        ))
    }
}
