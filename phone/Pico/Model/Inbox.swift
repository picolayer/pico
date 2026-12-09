// The inbox's view of the cards, as on the Mac (`inbox.ts`, `priorities.ts`): which show
// (filters, unread only), in what order, how they're grouped, and how priorities are drawn.
// Remembered on this device.

import Foundation
import Observation

/// What a card is, for filtering and grouping.
enum InboxKind: String, Codable, CaseIterable, Identifiable, Sendable {
    case decision, reply, note, finished, quarantine
    var id: Self { self }
    var title: String {
        switch self {
        case .decision: String(localized: "Decision")
        case .reply: String(localized: "Reply to send")
        case .note: String(localized: "Note")
        case .finished: String(localized: "Work finished")
        case .quarantine: String(localized: "Quarantine")
        }
    }
    var symbol: String {
        switch self {
        case .decision: "arrow.triangle.branch"
        case .reply: "arrowshape.turn.up.left"
        case .note: "doc.text"
        case .finished: "checkmark.circle"
        case .quarantine: "exclamationmark.shield"
        }
    }
}

enum GroupBy: String, Codable, CaseIterable, Identifiable, Sendable {
    case none, priority, project, kind
    var id: Self { self }
    var title: String {
        switch self {
        case .none: String(localized: "No Grouping")
        case .priority: String(localized: "Priority")
        case .project: String(localized: "Project")
        case .kind: String(localized: "Type")
        }
    }
}

enum InboxOrder: String, Codable, CaseIterable, Identifiable, Sendable {
    case priority, newest, oldest
    var id: Self { self }
    var title: String {
        switch self {
        case .priority: String(localized: "Priority")
        case .newest: String(localized: "Newest")
        case .oldest: String(localized: "Oldest")
        }
    }
}

struct InboxFilters: Codable, Equatable, Sendable {
    var kind: [InboxKind] = []
    /// Who it's from (a Slack name); "" for cards from no one (Pico's own).
    var from: [String] = []
    /// Who's in it: who it's from, who else is in the group DM, who it mentions.
    var involved: [String] = []
    /// Its project; "" for cards with none.
    var project: [String] = []
    /// Priority levels (0, the most urgent), as shown.
    var priority: [Int] = []

    var any: Bool { !(kind.isEmpty && from.isEmpty && involved.isEmpty && project.isEmpty && priority.isEmpty) }
}

extension InboxFilters {
    /// What an older version kept leaves the rest out.
    init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        kind = try c.decodeIfPresent([InboxKind].self, forKey: .kind) ?? []
        from = try c.decodeIfPresent([String].self, forKey: .from) ?? []
        involved = try c.decodeIfPresent([String].self, forKey: .involved) ?? []
        project = try c.decodeIfPresent([String].self, forKey: .project) ?? []
        priority = try c.decodeIfPresent([Int].self, forKey: .priority) ?? []
    }
}

struct InboxDisplay: Codable, Equatable, Sendable {
    var groupBy: GroupBy = .none
    var order: InboxOrder = .priority
    var unreadFirst = false
    var unreadOnly = false
    var showLater = true
    /// After you act on a card (decide, send, Done, Later), the next one's screen opens in its
    /// place; off, back to the list.
    var openNext = false

    init() {}

    /// What was kept, with anything it doesn't say (kept before it was added) as it starts.
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let d = InboxDisplay()
        groupBy = (try? c.decodeIfPresent(GroupBy.self, forKey: .groupBy)) ?? d.groupBy
        order = (try? c.decodeIfPresent(InboxOrder.self, forKey: .order)) ?? d.order
        unreadFirst = (try? c.decodeIfPresent(Bool.self, forKey: .unreadFirst)) ?? d.unreadFirst
        unreadOnly = (try? c.decodeIfPresent(Bool.self, forKey: .unreadOnly)) ?? d.unreadOnly
        showLater = (try? c.decodeIfPresent(Bool.self, forKey: .showLater)) ?? d.showLater
        openNext = (try? c.decodeIfPresent(Bool.self, forKey: .openNext)) ?? d.openNext
    }
}

enum PriorityIcon: String, Codable, CaseIterable, Identifiable, Sendable {
    case urgent, alert, flame, bars3, bars2, bars1, arrowUp = "arrow-up", arrowDown = "arrow-down", dot, dashes, none
    var id: Self { self }
    var title: String {
        switch self {
        case .urgent: String(localized: "Exclamation")
        case .alert: String(localized: "Warning")
        case .flame: String(localized: "Flame")
        case .bars3: String(localized: "Three Bars")
        case .bars2: String(localized: "Two Bars")
        case .bars1: String(localized: "One Bar")
        case .arrowUp: String(localized: "Arrow Up")
        case .arrowDown: String(localized: "Arrow Down")
        case .dot: String(localized: "Dot")
        case .dashes: String(localized: "Dashes")
        case .none: String(localized: "None")
        }
    }
}

