// The inbox: what needs you, most urgent first (or as its display options say), filtered as you
// like, what looks like an attack apart at the end, then what comes back later. Plain rows, as on
// the Mac: a title, one line, its project. Swipe a card to put it away or off; touch and hold for
// everything else.

import SwiftUI

struct CardsView: View {
    @Environment(AppModel.self) private var model
    @State private var ask: ItemAsk?
    private var inbox = InboxSettings.shared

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

    /// Lines for what's on its way, to take back.
    private func goingRows(_ lines: [Going]) -> some View {
        ForEach(lines) { item in
            GoingRow(item: item) {
                Task {
                    switch item {
                    case .reply(let card): await model.undoSend(card)
                    case .answer(let decision): await model.takeBack(decision)
                    }
                }
            }
            // A new wait for the same card (taken back, then sent or decided again): a new line,
            // its fuse from the start.
            .id("\(item.id)@\(item.at.timeIntervalSince1970)")
            .picoRow()
            .id(item.id)
        }
    }

    private func list(_ brief: Brief) -> some View {
        let groups = model.groups()
        let all = brief.needsYou.count + brief.cards.count
        let at = model.goingAt(shown: groups.flatMap(\.items).map(\.key))
        return ScrollViewReader { scroll in
            List {
                // What you sent or decided waits a few seconds before it counts, as a line where its
                // card was (GoingRow); here when where it was isn't shown.
                if let lines = at[AppModel.top] {
                    Section { goingRows(lines) }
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
                if all > 0 || inbox.finding {
                    InboxBar(brief: brief, hidden: all - groups.reduce(0) { $0 + $1.count })
                        .listRowBackground(Color.canvas)
                        .listRowInsets(EdgeInsets(top: 0, leading: 20, bottom: 0, trailing: 12))
                        .listRowSeparator(.hidden)
                }
                ForEach(groups) { group in
                    Section {
                        ForEach(group.items) { item in
                            if let lines = at[item.key] { goingRows(lines) }
                            switch item {
                            case .decision(let d): decisionRow(d, mark: group.level == nil)
                            case .card(let c): cardRow(c, mark: group.level == nil)
                            }
                        }
                        if group.id == groups.last?.id, let lines = at[AppModel.end] { goingRows(lines) }
                    } header: {
                        if !group.title.isEmpty {
                            HStack(spacing: 6) {
                                if let level = group.level {
                                    PriorityMark(icon: inbox.priorities.icon(level)).font(.footnote)
                                }
                                GroupHeader(text: Text(group.title), count: group.count, color: group.key == "quarantine" ? .red : nil)
                            }
                        }
                    }
                }
                // Everything's filtered out: said, so it isn't taken for nothing waiting.
                if all > 0, groups.isEmpty {
                    VStack(spacing: 10) {
                        Text(
                            !inbox.query.isEmpty && !inbox.filters.any && !inbox.display.unreadOnly ? "No card has “\(inbox.query)”."
                                : inbox.display.unreadOnly && !inbox.filters.any && inbox.query.isEmpty ? "Nothing unread." : "No card matches the filters."
                        )
                            .font(.subheadline)
                            .foregroundStyle(.muted)
                        Button("Show Everything") {
                            inbox.filters = InboxFilters()
                            inbox.display.unreadOnly = false
                            inbox.query = ""
                            inbox.finding = false
                        }
                        .font(.subheadline.weight(.medium))
                    }
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 24)
                    .listRowBackground(Color.canvas)
                    .listRowSeparator(.hidden)
                }
                if !brief.later.isEmpty, inbox.display.showLater {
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

    /// `mark`: its priority's icon, unless its group says it.
    private func decisionRow(_ decision: Decision, mark: Bool) -> some View {
        NavigationLink(value: Route.decision(decision.decisionId)) {
            DecisionRow(decision: decision, new: model.isNew("d\(decision.decisionId)"), priority: mark ? inbox.priorities : nil, people: model.people(in: .decision(decision)))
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

    private func cardRow(_ card: Card, mark: Bool) -> some View {
        NavigationLink(value: Route.card(card.id)) {
            CardRow(card: card, new: model.isNew("c\(card.id)"), priority: mark ? inbox.priorities : nil, people: model.people(in: .card(card)))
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

/// Never opened: a point of the accent at the row's left edge, as on the Mac (like Mail's).
struct NewMark: View {
    var body: some View {
        Circle()
            .fill(Color.accentMark)
            .frame(width: 7, height: 7)
            .accessibilityLabel("New")
    }
}

/// Something on its way, where its card was: one quiet line ("Sent to Sam · 4 s · Undo"), a fuse
/// along the bottom burning down, the next card right below (as on the Mac).
struct GoingRow: View {
    let item: Going
    let takeBack: () -> Void
    /// When it was first shown, for how much of the wait is left.
    @State private var start = Date.now

    var body: some View {
        TimelineView(.periodic(from: .now, by: 0.25)) { context in
            let whole = max(1, item.at.timeIntervalSince(start))
            let part = min(1, max(0, item.at.timeIntervalSince(context.date) / whole))
            HStack(spacing: 7) {
                Image(systemName: "arrow.uturn.backward")
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(Color.accentMark)
                Text(item.what)
                    .lineLimit(1)
                Text(item.left(at: context.date))
                    .foregroundStyle(.dim)
                    .monospacedDigit()
                Spacer(minLength: 0)
                Button("Undo", action: takeBack)
                    .font(.subheadline.weight(.semibold))
                    .buttonStyle(.borderless)
                    .tint(.primary)
                    .accessibilityLabel(Self.takeBackLabel(item))
                    .accessibilityIdentifier("take-back")
            }
            .font(.subheadline)
            .foregroundStyle(.muted)
            .padding(.leading, 12)
            .padding(.trailing, 10)
            .frame(minHeight: 40)
            .overlay(alignment: .bottomLeading) {
                GeometryReader { g in
                    Rectangle()
                        .fill(Color.accentMark)
                        .frame(width: g.size.width * part, height: 2)
                        .frame(maxHeight: .infinity, alignment: .bottom)
                }
            }
            .clipShape(.rect(cornerRadius: 10))
            .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(Color.dim.opacity(0.6), style: StrokeStyle(lineWidth: 1, dash: [4, 3])))
        }
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("going")
    }

    /// "Undo: sent to Anna in #eng", "Undo: chose “Allow”", as on the Mac.
    static func takeBackLabel(_ item: Going) -> String {
        switch item {
        case .reply(let card): String(localized: "Undo: sent to \(card.reply?.recipient ?? card.title)")
        case .answer(let d): String(localized: "Undo: chose “\(d.held?.answer ?? "")”")
        }
    }
}

struct CardRow: View {
    let card: Card
    var new = false
    /// How priorities show; nil when its group says it.
    var priority: Priorities? = nil
    /// Who's in it, as pills.
    var people: [String] = []

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let source = card.source {
                SourceLine(source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                if card.danger != nil {
                    DangerMark().font(.subheadline)
                } else if let priority {
                    PriorityMark(priorities: priority, of: card.priority).font(.subheadline)
                }
                Text(card.title)
                    .font(.callout.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
                Spacer(minLength: 0)
            }
            .overlay(alignment: .leading) { if new { NewMark().offset(x: -14) } }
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
            RowFooter(project: card.project, space: card.space, at: card.updatedAt, ids: ["c\(card.id)"] + (card.taskId.map { ["t\($0)"] } ?? []), refs: card.refs, people: people) {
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
    /// How priorities show; nil when its group says it.
    var priority: Priorities? = nil
    /// Who's in it, as pills.
    var people: [String] = []

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let source = decision.source {
                SourceLine(source)
            }
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                if let priority {
                    PriorityMark(priorities: priority, of: decision.priority).font(.subheadline)
                }
                Text(decision.headline)
                    .font(.callout.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(3)
                Spacer(minLength: 0)
            }
            .overlay(alignment: .leading) { if new { NewMark().offset(x: -14) } }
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
            RowFooter(project: decision.project, space: decision.space, at: decision.createdAt, ids: ["d\(decision.decisionId)"], refs: decision.refs, people: people) {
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
    /// Who's in it: a pill or two, as fit.
    var people: [String] = []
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
            ViewThatFits(in: .horizontal) {
                ForEach((0...min(people.count, 2)).reversed(), id: \.self) { n in
                    HStack(spacing: 6) { ForEach(people.prefix(n), id: \.self) { PersonPill(name: $0) } }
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
