// What needs you: decisions first, then cards (by urgency, or by project), what looks like an
// attack apart at the end, then what comes back later. Plain rows, as on the Mac: a title, one
// line, its project. Swipe a card to put it away or off; touch and hold for everything else.

import SwiftUI

/// How the cards are grouped, as on the Mac (⌘G there).
enum GroupBy: String, CaseIterable, Identifiable {
    case urgency, project

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .urgency: "By Urgency"
        case .project: "By Project"
        }
    }
}

/// A group of rows: what it's called, and decisions and cards in it.
struct CardGroup: Identifiable, Equatable {
    var key: String
    var title: String
    var decisions: [Decision] = []
    var cards: [Card] = []

    var id: String { key }
    var count: Int { decisions.count + cards.count }

    /// The Mac's `groupItems`, on the phone: most urgent first, and in each group its decisions
    /// first (they wait on you); what looks like an attack is always last, in Quarantine.
    static func groups(_ brief: Brief, by: GroupBy) -> [CardGroup] {
        let safe = brief.cards.filter { $0.danger == nil }
        var out: [CardGroup] = []
        switch by {
        case .urgency:
            for p in [Priority.p0, .p1, .p2, .p3] {
                let decisions = brief.needsYou.filter { $0.priority == p }
                let cards = safe.filter { $0.priority == p }
                if !decisions.isEmpty || !cards.isEmpty {
                    out.append(CardGroup(key: p.rawValue, title: p.urgency, decisions: decisions, cards: cards))
                }
            }
        case .project:
            var order: [String] = []
            var groups: [String: CardGroup] = [:]
            func group(_ project: String?) -> String {
                let key = project ?? ""
                if groups[key] == nil {
                    order.append(key)
                    groups[key] = CardGroup(key: "p-\(key)", title: project ?? String(localized: "Other"))
                }
                return key
            }
            for d in brief.needsYou.sorted(by: { $0.priority < $1.priority }) { groups[group(d.project)]!.decisions.append(d) }
            for c in safe.sorted(by: { $0.priority < $1.priority }) { groups[group(c.project)]!.cards.append(c) }
            // Most urgent first; what has no project last.
            out = order.compactMap { groups[$0] }.sorted { a, b in
                if (a.key == "p-") != (b.key == "p-") { return b.key == "p-" }
                return a.rank < b.rank
            }
        }
        let quarantined = brief.cards.filter { $0.danger != nil }
        if !quarantined.isEmpty { out.append(CardGroup(key: "quarantine", title: String(localized: "Quarantine"), cards: quarantined)) }
        return out
    }

    private var rank: Priority {
        (decisions.map(\.priority) + cards.map(\.priority)).min() ?? .p3
    }
}

extension Priority {
    /// The Mac's `URGENCY`, as a group's name.
    var urgency: String {
        switch self {
        case .p0: String(localized: "Urgent")
        case .p1: String(localized: "Important")
        case .p2: String(localized: "Normal")
        case .p3: String(localized: "Later")
        }
    }
}

struct CardsView: View {
    @Environment(AppModel.self) private var model
    @AppStorage("cards.groupBy") private var groupBy = GroupBy.urgency
    @State private var ask: ItemAsk?

    var body: some View {
        Group {
            if let brief = model.brief {
                list(brief)
            } else {
                ConnectingView()
            }
        }
        .itemAsks($ask)
    }