/// How many priority levels show, and each one's icon. Pico weighs everything on four (P0 to P3);
/// with fewer, the lower ones show together.
struct Priorities: Codable, Equatable, Sendable {
    var count: Int = 4
    var icons: [PriorityIcon] = Priorities.defaultIcons(4)

    static func defaultIcons(_ count: Int) -> [PriorityIcon] {
        switch count {
        case 2: [.urgent, .none]
        case 3: [.urgent, .bars2, .bars1]
        default: [.urgent, .bars3, .bars2, .bars1]
        }
    }

    static func names(_ count: Int) -> [String] {
        switch count {
        case 2: [String(localized: "Urgent"), String(localized: "Normal")]
        case 3: [String(localized: "Urgent"), String(localized: "Normal"), String(localized: "Low")]
        default: [String(localized: "Urgent"), String(localized: "High"), String(localized: "Medium"), String(localized: "Low")]
        }
    }

    var names: [String] { Self.names(count) }

    /// The level (0, the most urgent) a priority shows at. Three: P1 and P2 are Normal, P3 Low.
    /// Two: P0 is Urgent, the rest Normal.
    func level(_ p: Priority) -> Int {
        let r = ["P0": 0, "P1": 1, "P2": 2, "P3": 3][p.rawValue] ?? 3
        switch count {
        case 2: return r == 0 ? 0 : 1
        case 3: return r == 0 ? 0 : r == 3 ? 2 : 1
        default: return r
        }
    }

    func icon(_ level: Int) -> PriorityIcon { level < icons.count ? icons[level] : .none }
    func name(_ level: Int) -> String { level < names.count ? names[level] : "" }
}

/// A row in the inbox: a decision or a card.
enum InboxItem: Identifiable, Hashable, Sendable {
    case decision(Decision)
    case card(Card)

    var id: String { key }
    var key: String {
        switch self {
        case .decision(let d): "d\(d.decisionId)"
        case .card(let c): "c\(c.id)"
        }
    }
    var route: Route {
        switch self {
        case .decision(let d): .decision(d.decisionId)
        case .card(let c): .card(c.id)
        }
    }
    var priority: Priority {
        switch self {
        case .decision(let d): d.priority
        case .card(let c): c.priority
        }
    }
    var project: String? {
        switch self {
        case .decision(let d): d.project
        case .card(let c): c.project
        }
    }
    var created: Date {
        switch self {
        case .decision(let d): d.createdAt
        case .card(let c): c.createdAt
        }
    }
    var kind: InboxKind {
        switch self {
        case .decision: return .decision
        case .card(let c):
            if c.danger != nil { return .quarantine }
            if c.reply != nil { return .reply }
            return c.tone == .done ? .finished : .note
        }
    }
    /// Whether it has every word of `query` in what it says (its title, text, where it is, who
    /// it's from, its PRs and issues), as on the Mac. Any case; nothing typed matches everything.
    func matches(_ query: String) -> Bool {
        let words = query.lowercased().split(whereSeparator: \.isWhitespace)
        guard !words.isEmpty else { return true }
        let said: [String?]
        switch self {
        case .decision(let d):
            said = [d.question, d.context, d.taskTitle, d.project, d.source?.from, d.source?.place] + d.options + d.refs.map(\.id)
        case .card(let c):
            said = [c.title, c.body, c.project, c.source?.from, c.source?.place, c.reply?.to, c.reply?.place, c.reply?.said] + c.refs.map(\.id)
        }
        let hay = said.compactMap { $0 }.joined(separator: "\n").lowercased()
        return words.allSatisfy { hay.contains($0) }
    }

    /// Everyone in it: who it's from, who else is in its conversation (as the directory names them),
    /// and anyone `known` says its text names ("@nadir", "Nadir Akhmetov", "Nadir" when only one has
    /// that name). The Mac's `involved`.
    @MainActor
    func people(known: [PersonAlias]) -> [String] {
        var out: [String] = []
        let said: [String?]
        switch self {
        case .decision(let d): said = [d.question, d.context, d.taskTitle]
        case .card(let c): said = [c.title, c.body, c.reply?.said]
        }
        for p in direct.map(People.shared.canon) where !out.contains(p) { out.append(p) }
        let text = said.compactMap { $0 }.joined(separator: "\n")
        let hay = text.lowercased()
        for a in known where a.text.count >= 2 && !out.contains(a.name) {
            if a.exact ? Self.names(text, a.text, notFirst: true) : Self.names(hay, a.text.lowercased(), notFirst: false) {
                out.append(a.name)
            }
        }
        return out
    }

