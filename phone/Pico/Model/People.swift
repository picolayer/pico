// Who people are, as on the Mac: Slack's directory as the Mac keeps it (`/v1/people`), with what
// Pico learned about working with them, and how cards name them (the Mac's `people.ts`).

import Foundation
import Observation

/// Someone you work with: who they are in Slack and GitHub, and what Pico learned about them.
struct Person: Codable, Hashable, Sendable, Identifiable {
    var id: Int
    var name: String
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
    /// or a first name only one of them has.
    func find(_ who: String?) -> Person? {
        guard let who else { return nil }
        let w = who.trimmingCharacters(in: .whitespaces).trimmingCharacters(in: CharacterSet(charactersIn: "@")).lowercased()
        guard !w.isEmpty else { return nil }
        let same = { (s: String?) in s?.lowercased() == w }
        if let p = all.first(where: { same($0.name) || same($0.slackHandle) || same($0.github) }) { return p }
        let firsts = all.filter { $0.name.split(separator: " ").first?.lowercased() == w }
        return firsts.count == 1 ? firsts[0] : nil
    }

    /// A name as the directory has it ("Ken" → "Ken Lee"), else as it is.
    func canon(_ name: String) -> String { find(name)?.name ?? name }

    /// How text may name everyone: their whole name, @handle, and their first name when only one
    /// has it; and `names` (from cards) as they are.
    func aliases(names: [String]) -> [PersonAlias] {
        var out: [PersonAlias] = []
        var firsts: [String: Int] = [:]
        for p in all { if let f = p.name.split(separator: " ").first { firsts[f.lowercased(), default: 0] += 1 } }
        for p in all {
            out.append(PersonAlias(text: p.name, name: p.name, exact: false))
            if let h = p.slackHandle { out.append(PersonAlias(text: "@\(h)", name: p.name, exact: false)) }
            if let first = p.name.split(separator: " ").first.map(String.init), first != p.name, first.count >= 3,
               firsts[first.lowercased()] == 1 {
                out.append(PersonAlias(text: first, name: p.name, exact: true))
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