    private func list(_ brief: Brief) -> some View {
        let groups = CardGroup.groups(brief, by: groupBy)
        return ScrollViewReader { scroll in
            List {
                // What you sent or decided waits a few seconds before it counts: on top, hazed, to
                // take back.
                if !model.going.isEmpty {
                    Section {
                        ForEach(model.going) { item in
                            GoingRow(item: item) {
                                Task {
                                    switch item {
                                    case .reply(let card): await model.undoSend(card)
                                    case .answer(let decision): await model.takeBack(decision)
                                    }
                                }
                            }
                            .picoRow()
                            .id(item.id)
                        }
                    }
                }
                // A source Pico can't reach: said, so an empty list means nothing's waiting.
                if !brief.sourcesDown.isEmpty {
                    Section {
                        ForEach(brief.sourcesDown, id: \.source) { down in
                            Label("\(down.source) can't be reached: \(down.problem)", systemImage: "circle.dashed")
                                .font(.subheadline)
                                .foregroundStyle(.muted)
                                .picoRow()
                        }
                    }
                }
                if !brief.usage.isEmpty {
                    Section {
                        ForEach(brief.usage, id: \.agent) { limit in
                            UsageRow(agent: limit.agent, resetsAt: limit.resetsAt, waiting: limit.queued.count)
                                .picoRow()
                        }
                    }
                }
                ForEach(Array(groups.enumerated()), id: \.element.id) { i, group in
                    Section {
                        ForEach(group.decisions) { decisionRow($0) }
                        ForEach(group.cards) { cardRow($0) }
                    } header: {
                        header(
                            GroupHeader(text: Text(group.title), count: group.count, color: group.key == "quarantine" ? .red : .amber),
                            first: i == 0
                        )
                    }
                }
                if !brief.later.isEmpty {
                    Section {
                        ForEach(brief.later) { item in
                            LaterRow(item: item)
                                .picoRow()
                                .swipeActions(edge: .trailing) {
                                    Button(item.isScheduled ? "Call Off" : "Now", systemImage: item.isScheduled ? "xmark" : "arrow.uturn.backward") {
                                        Task { await model.bringBack(item) }
                                    }
                                    .tint(item.isScheduled ? .red : .accentMark)
                                }
                                .contextMenu {
                                    if item.isScheduled {
                                        Button("Call It Off", systemImage: "xmark", role: .destructive) { Task { await model.bringBack(item) } }
                                    } else {
                                        Button("Bring Back Now", systemImage: "arrow.uturn.backward") { Task { await model.bringBack(item) } }
                                    }
                                }
                        }
                    } header: {
                        GroupHeader(title: "Later", count: brief.later.count)
                    }
                }
            }
            .picoList()
            .overlay {
                if brief.needsYou.isEmpty, brief.cards.isEmpty, brief.usage.isEmpty, brief.later.isEmpty, model.going.isEmpty {
                    AllClear(done: !brief.done.isEmpty)
                }
            }
            .refreshable { await model.refresh() }
            // Something just sent or decided: up to where it waits, so you see it and can take it back.
            .onChange(of: model.going.map(\.id)) { old, new in
                guard let added = new.first(where: { !old.contains($0) }) else { return }
                withAnimation(.smooth) { scroll.scrollTo(added, anchor: .top) }
            }
        }
    }

    /// A group's header; the first has the way they're grouped beside it.
    private func header(_ title: GroupHeader, first: Bool) -> some View {
        HStack {
            title
            Spacer()
            if first {
                Menu {
                    Picker("Group", selection: $groupBy) {
                        ForEach(GroupBy.allCases) { Text($0.title).tag($0) }
                    }
                } label: {
                    Image(systemName: "line.3.horizontal.decrease")
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(.dim)
                        .frame(width: 30, height: 22)
                        .contentShape(.rect)
                }
                .accessibilityLabel("Group")
                .accessibilityIdentifier("group-by")
            }
        }
    }

    private func decisionRow(_ decision: Decision) -> some View {
        NavigationLink(value: Route.decision(decision.decisionId)) {
            DecisionRow(decision: decision, new: model.isNew("d\(decision.decisionId)"))
        }
        .picoRow()
        .swipeActions(edge: .leading) {
            Button("Later", systemImage: "clock") { ask = .later(.decision(decision.decisionId)) }
                .tint(.amber)
        }
        .contextMenu {
            DecisionMenu(decision: decision, ask: $ask) { replyTo(.decision(decision.decisionId)) }
        }
    }

    private func cardRow(_ card: Card) -> some View {
        NavigationLink(value: Route.card(card.id)) {
            CardRow(card: card, new: model.isNew("c\(card.id)"))
        }
        .picoRow()
        .swipeActions(edge: .trailing, allowsFullSwipe: true) {
            Button("Done", systemImage: "checkmark") { Task { await model.done(card) } }
                .tint(.green)
        }
        .swipeActions(edge: .leading) {
            Button("Later", systemImage: "clock") { ask = .later(.card(card.id)) }
                .tint(.amber)
        }
        .contextMenu {
            CardMenu(card: card, ask: $ask) { replyTo(.card(card.id)) }
        }
    }