    /// Who it's from and who else is in its conversation, as the card says them.
    private var direct: [String] {
        switch self {
        case .decision(let d): return ([d.source?.from] + (d.source?.people ?? [])).compactMap { $0 }
        case .card(let c): return ([from] + (c.source?.people ?? [])).compactMap { $0 }
        }
    }

    /// Whether `hay` has `name` as a whole word, not part of one ("Al" in "also"); `notFirst`: not
    /// as the text's first word (a capitalised verb, "Mark PR ready").
    private static func names(_ hay: String, _ name: String, notFirst: Bool) -> Bool {
        var from = hay.startIndex
        while let r = hay.range(of: name, range: from..<hay.endIndex) {
            let before = r.lowerBound == hay.startIndex ? nil : hay[hay.index(before: r.lowerBound)]
            let after = r.upperBound == hay.endIndex ? nil : hay[r.upperBound]
            let whole = !(before?.isLetter ?? false || before?.isNumber ?? false) && !(after?.isLetter ?? false || after?.isNumber ?? false)
            let first = hay[hay.startIndex..<r.lowerBound].trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            if whole, !(notFirst && first) { return true }
            from = hay.index(after: r.lowerBound)
        }
        return false
    }

    /// Everyone the cards come from or have in their conversations, as the directory names them.
    @MainActor
    static func everyone(_ items: [InboxItem]) -> [String] {
        var out: [String] = []
        for item in items {
            for p in item.direct.map(People.shared.canon) where !out.contains(p) { out.append(p) }
        }
        return out
    }

    /// How the cards' text may name people: everyone in the directory, and everyone on the cards.
    @MainActor
    static func aliases(_ items: [InboxItem]) -> [PersonAlias] {
        People.shared.aliases(names: everyone(items))
    }

    /// Who it's from: who wrote the message it's about, or whom a reply answers.
    var from: String? {
        switch self {
        case .decision(let d): return d.source?.from
        case .card(let c):
            if let from = c.source?.from { return from }
            guard let r = c.reply, r.to != r.place else { return nil }
            return r.to
        }
    }
}

/// A group of rows: what it's called, its priority level when grouped by priority, and its rows.
struct CardGroup: Identifiable, Equatable {
    var key: String
    var title: String
    var level: Int? = nil
    var items: [InboxItem] = []

    var id: String { key }
    var count: Int { items.count }
}

@MainActor
@Observable
final class InboxSettings {
    static let shared = InboxSettings()

    private let defaults: UserDefaults

    var filters: InboxFilters { didSet { save(filters, Keys.filters) } }
    /// Finding in the inbox: the field shows, and only cards with every word typed (not kept).
    var finding = false
    var query = ""
    var display: InboxDisplay { didSet { save(display, Keys.display) } }
    var priorities: Priorities {
        didSet {
            // A different count: the levels picked mean something else now.
            if priorities.count != oldValue.count, !filters.priority.isEmpty { filters.priority = [] }
            save(priorities, Keys.priorities)
        }
    }

