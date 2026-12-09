// Who people are, as on the Mac: Slack's directory as the Mac keeps it (`/v1/people`), with what
// Pico learned about working with them, and how cards name them (the Mac's `people.ts`).

import Foundation
import Observation

/// Someone you work with: who they are in Slack and GitHub, and what Pico learned about them.
struct Person: Codable, Hashable, Sendable, Identifiable {
    var id: Int
    var name: String
    /// What they go by in Slack, when it isn't their name.
    var displayName: String?
    var slackId: String?
    var slackHandle: String?
    var github: String?
    var avatar: String?
    /// Their position.
    var title: String?
    var goal: String?
    var currentGoal: String?
    var focus: [String]?
    var expertise: [String]?
    var prefers: [String]?
    /// How you write to them.
    var style: String?
    /// What you can hand them.
    var delegate: [String]?
    var delegatesToYou: [String]?
    /// What they may do where, as you said it.
    var access: [PersonAccess]?
    var learnedAt: String?
}

struct PersonAccess: Codable, Hashable, Sendable {
    var system: String
    var level: String
}

/// A way a card's text may name someone: `text` means `name`. `exact`: only as written (a first
/// name, capitalised, not opening the text), so "Mark PR ready" isn't Mark.
struct PersonAlias: Equatable, Sendable {
    var text: String
    var name: String
    var exact: Bool
}

/// The people the Mac knows; set as they come (AppModel), read by the inbox and the pills.
@MainActor @Observable
final class People {
    static let shared = People()
    var all: [Person] = []

    /// The person `who` names: their name, Slack handle or GitHub login (any case, `@` or not),
    /// or one word of a name only one of them has ("Nadir" for Mohamed Nadir Rhazi).
    func find(_ who: String?) -> Person? {
        guard let who else { return nil }
        let w = who.trimmingCharacters(in: .whitespaces).trimmingCharacters(in: CharacterSet(charactersIn: "@")).lowercased()
        guard !w.isEmpty else { return nil }
        let same = { (s: String?) in s?.lowercased() == w }
        if let p = all.first(where: { same($0.name) || same($0.displayName) || same($0.slackHandle) || same($0.github) }) { return p }
        // One word of a name only one has: a first name, or a middle name they go by.
        let with = all.filter { $0.name.lowercased().split(separator: " ").contains(Substring(w)) }
        return with.count == 1 && w.count >= 3 ? with[0] : nil
    }

    /// A name as the directory has it ("Ken" → "Ken Lee"), else as it is.
    func canon(_ name: String) -> String { find(name)?.name ?? name }

    /// How text may name everyone: their whole name, @handle, and their first name when only one
    /// has it; and `names` (from cards) as they are.
    func aliases(names: [String]) -> [PersonAlias] {
        var out: [PersonAlias] = []
        var count: [String: Int] = [:]
        for p in all { for w in Set(p.name.lowercased().split(separator: " ")) { count[String(w), default: 0] += 1 } }
        for p in all {
            out.append(PersonAlias(text: p.name, name: p.name, exact: false))
            if let d = p.displayName { out.append(PersonAlias(text: d, name: p.name, exact: d.count < 3 || !d.contains(" "))) }
            if let h = p.slackHandle { out.append(PersonAlias(text: "@\(h)", name: p.name, exact: false)) }
            let parts = p.name.split(separator: " ").map(String.init)
            guard parts.count > 1 else { continue }
            for part in parts where part.count >= 3 && count[part.lowercased()] == 1 {
                // "RHAZI" as a sentence writes it: "Rhazi".
                let written = part == part.uppercased() ? part.prefix(1) + part.dropFirst().lowercased() : part
                out.append(PersonAlias(text: String(written), name: p.name, exact: true))
            }
        }
        let known = Set(all.map(\.name))
        for n in names where !known.contains(n) { out.append(PersonAlias(text: n, name: n, exact: false)) }
        return out
    }

    /// Initials for someone with no photo: "NA" for Nadir Akhmetov.
    static func initials(_ name: String) -> String {
        let words = name.split(separator: " ")
        let first = words.first?.first.map(String.init) ?? ""
        let last = words.count > 1 ? words.last?.first.map(String.init) ?? "" : ""
        let s = (first + last).uppercased()
        return s.isEmpty ? "?" : s
    }
}

/// What you said about a card without putting it away (developer mode), as the Mac keeps it.
struct CardFeedback: Codable, Hashable, Sendable, Identifiable {
    var id: Int
    var at: String
    /// The card or decision: `c5`, `d12`.
    var about: String
    var title: String
    var said: String
    var addressedAt: String?
    var addressed: String?
}

private struct FeedbackRequest: Encodable {
    var about: String
    var said: String
}

private struct FeedbackAddressed: Encodable {
    var addressed: String?
}

extension AppModel {
    /// What you said about cards, newest first (developer mode).
    func loadFeedback() async {
        guard !sample, let daemon, let all = try? await daemon.get("v1/feedback", as: [CardFeedback].self) else { return }
        feedback = all
    }

    /// Say something about `about` (`c5`, `d12`); it stays up.
    func addFeedback(_ about: String, said: String) async {
        let said = said.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !said.isEmpty else { return }
        _ = await perform(String(localized: "Couldn't keep what you said")) { daemon in
            let saved = try await daemon.post("v1/feedback", FeedbackRequest(about: about, said: said), as: CardFeedback.self)
            self.feedback.insert(saved, at: 0)
        }
    }

    /// A comment dealt with, or open again (nil).
    func addressFeedback(_ id: Int, how: String?) async {
        _ = await perform(String(localized: "Couldn't change that comment")) { daemon in
            let saved = try await daemon.put("v1/feedback/\(id)", FeedbackAddressed(addressed: how), as: CardFeedback.self)
            self.feedback = self.feedback.map { $0.id == id ? saved : $0 }
        }
    }
}