    /// What you type next in the prompt goes to it.
    private func replyTo(_ route: Route) {
        model.replyingTo = route
        model.askForPrompt()
    }
}

/// Nothing needs you: Pico, content (pleased when work has just finished), and a word.
struct AllClear: View {
    var done = false
    private var accent = Appearance.shared.accent

    init(done: Bool = false) { self.done = done }

    var body: some View {
        VStack(spacing: 14) {
            PicoView(pose: done ? .done : .idle, colour: accent.shades.dark)
                .frame(width: 56, height: 56)
            Text("Nothing needs you right now.")
                .font(.subheadline)
                .foregroundStyle(.muted)
        }
        .accessibilityElement(children: .combine)
    }
}

/// Never opened: a point of the accent, as the Mac's bell.
struct NewMark: View {
    var body: some View {
        Circle()
            .fill(Color.accentMark)
            .frame(width: 7, height: 7)
            .accessibilityLabel("New")
    }
}

/// Something on its way: its row as it was, hazed (nothing on it works until it's taken back),
/// and under it how long until it counts, with a button to take it back.
struct GoingRow: View {
    let item: Going
    let takeBack: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Group {
                switch item {
                case .reply(let card): CardRow(card: card, new: false)
                case .answer(let decision): DecisionRow(decision: decision, new: false)
                }
            }
            .opacity(0.45)
            .saturation(0.3)
            .blur(radius: 0.4)
            .allowsHitTesting(false)
            .accessibilityHidden(true)
            HStack(spacing: 8) {
                TimelineView(.periodic(from: .now, by: 1)) { context in
                    Text(item.line(at: context.date))
                        .font(.footnote)
                        .foregroundStyle(.muted)
                        .monospacedDigit()
                        .lineLimit(1)
                }
                Spacer(minLength: 0)
                Button(action: takeBack) {
                    Image(systemName: "arrow.uturn.backward")
                        .font(.footnote.weight(.semibold))
                        .frame(width: 32, height: 28)
                        .contentShape(.rect)
                }
                .buttonStyle(.borderless)
                .tint(Color.accentMark)
                .accessibilityLabel(Self.takeBackLabel(item))
                .accessibilityIdentifier("take-back")
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("going")
    }

    /// "Take back: sending to Anna in #eng", "Take back: answering “Allow”", as on the Mac.
    static func takeBackLabel(_ item: Going) -> String {
        switch item {
        case .reply(let card): String(localized: "Take back: sending to \(card.reply?.recipient ?? card.title)")
        case .answer(let d): String(localized: "Take back: answering “\(d.held?.answer ?? "")”")
        }
    }
}

struct CardRow: View {
    let card: Card
    var new = false

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let source = card.source {
                SourceLine(source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                if card.danger != nil {
                    DangerMark().font(.subheadline)
                } else if card.priority == .p0 {
                    UrgentMark().font(.subheadline)
                }
                Text(card.title)
                    .font(.callout.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
                Spacer(minLength: 0)
                if new { NewMark() }
            }
            if let danger = card.danger {
                Text("Looks like an attack: \(danger)")
                    .font(.subheadline)
                    .foregroundStyle(.red)
                    .lineLimit(2)
            } else if let line = card.body.map(plain), !line.isEmpty {
                Text(line)
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .lineLimit(1)
            }
            RowFooter(project: card.project, space: card.space, at: card.updatedAt, ids: ["c\(card.id)"] + (card.taskId.map { ["t\($0)"] } ?? []), refs: card.refs) {
                Tally(checks: card.checks, reads: card.artifacts.count)
            }
        }
        .accessibilityElement(children: .combine)
    }
}

/// How the checks went (✓ 3, or ✗ 1 failed) and that there's something to read.
private struct Tally: View {
    let checks: [Check]
    let reads: Int

    var body: some View {
        let failed = checks.filter { $0.status == .fail }.count
        let passed = checks.filter { $0.status == .pass }.count
        HStack(spacing: 8) {
            if failed > 0 {
                Label("\(failed)", systemImage: "xmark.circle")
                    .foregroundStyle(.red)
                    .accessibilityLabel("\(failed) of \(checks.count) checks failed")
            } else if passed > 0 {
                Label("\(passed)", systemImage: "checkmark.circle")
                    .foregroundStyle(.green)
                    .accessibilityLabel("\(passed) checks passed")
            }
            if reads > 0 {
                Image(systemName: "doc.text")
                    .foregroundStyle(.dim)
                    .accessibilityLabel("Something to read")
            }
        }
        .font(.caption)
        .labelStyle(.titleAndIcon)
    }
}