    enum Keys {
        static let filters = "inbox.filters"
        static let display = "inbox.display"
        static let priorities = "inbox.priorities"
        static let all = [filters, display, priorities, "cards.groupBy"]
    }

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        func load<T: Decodable>(_ key: String) -> T? {
            defaults.data(forKey: key).flatMap { try? JSONDecoder().decode(T.self, from: $0) }
        }
        filters = load(Keys.filters) ?? InboxFilters()
        var display: InboxDisplay = load(Keys.display) ?? InboxDisplay()
        // Before the inbox: grouped by project, if that's what you'd picked.
        if defaults.data(forKey: Keys.display) == nil, defaults.string(forKey: "cards.groupBy") == "project" { display.groupBy = .project }
        self.display = display
        var p: Priorities = load(Keys.priorities) ?? Priorities()
        if ![2, 3, 4].contains(p.count) { p = Priorities() }
        if p.icons.count != p.count { p.icons = Priorities.defaultIcons(p.count) }
        priorities = p
    }

    /// Back to how it starts (the sample data, the snapshots).
    func reset() {
        finding = false
        query = ""
        filters = InboxFilters()
        display = InboxDisplay()
        priorities = Priorities()
    }

    private func save(_ value: some Encodable, _ key: String) {
        if let data = try? JSONEncoder().encode(value) { defaults.set(data, forKey: key) }
    }

    func toggle(kind: InboxKind) { filters.kind.toggle(kind) }
    func toggle(from: String) { filters.from.toggle(from) }
    func toggle(involved: String) { filters.involved.toggle(involved) }
    func toggle(project: String) { filters.project.toggle(project) }
    func toggle(level: Int) { filters.priority.toggle(level) }

    /// Whether `item` passes the filters: in each field with any picked, it's one of them.
    func passes(_ item: InboxItem, unread: Bool, known: [PersonAlias] = [], finding: Bool = true) -> Bool {
        if display.unreadOnly, !unread { return false }
        if finding, !item.matches(query) { return false }
        let f = filters
        if !f.kind.isEmpty, !f.kind.contains(item.kind) { return false }
        if !f.from.isEmpty, !f.from.contains(item.from ?? "") { return false }
        if !f.involved.isEmpty, !item.people(known: known).contains(where: f.involved.contains) { return false }
        if !f.project.isEmpty, !f.project.contains(item.project ?? "") { return false }
        if !f.priority.isEmpty, !f.priority.contains(priorities.level(item.priority)) { return false }
        return true
    }

    /// The inbox's count, as its filters and unread only have it (not what's typed in Find): how
    /// many you haven't opened, of how many. The Mac's `tally`.
    func tally(_ brief: Brief, isNew: (String) -> Bool) -> (fresh: Int, total: Int) {
        let all: [InboxItem] = brief.needsYou.map(InboxItem.decision) + brief.cards.map(InboxItem.card)
        let known = filters.involved.isEmpty ? [] : InboxItem.aliases(all)
        let shown = all.filter { passes($0, unread: isNew($0.key), known: known, finding: false) }
        return (shown.filter { isNew($0.key) }.count, shown.count)
    }

    /// The Mac's `arrange`: the rows in groups, in order. Quarantine is kept apart, last, unless
    /// grouped by type. Without grouping, one group with no title. By priority, decisions come first
    /// in each level (they wait on you); else by when they came. Unread first, when asked, before
    /// all of that. `keep` stays though the filters would hide it (the card you have open).
    func arrange(_ brief: Brief, isNew: (String) -> Bool, keep: String? = nil) -> [CardGroup] {
        let all: [InboxItem] = brief.needsYou.map(InboxItem.decision) + brief.cards.map(InboxItem.card)
        // The open card stays though opening it made it read; not past what you typed or picked.
        let known = filters.involved.isEmpty ? [] : InboxItem.aliases(all)
        let shown = all.enumerated().filter { passes($0.element, unread: isNew($0.element.key) || $0.element.key == keep, known: known) }
        let d = display
        func before(_ a: (offset: Int, element: InboxItem), _ b: (offset: Int, element: InboxItem)) -> Bool {
            if d.unreadFirst {
                let (x, y) = (isNew(a.element.key), isNew(b.element.key))
                if x != y { return x }
            }
            switch d.order {
            case .priority:
                if a.element.priority != b.element.priority { return a.element.priority < b.element.priority }
                let (x, y) = (a.element.kind == .decision, b.element.kind == .decision)
                if x != y { return x }
            case .newest, .oldest:
                if a.element.created != b.element.created {
                    return d.order == .newest ? a.element.created > b.element.created : a.element.created < b.element.created
                }
            }
            return a.offset < b.offset
        }
        var groups: [String: (group: CardGroup, rank: Int, first: Int, rows: [(offset: Int, element: InboxItem)])] = [:]
        let kinds = InboxKind.allCases
        for row in shown {
            let item = row.element
            let r = ["P0": 0, "P1": 1, "P2": 2, "P3": 3][item.priority.rawValue] ?? 3
            var key = "", title = "", level: Int? = nil, rank = 0
            if item.kind == .quarantine, d.groupBy != .kind {
                (key, title, rank) = ("quarantine", InboxKind.quarantine.title, 1_000_000)
            } else {
                switch d.groupBy {
                case .priority:
                    let l = priorities.level(item.priority)
                    (key, title, level, rank) = ("p\(l)", priorities.name(l), l, l)
                case .project:
                    // The most urgent project first; cards with none after those with one.
                    (key, title, rank) = (item.project ?? "", item.project ?? String(localized: "No project"), (item.project == nil ? 1000 : 0) + r)
                case .kind:
                    (key, title, rank) = (item.kind.rawValue, item.kind.title, kinds.firstIndex(of: item.kind) ?? 0)
                case .none:
                    break
                }
            }
            if var g = groups[key] {
                g.rows.append(row)
                g.rank = min(g.rank, rank)
                groups[key] = g
            } else {
                groups[key] = (CardGroup(key: key, title: title, level: level), rank, row.offset, [row])
            }
        }
        return groups.values
            .sorted { $0.rank != $1.rank ? $0.rank < $1.rank : $0.first < $1.first }
            .map { g in
                var group = g.group
                group.items = g.rows.sorted(by: before).map(\.element)
                return group
            }
    }
}

private extension Array where Element: Equatable {
    mutating func toggle(_ value: Element) {
        if let i = firstIndex(of: value) { remove(at: i) } else { append(value) }
    }
}