struct DecisionRow: View {
    let decision: Decision
    var new = false

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let source = decision.source {
                SourceLine(source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                if decision.priority == .p0 {
                    UrgentMark().font(.subheadline)
                }
                Text(decision.headline)
                    .font(.callout.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(3)
                Spacer(minLength: 0)
                if new { NewMark() }
            }
            if let call = decision.kind.call {
                Text(call)
                    .font(.footnote.monospaced())
                    .foregroundStyle(.muted)
                    .lineLimit(1)
            } else if let recommendation = decision.recommendation {
                Text(decision.recommendationReason.map { "Suggested: \(recommendation). \($0)" } ?? "Suggested: \(recommendation)")
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .lineLimit(1)
            }
            RowFooter(project: decision.project, space: decision.space, at: decision.createdAt, ids: ["d\(decision.decisionId)"], refs: decision.refs) {
                if !decision.asked.isEmpty {
                    Label("\(decision.asked.count)", systemImage: "bubble.left.and.bubble.right")
                        .font(.caption)
                        .foregroundStyle(.dim)
                        .accessibilityLabel("You asked \(decision.asked.count) times")
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

private struct RowFooter<Extra: View>: View {
    let project: String?
    let space: String?
    let at: Date
    var ids: [String] = []
    /// The PRs and issues it's about, beside the project, as on the Mac's closed cards.
    var refs: [WorkRef] = []
    @ViewBuilder var extra: Extra

    var body: some View {
        HStack(spacing: 8) {
            if project != nil || space != nil {
                ProjectChip(name: project, space: space)
                    .layoutPriority(1)
            }
            // As many as fit; the rest are on the card.
            ViewThatFits(in: .horizontal) {
                ForEach((0...min(refs.count, 3)).reversed(), id: \.self) { n in
                    HStack(spacing: 6) { ForEach(refs.prefix(n), id: \.self) { RefChip($0) } }
                }
            }
            extra
            Spacer(minLength: 0)
            ForEach(ids, id: \.self) { DevId(id: $0) }
            Text(at, format: .relative(presentation: .named))
                .font(.caption)
                .foregroundStyle(.dim)
        }
        .padding(.top, 2)
    }
}

extension LaterItem {
    /// Work scheduled for a time or a message (`s3`), not something you put off.
    var isScheduled: Bool { key.hasPrefix("s") }
}

private struct LaterRow: View {
    let item: LaterItem

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            Image(systemName: item.isScheduled ? "calendar" : "alarm")
                .foregroundStyle(.dim)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 4) {
                Text(item.title)
                    .font(.subheadline.weight(.medium))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
                HStack(spacing: 8) {
                    Group {
                        if let at = item.at {
                            Text(item.isScheduled ? "Starts \(at, format: .relative(presentation: .named))" : "Back \(at, format: .relative(presentation: .named))")
                        } else if let waitingFor = item.waitingFor {
                            Text("When \(waitingFor) arrives")
                        }
                    }
                    .font(.caption)
                    .foregroundStyle(.dim)
                    Spacer(minLength: 0)
                    DevId(id: item.key)
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

private struct UsageRow: View {
    let agent: String
    let resetsAt: Date?
    let waiting: Int

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            Image(systemName: "hourglass")
                .foregroundStyle(.amber)
            VStack(alignment: .leading, spacing: 2) {
                Text(agent == "lead" ? "Pico is out of usage" : "\(agent) is out of usage")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.ink)
                Group {
                    if let resetsAt {
                        Text("Back \(resetsAt, format: .relative(presentation: .named)); \(waiting) waiting")
                    } else {
                        Text("\(waiting) waiting; they go on when it's back")
                    }
                }
                .font(.caption)
                .foregroundStyle(.muted)
            }
        }
        .accessibilityElement(children: .combine)
    }
}

#Preview {
    NavigationStack {
        CardsView()
    }
    .environment(AppModel.preview())
}
